//! Native BetterScript scene graph and rendering protocol.
//!
//! This is not a DOM, an HTML renderer, or a conventional browser page. BetterScript
//! owns a semantic retained scene graph and emits a small, host-neutral patch
//! protocol. A host may display it in a terminal, native window, remote renderer,
//! headless test, or another BetterScript host. Styling is typed scene data, not
//! a cascading global stylesheet. Events reference stable node paths and function
//! or native handlers in the executable unit.

use std::collections::BTreeMap;

use bs_ir::executable::{ExecutableUnit, UiNode};
use bs_ir::value::Value;

use crate::unit_vm::UiRenderNode;

/// Semantic element kind. Unknown tags are preserved for host extensions.
pub type SceneTag = String;

/// Stable structural path from a scene root to a node.
pub type NodePath = Vec<usize>;

/// A host-neutral style value. Dimensions remain explicit (for example `16px`,
/// `2rem`, `50%`); no CSS cascade or selector matching is implied.
pub type SceneStyle = BTreeMap<String, String>;

/// Typed semantic attributes. Values are rendered deterministically for hosts.
pub type SceneProps = BTreeMap<String, String>;

/// An event binding attached to a scene node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventBinding {
    /// Semantic event name (`click`, `input`, `keydown`, `pointerdown`, ...).
    pub event: String,
    /// Stable target path, filled in when events are queried.
    pub path: NodePath,
    pub handler: EventHandler,
    /// Accessibility and input modifiers (`capture`, `prevent-default`, ...).
    pub modifiers: Vec<String>,
}

/// Event handler in a BetterScript executable unit or host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventHandler {
    /// Function-table index in `.bsc`.
    Function(u32),
    /// Native host function name.
    Native(String),
}

/// A native scene node. Unlike DOM nodes, no mutable JavaScript object graph or
/// ambient authority is exposed to application code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SceneNode {
    Element {
        tag: SceneTag,
        id: Option<String>,
        classes: Vec<String>,
        props: SceneProps,
        style: SceneStyle,
        events: Vec<EventBinding>,
        children: Vec<SceneNode>,
    },
    Text(String),
    /// A semantic group with no extra presentation.
    Group {
        children: Vec<SceneNode>,
    },
}

impl SceneNode {
    pub fn element(tag: impl Into<String>) -> Self {
        Self::Element {
            tag: tag.into(),
            id: None,
            classes: Vec::new(),
            props: BTreeMap::new(),
            style: BTreeMap::new(),
            events: Vec::new(),
            children: Vec::new(),
        }
    }

    pub fn children(&self) -> &[SceneNode] {
        match self {
            Self::Element { children, .. } | Self::Group { children } => children,
            Self::Text(_) => &[],
        }
    }
}

/// Retained semantic scene. `revision` increments only on committed updates.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scene {
    pub roots: Vec<SceneNode>,
    pub revision: u64,
}

/// Host-neutral render operation. `path` is a stable structural path; hosts can
/// apply patches without exposing mutable nodes to BetterScript code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderPatch {
    Insert {
        parent: NodePath,
        index: usize,
        node: SceneNode,
    },
    Remove {
        path: NodePath,
    },
    Replace {
        path: NodePath,
        node: SceneNode,
    },
    SetText {
        path: NodePath,
        text: String,
    },
    SetStyle {
        path: NodePath,
        style: SceneStyle,
    },
    SetProps {
        path: NodePath,
        props: SceneProps,
    },
}

/// One committed render frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderFrame {
    pub revision: u64,
    /// `None` for a complete initial frame; `Some(previous_revision)` otherwise.
    pub previous_revision: Option<u64>,
    pub patches: Vec<RenderPatch>,
    /// Complete scene snapshot for hosts that prefer retained rendering.
    pub scene: Scene,
}

/// Rendering backend. BetterScript computes scenes; hosts only display/patch.
pub trait SceneRenderer {
    fn render(&mut self, frame: &RenderFrame) -> bs_diagnostics::BsResult<()>;
}

/// Deterministic non-displaying renderer for tests, remote forwarding, and
/// headless BetterScript execution.
#[derive(Debug, Default)]
pub struct MemoryRenderer {
    pub frames: Vec<RenderFrame>,
}

impl SceneRenderer for MemoryRenderer {
    fn render(&mut self, frame: &RenderFrame) -> bs_diagnostics::BsResult<()> {
        self.frames.push(frame.clone());
        Ok(())
    }
}

