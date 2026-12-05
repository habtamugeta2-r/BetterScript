//! BetterScript engine-owned multi-mode layout solver (`column`, `row`, `stack`,
//! `overlay`, `grid`, `pin`) and spatial hit-testing (`hit_test`).
//!
//! No HTML box model, no CSS specificity cascade — layout operates directly on
//! typed `SceneNode`s with intrinsic glyph metrics from [`crate::font`].

use crate::font::measure_text;
use crate::scene::{parse_px, NodeKind, SceneNode};

/// Laid-out axis-aligned rectangle in device-independent pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Rect { x, y, w, h }
    }

    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }

    pub fn intersects(&self, other: &Rect) -> bool {
        self.x < other.x + other.w
            && self.x + self.w > other.x
            && self.y < other.y + other.h
            && self.y + self.h > other.y
    }

    pub fn intersect(&self, other: &Rect) -> Option<Rect> {
        let x0 = self.x.max(other.x);
        let y0 = self.y.max(other.y);
        let x1 = (self.x + self.w).min(other.x + other.w);
        let y1 = (self.y + self.h).min(other.y + other.h);
        if x1 > x0 && y1 > y0 {
            Some(Rect::new(x0, y0, x1 - x0, y1 - y0))
        } else {
            None
        }
    }
}

/// Layout direction for a container.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    Column,
    Row,
    Stack,
    Grid,
}

/// A laid-out node with computed bounds and child nodes.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutNode {
    pub kind: NodeKind,
    pub tag: String,
    pub classes: Vec<String>,
    pub text: Option<String>,
    pub style: Vec<(String, String)>,
    pub rect: Rect,
    pub children: Vec<LayoutNode>,
}

/// Viewport dimensions for layout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    pub width: f32,
    pub height: f32,
}

impl Default for Viewport {
    fn default() -> Self {
        Viewport {
            width: 800.0,
            height: 600.0,
        }
    }
}

/// Lay out a list of scene nodes inside `viewport`.
pub fn layout_scene(nodes: &[SceneNode], viewport: Viewport) -> Vec<LayoutNode> {
    if nodes.is_empty() {
        return Vec::new();
    }
    let slot_h = (viewport.height / nodes.len() as f32).max(40.0);
    nodes
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let slot = Rect::new(0.0, i as f32 * slot_h, viewport.width, slot_h);
            layout_node(n, slot)
        })
        .collect()
}

fn style_num(node: &SceneNode, key: &str, ref_len: f32, default: f32) -> f32 {
    node.style_get(key)
        .and_then(|v| parse_size(v, ref_len))
        .unwrap_or(default)
}

fn parse_size(raw: &str, ref_len: f32) -> Option<f32> {
    let t = raw.trim();
    if let Some(p) = t.strip_suffix('%') {
        return Some((p.parse::<f32>().ok()? / 100.0) * ref_len);
    }
    if t.eq_ignore_ascii_case("fill") || t.eq_ignore_ascii_case("full") {
        return Some(ref_len);
    }
    parse_px(t)
}

fn layout_mode(node: &SceneNode) -> Axis {
    if let Some(l) = node.style_get("layout") {
        let low = l.to_ascii_lowercase();
        if low.contains("grid") {
            return Axis::Grid;
        }
        if low.contains("row") || low.contains("horizontal") {
            return Axis::Row;
        }
        if low.contains("overlay") || low == "stack" || low.contains("z") {
            return Axis::Stack;
        }
        if low.contains("column") || low.contains("vertical") {
            return Axis::Column;
        }
    }
    match node.tag.as_str() {
        "row" | "header" | "toolbar" => Axis::Row,
        "grid" => Axis::Grid,
        "overlay" | "stack" => Axis::Stack,
        _ => Axis::Column,
    }
}

fn intrinsic_font_size(node: &SceneNode) -> f32 {
    node.style_get("font-size")
        .or_else(|| node.style_get("font_size"))
        .and_then(parse_px)
        .unwrap_or(match node.tag.as_str() {
            "h1" => 24.0,
            "h2" => 19.0,
            "h3" => 16.0,
            _ => 14.0,
        })
}

