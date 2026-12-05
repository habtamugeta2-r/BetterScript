//! Unified post-browser platform workspace coordinating shared units, isolated
//! capsules, hierarchical capability attenuation, typed IPC, and bounded surface composition.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use bs_diagnostics::{BsError, BsResult};
use bs_ir::executable::ExecutableUnit;
use bs_ir::value::Value;
use bs_render::layout::Rect;
use bs_render::paint::Color;
use bs_render::raster::Image;
use bs_runtime::scene::{NodePath, RenderPatch};

use crate::capsule::{attenuate_caps, Capsule, CapsuleLifecycle, CapsuleSpec, EmbeddedSurface};
use crate::ipc::{ChannelEnvelope, ChannelPolicy, ServiceBus};
use crate::store::{ContentStore, ContentStoreStats};

/// Outcome of delivering a pointer click into a workspace capsule.
#[derive(Debug, Clone)]
pub struct InteractionResult {
    pub capsule_id: u64,
    pub hit_path: Option<NodePath>,
    pub target_path: Option<NodePath>,
    pub handled: bool,
    pub patches: Vec<RenderPatch>,
    pub dirty_pixels_touched: usize,
    pub full_frame_pixels: usize,
}

/// Workspace-wide memory & sharing telemetry.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WorkspaceMemoryStats {
    pub active_capsules: usize,
    pub hibernated_capsules: usize,
    pub terminated_capsules: usize,
    pub unique_units: usize,
    pub total_unit_loads: u64,
    pub shared_unit_dedup_hits: u64,
    pub unique_bytecode_bytes: usize,
    pub avoided_duplicate_bytes: usize,
    pub capsule_runtime_bytes: usize,
    pub capsule_render_bytes: usize,
    pub capsule_snapshot_bytes: usize,
    pub total_capsule_bytes: usize,
}

/// Unified post-browser workspace managing capsules, code deduplication, IPC, and composition.
#[derive(Debug)]
pub struct PlatformWorkspace {
    pub store: ContentStore,
    pub bus: ServiceBus,
    capsules: BTreeMap<u64, Capsule>,
    next_capsule_id: u64,
    pub focused_capsule: Option<u64>,
}

impl Default for PlatformWorkspace {
    fn default() -> Self {
        Self::new()
    }
}

impl PlatformWorkspace {
    pub fn new() -> Self {
        Self {
            store: ContentStore::new(),
            bus: ServiceBus::new(),
            capsules: BTreeMap::new(),
            next_capsule_id: 1,
            focused_capsule: None,
        }
    }

    pub fn install_source(&mut self, src: &str, file: Option<&Path>) -> BsResult<String> {
        let (hash, _, _) = self.store.install_source(src, file)?;
        Ok(hash)
    }

    pub fn install_bytes(&mut self, bytes: &[u8]) -> BsResult<String> {
        let (hash, _) = self.store.install_bytes(bytes)?;
        Ok(hash)
    }

    pub fn install_unit(&mut self, unit: &ExecutableUnit) -> BsResult<String> {
        let (hash, _, _) = self.store.install_unit(unit)?;
        Ok(hash)
    }

    /// Spawn a root capsule from an already-installed unit digest.
    pub fn spawn(&mut self, spec: CapsuleSpec) -> BsResult<u64> {
        if let Some(parent_id) = spec.parent_id {
            return self.spawn_child_internal(parent_id, spec, None, Rect::new(0.0, 0.0, 0.0, 0.0));
        }
        let id = self.next_capsule_id;
        self.next_capsule_id += 1;
        let cap = Capsule::spawn(id, spec, &self.store)?;
        self.capsules.insert(id, cap);
        if self.focused_capsule.is_none() {
            self.focused_capsule = Some(id);
        }
        Ok(id)
    }

    /// Spawn a child capsule embedded into `parent_id`'s surface with monotonically attenuated caps.
    pub fn spawn_embedded(
        &mut self,
        parent_id: u64,
        mut child_spec: CapsuleSpec,
        host_node_id: Option<String>,
        fallback_bounds: Rect,
    ) -> BsResult<u64> {
        child_spec.parent_id = Some(parent_id);
        self.spawn_child_internal(parent_id, child_spec, host_node_id, fallback_bounds)
    }

