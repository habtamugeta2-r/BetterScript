//! Isolated lightweight application capsules with monotonic capability attenuation,
//! parent-child surface composition, incremental dirty-rect repainting, and hibernation.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use bs_diagnostics::{BsError, BsResult};
use bs_ir::value::Value;
use bs_render::{
    layout::{
        layout_scene, rect_at_path, try_apply_layout_patches, IncrementalLayoutPatch, LayoutNode,
        Rect, Viewport,
    },
    paint::{display_list, Color, PaintOp},
    raster::{rasterize, rasterize_dirty_with_stats, Image},
    scene::{NodeKind, SceneNode as RenderNode},
};
use bs_runtime::scene::{
    NodePath, RenderPatch, Scene, SceneNode as RuntimeSceneNode, SceneProps, SceneStyle,
};
use bs_runtime::{eval_unit, LiveComponent, RefreshStats, Runtime, ServiceProxyFn};

use crate::store::ContentStore;

/// Lifecycle state of an application capsule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapsuleLifecycle {
    Active,
    Suspended,
    Hibernated,
    Terminated,
}

/// Child capsule composited inside a parent capsule viewport slot.
#[derive(Debug, Clone, PartialEq)]
pub struct EmbeddedSurface {
    pub child_id: u64,
    /// Optional parent node id where the child surface mounts dynamically.
    pub host_node_id: Option<String>,
    /// Explicit fallback / fixed bounds when no host node id is matched.
    pub bounds: Rect,
}

/// Configuration for creating a new isolated capsule.
#[derive(Debug, Clone)]
pub struct CapsuleSpec {
    pub name: String,
    pub unit_hash: String,
    pub component_name: Option<String>,
    pub props: BTreeMap<String, Value>,
    pub granted_caps: BTreeSet<String>,
    pub fuel_limit: Option<u64>,
    pub heap_object_limit: Option<usize>,
    pub viewport: Viewport,
    pub clear_color: Color,
    pub working_dir: PathBuf,
    pub parent_id: Option<u64>,
}

impl CapsuleSpec {
    pub fn new(name: impl Into<String>, unit_hash: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            unit_hash: unit_hash.into(),
            component_name: None,
            props: BTreeMap::new(),
            granted_caps: BTreeSet::new(),
            fuel_limit: None,
            heap_object_limit: None,
            viewport: Viewport::default(),
            clear_color: Color::WHITE,
            working_dir: PathBuf::from("."),
            parent_id: None,
        }
    }

    pub fn with_caps(mut self, caps: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.granted_caps = caps.into_iter().map(Into::into).collect();
        self
    }

    pub fn with_viewport(mut self, width: f32, height: f32) -> Self {
        self.viewport = Viewport { width, height };
        self
    }

    pub fn with_budgets(mut self, fuel: Option<u64>, heap_objects: Option<usize>) -> Self {
        self.fuel_limit = fuel;
        self.heap_object_limit = heap_objects;
        self
    }
}

/// Enforce monotonic capability attenuation: child requests cannot exceed parent grants.
pub fn attenuate_caps(
    parent_caps: &BTreeSet<String>,
    requested: &BTreeSet<String>,
) -> BsResult<BTreeSet<String>> {
    for cap in requested {
        if !parent_caps.contains(cap) {
            return Err(BsError::new(
                "E-402",
                format!(
                    "capability privilege escalation: child requested '{cap}' not held by parent"
                ),
            ));
        }
    }
    Ok(requested.clone())
}

/// Compact serialized state retained while a capsule is [`CapsuleLifecycle::Hibernated`].
#[derive(Debug, Clone, Default)]
pub struct CapsuleStateSnapshot {
    pub component_state: BTreeMap<String, Value>,
    pub global_state: BTreeMap<String, Value>,
    pub env_flags: Vec<String>,
    pub active_pseudo: BTreeMap<NodePath, String>,
    pub revoked_cap_ids: BTreeSet<u64>,
    pub revoked_targets: BTreeSet<String>,
    pub last_value: Option<Value>,
}

impl CapsuleStateSnapshot {
    /// Structural byte footprint estimate of retained hibernation metadata.
    pub fn approx_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self
                .component_state
                .iter()
                .map(|(k, v)| k.len() + approx_value_bytes(v))
                .sum::<usize>()
            + self
                .global_state
                .iter()
                .map(|(k, v)| k.len() + approx_value_bytes(v))
                .sum::<usize>()
            + self.env_flags.iter().map(|s| s.len() + 24).sum::<usize>()
            + self.revoked_cap_ids.len() * 8
            + self
                .revoked_targets
                .iter()
                .map(|s| s.len() + 24)
                .sum::<usize>()
    }
}