/// Minimal terminal host. This is a real display backend, not an HTML/browser
/// embedding. Rich native window hosts can implement [`SceneRenderer`].
#[derive(Debug, Default)]
pub struct TerminalRenderer;

impl SceneRenderer for TerminalRenderer {
    fn render(&mut self, frame: &RenderFrame) -> bs_diagnostics::BsResult<()> {
        print!("{}", render_scene_text(&frame.scene));
        Ok(())
    }
}

/// An input event delivered to a native scene event handler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputEvent {
    /// Path of the target node. Empty targets a scene root list.
    pub path: NodePath,
    /// `click`, `input`, `change`, `keydown`, `keyup`, `pointerdown`, ...
    pub event: String,
    /// Semantic event payload; no DOM `Event` object is exposed.
    pub payload: BTreeMap<String, String>,
}

impl Scene {
    pub fn new(roots: Vec<SceneNode>) -> Self {
        Self { roots, revision: 0 }
    }

    /// Produce a complete initial render frame.
    pub fn initial_frame(&self) -> RenderFrame {
        let patches = self
            .roots
            .iter()
            .cloned()
            .enumerate()
            .map(|(index, node)| RenderPatch::Insert {
                parent: Vec::new(),
                index,
                node,
            })
            .collect();
        RenderFrame {
            revision: self.revision,
            previous_revision: None,
            patches,
            scene: self.clone(),
        }
    }

    /// Compute a minimal deterministic patch between two retained scenes.
    pub fn diff(previous: &Scene, next: &Scene) -> Vec<RenderPatch> {
        let mut patches = Vec::new();
        diff_nodes(&previous.roots, &next.roots, &mut Vec::new(), &mut patches);
        patches
    }

    /// Commit a new scene revision and return its render frame.
    pub fn commit(&mut self, roots: Vec<SceneNode>) -> RenderFrame {
        let previous = self.clone();
        self.roots = roots;
        self.revision = self.revision.saturating_add(1);
        let patches = Self::diff(&previous, self);
        RenderFrame {
            revision: self.revision,
            previous_revision: Some(previous.revision),
            patches,
            scene: self.clone(),
        }
    }

    /// Find a node by stable structural path.
    pub fn node_at(&self, path: &[usize]) -> Option<&SceneNode> {
        let mut current: Option<&SceneNode> = None;
        let mut siblings = self.roots.as_slice();
        for &index in path {
            let node = siblings.get(index)?;
            current = Some(node);
            siblings = node.children();
        }
        current
    }