    fn spawn_child_internal(
        &mut self,
        parent_id: u64,
        mut child_spec: CapsuleSpec,
        host_node_id: Option<String>,
        bounds: Rect,
    ) -> BsResult<u64> {
        let parent = self.capsules.get(&parent_id).ok_or_else(|| {
            BsError::new("PLAT-404", format!("parent capsule #{parent_id} not found"))
        })?;
        if parent.lifecycle == CapsuleLifecycle::Terminated {
            return Err(BsError::new(
                "PLAT-LIFE-004",
                format!("cannot embed under terminated parent capsule #{parent_id}"),
            ));
        }
        let attenuated = attenuate_caps(&parent.spec.granted_caps, &child_spec.granted_caps)?;
        child_spec.granted_caps = attenuated;
        let id = self.next_capsule_id;
        self.next_capsule_id += 1;
        let child = Capsule::spawn(id, child_spec, &self.store)?;
        self.capsules.insert(id, child);
        if let Some(parent_mut) = self.capsules.get_mut(&parent_id) {
            parent_mut.embedded_children.push(EmbeddedSurface {
                child_id: id,
                host_node_id,
                bounds,
            });
        }
        Ok(id)
    }

    pub fn capsule(&self, id: u64) -> Option<&Capsule> {
        self.capsules.get(&id)
    }

    pub fn capsule_mut(&mut self, id: u64) -> Option<&mut Capsule> {
        self.capsules.get_mut(&id)
    }

    /// Revoke capability `cap` from `capsule_id` and transitively from all embedded descendants.
    pub fn revoke_capability(&mut self, capsule_id: u64, cap: &str) {
        let subtree = self.collect_subtree_ids(capsule_id);
        for cid in subtree {
            if let Some(c) = self.capsules.get_mut(&cid) {
                c.revoke_cap(cap);
            }
        }
    }

    /// Terminate a capsule and all embedded descendants, cleaning up their IPC registrations.
    pub fn terminate_capsule(&mut self, capsule_id: u64) {
        let subtree = self.collect_subtree_ids(capsule_id);
        for cid in subtree {
            if let Some(c) = self.capsules.get_mut(&cid) {
                c.terminate();
            }
            self.bus.unregister_capsule(cid);
            if self.focused_capsule == Some(cid) {
                self.focused_capsule = None;
            }
        }
    }

    pub fn hibernate_capsule(&mut self, capsule_id: u64) -> BsResult<()> {
        let c = self
            .capsules
            .get_mut(&capsule_id)
            .ok_or_else(|| BsError::new("PLAT-404", format!("capsule #{capsule_id} not found")))?;
        c.hibernate()
    }

    pub fn wake_capsule(&mut self, capsule_id: u64) -> BsResult<()> {
        let c = self
            .capsules
            .get_mut(&capsule_id)
            .ok_or_else(|| BsError::new("PLAT-404", format!("capsule #{capsule_id} not found")))?;
        c.wake(&self.store)
    }

    pub fn register_service(
        &mut self,
        owner_capsule: u64,
        service: impl Into<String>,
        policy: ChannelPolicy,
    ) -> BsResult<()> {
        if !self.capsules.contains_key(&owner_capsule) {
            return Err(BsError::new(
                "PLAT-404",
                format!("capsule #{owner_capsule} not found"),
            ));
        }
        self.bus.register(owner_capsule, service, policy)
    }

    pub fn send_message(
        &mut self,
        from_capsule: u64,
        service: &str,
        payload: Value,
    ) -> BsResult<()> {
        let from = self.capsules.get(&from_capsule).ok_or_else(|| {
            BsError::new(
                "PLAT-404",
                format!("sender capsule #{from_capsule} not found"),
            )
        })?;
        if from.lifecycle == CapsuleLifecycle::Terminated {
            return Err(BsError::new(
                "PLAT-LIFE-005",
                "terminated capsule cannot send IPC",
            ));
        }
        self.bus.send(from_capsule, service, payload)
    }

    pub fn recv_message(
        &mut self,
        caller_capsule: u64,
        service: &str,
    ) -> BsResult<Option<ChannelEnvelope>> {
        self.bus.recv(caller_capsule, service)
    }

    /// Spatial pointer click -> hit-test -> ancestor bubbling -> transactional handler -> dirty repaint.
    pub fn dispatch_pointer_click(
        &mut self,
        capsule_id: u64,
        x: f32,
        y: f32,
    ) -> BsResult<InteractionResult> {
        let cap = self
            .capsules
            .get_mut(&capsule_id)
            .ok_or_else(|| BsError::new("PLAT-404", format!("capsule #{capsule_id} not found")))?;
        let (hit_path, target_path) = cap.resolve_event_target(x, y, "click");
        if let Some(ref target) = target_path {
            let (handled, patches, dirty_pixels_touched) =
                cap.dispatch_event(target, "click", None)?;
            return Ok(InteractionResult {
                capsule_id,
                hit_path,
                target_path,
                handled,
                patches,
                dirty_pixels_touched,
                full_frame_pixels: cap.last_full_pixels,
            });
        }
        Ok(InteractionResult {
            capsule_id,
            hit_path,
            target_path: None,
            handled: false,
            patches: Vec::new(),
            dirty_pixels_touched: 0,
            full_frame_pixels: cap.last_full_pixels,
        })
    }