/// Transparent structural memory accounting for one capsule (for telemetry & benchmarks).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CapsuleMemoryFootprint {
    pub runtime_bytes: usize,
    pub scene_bytes: usize,
    pub layout_bytes: usize,
    pub framebuffer_bytes: usize,
    pub snapshot_bytes: usize,
}

impl CapsuleMemoryFootprint {
    pub fn total_bytes(&self) -> usize {
        self.runtime_bytes
            + self.scene_bytes
            + self.layout_bytes
            + self.framebuffer_bytes
            + self.snapshot_bytes
    }
}

/// Per-frame reactive, layout, and raster telemetry from mounting or patching a UI surface.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CapsuleRenderMetrics {
    pub layout_skipped: bool,
    pub ops_evaluated: usize,
    pub ops_culled: usize,
    pub dirty_pixels: usize,
    pub full_pixels: usize,
    pub surgical_slots: usize,
    pub total_slots: usize,
    pub used_surgical_reactive: bool,
}

/// An isolated execution + UI presentation capsule.
pub struct Capsule {
    pub id: u64,
    pub spec: CapsuleSpec,
    pub lifecycle: CapsuleLifecycle,
    pub runtime: Option<Runtime>,
    pub live: Option<LiveComponent>,
    pub headless_value: Option<Value>,
    pub captured_stdout: String,
    pub render_scene: Vec<RenderNode>,
    pub layout: Vec<LayoutNode>,
    pub ops: Vec<PaintOp>,
    pub framebuffer: Option<Image>,
    pub embedded_children: Vec<EmbeddedSurface>,
    pub snapshot: Option<CapsuleStateSnapshot>,
    pub last_dirty_pixels: usize,
    pub last_full_pixels: usize,
    pub last_metrics: CapsuleRenderMetrics,
}

impl Capsule {
    /// Instantiate and mount a capsule from a unit already stored in [`ContentStore`].
    pub fn spawn(id: u64, spec: CapsuleSpec, store: &ContentStore) -> BsResult<Self> {
        Self::spawn_with_proxy(id, spec, store, None, BTreeSet::new(), None)
    }

    /// Instantiate a capsule with optional initial snapshot and remote service proxy bindings.
    pub fn spawn_with_proxy(
        id: u64,
        spec: CapsuleSpec,
        store: &ContentStore,
        restore: Option<&CapsuleStateSnapshot>,
        remote_services: BTreeSet<String>,
        service_proxy: Option<ServiceProxyFn>,
    ) -> BsResult<Self> {
        let mut cap = Self {
            id,
            spec,
            lifecycle: CapsuleLifecycle::Active,
            runtime: None,
            live: None,
            headless_value: None,
            captured_stdout: String::new(),
            render_scene: Vec::new(),
            layout: Vec::new(),
            ops: Vec::new(),
            framebuffer: None,
            embedded_children: Vec::new(),
            snapshot: None,
            last_dirty_pixels: 0,
            last_full_pixels: 0,
            last_metrics: CapsuleRenderMetrics::default(),
        };
        cap.boot_with_proxy(store, restore, remote_services, service_proxy)?;
        Ok(cap)
    }

