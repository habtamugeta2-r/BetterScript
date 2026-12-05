//! Perceptual color math (`oklch`, `oklab`, `srgb`, `display-p3`, `hsl`, `#hex`),
//! WCAG 2.1 contrast calculation, and display-list lowering from laid-out scenes.

use crate::layout::{LayoutNode, Rect};
use crate::scene::{parse_px, NodeKind};

/// Linear-friendly RGBA color in `[0.0, 1.0]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const TRANSPARENT: Color = Color::rgba(0.0, 0.0, 0.0, 0.0);
    pub const BLACK: Color = Color::rgba(0.0, 0.0, 0.0, 1.0);
    pub const WHITE: Color = Color::rgba(1.0, 1.0, 1.0, 1.0);

    pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Color { r, g, b, a }
    }

    /// Relative luminance per WCAG 2.1.
    pub fn luminance(&self) -> f32 {
        fn lin(c: f32) -> f32 {
            let c = c.clamp(0.0, 1.0);
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * lin(self.r) + 0.7152 * lin(self.g) + 0.0722 * lin(self.b)
    }

    /// WCAG 2.1 contrast ratio against `other` in `[1.0, 21.0]`.
    pub fn contrast_ratio(&self, other: &Color) -> f32 {
        let l1 = self.luminance();
        let l2 = other.luminance();
        let (hi, lo) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    }

    /// Parse `#hex`, `oklch(...)`, `oklab(...)`, `srgb(...)`, `color(display-p3 ...)`,
    /// `rgb(...)`/`rgba(...)`, `hsl(...)`/`hsla(...)`, or named colors.
    pub fn parse(raw: &str) -> Option<Self> {
        let s = raw.trim().trim_matches('"').trim_matches('\'').trim();
        let lower = s.to_ascii_lowercase();
        if let Some(named) = named_color(&lower) {
            return Some(named);
        }
        if let Some(hex) = lower.strip_prefix('#') {
            return parse_hex(hex);
        }
        if let Some(inner) = strip_fn(&lower, "oklch") {
            return parse_oklch(inner);
        }
        if let Some(inner) = strip_fn(&lower, "oklab") {
            return parse_oklab(inner);
        }
        if let Some(inner) = strip_fn(&lower, "srgb") {
            return parse_srgb(inner);
        }
        if let Some(inner) = strip_fn(&lower, "color") {
            if let Some(rest) = inner.trim().strip_prefix("display-p3") {
                return parse_display_p3(rest);
            }
            if let Some(rest) = inner.trim().strip_prefix("srgb") {
                return parse_srgb(rest);
            }
        }
        if let Some(inner) = strip_fn(&lower, "rgba").or_else(|| strip_fn(&lower, "rgb")) {
            return parse_rgb(inner);
        }
        if let Some(inner) = strip_fn(&lower, "hsla").or_else(|| strip_fn(&lower, "hsl")) {
            return parse_hsl(inner);
        }
        None
    }
}

fn strip_fn<'a>(s: &'a str, name: &str) -> Option<&'a str> {
    let rest = s.strip_prefix(name)?.trim_start();
    let rest = rest.strip_prefix('(')?;
    rest.strip_suffix(')')
}

fn split_color_args(inner: &str) -> (Vec<&str>, Option<&str>) {
    let (main, alpha) = if let Some((a, b)) = inner.split_once('/') {
        (a, Some(b.trim()))
    } else {
        (inner, None)
    };
    let parts: Vec<&str> = main
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|t| !t.is_empty())
        .collect();
    if alpha.is_none() && parts.len() == 4 {
        (parts[..3].to_vec(), Some(parts[3]))
    } else {
        (parts, alpha)
    }
}

fn parse_alpha(s: Option<&str>) -> Option<f32> {
    match s {
        None => Some(1.0),
        Some(t) => {
            if let Some(p) = t.strip_suffix('%') {
                Some((p.parse::<f32>().ok()? / 100.0).clamp(0.0, 1.0))
            } else {
                Some(t.parse::<f32>().ok()?.clamp(0.0, 1.0))
            }
        }
    }
}

fn parse_unit_or_pct(s: &str, pct_scale: f32) -> Option<f32> {
    if let Some(p) = s.strip_suffix('%') {
        Some((p.parse::<f32>().ok()? / 100.0) * pct_scale)
    } else {
        s.parse::<f32>().ok()
    }
}