fn intrinsic_size(node: &SceneNode, avail_w: f32, avail_h: f32) -> (f32, f32) {
    let pad = style_num(node, "padding", avail_w, 8.0);
    let exp_w = node.style_get("width").and_then(|v| parse_size(v, avail_w));
    let exp_h = node
        .style_get("height")
        .and_then(|v| parse_size(v, avail_h));
    if let (Some(w), Some(h)) = (exp_w, exp_h) {
        return (w, h);
    }

    if let Some(txt) = &node.text {
        let fs = intrinsic_font_size(node);
        let (tw, th) = measure_text(txt, fs, Some((avail_w - 2.0 * pad).max(40.0)));
        return (
            exp_w.unwrap_or((tw + 2.0 * pad).max(40.0).min(avail_w)),
            exp_h.unwrap_or((th + 2.0 * pad).max(32.0)),
        );
    }

    if !node.children.is_empty() {
        let gap = style_num(node, "gap", avail_w, 8.0);
        let inner_w = (avail_w - 2.0 * pad).max(16.0);
        let axis = layout_mode(node);
        let (cw, ch) = match axis {
            Axis::Column => {
                let mut h = 0.0f32;
                let mut w = 0.0f32;
                for (i, ch) in node.children.iter().enumerate() {
                    let (sw, sh) = intrinsic_size(ch, inner_w, avail_h);
                    w = w.max(sw);
                    h += sh + if i > 0 { gap } else { 0.0 };
                }
                (w, h)
            }
            Axis::Row => {
                let mut h = 0.0f32;
                let mut w = 0.0f32;
                for (i, ch) in node.children.iter().enumerate() {
                    let (sw, sh) = intrinsic_size(ch, inner_w, avail_h);
                    w += sw + if i > 0 { gap } else { 0.0 };
                    h = h.max(sh);
                }
                (w, h)
            }
            Axis::Stack => {
                let mut w = 0.0f32;
                let mut h = 0.0f32;
                for ch in &node.children {
                    let (sw, sh) = intrinsic_size(ch, inner_w, avail_h);
                    w = w.max(sw);
                    h = h.max(sh);
                }
                (w, h)
            }
            Axis::Grid => {
                let cols = grid_cols(node).max(1);
                let cell_w = ((inner_w - gap * (cols as f32 - 1.0)) / cols as f32).max(24.0);
                let rows = node.children.len().div_ceil(cols);
                let mut row_h_sum = 0.0f32;
                for r in 0..rows {
                    let mut rh = 0.0f32;
                    for c in 0..cols {
                        if let Some(ch) = node.children.get(r * cols + c) {
                            let (_, sh) = intrinsic_size(ch, cell_w, avail_h);
                            rh = rh.max(sh);
                        }
                    }
                    row_h_sum += rh + if r > 0 { gap } else { 0.0 };
                }
                (inner_w, row_h_sum)
            }
        };
        return (
            exp_w.unwrap_or((cw + 2.0 * pad).min(avail_w)),
            exp_h.unwrap_or(ch + 2.0 * pad),
        );
    }

    (exp_w.unwrap_or(avail_w.min(120.0)), exp_h.unwrap_or(44.0))
}

fn grid_cols(node: &SceneNode) -> usize {
    if let Some(c) = node.style_get("cols").or_else(|| node.style_get("columns")) {
        if let Ok(n) = c.trim().parse::<usize>() {
            return n.max(1);
        }
    }
    if let Some(l) = node.style_get("layout") {
        if let Some(rest) = l.strip_prefix("grid(") {
            if let Some(num) = rest
                .strip_suffix(')')
                .and_then(|s| s.trim().parse::<usize>().ok())
            {
                return num.max(1);
            }
        }
    }
    2
}