    fn boot_with_proxy(
        &mut self,
        store: &ContentStore,
        restore: Option<&CapsuleStateSnapshot>,
        remote_services: BTreeSet<String>,
        service_proxy: Option<ServiceProxyFn>,
    ) -> BsResult<()> {
        let unit = store.require(&self.spec.unit_hash)?;
        let mut rt = Runtime::new(self.spec.working_dir.clone());
        rt.set_sandbox_caps(self.spec.granted_caps.iter().cloned().collect());
        rt.set_fuel_limit(self.spec.fuel_limit);
        rt.set_heap_limit(self.spec.heap_object_limit);
        rt.capture_output = Some(String::new());
        if let Some(proxy) = service_proxy {
            rt.set_service_proxy(remote_services, proxy);
        }

        if let Some(snap) = restore {
            rt.revocations.revoked_cap_ids = snap.revoked_cap_ids.clone();
            rt.revocations.revoked_targets = snap.revoked_targets.clone();
        }

        let has_ui = self.spec.component_name.is_some() || !unit.bundle.components.is_empty();
        if has_ui {
            let mut live = LiveComponent::mount_with_restored_state(
                &mut rt,
                unit,
                self.spec.component_name.as_deref(),
                self.spec.props.clone(),
                restore.map(|s| &s.global_state),
                restore.map(|s| &s.component_state),
            )?;
            if let Some(snap) = restore {
                let needs_env_refresh =
                    !snap.env_flags.is_empty() || !snap.active_pseudo.is_empty();
                if !snap.env_flags.is_empty() {
                    live.set_env_flags(snap.env_flags.clone());
                }
                if !snap.active_pseudo.is_empty() {
                    live.active_pseudo = snap.active_pseudo.clone();
                }
                if needs_env_refresh {
                    let _ = live.refresh(&mut rt)?;
                }
            }
            self.captured_stdout = rt.capture_output.clone().unwrap_or_default();
            self.runtime = Some(rt);
            self.live = Some(live);
            self.rebuild_full_render()?;
        } else {
            let val = eval_unit(&mut rt, unit, true)?;
            if let Some(snap) = restore {
                for (name, sval) in &snap.global_state {
                    let _ = rt.global.borrow_mut().assign(name, sval.clone());
                }
            }
            self.captured_stdout = rt.capture_output.clone().unwrap_or_default();
            self.headless_value = Some(val);
            self.runtime = Some(rt);
            self.live = None;
        }
        self.lifecycle = CapsuleLifecycle::Active;
        self.snapshot = None;
        Ok(())
    }

    /// Recompute layout, display list, and full framebuffer from current `live.scene`.
    pub fn rebuild_full_render(&mut self) -> BsResult<()> {
        let Some(live) = &self.live else {
            return Ok(());
        };
        let (nodes, laid, ops, img, mut metrics) =
            render_static_scene(&live.scene, self.spec.viewport, self.spec.clear_color);
        let stats = live.last_refresh_stats;
        metrics.surgical_slots = stats.evaluated_slots;
        metrics.total_slots = stats.total_slots;
        metrics.used_surgical_reactive = stats.used_surgical_path;
        self.render_scene = nodes;
        self.layout = laid;
        self.ops = ops;
        self.framebuffer = Some(img);
        self.last_dirty_pixels = metrics.dirty_pixels;
        self.last_full_pixels = metrics.full_pixels;
        self.last_metrics = metrics;
        Ok(())
    }

    /// Refresh reactive scene after external state change and repaint only dirty regions.
    pub fn apply_patches_and_repaint(&mut self, patches: &[RenderPatch]) -> BsResult<usize> {
        let Some(live) = &self.live else {
            return Ok(0);
        };
        if patches.is_empty() && self.framebuffer.is_some() {
            let stats = live.last_refresh_stats;
            self.last_metrics = CapsuleRenderMetrics {
                layout_skipped: true,
                ops_evaluated: 0,
                ops_culled: self.ops.len(),
                dirty_pixels: 0,
                full_pixels: self.last_full_pixels,
                surgical_slots: stats.evaluated_slots,
                total_slots: stats.total_slots,
                used_surgical_reactive: stats.used_surgical_path,
            };
            self.last_dirty_pixels = 0;
            return Ok(0);
        }

        let metrics = apply_patches_to_surface(
            &live.scene,
            RenderBuffers {
                render_scene: &mut self.render_scene,
                layout: &mut self.layout,
                ops: &mut self.ops,
                framebuffer: &mut self.framebuffer,
            },
            self.spec.viewport,
            self.spec.clear_color,
            patches,
            Some(live.last_refresh_stats),
        );
        self.last_dirty_pixels = metrics.dirty_pixels;
        self.last_full_pixels = metrics.full_pixels;
        self.last_metrics = metrics;
        Ok(metrics.dirty_pixels)
    }

    /// Deliver a UI event at `path` (if active), triggering transactional update + incremental repaint.
    pub fn dispatch_event(
        &mut self,
        path: &[usize],
        hook: &str,
        payload: Option<Value>,
    ) -> BsResult<(bool, Vec<RenderPatch>, usize)> {
        if self.lifecycle != CapsuleLifecycle::Active {
            return Err(BsError::new(
                "PLAT-LIFE-001",
                format!(
                    "cannot dispatch '{hook}' to non-active capsule #{}",
                    self.id
                ),
            ));
        }
        let Some(rt) = self.runtime.as_mut() else {
            return Ok((false, Vec::new(), 0));
        };
        let Some(live) = self.live.as_mut() else {
            return Ok((false, Vec::new(), 0));
        };
        let (handled, patches) = live.dispatch_event(rt, path, hook, payload)?;
        self.captured_stdout = rt.capture_output.clone().unwrap_or_default();
        let touched = if handled {
            self.apply_patches_and_repaint(&patches)?
        } else {
            0
        };
        Ok((handled, patches, touched))
    }