fn parse_angle_deg(s: &str) -> Option<f32> {
    if let Some(v) = s.strip_suffix("deg") {
        v.parse::<f32>().ok()
    } else if let Some(v) = s.strip_suffix("rad") {
        Some(v.parse::<f32>().ok()?.to_degrees())
    } else if let Some(v) = s.strip_suffix("turn") {
        Some(v.parse::<f32>().ok()? * 360.0)
    } else {
        s.parse::<f32>().ok()
    }
}

fn linear_to_srgb(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.0031308 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

fn oklab_to_color(l_ok: f32, a_ok: f32, b_ok: f32, alpha: f32) -> Color {
    let (l_k, a_k, b_k) = (l_ok as f64, a_ok as f64, b_ok as f64);
    let l_ = l_k + 0.3963377774 * a_k + 0.2158037573 * b_k;
    let m_ = l_k - 0.1055613458 * a_k - 0.0638541728 * b_k;
    let s_ = l_k - 0.0894841775 * a_k - 1.2914855480 * b_k;

    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;

    let r_lin = 4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s;
    let g_lin = -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s;
    let b_lin = -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s;

    Color::rgba(
        linear_to_srgb(r_lin as f32),
        linear_to_srgb(g_lin as f32),
        linear_to_srgb(b_lin as f32),
        alpha,
    )
}

fn parse_oklch(inner: &str) -> Option<Color> {
    let (parts, a_str) = split_color_args(inner);
    if parts.len() != 3 {
        return None;
    }
    let l = parse_unit_or_pct(parts[0], 1.0)?;
    let c = parse_unit_or_pct(parts[1], 0.4)?;
    let h_deg = parse_angle_deg(parts[2])?;
    let a = parse_alpha(a_str)?;
    let h = h_deg.to_radians();
    Some(oklab_to_color(l, c * h.cos(), c * h.sin(), a))
}

fn parse_oklab(inner: &str) -> Option<Color> {
    let (parts, a_str) = split_color_args(inner);
    if parts.len() != 3 {
        return None;
    }
    let l = parse_unit_or_pct(parts[0], 1.0)?;
    let a_ok = parse_unit_or_pct(parts[1], 0.4)?;
    let b_ok = parse_unit_or_pct(parts[2], 0.4)?;
    let alpha = parse_alpha(a_str)?;
    Some(oklab_to_color(l, a_ok, b_ok, alpha))
}

fn parse_srgb(inner: &str) -> Option<Color> {
    let (parts, a_str) = split_color_args(inner);
    if parts.len() != 3 {
        return None;
    }
    let r = parse_unit_or_pct(parts[0], 1.0)?.clamp(0.0, 1.0);
    let g = parse_unit_or_pct(parts[1], 1.0)?.clamp(0.0, 1.0);
    let b = parse_unit_or_pct(parts[2], 1.0)?.clamp(0.0, 1.0);
    let a = parse_alpha(a_str)?;
    Some(Color::rgba(r, g, b, a))
}

fn parse_display_p3(inner: &str) -> Option<Color> {
    let (parts, a_str) = split_color_args(inner);
    if parts.len() != 3 {
        return None;
    }
    let pr = parse_unit_or_pct(parts[0], 1.0)?;
    let pg = parse_unit_or_pct(parts[1], 1.0)?;
    let pb = parse_unit_or_pct(parts[2], 1.0)?;
    let a = parse_alpha(a_str)?;
    fn srgb_to_lin(c: f32) -> f32 {
        if c.abs() <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }
    let (lr, lg, lb) = (srgb_to_lin(pr), srgb_to_lin(pg), srgb_to_lin(pb));
    let sr = 1.2249401 * lr - 0.2249404 * lg;
    let sg = -0.0420569 * lr + 1.0420571 * lg;
    let sb = -0.0196376 * lr - 0.0786361 * lg + 1.0982735 * lb;
    Some(Color::rgba(
        linear_to_srgb(sr),
        linear_to_srgb(sg),
        linear_to_srgb(sb),
        a,
    ))
}

fn parse_rgb(inner: &str) -> Option<Color> {
    let (parts, a_str) = split_color_args(inner);
    if parts.len() != 3 {
        return None;
    }
    let ch = |t: &str| -> Option<f32> {
        if let Some(p) = t.strip_suffix('%') {
            Some((p.parse::<f32>().ok()? / 100.0).clamp(0.0, 1.0))
        } else {
            Some((t.parse::<f32>().ok()? / 255.0).clamp(0.0, 1.0))
        }
    };
    let a = parse_alpha(a_str)?;
    Some(Color::rgba(ch(parts[0])?, ch(parts[1])?, ch(parts[2])?, a))
}

fn parse_hsl(inner: &str) -> Option<Color> {
    let (parts, a_str) = split_color_args(inner);
    if parts.len() != 3 {
        return None;
    }
    let h = parse_angle_deg(parts[0])?.rem_euclid(360.0) / 360.0;
    let s = parse_unit_or_pct(parts[1], 1.0)?.clamp(0.0, 1.0);
    let l = parse_unit_or_pct(parts[2], 1.0)?.clamp(0.0, 1.0);
    let a = parse_alpha(a_str)?;
    let (r, g, b) = if s == 0.0 {
        (l, l, l)
    } else {
        fn hue2rgb(p: f32, q: f32, mut t: f32) -> f32 {
            if t < 0.0 {
                t += 1.0;
            }
            if t > 1.0 {
                t -= 1.0;
            }
            if t < 1.0 / 6.0 {
                return p + (q - p) * 6.0 * t;
            }
            if t < 0.5 {
                return q;
            }
            if t < 2.0 / 3.0 {
                return p + (q - p) * (2.0 / 3.0 - t) * 6.0;
            }
            p
        }
        let q = if l < 0.5 {
            l * (1.0 + s)
        } else {
            l + s - l * s
        };
        let p = 2.0 * l - q;
        (
            hue2rgb(p, q, h + 1.0 / 3.0),
            hue2rgb(p, q, h),
            hue2rgb(p, q, h - 1.0 / 3.0),
        )
    };
    Some(Color::rgba(r, g, b, a))
}

fn parse_hex(hex: &str) -> Option<Color> {
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    let nib = |i: usize| {
        let d = u8::from_str_radix(&hex[i..i + 1], 16).ok()?;
        Some(d * 17)
    };
    let (r, g, b, a) = match hex.len() {
        3 => (nib(0)?, nib(1)?, nib(2)?, 255),
        4 => (nib(0)?, nib(1)?, nib(2)?, nib(3)?),
        6 => (byte(0)?, byte(2)?, byte(4)?, 255),
        8 => (byte(0)?, byte(2)?, byte(4)?, byte(6)?),
        _ => return None,
    };
    Some(Color::rgba(
        r as f32 / 255.0,
        g as f32 / 255.0,
        b as f32 / 255.0,
        a as f32 / 255.0,
    ))
}

fn named_color(s: &str) -> Option<Color> {
    Some(match s {
        "transparent" => Color::TRANSPARENT,
        "black" => Color::BLACK,
        "white" => Color::WHITE,
        "red" => Color::rgba(0.937, 0.267, 0.267, 1.0),
        "green" | "emerald" => Color::rgba(0.063, 0.725, 0.506, 1.0),
        "blue" | "accent" => Color::rgba(0.145, 0.388, 0.922, 1.0),
        "gray" | "grey" => Color::rgba(0.58, 0.64, 0.72, 1.0),
        "slate" => Color::rgba(0.20, 0.25, 0.33, 1.0),
        "amber" => Color::rgba(0.96, 0.62, 0.04, 1.0),
        "indigo" => Color::rgba(0.39, 0.40, 0.95, 1.0),
        _ => return None,
    })
}

/// Device-independent paint primitives forming the BetterScript display list.
#[derive(Debug, Clone, PartialEq)]
pub enum PaintOp {
    FillRect {
        rect: Rect,
        color: Color,
    },
    StrokeRect {
        rect: Rect,
        color: Color,
        width: f32,
    },
    FillRoundedRect {
        rect: Rect,
        radius: f32,
        color: Color,
    },
    StrokeRoundedRect {
        rect: Rect,
        radius: f32,
        color: Color,
        width: f32,
    },
    BoxShadow {
        rect: Rect,
        radius: f32,
        offset_x: f32,
        offset_y: f32,
        blur: f32,
        color: Color,
    },
    Text {
        x: f32,
        y: f32,
        text: String,
        color: Color,
        size: f32,
    },
    PushClip(Rect),
    PopClip,
}

/// Generate a painter's-order display list from a laid-out scene tree.
pub fn display_list(nodes: &[LayoutNode]) -> Vec<PaintOp> {
    let mut ops = Vec::new();
    for n in nodes {
        paint_node(n, &mut ops, Color::rgba(0.92, 0.94, 0.97, 1.0));
    }
    ops
}

fn style_of<'a>(node: &'a LayoutNode, key: &str) -> Option<&'a str> {
    node.style
        .iter()
        .rev()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

