//! Hand-rolled JSON emission (no serde; workspace is dependency-free).

use crate::layout::{LayoutNode, Rect};
use crate::paint::{Color, PaintOp};

pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn num(v: f32) -> String {
    if v.is_finite() && v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

fn rect_json(r: &Rect) -> String {
    format!(
        "{{\"x\":{},\"y\":{},\"w\":{},\"h\":{}}}",
        num(r.x),
        num(r.y),
        num(r.w),
        num(r.h)
    )
}

fn color_json(c: &Color) -> String {
    format!("[{},{},{},{}]", num(c.r), num(c.g), num(c.b), num(c.a))
}

/// Serialize a display list to JSON.
pub fn display_list_json(ops: &[PaintOp]) -> String {
    let mut s = String::from("[");
    for (i, op) in ops.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        match op {
            PaintOp::FillRect { rect, color } => {
                s.push_str(&format!(
                    "{{\"op\":\"fill\",\"rect\":{},\"color\":{}}}",
                    rect_json(rect),
                    color_json(color)
                ));
            }
            PaintOp::FillRoundedRect {
                rect,
                color,
                radius,
            } => {
                s.push_str(&format!(
                    "{{\"op\":\"fill_rounded\",\"rect\":{},\"color\":{},\"radius\":{}}}",
                    rect_json(rect),
                    color_json(color),
                    num(*radius)
                ));
            }
            PaintOp::StrokeRect { rect, color, width } => {
                s.push_str(&format!(
                    "{{\"op\":\"stroke\",\"rect\":{},\"color\":{},\"width\":{}}}",
                    rect_json(rect),
                    color_json(color),
                    num(*width)
                ));
            }
            PaintOp::StrokeRoundedRect {
                rect,
                color,
                width,
                radius,
            } => {
                s.push_str(&format!(
                    "{{\"op\":\"stroke_rounded\",\"rect\":{},\"color\":{},\"width\":{},\"radius\":{}}}",
                    rect_json(rect),
                    color_json(color),
                    num(*width),
                    num(*radius)
                ));
            }
            PaintOp::BoxShadow {
                rect,
                color,
                radius,
                blur,
                offset_x,
                offset_y,
            } => {
                s.push_str(&format!(
                    "{{\"op\":\"shadow\",\"rect\":{},\"color\":{},\"radius\":{},\"blur\":{},\"offset_x\":{},\"offset_y\":{}}}",
                    rect_json(rect),
                    color_json(color),
                    num(*radius),
                    num(*blur),
                    num(*offset_x),
                    num(*offset_y)
                ));
            }
            PaintOp::PushClip(rect) => {
                s.push_str(&format!(
                    "{{\"op\":\"push_clip\",\"rect\":{}}}",
                    rect_json(rect)
                ));
            }
            PaintOp::PopClip => {
                s.push_str("{\"op\":\"pop_clip\"}");
            }
            PaintOp::Text {
                x,
                y,
                text,
                color,
                size,
            } => {
                s.push_str(&format!(
                    "{{\"op\":\"text\",\"x\":{},\"y\":{},\"text\":\"{}\",\"color\":{},\"size\":{}}}",
                    num(*x),
                    num(*y),
                    escape(text),
                    color_json(color),
                    num(*size)
                ));
            }
        }
    }
    s.push(']');
    s
}

/// Serialize a laid-out scene tree to JSON.
pub fn layout_json(nodes: &[LayoutNode]) -> String {
    let mut s = String::from("[");
    for (i, n) in nodes.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&layout_node_json(n));
    }
    s.push(']');
    s
}

fn layout_node_json(n: &LayoutNode) -> String {
    let classes: Vec<String> = n
        .classes
        .iter()
        .map(|c| format!("\"{}\"", escape(c)))
        .collect();
    let style: Vec<String> = n
        .style
        .iter()
        .map(|(k, v)| format!("[\"{}\",\"{}\"]", escape(k), escape(v)))
        .collect();
    let children: Vec<String> = n.children.iter().map(layout_node_json).collect();
    format!(
        "{{\"tag\":\"{}\",\"classes\":[{}],\"text\":{},\"rect\":{},\"style\":[{}],\"children\":[{}]}}",
        escape(&n.tag),
        classes.join(","),
        match &n.text {
            Some(t) => format!("\"{}\"", escape(t)),
            None => "null".to_string(),
        },
        rect_json(&n.rect),
        style.join(","),
        children.join(","),
    )
}