    /// Spatial hit-test + ancestor bubbling to find the clickable target at `(x, y)`.
    pub fn resolve_event_target(
        &self,
        x: f32,
        y: f32,
        hook: &str,
    ) -> (Option<NodePath>, Option<NodePath>) {
        let Some(live) = &self.live else {
            return (bs_render::hit_test(&self.layout, x, y), None);
        };
        resolve_scene_event_target(&live.scene, &self.layout, x, y, hook)
    }

    /// Drop runtime, scene, layout, and pixel buffers while keeping compact state for instant wake.
    pub fn hibernate(&mut self) -> BsResult<()> {
        if self.lifecycle == CapsuleLifecycle::Terminated {
            return Err(BsError::new(
                "PLAT-LIFE-002",
                "cannot hibernate terminated capsule",
            ));
        }
        if self.lifecycle == CapsuleLifecycle::Hibernated {
            return Ok(());
        }
        let snap = capture_snapshot(
            self.runtime.as_ref(),
            self.live.as_ref(),
            self.headless_value.as_ref(),
        );
        self.snapshot = Some(snap);
        self.live = None;
        self.runtime = None;
        self.render_scene.clear();
        self.layout.clear();
        self.ops.clear();
        self.framebuffer = None;
        self.lifecycle = CapsuleLifecycle::Hibernated;
        Ok(())
    }

    /// Wake a hibernated or suspended capsule using the shared unit in [`ContentStore`].
    pub fn wake(&mut self, store: &ContentStore) -> BsResult<()> {
        if self.lifecycle == CapsuleLifecycle::Terminated {
            return Err(BsError::new(
                "PLAT-LIFE-003",
                "cannot wake terminated capsule",
            ));
        }
        if self.lifecycle == CapsuleLifecycle::Active && self.runtime.is_some() {
            return Ok(());
        }
        let snap = self.snapshot.clone();
        self.boot_with_proxy(store, snap.as_ref(), BTreeSet::new(), None)
    }

    pub fn suspend(&mut self) {
        if self.lifecycle == CapsuleLifecycle::Active {
            self.lifecycle = CapsuleLifecycle::Suspended;
        }
    }

    pub fn terminate(&mut self) {
        self.live = None;
        self.runtime = None;
        self.render_scene.clear();
        self.layout.clear();
        self.ops.clear();
        self.framebuffer = None;
        self.snapshot = None;
        self.lifecycle = CapsuleLifecycle::Terminated;
    }

    /// Remove a capability from this capsule immediately (preserving sandbox discipline).
    pub fn revoke_cap(&mut self, cap: &str) {
        self.spec.granted_caps.remove(cap);
        if let Some(rt) = self.runtime.as_mut() {
            let caps: std::collections::HashSet<String> =
                self.spec.granted_caps.iter().cloned().collect();
            rt.set_sandbox_caps(caps);
            rt.revocations.revoked_targets.insert(cap.to_string());
        }
    }

    /// Resolve effective composition bounds inside parent layout (host slot id override or fallback).
    pub fn resolve_embed_bounds(&self, surface: &EmbeddedSurface) -> Rect {
        if let Some(target_id) = &surface.host_node_id {
            if let Some(r) = find_rect_by_id(&self.render_scene, &self.layout, target_id) {
                return r;
            }
        }
        surface.bounds
    }