    /// Return matching event bindings for an input event in deterministic order.
    pub fn event_bindings(&self, event: &InputEvent) -> Vec<EventBinding> {
        let Some(node) = self.node_at(&event.path) else {
            return Vec::new();
        };
        match node {
            SceneNode::Element { events, .. } => events
                .iter()
                .filter(|binding| binding.event == event.event)
                .map(|binding| EventBinding {
                    event: binding.event.clone(),
                    path: event.path.clone(),
                    handler: binding.handler.clone(),
                    modifiers: binding.modifiers.clone(),
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    /// Convert a `.bsc` semantic UI tree to a native scene.
    pub fn from_unit(unit: &ExecutableUnit) -> bs_diagnostics::BsResult<Self> {
        let strings = &unit.strings;
        let roots = unit
            .ui_tree
            .iter()
            .map(|node| scene_from_ui_node(unit, strings, node))
            .collect::<bs_diagnostics::BsResult<Vec<_>>>()?;
        Ok(Self::new(roots))
    }
}

/// Build a native scene from host-rendered `.bsc` nodes.
pub fn scene_from_render_nodes(nodes: &[UiRenderNode]) -> Scene {
    Scene::new(nodes.iter().map(scene_from_render_node).collect())
}

pub fn scene_from_render_node(node: &UiRenderNode) -> SceneNode {
    let UiRenderNode {
        tag,
        id,
        classes,
        props,
        style,
        event_handlers,
        children,
    } = node;
    if tag == "text" {
        return SceneNode::Text(props.get("content").map(display_value).unwrap_or_default());
    }
    let events = event_handlers
        .iter()
        .map(|(event, function)| EventBinding {
            event: event.clone(),
            path: Vec::new(),
            handler: EventHandler::Function(*function),
            modifiers: Vec::new(),
        })
        .collect();
    SceneNode::Element {
        tag: tag.clone(),
        id: id.clone(),
        classes: classes.clone(),
        props: props
            .iter()
            .map(|(k, v)| (k.clone(), display_value(v)))
            .collect(),
        style: style
            .iter()
            .map(|(k, v)| (k.clone(), display_value(v)))
            .collect(),
        events,
        children: children.iter().map(scene_from_render_node).collect(),
    }
}

fn scene_from_ui_node(
    unit: &ExecutableUnit,
    strings: &[String],
    node: &UiNode,
) -> bs_diagnostics::BsResult<SceneNode> {
    match node {
        UiNode::Element {
            tag,
            id,
            classes,
            props,
            style,
            children,
            event_handlers,
        } => {
            let tag = string_at(strings, *tag)?;
            let id = id.map(|idx| string_at(strings, idx)).transpose()?;
            let classes = classes
                .iter()
                .map(|idx| string_at(strings, *idx))
                .collect::<bs_diagnostics::BsResult<Vec<_>>>()?;
            let props = props
                .iter()
                .map(|(name, value)| {
                    Ok((
                        string_at(strings, *name)?,
                        value_display(unit, strings, *value)?,
                    ))
                })
                .collect::<bs_diagnostics::BsResult<SceneProps>>()?;
            let style = style
                .iter()
                .map(|(name, value)| {
                    Ok((
                        string_at(strings, *name)?,
                        value_display(unit, strings, *value)?,
                    ))
                })
                .collect::<bs_diagnostics::BsResult<SceneStyle>>()?;
            let events = event_handlers
                .iter()
                .map(|(event, function)| {
                    Ok(EventBinding {
                        event: string_at(strings, *event)?,
                        path: Vec::new(),
                        handler: EventHandler::Function(*function),
                        modifiers: Vec::new(),
                    })
                })
                .collect::<bs_diagnostics::BsResult<Vec<_>>>()?;
            let children = children
                .iter()
                .map(|child| scene_from_ui_node(unit, strings, child))
                .collect::<bs_diagnostics::BsResult<Vec<_>>>()?;
            Ok(SceneNode::Element {
                tag,
                id,
                classes,
                props,
                style,
                events,
                children,
            })
        }
        UiNode::Text { content } => Ok(SceneNode::Text(string_at(strings, *content)?)),
        UiNode::For { body, .. } => Ok(SceneNode::Group {
            children: body
                .iter()
                .map(|child| scene_from_ui_node(unit, strings, child))
                .collect::<bs_diagnostics::BsResult<Vec<_>>>()?,
        }),
        UiNode::If { then, .. } => Ok(SceneNode::Group {
            children: then
                .iter()
                .map(|child| scene_from_ui_node(unit, strings, child))
                .collect::<bs_diagnostics::BsResult<Vec<_>>>()?,
        }),
        UiNode::Component { children, .. } => Ok(SceneNode::Group {
            children: children
                .iter()
                .map(|child| scene_from_ui_node(unit, strings, child))
                .collect::<bs_diagnostics::BsResult<Vec<_>>>()?,
        }),
    }
}

fn string_at(strings: &[String], index: u32) -> bs_diagnostics::BsResult<String> {
    strings.get(index as usize).cloned().ok_or_else(|| {
        bs_diagnostics::BsError::new("BSC-UI-001", "invalid string index in UI node")
    })
}

fn value_display(
    unit: &ExecutableUnit,
    strings: &[String],
    index: u32,
) -> bs_diagnostics::BsResult<String> {
    let constant = unit.constants.get(index as usize).ok_or_else(|| {
        bs_diagnostics::BsError::new("BSC-UI-002", "invalid constant index in UI node")
    })?;
    Ok(match constant {
        bs_ir::executable::Constant::Unit => "()".to_string(),
        bs_ir::executable::Constant::Bool(v) => v.to_string(),
        bs_ir::executable::Constant::Int(v) => v.to_string(),
        bs_ir::executable::Constant::Float(v) => v.to_string(),
        bs_ir::executable::Constant::Decimal { mantissa, scale } => {
            format!("{mantissa}e-{scale}")
        }
        bs_ir::executable::Constant::Char(v) => v.to_string(),
        bs_ir::executable::Constant::Str(idx) => string_at(strings, *idx)?,
        bs_ir::executable::Constant::Bytes(idx) => string_at(strings, *idx)?,
        bs_ir::executable::Constant::Quantity { val, unit: idx } => {
            format!("{val}{}", string_at(strings, *idx)?)
        }
    })
}

fn diff_nodes(
    previous: &[SceneNode],
    next: &[SceneNode],
    path: &mut NodePath,
    patches: &mut Vec<RenderPatch>,
) {
    let common = previous.len().min(next.len());
    for index in 0..common {
        path.push(index);
        diff_node(&previous[index], &next[index], path, patches);
        path.pop();
    }
    if next.len() > previous.len() {
        let parent = path.clone();
        for (index, node) in next.iter().enumerate().skip(previous.len()) {
            patches.push(RenderPatch::Insert {
                parent: parent.clone(),
                index,
                node: node.clone(),
            });
        }
    }
    for index in (next.len()..previous.len()).rev() {
        let mut removal = path.clone();
        removal.push(index);
        patches.push(RenderPatch::Remove { path: removal });
    }
}

fn diff_node(
    previous: &SceneNode,
    next: &SceneNode,
    path: &NodePath,
    patches: &mut Vec<RenderPatch>,
) {
    match (previous, next) {
        (SceneNode::Text(a), SceneNode::Text(b)) => {
            if a != b {
                patches.push(RenderPatch::SetText {
                    path: path.clone(),
                    text: b.clone(),
                });
            }
        }
        (
            SceneNode::Element {
                tag: at,
                id: aid,
                classes: ac,
                props: ap,
                style: as_,
                events: ae,
                children: ach,
            },
            SceneNode::Element {
                tag: bt,
                id: bid,
                classes: bc,
                props: bp,
                style: bs,
                events: be,
                children: bch,
            },
        ) if at == bt && aid == bid && ac == bc && ae == be => {
            if as_ != bs {
                patches.push(RenderPatch::SetStyle {
                    path: path.clone(),
                    style: bs.clone(),
                });
            }
            if ap != bp {
                patches.push(RenderPatch::SetProps {
                    path: path.clone(),
                    props: bp.clone(),
                });
            }
            diff_children(ach, bch, path, patches);
        }
        (SceneNode::Group { children: a }, SceneNode::Group { children: b }) => {
            diff_children(a, b, path, patches);
        }
        _ => patches.push(RenderPatch::Replace {
            path: path.clone(),
            node: next.clone(),
        }),
    }
}

fn diff_children(
    previous: &[SceneNode],
    next: &[SceneNode],
    path: &NodePath,
    patches: &mut Vec<RenderPatch>,
) {
    let mut child_path = path.clone();
    diff_nodes(previous, next, &mut child_path, patches);
}

/// Deterministic terminal rendering. Semantic roles remain available to native
/// hosts; this output is intentionally not HTML or CSS.
pub fn render_scene_text(scene: &Scene) -> String {
    let mut out = String::new();
    for root in &scene.roots {
        render_node_text(root, 0, &mut out);
    }
    out
}

fn render_node_text(node: &SceneNode, depth: usize, out: &mut String) {
    let indent = "  ".repeat(depth);
    match node {
        SceneNode::Text(text) => {
            out.push_str(&indent);
            out.push_str(text);
            out.push('\n');
        }
        SceneNode::Group { children } => {
            for child in children {
                render_node_text(child, depth, out);
            }
        }
        SceneNode::Element {
            tag,
            id,
            props,
            children,
            ..
        } => {
            out.push_str(&indent);
            out.push_str(&format!("[{tag}"));
            if let Some(id) = id {
                out.push_str(&format!("#{id}"));
            }
            if let Some(label) = props.get("label").or_else(|| props.get("aria-label")) {
                out.push_str(&format!(" {label}"));
            }
            out.push_str("]\n");
            for child in children {
                render_node_text(child, depth + 1, out);
            }
        }
    }
}

/// Render a `.bsc` UI tree without starting a browser or executing HTML/CSS/JS.
pub fn render_unit_text(unit: &ExecutableUnit) -> bs_diagnostics::BsResult<String> {
    Ok(render_scene_text(&Scene::from_unit(unit)?))
}

/// Convenience for host-rendered `.bsc` output.
pub fn display_value(value: &Value) -> String {
    value.display_repr()
}
