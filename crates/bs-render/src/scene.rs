//! Retained scene graph — BetterScript's native post-browser UI tree.
//!
//! Unlike the legacy web target (HTML + CSS + JS in a browser), this is a
//! device-independent, engine-owned scene graph. BetterScript `component` /
//! `view` declarations are lowered *directly* into `SceneNode`s; no DOM, no
//! HTML elements, no CSS cascade. The host compositor consumes the scene (or
//! the flattened display list produced by [`crate::layout`]).

use bs_syntax::ast::{Expr, ExprKind, StrInterpPart, StyleItem, UnaryOp, ViewNode, ViewPropVal};

/// Native node kind in the retained scene graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    /// A laid-out container box (was `box`/`row`/`column`/`grid`/HTML element).
    Container,
    /// A run of text.
    Text,
    /// A replaced/graphic element (image, surface, rect, …) carried by `tag`.
    Graphic,
}

/// A node in the retained scene graph.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneNode {
    pub kind: NodeKind,
    /// Original BetterScript tag (`box`, `row`, `column`, `text`, `image`, `rect`, …). Not an HTML tag.
    pub tag: String,
    pub id: Option<String>,
    pub classes: Vec<String>,
    pub text: Option<String>,
    /// Inline/style props as resolved string key/value pairs (no CSS engine).
    pub style: Vec<(String, String)>,
    /// Event hooks present on this node (e.g. `click`); handlers are bound at runtime, not stringified JS.
    pub events: Vec<String>,
    /// Child nodes in source order.
    pub children: Vec<SceneNode>,
}

impl SceneNode {
    pub fn container(tag: &str) -> Self {
        SceneNode {
            kind: NodeKind::Container,
            tag: tag.to_string(),
            id: None,
            classes: Vec::new(),
            text: None,
            style: Vec::new(),
            events: Vec::new(),
            children: Vec::new(),
        }
    }

    pub fn text(s: impl Into<String>) -> Self {
        SceneNode {
            kind: NodeKind::Text,
            tag: "text".to_string(),
            id: None,
            classes: Vec::new(),
            text: Some(s.into()),
            style: Vec::new(),
            events: Vec::new(),
            children: Vec::new(),
        }
    }