    pub fn memory_footprint(&self) -> CapsuleMemoryFootprint {
        let runtime_bytes = match (&self.runtime, &self.live) {
            (Some(rt), Some(live)) => {
                // Struct overhead + global/component bindings + live tables.
                let base = std::mem::size_of::<Runtime>() + std::mem::size_of::<LiveComponent>();
                let global_b: usize = rt
                    .global
                    .borrow()
                    .bindings
                    .iter()
                    .map(|(k, b)| k.len() + approx_value_bytes(&b.val))
                    .sum();
                let comp_b: usize = live
                    .env
                    .borrow()
                    .bindings
                    .iter()
                    .map(|(k, b)| k.len() + approx_value_bytes(&b.val))
                    .sum();
                let runtime_scene_bytes = approx_runtime_scene_bytes(&live.scene);
                base + global_b + comp_b + runtime_scene_bytes + 4096
            }
            (Some(rt), None) => {
                let global_b: usize = rt
                    .global
                    .borrow()
                    .bindings
                    .iter()
                    .map(|(k, b)| k.len() + approx_value_bytes(&b.val))
                    .sum();
                std::mem::size_of::<Runtime>() + global_b + 2048
            }
            _ => 0,
        };
        let scene_bytes: usize = self.render_scene.iter().map(approx_render_node_bytes).sum();
        let layout_bytes: usize = self
            .layout
            .iter()
            .map(approx_layout_node_bytes)
            .sum::<usize>()
            + self.ops.len() * std::mem::size_of::<PaintOp>();
        let framebuffer_bytes = self
            .framebuffer
            .as_ref()
            .map(|img| img.pixels.len())
            .unwrap_or(0);
        let snapshot_bytes = self
            .snapshot
            .as_ref()
            .map(CapsuleStateSnapshot::approx_bytes)
            .unwrap_or(0);
        CapsuleMemoryFootprint {
            runtime_bytes,
            scene_bytes,
            layout_bytes,
            framebuffer_bytes,
            snapshot_bytes,
        }
    }
}

impl std::fmt::Debug for Capsule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Capsule")
            .field("id", &self.id)
            .field("name", &self.spec.name)
            .field("lifecycle", &self.lifecycle)
            .field("granted_caps", &self.spec.granted_caps)
            .finish()
    }
}

/// Convert a runtime semantic `Scene` into `bs_render::SceneNode`s preserving exact `NodePath` alignment.
pub fn bridge_scene(scene: &Scene) -> Vec<RenderNode> {
    scene.roots.iter().map(convert_runtime_node).collect()
}

fn convert_runtime_node(node: &RuntimeSceneNode) -> RenderNode {
    match node {
        RuntimeSceneNode::Text(text) => RenderNode::text(text.clone()),
        RuntimeSceneNode::Group { children } => RenderNode {
            kind: NodeKind::Container,
            tag: "group".to_string(),
            id: None,
            classes: Vec::new(),
            text: None,
            style: Vec::new(),
            events: Vec::new(),
            children: children.iter().map(convert_runtime_node).collect(),
        },
        RuntimeSceneNode::Element {
            tag,
            id,
            classes,
            props,
            style,
            events,
            children,
        } => {
            let kind = match tag.as_str() {
                "text" | "inline" => NodeKind::Text,
                "image" | "rect" | "circle" | "line" | "path" | "polygon" | "ellipse" | "curve"
                | "wave" | "surface" | "group" | "embed" => NodeKind::Graphic,
                _ => NodeKind::Container,
            };
            let mut flat_style = extract_element_render_style(props, style);
            let text_fallback = extract_element_text_fallback(props, !children.is_empty());
            let _ = &mut flat_style;
            RenderNode {
                kind,
                tag: tag.clone(),
                id: id.clone(),
                classes: classes.clone(),
                text: text_fallback,
                style: flat_style,
                events: events.iter().map(|e| e.event.clone()).collect(),
                children: children.iter().map(convert_runtime_node).collect(),
            }
        }
    }
}

fn normalize_bridge_key(k: &str) -> String {
    match k {
        "bg" => "background".to_string(),
        other => other.replace('_', "-"),
    }
}

fn collect_patch_rects(laid: &[LayoutNode], patches: &[RenderPatch]) -> Vec<Rect> {
    let mut rects = Vec::new();
    for patch in patches {
        let path: &[usize] = match patch {
            RenderPatch::Insert { parent, .. } => parent,
            RenderPatch::Remove { path }
            | RenderPatch::Replace { path, .. }
            | RenderPatch::SetText { path, .. }
            | RenderPatch::SetStyle { path, .. }
            | RenderPatch::SetProps { path, .. } => path,
        };
        if let Some(r) = find_rect_or_ancestor(laid, path) {
            rects.push(r);
        }
    }
    rects
}

fn find_rect_or_ancestor(laid: &[LayoutNode], path: &[usize]) -> Option<Rect> {
    for len in (1..=path.len()).rev() {
        if let Some(r) = rect_at_path(laid, &path[..len]) {
            return Some(r);
        }
    }
    None
}

fn coalesce_rects(rects: Vec<Rect>) -> Vec<Rect> {
    let mut out: Vec<Rect> = Vec::new();
    for r in rects {
        if let Some(existing) = out.iter_mut().find(|e| e.intersects(&r)) {
            let x0 = existing.x.min(r.x);
            let y0 = existing.y.min(r.y);
            let x1 = (existing.x + existing.w).max(r.x + r.w);
            let y1 = (existing.y + existing.h).max(r.y + r.h);
            *existing = Rect::new(x0, y0, x1 - x0, y1 - y0);
        } else {
            out.push(r);
        }
    }
    out
}