/// Lay out a single `SceneNode` inside `slot`.
pub fn layout_node(node: &SceneNode, slot: Rect) -> LayoutNode {
    let w = node
        .style_get("width")
        .and_then(|v| parse_size(v, slot.w))
        .unwrap_or(slot.w);
    let h = node
        .style_get("height")
        .and_then(|v| parse_size(v, slot.h))
        .unwrap_or(slot.h);
    let margin = style_num(node, "margin", slot.w, 0.0);
    let rect = Rect::new(
        slot.x + margin,
        slot.y + margin,
        (w - 2.0 * margin).max(0.0),
        (h - 2.0 * margin).max(0.0),
    );

    let pad = style_num(node, "padding", rect.w, 8.0);
    let gap = style_num(node, "gap", rect.w, 8.0);
    let inner = Rect::new(
        rect.x + pad,
        rect.y + pad,
        (rect.w - 2.0 * pad).max(0.0),
        (rect.h - 2.0 * pad).max(0.0),
    );

    let children = if node.children.is_empty() {
        Vec::new()
    } else {
        match layout_mode(node) {
            Axis::Row => {
                let n = node.children.len();
                let mut total_fixed = 0.0f32;
                let mut grows = Vec::with_capacity(n);
                let mut sizes = Vec::with_capacity(n);
                for ch in &node.children {
                    let g = ch
                        .style_get("grow")
                        .or_else(|| ch.style_get("flex"))
                        .and_then(|v| v.trim().parse::<f32>().ok())
                        .unwrap_or(
                            if ch.style_get("width").is_none() && ch.tag != "button" && n > 1 {
                                1.0
                            } else {
                                0.0
                            },
                        );
                    let (iw, _) = intrinsic_size(ch, inner.w, inner.h);
                    grows.push(g);
                    sizes.push(iw);
                    if g == 0.0 {
                        total_fixed += iw;
                    }
                }
                let total_gap = gap * (n.saturating_sub(1) as f32);
                let grow_sum: f32 = grows.iter().sum();
                let rem = (inner.w - total_fixed - total_gap).max(0.0);
                let mut x = inner.x;
                let mut out = Vec::with_capacity(n);
                for (i, ch) in node.children.iter().enumerate() {
                    let cw = if grows[i] > 0.0 && grow_sum > 0.0 {
                        (rem * (grows[i] / grow_sum)).max(sizes[i].min(inner.w))
                    } else {
                        sizes[i].min((inner.x + inner.w - x).max(16.0))
                    };
                    let child_slot = Rect::new(x, inner.y, cw, inner.h);
                    x += cw + gap;
                    out.push(layout_node(ch, child_slot));
                }
                out
            }
            Axis::Column => {
                let n = node.children.len();
                let mut y = inner.y;
                let mut out = Vec::with_capacity(n);
                let total_gap = gap * (n.saturating_sub(1) as f32);
                let est_heights: Vec<f32> = node
                    .children
                    .iter()
                    .map(|ch| {
                        let (_, ih) = intrinsic_size(ch, inner.w, inner.h);
                        ih
                    })
                    .collect();
                let total_intrinsic: f32 = est_heights.iter().sum::<f32>() + total_gap;
                let scale = if total_intrinsic > inner.h && total_intrinsic > 0.0 {
                    (inner.h / total_intrinsic).max(0.25)
                } else {
                    1.0
                };
                for (i, ch) in node.children.iter().enumerate() {
                    let grow = ch
                        .style_get("grow")
                        .and_then(|v| v.trim().parse::<f32>().ok())
                        .unwrap_or(0.0);
                    let ch_h = if grow > 0.0 && total_intrinsic < inner.h {
                        est_heights[i] + (inner.h - total_intrinsic)
                    } else {
                        (est_heights[i] * scale).max(24.0)
                    };
                    let child_slot = Rect::new(
                        inner.x,
                        y,
                        inner.w,
                        ch_h.min((inner.y + inner.h - y).max(20.0)),
                    );
                    y += ch_h + gap;
                    out.push(layout_node(ch, child_slot));
                }
                out
            }
            Axis::Stack => node
                .children
                .iter()
                .map(|ch| {
                    let left = style_num(ch, "left", inner.w, 0.0);
                    let top = style_num(ch, "top", inner.h, 0.0);
                    layout_node(
                        ch,
                        Rect::new(
                            inner.x + left,
                            inner.y + top,
                            (inner.w - left).max(0.0),
                            (inner.h - top).max(0.0),
                        ),
                    )
                })
                .collect(),
            Axis::Grid => {
                let cols = grid_cols(node).max(1);
                let rows = node.children.len().div_ceil(cols).max(1);
                let cell_w = ((inner.w - gap * (cols as f32 - 1.0)) / cols as f32).max(16.0);
                let cell_h = ((inner.h - gap * (rows as f32 - 1.0)) / rows as f32).max(24.0);
                node.children
                    .iter()
                    .enumerate()
                    .map(|(i, ch)| {
                        let r = i / cols;
                        let c = i % cols;
                        layout_node(
                            ch,
                            Rect::new(
                                inner.x + c as f32 * (cell_w + gap),
                                inner.y + r as f32 * (cell_h + gap),
                                cell_w,
                                cell_h,
                            ),
                        )
                    })
                    .collect()
            }
        }
    };

    LayoutNode {
        kind: node.kind,
        tag: node.tag.clone(),
        classes: node.classes.clone(),
        text: node.text.clone(),
        style: node.style.clone(),
        rect,
        children,
    }
}