    /// Composite a capsule and any active embedded child capsules into one bounded RGBA framebuffer.
    pub fn composite_surface(&self, root_capsule_id: u64, clear: Color) -> BsResult<Image> {
        let root = self.capsules.get(&root_capsule_id).ok_or_else(|| {
            BsError::new("PLAT-404", format!("capsule #{root_capsule_id} not found"))
        })?;
        let w = root.spec.viewport.width.max(1.0) as u32;
        let h = root.spec.viewport.height.max(1.0) as u32;
        let mut out = root
            .framebuffer
            .clone()
            .unwrap_or_else(|| Image::new(w, h, clear));
        self.blit_children(root_capsule_id, 0, 0, &mut out);
        Ok(out)
    }

    fn blit_children(&self, parent_id: u64, origin_x: i32, origin_y: i32, dst: &mut Image) {
        let Some(parent) = self.capsules.get(&parent_id) else {
            return;
        };
        for surf in &parent.embedded_children {
            let Some(child) = self.capsules.get(&surf.child_id) else {
                continue;
            };
            if child.lifecycle != CapsuleLifecycle::Active {
                continue;
            }
            let bounds = parent.resolve_embed_bounds(surf);
            if let Some(src) = &child.framebuffer {
                let clip_x0 = (origin_x + bounds.x as i32).max(0);
                let clip_y0 = (origin_y + bounds.y as i32).max(0);
                let clip_x1 = (origin_x + (bounds.x + bounds.w) as i32).min(dst.width as i32);
                let clip_y1 = (origin_y + (bounds.y + bounds.h) as i32).min(dst.height as i32);
                for dy in clip_y0..clip_y1 {
                    let sy = (dy - (origin_y + bounds.y as i32)) as u32;
                    if sy >= src.height {
                        continue;
                    }
                    for dx in clip_x0..clip_x1 {
                        let sx = (dx - (origin_x + bounds.x as i32)) as u32;
                        if sx >= src.width {
                            continue;
                        }
                        let si = ((sy * src.width + sx) * 4) as usize;
                        let di = ((dy as u32 * dst.width + dx as u32) * 4) as usize;
                        let a = src.pixels[si + 3] as f32 / 255.0;
                        if a <= 0.0 {
                            continue;
                        }
                        for c in 0..3 {
                            let bg = dst.pixels[di + c] as f32;
                            let fg = src.pixels[si + c] as f32;
                            dst.pixels[di + c] =
                                (fg * a + bg * (1.0 - a)).round().clamp(0.0, 255.0) as u8;
                        }
                        dst.pixels[di + 3] = 255;
                    }
                }
            }
            self.blit_children(
                child.id,
                origin_x + bounds.x as i32,
                origin_y + bounds.y as i32,
                dst,
            );
        }
    }

    pub fn memory_stats(&self) -> WorkspaceMemoryStats {
        let store_stats: ContentStoreStats = self.store.stats();
        let mut active = 0usize;
        let mut hibernated = 0usize;
        let mut terminated = 0usize;
        let mut runtime_bytes = 0usize;
        let mut render_bytes = 0usize;
        let mut snapshot_bytes = 0usize;
        for cap in self.capsules.values() {
            match cap.lifecycle {
                CapsuleLifecycle::Active | CapsuleLifecycle::Suspended => active += 1,
                CapsuleLifecycle::Hibernated => hibernated += 1,
                CapsuleLifecycle::Terminated => terminated += 1,
            }
            let fp = cap.memory_footprint();
            runtime_bytes += fp.runtime_bytes;
            render_bytes += fp.scene_bytes + fp.layout_bytes + fp.framebuffer_bytes;
            snapshot_bytes += fp.snapshot_bytes;
        }
        WorkspaceMemoryStats {
            active_capsules: active,
            hibernated_capsules: hibernated,
            terminated_capsules: terminated,
            unique_units: store_stats.unique_units,
            total_unit_loads: store_stats.total_requests,
            shared_unit_dedup_hits: store_stats.dedup_hits,
            unique_bytecode_bytes: store_stats.unique_bytecode_bytes,
            avoided_duplicate_bytes: store_stats.avoided_duplicate_bytes,
            capsule_runtime_bytes: runtime_bytes,
            capsule_render_bytes: render_bytes,
            capsule_snapshot_bytes: snapshot_bytes,
            total_capsule_bytes: runtime_bytes + render_bytes + snapshot_bytes,
        }
    }

    fn collect_subtree_ids(&self, root_id: u64) -> Vec<u64> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        let mut stack = vec![root_id];
        while let Some(cur) = stack.pop() {
            if !seen.insert(cur) {
                continue;
            }
            out.push(cur);
            if let Some(c) = self.capsules.get(&cur) {
                for surf in &c.embedded_children {
                    stack.push(surf.child_id);
                }
            }
        }
        out
    }
}