fn extract_element_render_style(props: &SceneProps, style: &SceneStyle) -> Vec<(String, String)> {
    let mut flat_style: Vec<(String, String)> = style
        .iter()
        .map(|(k, v)| (normalize_bridge_key(k), v.clone()))
        .collect();
    for (k, v) in props {
        if matches!(k.as_str(), "label" | "placeholder" | "title") {
            flat_style.push((k.clone(), v.clone()));
        }
    }
    flat_style
}

fn extract_element_text_fallback(props: &SceneProps, has_children: bool) -> Option<String> {
    if has_children {
        None
    } else {
        props
            .get("value")
            .or_else(|| props.get("label"))
            .or_else(|| props.get("placeholder"))
            .cloned()
    }
}

pub(crate) struct RenderBuffers<'a> {
    pub render_scene: &'a mut Vec<RenderNode>,
    pub layout: &'a mut Vec<LayoutNode>,
    pub ops: &'a mut Vec<PaintOp>,
    pub framebuffer: &'a mut Option<Image>,
}

pub(crate) fn apply_patches_to_surface(
    runtime_scene: &Scene,
    buf: RenderBuffers<'_>,
    viewport: Viewport,
    clear_color: Color,
    patches: &[RenderPatch],
    stats_hint: Option<RefreshStats>,
) -> CapsuleRenderMetrics {
    let w = viewport.width.max(1.0) as u32;
    let h = viewport.height.max(1.0) as u32;
    let full = (w as usize) * (h as usize);

    let mut dirty_rects = collect_patch_rects(buf.layout, patches);
    let inc = patches_to_incremental(runtime_scene, patches);
    let layout_skipped = if !buf.layout.is_empty() {
        if let Some(ref inc_patches) = inc {
            try_apply_layout_patches(buf.layout, inc_patches)
        } else {
            false
        }
    } else {
        false
    };

    if layout_skipped {
        if let Some(ref inc_patches) = inc {
            apply_incremental_to_render_scene(buf.render_scene, inc_patches);
        }
        dirty_rects.extend(collect_patch_rects(buf.layout, patches));
    } else {
        *buf.render_scene = bridge_scene(runtime_scene);
        *buf.layout = layout_scene(buf.render_scene, viewport);
        dirty_rects.extend(collect_patch_rects(buf.layout, patches));
    }

    *buf.ops = display_list(buf.layout);

    let (touched, ops_evaluated, ops_culled) = if dirty_rects.is_empty()
        || buf
            .framebuffer
            .as_ref()
            .is_none_or(|i| i.width != w || i.height != h)
    {
        *buf.framebuffer = Some(rasterize(buf.ops, w, h, clear_color));
        (full, buf.ops.len(), 0)
    } else {
        let merged = coalesce_rects(dirty_rects);
        let img = buf
            .framebuffer
            .as_mut()
            .expect("framebuffer checked present");
        let stats = rasterize_dirty_with_stats(buf.ops, &merged, clear_color, img);
        (stats.pixels_touched, stats.ops_evaluated, stats.ops_culled)
    };

    CapsuleRenderMetrics {
        layout_skipped,
        ops_evaluated,
        ops_culled,
        dirty_pixels: touched,
        full_pixels: full,
        surgical_slots: stats_hint.map(|s| s.evaluated_slots).unwrap_or(0),
        total_slots: stats_hint.map(|s| s.total_slots).unwrap_or(0),
        used_surgical_reactive: stats_hint.is_some_and(|s| s.used_surgical_path),
    }
}