fn paint_node(node: &LayoutNode, ops: &mut Vec<PaintOp>, inherited_fg: Color) {
    let radius = style_of(node, "radius")
        .or_else(|| style_of(node, "border-radius"))
        .and_then(parse_px)
        .unwrap_or_else(|| if node.tag == "button" { 6.0 } else { 0.0 });

    if let Some(sh) = style_of(node, "shadow") {
        let shadow_color = Color::parse(sh).unwrap_or(Color::rgba(0.0, 0.0, 0.0, 0.28));
        if shadow_color.a > 0.0 {
            ops.push(PaintOp::BoxShadow {
                rect: node.rect,
                radius,
                offset_x: 0.0,
                offset_y: 4.0,
                blur: 8.0,
                color: shadow_color,
            });
        }
    }

    let bg = style_of(node, "bg")
        .or_else(|| style_of(node, "background"))
        .and_then(Color::parse)
        .or_else(|| default_bg_for_tag(&node.tag, &node.classes));

    if let Some(color) = bg {
        if color.a > 0.0 {
            if radius > 0.5 {
                ops.push(PaintOp::FillRoundedRect {
                    rect: node.rect,
                    radius,
                    color,
                });
            } else {
                ops.push(PaintOp::FillRect {
                    rect: node.rect,
                    color,
                });
            }
        }
    }

    if let Some(border_val) = style_of(node, "border") {
        let mut width = 1.0f32;
        let mut bcolor = Color::rgba(0.35, 0.42, 0.55, 1.0);
        for tok in border_val.split_whitespace() {
            if let Some(px) = parse_px(tok) {
                width = px;
            } else if let Some(c) = Color::parse(tok) {
                bcolor = c;
            }
        }
        if radius > 0.5 {
            ops.push(PaintOp::StrokeRoundedRect {
                rect: node.rect,
                radius,
                color: bcolor,
                width,
            });
        } else {
            ops.push(PaintOp::StrokeRect {
                rect: node.rect,
                color: bcolor,
                width,
            });
        }
    } else if matches!(
        node.tag.as_str(),
        "button" | "input" | "card" | "box" | "header" | "main"
    ) {
        let c = Color::rgba(0.28, 0.34, 0.46, 0.55);
        if radius > 0.5 {
            ops.push(PaintOp::StrokeRoundedRect {
                rect: node.rect,
                radius,
                color: c,
                width: 1.0,
            });
        } else {
            ops.push(PaintOp::StrokeRect {
                rect: node.rect,
                color: c,
                width: 1.0,
            });
        }
    }

    let fg = style_of(node, "color")
        .and_then(Color::parse)
        .unwrap_or(inherited_fg);
    let font_size = style_of(node, "font-size")
        .or_else(|| style_of(node, "font_size"))
        .and_then(parse_px)
        .unwrap_or(match node.tag.as_str() {
            "h1" => 24.0,
            "h2" => 19.0,
            "h3" => 16.0,
            _ => 14.0,
        });

    if let Some(txt) = &node.text {
        let pad = style_of(node, "padding").and_then(parse_px).unwrap_or(6.0);
        ops.push(PaintOp::Text {
            x: node.rect.x + pad,
            y: node.rect.y + pad,
            text: txt.clone(),
            color: fg,
            size: font_size,
        });
    }

    if node.kind == NodeKind::Graphic {
        if let Some(c) = bg {
            let _ = c;
        } else {
            ops.push(PaintOp::FillRect {
                rect: node.rect,
                color: Color::rgba(0.22, 0.32, 0.48, 0.8),
            });
        }
    }

    let clipped = style_of(node, "overflow").is_some_and(|v| v == "hidden");
    if clipped {
        ops.push(PaintOp::PushClip(node.rect));
    }
    for ch in &node.children {
        paint_node(ch, ops, fg);
    }
    if clipped {
        ops.push(PaintOp::PopClip);
    }
}

fn default_bg_for_tag(tag: &str, classes: &[String]) -> Option<Color> {
    if classes.iter().any(|c| c == "primary") {
        return Some(Color::rgba(0.145, 0.388, 0.922, 1.0));
    }
    match tag {
        "button" => Some(Color::rgba(0.18, 0.25, 0.38, 1.0)),
        "header" | "toolbar" => Some(Color::rgba(0.09, 0.12, 0.19, 1.0)),
        "main" | "component" | "studio" => Some(Color::rgba(0.06, 0.08, 0.13, 1.0)),
        "card" | "panel" | "box" => Some(Color::rgba(0.11, 0.15, 0.22, 1.0)),
        _ => None,
    }
}