    /// Look up a style key.
    pub fn style_get(&self, key: &str) -> Option<&str> {
        self.style
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}

/// Build a scene graph from a slice of `ViewNode`s.
pub fn scene_from_view(nodes: &[ViewNode]) -> Vec<SceneNode> {
    nodes.iter().map(scene_node_from_view).collect()
}

fn scene_node_from_view(node: &ViewNode) -> SceneNode {
    match node {
        ViewNode::Element {
            tag,
            classes,
            inline_props,
            text,
            props,
            children,
            ..
        } => {
            let kind = match tag.as_str() {
                "text" | "inline" => NodeKind::Text,
                "image" | "rect" | "circle" | "line" | "path" | "polygon" | "ellipse" | "curve"
                | "wave" | "surface" | "group" => NodeKind::Graphic,
                _ => NodeKind::Container,
            };
            let mut style: Vec<(String, String)> = Vec::new();
            let mut id: Option<String> = None;
            let mut events: Vec<String> = Vec::new();

            // Inline props (`k=v`) merge into style unless they are identity/event props.
            for (k, v) in inline_props {
                apply_prop(&mut style, &mut id, &mut events, k, &expr_to_string(v));
            }
            for p in props {
                match &p.value {
                    ViewPropVal::Expr(e) => apply_prop(
                        &mut style,
                        &mut id,
                        &mut events,
                        &p.name,
                        &expr_to_string(e),
                    ),
                    ViewPropVal::Bind(e) => {
                        events.push(format!("bind:{}", expr_to_string(e)));
                    }
                    ViewPropVal::Event { hook, .. } => events.push(hook.clone()),
                }
            }

            let mut node = SceneNode {
                kind,
                tag: tag.clone(),
                id,
                classes: classes.clone(),
                text: text.as_ref().map(expr_to_string),
                style,
                events,
                children: scene_from_view(children),
            };
            if kind == NodeKind::Text && node.text.is_none() && node.children.is_empty() {
                node.text = Some(String::new());
            }
            node
        }
        ViewNode::Text { expr, .. } => SceneNode::text(expr_to_string(expr)),
        ViewNode::For { body, .. } => {
            // Static scene snapshot: emit body once. Reactive `for` expands at runtime; structure preserved.
            let mut node = SceneNode::container("for");
            node.children = scene_from_view(body);
            node
        }
        ViewNode::If {
            then_nodes,
            else_nodes,
            ..
        } => {
            // Conditional structure preserved; default snapshot emits the `then` branch.
            let mut node = SceneNode::container("if");
            node.children = scene_from_view(then_nodes);
            if !else_nodes.is_empty() {
                node.style
                    .push(("has-else".to_string(), "true".to_string()));
            }
            node
        }
        ViewNode::Match { arms, .. } => {
            let mut node = SceneNode::container("match");
            if let Some((_, body)) = arms.first() {
                node.children = scene_from_view(body);
            }
            node
        }
        ViewNode::Use { name, children, .. } => {
            let mut node = SceneNode::container("use");
            node.classes.push(name.clone());
            node.children = scene_from_view(children);
            node
        }
        ViewNode::Slot { name, fallback, .. } => {
            let mut node = SceneNode::container("slot");
            if let Some(n) = name {
                node.classes.push(n.clone());
            }
            node.children = scene_from_view(fallback);
            node
        }
        ViewNode::Let { .. } => SceneNode::container("let"),
    }
}

fn apply_prop(
    style: &mut Vec<(String, String)>,
    id: &mut Option<String>,
    events: &mut Vec<String>,
    key: &str,
    value: &str,
) {
    match key {
        "id" => *id = Some(value.to_string()),
        "label" | "aria-label" => style.push(("label".to_string(), value.to_string())),
        k if k.starts_with("on:") => events.push(k.trim_start_matches("on:").to_string()),
        k => style.push((normalize_style_key(k), value.to_string())),
    }
}

/// Map BetterScript style keywords to native property names (no CSS).
fn normalize_style_key(k: &str) -> String {
    match k {
        "bg" => "background".to_string(),
        "layout" => "layout".to_string(),
        other => other.replace('_', "-"),
    }
}

/// Fold `StyleItem::Prop`s and descendant `StyleItem::Rule`s into a scene subtree
/// (engine-owned styling, not a CSS rule cascade).
pub fn apply_style_items(node: &mut SceneNode, items: &[StyleItem]) {
    for item in items {
        match item {
            StyleItem::Prop { name, value } => {
                node.style
                    .push((normalize_style_key(name), expr_to_string(value)));
            }
            StyleItem::Rule {
                selector, props, ..
            } => {
                apply_rule_recursive(node, selector, props);
            }
            StyleItem::Env { conds, rules } => {
                if !conds.iter().any(|c| c == "dark") {
                    apply_style_items(node, rules);
                }
            }
            StyleItem::When { .. } | StyleItem::Use { .. } => {}
        }
    }
}

fn selector_matches(node: &SceneNode, selector: &str) -> bool {
    let sel = selector.trim();
    if sel.is_empty() {
        return false;
    }
    if sel == "*" {
        return true;
    }
    if let Some(id_sel) = sel.strip_prefix('#') {
        return node.id.as_deref() == Some(id_sel);
    }
    if let Some(cls_sel) = sel.strip_prefix('.') {
        return node.classes.iter().any(|c| c == cls_sel);
    }
    node.tag == sel
}

fn apply_rule_recursive(node: &mut SceneNode, selector: &str, props: &[(String, Expr)]) {
    if selector_matches(node, selector) {
        for (name, value) in props {
            let key = normalize_style_key(name);
            let val = expr_to_string(value);
            if let Some(existing) = node.style.iter_mut().find(|(k, _)| *k == key) {
                existing.1 = val;
            } else {
                node.style.push((key, val));
            }
        }
    }
    for child in &mut node.children {
        apply_rule_recursive(child, selector, props);
    }
}

/// Extract a plain-string rendering of an expression. Non-literal expressions render as empty
/// (they are evaluated by the runtime before reaching the renderer in the live pipeline).
pub fn expr_to_string(expr: &Expr) -> String {
    match &expr.kind {
        ExprKind::Int(v, Some(u)) => format!("{v}{u}"),
        ExprKind::Int(v, None) => v.to_string(),
        ExprKind::Float(v, Some(u)) => format!("{}{u}", trim_float(*v)),
        ExprKind::Float(v, None) => trim_float(*v),
        ExprKind::Decimal(s, Some(u)) => format!("{s}{u}"),
        ExprKind::Decimal(s, None) => s.clone(),
        ExprKind::Bool(b) => b.to_string(),
        ExprKind::Char(c) => c.to_string(),
        ExprKind::RawStr(s) => s.clone(),
        ExprKind::Str(parts) => parts
            .iter()
            .map(|p| match p {
                StrInterpPart::Literal(s) => s.clone(),
                StrInterpPart::Expr(_) => String::new(),
            })
            .collect(),
        ExprKind::Ident(s) => s.clone(),
        ExprKind::TokenRef { group, name } => format!("${group}.{name}"),
        ExprKind::Unary {
            op: UnaryOp::Neg,
            expr,
        } => {
            let inner = expr_to_string(expr);
            if inner.is_empty() {
                String::new()
            } else {
                format!("-{inner}")
            }
        }
        ExprKind::Call { callee, args, .. } => {
            let head = expr_to_string(callee);
            if head.is_empty() {
                return String::new();
            }
            let rendered_args: Vec<String> = args
                .iter()
                .map(|a| expr_to_string(&a.value))
                .filter(|s| !s.is_empty())
                .collect();
            format!("{head}({})", rendered_args.join(" "))
        }
        _ => String::new(),
    }
}

fn trim_float(v: f64) -> String {
    if v.is_finite() && v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

/// Extract unit-less numeric pixels from a string like `"12"`, `"12px"`, `"12m"`.
pub fn parse_px(s: &str) -> Option<f32> {
    let t = s.trim();
    let num = t
        .strip_suffix("px")
        .or_else(|| t.strip_suffix("pct"))
        .unwrap_or(t);
    num.trim().parse::<f32>().ok()
}