fn patches_to_incremental(
    runtime_scene: &Scene,
    patches: &[RenderPatch],
) -> Option<Vec<IncrementalLayoutPatch>> {
    let mut out = Vec::with_capacity(patches.len());
    for patch in patches {
        match patch {
            RenderPatch::Insert { .. }
            | RenderPatch::Remove { .. }
            | RenderPatch::Replace { .. } => {
                return None;
            }
            RenderPatch::SetText { path, text } => {
                out.push(IncrementalLayoutPatch::SetText {
                    path: path.clone(),
                    text: text.clone(),
                });
            }
            RenderPatch::SetStyle { path, style } => {
                let flat = match runtime_node_at(runtime_scene, path) {
                    Some(RuntimeSceneNode::Element {
                        props, style: cur, ..
                    }) => extract_element_render_style(props, cur),
                    _ => style
                        .iter()
                        .map(|(k, v)| (normalize_bridge_key(k), v.clone()))
                        .collect(),
                };
                out.push(IncrementalLayoutPatch::SetStyle {
                    path: path.clone(),
                    style: flat,
                });
            }
            RenderPatch::SetProps { path, .. } => {
                if let Some(RuntimeSceneNode::Element {
                    props,
                    style,
                    children,
                    ..
                }) = runtime_node_at(runtime_scene, path)
                {
                    let flat = extract_element_render_style(props, style);
                    out.push(IncrementalLayoutPatch::SetStyle {
                        path: path.clone(),
                        style: flat,
                    });
                    if let Some(text) = extract_element_text_fallback(props, !children.is_empty()) {
                        out.push(IncrementalLayoutPatch::SetText {
                            path: path.clone(),
                            text,
                        });
                    }
                }
                out.push(IncrementalLayoutPatch::SetProps { path: path.clone() });
            }
        }
    }
    Some(out)
}

fn apply_incremental_to_render_scene(scene: &mut [RenderNode], patches: &[IncrementalLayoutPatch]) {
    for patch in patches {
        match patch {
            IncrementalLayoutPatch::SetProps { .. } => {}
            IncrementalLayoutPatch::SetText { path, text } => {
                if let Some(node) = render_node_at_mut(scene, path) {
                    node.text = Some(text.clone());
                }
            }
            IncrementalLayoutPatch::SetStyle { path, style } => {
                if let Some(node) = render_node_at_mut(scene, path) {
                    node.style = style.clone();
                }
            }
        }
    }
}

fn render_node_at_mut<'a>(
    nodes: &'a mut [RenderNode],
    path: &[usize],
) -> Option<&'a mut RenderNode> {
    let (&first, rest) = path.split_first()?;
    let mut cur = nodes.get_mut(first)?;
    for &idx in rest {
        cur = cur.children.get_mut(idx)?;
    }
    Some(cur)
}

fn runtime_node_at<'a>(scene: &'a Scene, path: &[usize]) -> Option<&'a RuntimeSceneNode> {
    let (&first, rest) = path.split_first()?;
    let mut cur = scene.roots.get(first)?;
    for &idx in rest {
        cur = cur.children().get(idx)?;
    }
    Some(cur)
}

pub(crate) fn resolve_scene_event_target(
    scene: &Scene,
    layout: &[LayoutNode],
    x: f32,
    y: f32,
    hook: &str,
) -> (Option<NodePath>, Option<NodePath>) {
    let Some(hit) = bs_render::hit_test(layout, x, y) else {
        return (None, None);
    };
    for depth in (1..=hit.len()).rev() {
        if runtime_node_has_event(scene, &hit[..depth], hook) {
            return (Some(hit.clone()), Some(hit[..depth].to_vec()));
        }
    }
    (Some(hit), None)
}

pub(crate) fn render_static_scene(
    scene: &Scene,
    viewport: Viewport,
    clear_color: Color,
) -> (
    Vec<RenderNode>,
    Vec<LayoutNode>,
    Vec<PaintOp>,
    Image,
    CapsuleRenderMetrics,
) {
    let nodes = bridge_scene(scene);
    let laid = layout_scene(&nodes, viewport);
    let ops = display_list(&laid);
    let w = viewport.width.max(1.0) as u32;
    let h = viewport.height.max(1.0) as u32;
    let img = rasterize(&ops, w, h, clear_color);
    let full = (w as usize) * (h as usize);
    let metrics = CapsuleRenderMetrics {
        layout_skipped: false,
        ops_evaluated: ops.len(),
        ops_culled: 0,
        dirty_pixels: full,
        full_pixels: full,
        surgical_slots: 0,
        total_slots: 0,
        used_surgical_reactive: false,
    };
    (nodes, laid, ops, img, metrics)
}

fn runtime_node_has_event(scene: &Scene, path: &[usize], hook: &str) -> bool {
    match runtime_node_at(scene, path) {
        Some(RuntimeSceneNode::Element { events, .. }) => events.iter().any(|e| e.event == hook),
        _ => false,
    }
}

fn find_rect_by_id(scene: &[RenderNode], layout: &[LayoutNode], target_id: &str) -> Option<Rect> {
    for (snode, lnode) in scene.iter().zip(layout.iter()) {
        if snode.id.as_deref() == Some(target_id) {
            return Some(lnode.rect);
        }
        if let Some(r) = find_rect_by_id(&snode.children, &lnode.children, target_id) {
            return Some(r);
        }
    }
    None
}

