//! BetterScript native post-browser rendering (`bs-render`).
//!
//! Rebuilds the rendering pillar: instead of lowering `component`/`view` to
//! HTML + CSS + JavaScript for a conventional browser, BetterScript-native apps
//! are lowered to a retained **scene graph**, laid out by an engine-owned
//! layout solver, flattened to a device-independent **display list**, and
//! rasterized by a dependency-free **software rasterizer**. No DOM, no CSS
//! engine, no JS runtime, no embedded browser. Reuses BetterScript's own
//! checked AST (`bs-syntax`); nothing is started from scratch at the language
//! layer.
//!
//! Pipeline:
//! `component`/`view` AST → [`scene::SceneNode`] → [`layout::LayoutNode`]
//! → [`paint::PaintOp`] display list → [`raster::Image`] (PPM) / JSON.

pub mod ansi;
pub mod font;
pub mod json;
pub mod layout;
pub mod paint;
pub mod raster;
pub mod scene;

use bs_syntax::ast::{ComponentDecl, ItemKind, Program, ViewNode};

pub use layout::{
    hit_test, rect_at_path, try_apply_layout_patches, Axis, IncrementalLayoutPatch, LayoutNode,
    Rect, Viewport,
};
pub use paint::{Color, PaintOp};
pub use raster::{
    paint_op_bounds, rasterize_dirty, rasterize_dirty_with_stats, Image, RasterDirtyStats,
};
pub use scene::{NodeKind, SceneNode};

/// Build a scene graph from a whole program (all `component`s + standalone `view`s),
/// applying each component's `StyleItem::Prop`s and wrapping components in a container.
pub fn scene_from_program(prog: &Program) -> Vec<SceneNode> {
    let mut out = Vec::new();
    for item in &prog.items {
        match &item.kind {
            ItemKind::Component(c) => out.push(scene_from_component(c)),
            ItemKind::ViewDecl(v) => out.extend(scene::scene_from_view(&v.nodes)),
            _ => {}
        }
    }
    out
}

/// Build a scene node for a single component.
pub fn scene_from_component(c: &ComponentDecl) -> SceneNode {
    let mut node = SceneNode::container("component");
    node.classes.push(c.name.clone());
    node.children = scene::scene_from_view(&c.view);
    scene::apply_style_items(&mut node, &c.style);
    node
}

/// Build a scene graph directly from view nodes.
pub fn scene_from_view(nodes: &[ViewNode]) -> Vec<SceneNode> {
    scene::scene_from_view(nodes)
}

/// Full pipeline: program → laid-out scene → display list.
pub fn render_program(prog: &Program, viewport: Viewport) -> RenderedScene {
    let scene = scene_from_program(prog);
    render_scene(&scene, viewport)
}

/// Lay out a scene and produce its display list.
pub fn render_scene(scene: &[SceneNode], viewport: Viewport) -> RenderedScene {
    let layout = layout::layout_scene(scene, viewport);
    let ops = paint::display_list(&layout);
    RenderedScene {
        scene: scene.to_vec(),
        layout,
        ops,
        viewport,
    }
}

/// Result of rendering.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderedScene {
    pub scene: Vec<SceneNode>,
    pub layout: Vec<LayoutNode>,
    pub ops: Vec<PaintOp>,
    pub viewport: Viewport,
}

impl RenderedScene {
    /// Rasterize to a software image cleared to `clear`.
    pub fn rasterize(&self, clear: Color) -> Image {
        raster::rasterize(
            &self.ops,
            self.viewport.width.max(1.0) as u32,
            self.viewport.height.max(1.0) as u32,
            clear,
        )
    }

    /// JSON display list.
    pub fn display_list_json(&self) -> String {
        json::display_list_json(&self.ops)
    }

    /// JSON laid-out scene.
    pub fn layout_json(&self) -> String {
        json::layout_json(&self.layout)
    }

    /// Render to an ANSI terminal frame (post-browser host surface).
    pub fn ansi_frame(&self) -> String {
        ansi::render_ansi(
            &self.ops,
            self.viewport.width.max(1.0) as u32,
            self.viewport.height.max(1.0) as u32,
            Color::WHITE,
        )
    }

    /// Render to a plain-text frame (logs / CI / non-color terminals).
    pub fn text_frame(&self) -> String {
        ansi::render_text_frame(
            &self.ops,
            self.viewport.width.max(1.0) as u32,
            self.viewport.height.max(1.0) as u32,
        )
    }
}

#[cfg(test)]
mod tests;