/// Spatial hit-test in reverse painter's order (topmost/deepest matching child wins).
pub fn hit_test(nodes: &[LayoutNode], x: f32, y: f32) -> Option<Vec<usize>> {
    for (idx, n) in nodes.iter().enumerate().rev() {
        if let Some(mut sub_path) = hit_test(&n.children, x, y) {
            let mut full = vec![idx];
            full.append(&mut sub_path);
            return Some(full);
        }
        if n.rect.contains(x, y) {
            return Some(vec![idx]);
        }
    }
    None
}

/// Look up the bounding `Rect` of a laid-out node by `NodePath`.
pub fn rect_at_path(nodes: &[LayoutNode], path: &[usize]) -> Option<Rect> {
    let (&first, rest) = path.split_first()?;
    let node = nodes.get(first)?;
    if rest.is_empty() {
        Some(node.rect)
    } else {
        rect_at_path(&node.children, rest)
    }
}

/// Incremental layout patch descriptor matching [`bs_runtime::scene::RenderPatch`] leaves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IncrementalLayoutPatch {
    SetText {
        path: Vec<usize>,
        text: String,
    },
    SetStyle {
        path: Vec<usize>,
        style: Vec<(String, String)>,
    },
    SetProps {
        path: Vec<usize>,
    },
}

fn is_paint_only_style_key(k: &str) -> bool {
    matches!(
        k,
        "bg" | "background"
            | "color"
            | "shadow"
            | "border"
            | "radius"
            | "border-radius"
            | "opacity"
            | "label"
            | "placeholder"
            | "title"
    )
}

fn layout_node_at<'a>(nodes: &'a [LayoutNode], path: &[usize]) -> Option<&'a LayoutNode> {
    let (&first, rest) = path.split_first()?;
    let node = nodes.get(first)?;
    if rest.is_empty() {
        Some(node)
    } else {
        layout_node_at(&node.children, rest)
    }
}

fn layout_node_at_mut<'a>(
    nodes: &'a mut [LayoutNode],
    path: &[usize],
) -> Option<&'a mut LayoutNode> {
    let (&first, rest) = path.split_first()?;
    let node = nodes.get_mut(first)?;
    if rest.is_empty() {
        Some(node)
    } else {
        layout_node_at_mut(&mut node.children, rest)
    }
}

fn style_val<'a>(style: &'a [(String, String)], key: &str) -> Option<&'a str> {
    style
        .iter()
        .rev()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