fn is_snapshot_value(v: &Value) -> bool {
    !matches!(
        v,
        Value::Closure { .. } | Value::NativeFn { .. } | Value::Module(_) | Value::TaskHandle(_, _)
    )
}

pub(crate) fn capture_snapshot(
    rt_opt: Option<&Runtime>,
    live_opt: Option<&LiveComponent>,
    last_val: Option<&Value>,
) -> CapsuleStateSnapshot {
    let mut snap = CapsuleStateSnapshot {
        last_value: last_val.cloned(),
        ..CapsuleStateSnapshot::default()
    };
    if let Some(rt) = rt_opt {
        snap.revoked_cap_ids = rt.revocations.revoked_cap_ids.clone();
        snap.revoked_targets = rt.revocations.revoked_targets.clone();
        for (k, b) in &rt.global.borrow().bindings {
            if (b.is_state || b.mutable) && is_snapshot_value(&b.val) {
                snap.global_state.insert(k.clone(), b.val.clone());
            }
        }
    }
    if let Some(live) = live_opt {
        snap.env_flags = live.env_flags.clone();
        snap.active_pseudo = live.active_pseudo.clone();
        for (k, b) in &live.env.borrow().bindings {
            if (b.is_state || b.mutable) && is_snapshot_value(&b.val) {
                snap.component_state.insert(k.clone(), b.val.clone());
            }
        }
    }
    snap
}

fn approx_value_bytes(v: &Value) -> usize {
    let base = std::mem::size_of::<Value>();
    match v {
        Value::Str(s) | Value::Color(s) => base + s.len(),
        Value::Bytes(b) => base + b.len(),
        Value::List(l) | Value::Set(l) => {
            base + l.borrow().iter().map(approx_value_bytes).sum::<usize>()
        }
        Value::Tuple(xs) | Value::Vec(xs) | Value::Stream(xs) => {
            base + xs.iter().map(approx_value_bytes).sum::<usize>()
        }
        Value::Map(m) => {
            base + m
                .borrow()
                .iter()
                .map(|(k, v)| approx_value_bytes(k) + approx_value_bytes(v))
                .sum::<usize>()
        }
        Value::Struct { name, fields, .. } => {
            base + name.len()
                + fields
                    .borrow()
                    .iter()
                    .map(|(k, v)| k.len() + approx_value_bytes(v))
                    .sum::<usize>()
        }
        Value::Option(Some(x))
        | Value::Result(Ok(x))
        | Value::Result(Err(x))
        | Value::Secret(x)
        | Value::Tainted(x)
        | Value::Linear(x, _)
        | Value::Task(x) => base + approx_value_bytes(x),
        _ => base,
    }
}

fn approx_runtime_scene_bytes(scene: &Scene) -> usize {
    fn walk(node: &RuntimeSceneNode) -> usize {
        match node {
            RuntimeSceneNode::Text(s) => std::mem::size_of::<RuntimeSceneNode>() + s.len(),
            RuntimeSceneNode::Group { children } => {
                std::mem::size_of::<RuntimeSceneNode>() + children.iter().map(walk).sum::<usize>()
            }
            RuntimeSceneNode::Element {
                tag,
                props,
                style,
                events,
                children,
                ..
            } => {
                std::mem::size_of::<RuntimeSceneNode>()
                    + tag.len()
                    + props.iter().map(|(k, v)| k.len() + v.len()).sum::<usize>()
                    + style.iter().map(|(k, v)| k.len() + v.len()).sum::<usize>()
                    + events.len() * 32
                    + children.iter().map(walk).sum::<usize>()
            }
        }
    }
    scene.roots.iter().map(walk).sum()
}

fn approx_render_node_bytes(node: &RenderNode) -> usize {
    std::mem::size_of::<RenderNode>()
        + node.tag.len()
        + node.text.as_ref().map_or(0, |s| s.len())
        + node
            .style
            .iter()
            .map(|(k, v)| k.len() + v.len())
            .sum::<usize>()
        + node
            .children
            .iter()
            .map(approx_render_node_bytes)
            .sum::<usize>()
}

fn approx_layout_node_bytes(node: &LayoutNode) -> usize {
    std::mem::size_of::<LayoutNode>()
        + node.tag.len()
        + node.text.as_ref().map_or(0, |s| s.len())
        + node
            .children
            .iter()
            .map(approx_layout_node_bytes)
            .sum::<usize>()
}