fn layout_axis_of(node: &LayoutNode) -> Axis {
    if let Some(l) = style_val(&node.style, "layout") {
        let low = l.to_ascii_lowercase();
        if low.contains("grid") {
            return Axis::Grid;
        }
        if low.contains("row") || low.contains("horizontal") {
            return Axis::Row;
        }
        if low.contains("overlay") || low == "stack" || low.contains("z") {
            return Axis::Stack;
        }
        if low.contains("column") || low.contains("vertical") {
            return Axis::Column;
        }
    }
    match node.tag.as_str() {
        "row" | "header" | "toolbar" => Axis::Row,
        "grid" => Axis::Grid,
        "overlay" | "stack" => Axis::Stack,
        _ => Axis::Column,
    }
}

fn patch_preserves_geometry(layout: &[LayoutNode], patch: &IncrementalLayoutPatch) -> bool {
    match patch {
        IncrementalLayoutPatch::SetProps { .. } => true,
        IncrementalLayoutPatch::SetStyle { path, style } => {
            let Some(node) = layout_node_at(layout, path) else {
                return false;
            };
            for (k, v) in style {
                if !is_paint_only_style_key(k) && style_val(&node.style, k) != Some(v.as_str()) {
                    return false;
                }
            }
            for (k, v) in &node.style {
                if !is_paint_only_style_key(k) && style_val(style, k) != Some(v.as_str()) {
                    return false;
                }
            }
            true
        }
        IncrementalLayoutPatch::SetText { path, text } => {
            let Some(node) = layout_node_at(layout, path) else {
                return false;
            };
            let has_fixed_dims = style_val(&node.style, "width").is_some()
                && style_val(&node.style, "height").is_some();
            if !has_fixed_dims && path.len() >= 2 {
                if let Some(parent) = layout_node_at(layout, &path[..path.len() - 1]) {
                    if layout_axis_of(parent) == Axis::Row {
                        return false;
                    }
                }
            }
            let pad = style_val(&node.style, "padding")
                .and_then(|v| parse_size(v, node.rect.w))
                .unwrap_or(8.0);
            let fs = style_val(&node.style, "font-size")
                .or_else(|| style_val(&node.style, "font_size"))
                .and_then(parse_px)
                .unwrap_or(match node.tag.as_str() {
                    "h1" => 24.0,
                    "h2" => 19.0,
                    "h3" => 16.0,
                    _ => 14.0,
                });
            let (nw, nh) = measure_text(text, fs, Some((node.rect.w - 2.0 * pad).max(40.0)));
            let fits_w = (nw + 2.0 * pad) <= node.rect.w + 0.5;
            let fits_h = (nh + 2.0 * pad) <= node.rect.h + 0.5;
            let same_size = if let Some(old) = &node.text {
                let (ow, oh) = measure_text(old, fs, Some((node.rect.w - 2.0 * pad).max(40.0)));
                (ow - nw).abs() < 0.5 && (oh - nh).abs() < 0.5
            } else {
                false
            };
            (fits_w && fits_h) || same_size
        }
    }
}

/// Apply geometry-preserving patches directly to an existing `LayoutNode` tree in O(depth).
/// Returns `true` if full layout was safely skipped; returns `false` without mutating `layout`
/// when any patch requires re-layout.
pub fn try_apply_layout_patches(
    layout: &mut [LayoutNode],
    patches: &[IncrementalLayoutPatch],
) -> bool {
    if patches.is_empty() {
        return true;
    }
    if !patches.iter().all(|p| patch_preserves_geometry(layout, p)) {
        return false;
    }
    for patch in patches {
        match patch {
            IncrementalLayoutPatch::SetProps { .. } => {}
            IncrementalLayoutPatch::SetText { path, text } => {
                if let Some(node) = layout_node_at_mut(layout, path) {
                    node.text = Some(text.clone());
                }
            }
            IncrementalLayoutPatch::SetStyle { path, style } => {
                if let Some(node) = layout_node_at_mut(layout, path) {
                    node.style = style.clone();
                }
            }
        }
    }
    true
}
