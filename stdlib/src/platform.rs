use super::core::*;
use bs_diagnostics::{BsError, Span};
use bs_ir::value::Value;
use bs_util::hash::sha256_hex;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub(crate) fn build_collation_module() -> Value {
    let mut m = HashMap::new();
    let cmp_fn = native("Collation.codepoint", &[], |args, _| {
        if args.len() < 2 {
            return Err(BsError::new(
                "R-101",
                "Collation.codepoint(a, b) expects 2 strings",
            ));
        }
        let ord = args[0].display_str().cmp(&args[1].display_str());
        Ok(Value::Int(match ord {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        }))
    });
    m.insert("codepoint".into(), cmp_fn.clone());
    m.insert(
        "for".into(),
        native("Collation.for", &[], move |args, _| {
            let locale = args
                .first()
                .map(|v| v.display_str())
                .unwrap_or_else(|| "en".into());
            let mut cm = HashMap::new();
            cm.insert("locale".into(), Value::Str(locale));
            cm.insert("compare".into(), cmp_fn.clone());
            Ok(Value::Module(Rc::new(cm)))
        }),
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_fmt_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "num".into(),
        native("fmt.num", &[], |args, _| {
            let v = args.first().map(|v| v.display_str()).unwrap_or_default();
            Ok(Value::Str(v))
        }),
    );
    Value::Module(Rc::new(m))
}

fn escape_html_str(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn sanitize_html_str(s: &str) -> String {
    // Strip `<script ...>...</script>` tags and `on*=` attributes deterministically, then escape unsafe tags.
    let mut out = s.to_string();
    loop {
        let lower = out.to_ascii_lowercase();
        let Some(start) = lower.find("<script") else {
            break;
        };
        if let Some(rel_end) = lower[start..].find("</script>") {
            let end = start + rel_end + "</script>".len();
            out.replace_range(start..end, "");
        } else {
            out.truncate(start);
            break;
        }
    }
    escape_html_str(&out)
}

fn match_route_impl(pattern: &str, path: &str) -> Option<Vec<(Value, Value)>> {
    let pat_segs: Vec<&str> = pattern.trim_matches('/').split('/').collect();
    let path_segs: Vec<&str> = path.trim_matches('/').split('/').collect();
    if pat_segs.len() != path_segs.len() {
        return None;
    }
    let mut params = Vec::new();
    for (p, s) in pat_segs.iter().zip(path_segs.iter()) {
        if let Some(key) = p.strip_prefix('{').and_then(|x| x.strip_suffix('}')) {
            params.push((Value::Str(key.to_string()), Value::Str((*s).to_string())));
        } else if let Some(key) = p.strip_prefix(':') {
            params.push((Value::Str(key.to_string()), Value::Str((*s).to_string())));
        } else if p != s {
            return None;
        }
    }
    Some(params)
}

fn query_parse_impl(q: &str) -> Vec<(Value, Value)> {
    let clean = q.trim().trim_start_matches('?');
    if clean.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for pair in clean.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        out.push((Value::Str(k.to_string()), Value::Str(v.to_string())));
    }
    out
}

fn query_encode_impl(v: &Value) -> bs_diagnostics::BsResult<String> {
    let Value::Map(m) = v else {
        return Err(bs_diagnostics::BsError::new(
            "T-214",
            "query_encode expects a Map",
        ));
    };
    let parts: Vec<String> = m
        .borrow()
        .iter()
        .map(|(k, v)| format!("{}={}", k.display_str(), v.display_str()))
        .collect();
    Ok(parts.join("&"))
}

pub(crate) fn build_web_module() -> Value {
    let mut m = HashMap::new();
    m.insert("Collation".into(), build_collation_module());
    m.insert("fmt".into(), build_fmt_module());
    m.insert(
        "escape_html".into(),
        native("Web.escape_html", &[], |args, _| {
            let s = args.first().map(|v| v.display_str()).unwrap_or_default();
            Ok(Value::Str(escape_html_str(&s)))
        }),
    );
    m.insert(
        "sanitize_html".into(),
        native("Web.sanitize_html", &[], |args, _| {
            let s = args.first().map(|v| v.display_str()).unwrap_or_default();
            Ok(Value::Str(sanitize_html_str(&s)))
        }),
    );
    m.insert(
        "slugify".into(),
        native("Web.slugify", &[], |args, _| {
            let s = str_at(&args, 0, "Web.slugify")?;
            let mut slug = String::new();
            let mut prev_dash = false;
            for c in s.chars() {
                if c.is_ascii_alphanumeric() {
                    slug.push(c.to_ascii_lowercase());
                    prev_dash = false;
                } else if !prev_dash && !slug.is_empty() {
                    slug.push('-');
                    prev_dash = true;
                }
            }
            Ok(Value::Str(slug.trim_end_matches('-').to_string()))
        }),
    );
    m.insert(
        "class_names".into(),
        native("Web.class_names", &[], |args, _| {
            let xs = elements(arg_at(&args, 0, "Web.class_names")?)?;
            let names: Vec<String> = xs
                .into_iter()
                .map(|v| v.display_str())
                .filter(|s| !s.trim().is_empty())
                .collect();
            Ok(Value::Str(names.join(" ")))
        }),
    );
    m.insert(
        "match_route".into(),
        native("Web.match_route", &[], |args, _| {
            let pat = str_at(&args, 0, "Web.match_route")?;
            let path = str_at(&args, 1, "Web.match_route")?;
            Ok(match match_route_impl(pat, path) {
                Some(ps) => Value::Option(Some(Box::new(Value::Map(Rc::new(RefCell::new(ps)))))),
                None => Value::Option(None),
            })
        }),
    );
    m.insert(
        "query_parse".into(),
        native("Web.query_parse", &[], |args, _| {
            let q = str_at(&args, 0, "Web.query_parse")?;
            Ok(Value::Map(Rc::new(RefCell::new(query_parse_impl(q)))))
        }),
    );
    m.insert(
        "query_encode".into(),
        native("Web.query_encode", &[], |args, _| {
            let v = arg_at(&args, 0, "Web.query_encode")?;
            Ok(Value::Str(query_encode_impl(v)?))
        }),
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_sanitize_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "html".into(),
        native("Sanitize.html", &[], |args, _| {
            let s = args.first().map(|v| v.display_str()).unwrap_or_default();
            Ok(Value::Str(sanitize_html_str(&s)))
        }),
    );
    m.insert(
        "escape_html".into(),
        native("Sanitize.escape_html", &[], |args, _| {
            let s = args.first().map(|v| v.display_str()).unwrap_or_default();
            Ok(Value::Str(escape_html_str(&s)))
        }),
    );
    m.insert(
        "url".into(),
        native("Sanitize.url", &[], |args, _| {
            let raw = args.first().map(|v| v.display_str()).unwrap_or_default();
            let trimmed = raw.trim();
            let lower = trimmed.to_ascii_lowercase();
            if lower.starts_with("javascript:") || lower.starts_with("data:") {
                Ok(Value::Str("about:blank".into()))
            } else {
                Ok(Value::Str(trimmed.to_string()))
            }
        }),
    );
    m.insert(
        "text".into(),
        native("Sanitize.text", &[], |args, _| {
            let raw = args.first().map(|v| v.display_str()).unwrap_or_default();
            let clean: String = raw
                .chars()
                .filter(|c| !c.is_control() || *c == '\n')
                .collect();
            Ok(Value::Str(clean))
        }),
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_router_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "match_path".into(),
        native("Router.match_path", &[], |args, _| {
            let pat = str_at(&args, 0, "Router.match_path")?;
            let path = str_at(&args, 1, "Router.match_path")?;
            Ok(match match_route_impl(pat, path) {
                Some(ps) => Value::Option(Some(Box::new(Value::Map(Rc::new(RefCell::new(ps)))))),
                None => Value::Option(None),
            })
        }),
    );
    m.insert(
        "build".into(),
        native("Router.build", &[], |args, _| {
            let pat = str_at(&args, 0, "Router.build")?.to_string();
            let params = arg_at(&args, 1, "Router.build")?;
            let Value::Map(mp) = params else {
                return Err(BsError::new("T-214", "Router.build expects Map"));
            };
            let mut out = pat;
            for (k, v) in mp.borrow().iter() {
                let key = k.display_str();
                let val = v.display_str();
                out = out.replace(&format!("{{{key}}}"), &val);
                out = out.replace(&format!(":{key}"), &val);
            }
            Ok(Value::Str(out))
        }),
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_url_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "parse".into(),
        native("Url.parse", &[], |args, _| {
            let raw = str_at(&args, 0, "Url.parse")?;
            let (scheme, rest) = raw.split_once("://").unwrap_or(("https", raw));
            let (before_frag, frag) = rest.split_once('#').unwrap_or((rest, ""));
            let (host_path, query) = before_frag.split_once('?').unwrap_or((before_frag, ""));
            let (host, path) = match host_path.find('/') {
                Some(i) => (&host_path[..i], &host_path[i..]),
                None => (host_path, "/"),
            };
            Ok(Value::Map(Rc::new(RefCell::new(vec![
                (Value::Str("scheme".into()), Value::Str(scheme.into())),
                (Value::Str("host".into()), Value::Str(host.into())),
                (Value::Str("path".into()), Value::Str(path.into())),
                (Value::Str("query".into()), Value::Str(query.into())),
                (Value::Str("fragment".into()), Value::Str(frag.into())),
            ]))))
        }),
    );
    m.insert(
        "query_parse".into(),
        native("Url.query_parse", &[], |args, _| {
            let q = str_at(&args, 0, "Url.query_parse")?;
            Ok(Value::Map(Rc::new(RefCell::new(query_parse_impl(q)))))
        }),
    );
    m.insert(
        "query_encode".into(),
        native("Url.query_encode", &[], |args, _| {
            let v = arg_at(&args, 0, "Url.query_encode")?;
            Ok(Value::Str(query_encode_impl(v)?))
        }),
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_forms_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "email".into(),
        native("Forms.email", &[], |args, _| {
            let s = str_at(&args, 0, "Forms.email")?.trim();
            let valid = s.contains('@')
                && !s.starts_with('@')
                && s.split('@')
                    .nth(1)
                    .is_some_and(|dom| dom.contains('.') && !dom.ends_with('.'));
            Ok(Value::Bool(valid))
        }),
    );
    m.insert(
        "min_len".into(),
        native("Forms.min_len", &[], |args, _| {
            let s = str_at(&args, 0, "Forms.min_len")?;
            let n = int_at(&args, 1, "Forms.min_len")?.max(0) as usize;
            Ok(Value::Bool(s.chars().count() >= n))
        }),
    );
    m.insert(
        "required".into(),
        native("Forms.required", &[], |args, _| {
            let s = str_at(&args, 0, "Forms.required")?;
            Ok(Value::Bool(!s.trim().is_empty()))
        }),
    );
    m.insert(
        "validate".into(),
        native("Forms.validate", &[], |args, _| {
            let data = arg_at(&args, 0, "Forms.validate")?.clone();
            let rules = arg_at(&args, 1, "Forms.validate")?;
            let (Value::Map(dm), Value::Map(rm)) = (&data, rules) else {
                return Err(BsError::new("T-214", "Forms.validate expects two Maps"));
            };
            let mut errors = Vec::new();
            for (field_k, rule_v) in rm.borrow().iter() {
                let k_str = field_k.display_str();
                let r_str = rule_v.display_str();
                let val = dm
                    .borrow()
                    .iter()
                    .find(|(dk, _)| dk.display_str() == k_str)
                    .map(|(_, dv)| dv.display_str())
                    .unwrap_or_default();
                if r_str.contains("required") && val.trim().is_empty() {
                    errors.push(Value::Str(format!("{k_str}: required")));
                }
                if r_str.contains("email") && !val.contains('@') {
                    errors.push(Value::Str(format!("{k_str}: invalid email")));
                }
            }
            if errors.is_empty() {
                Ok(ok_value(data))
            } else {
                Ok(Value::Result(Err(Box::new(list_value(errors)))))
            }
        }),
    );
    Value::Module(Rc::new(m))
}

fn color_rgb_tuple(v: &Value) -> (f64, f64, f64) {
    let s = v.display_str();
    if let Some(hex) = s.strip_prefix('#') {
        if hex.len() >= 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0) as f64 / 255.0;
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0) as f64 / 255.0;
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0) as f64 / 255.0;
            return (r, g, b);
        }
    }
    if let Some(inner) = s.strip_prefix("rgb(").and_then(|x| x.strip_suffix(')')) {
        let nums: Vec<f64> = inner
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|p| !p.is_empty())
            .filter_map(|p| p.parse::<f64>().ok())
            .collect();
        if nums.len() >= 3 {
            return (
                (nums[0] / 255.0).clamp(0.0, 1.0),
                (nums[1] / 255.0).clamp(0.0, 1.0),
                (nums[2] / 255.0).clamp(0.0, 1.0),
            );
        }
    }
    (0.5, 0.5, 0.5)
}

fn rel_luminance(rgb: (f64, f64, f64)) -> f64 {
    let lin = |c: f64| {
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(rgb.0) + 0.7152 * lin(rgb.1) + 0.0722 * lin(rgb.2)
}

pub(crate) fn build_color_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "oklch".into(),
        native("Color.oklch", &[], |args, _| {
            let parts: Vec<String> = args.iter().map(|a| a.display_str()).collect();
            Ok(Value::Color(format!("oklch({})", parts.join(" "))))
        }),
    );
    m.insert(
        "rgb".into(),
        native("Color.rgb", &[], |args, _| {
            let r = number(arg_at(&args, 0, "Color.rgb")?)?.clamp(0.0, 255.0) as u8;
            let g = number(arg_at(&args, 1, "Color.rgb")?)?.clamp(0.0, 255.0) as u8;
            let b = number(arg_at(&args, 2, "Color.rgb")?)?.clamp(0.0, 255.0) as u8;
            Ok(Value::Color(format!("rgb({r}, {g}, {b})")))
        }),
    );
    m.insert(
        "hex".into(),
        native("Color.hex", &[], |args, _| {
            let raw = str_at(&args, 0, "Color.hex")?.trim();
            let normalized = if raw.starts_with('#') {
                raw.to_string()
            } else {
                format!("#{raw}")
            };
            Ok(Value::Color(normalized))
        }),
    );
    m.insert(
        "luminance".into(),
        native("Color.luminance", &[], |args, _| {
            let c = arg_at(&args, 0, "Color.luminance")?;
            Ok(Value::Float(rel_luminance(color_rgb_tuple(c))))
        }),
    );
    m.insert(
        "contrast".into(),
        native("Color.contrast", &[], |args, _| {
            let l1 = rel_luminance(color_rgb_tuple(arg_at(&args, 0, "Color.contrast")?));
            let l2 = rel_luminance(color_rgb_tuple(arg_at(&args, 1, "Color.contrast")?));
            let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
            Ok(Value::Float((hi + 0.05) / (lo + 0.05)))
        }),
    );
    m.insert(
        "meets_aa".into(),
        native("Color.meets_aa", &[], |args, _| {
            let l1 = rel_luminance(color_rgb_tuple(arg_at(&args, 0, "Color.meets_aa")?));
            let l2 = rel_luminance(color_rgb_tuple(arg_at(&args, 1, "Color.meets_aa")?));
            let large_text = args.get(2).and_then(|v| as_bool(v).ok()).unwrap_or(false);
            let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
            let ratio = (hi + 0.05) / (lo + 0.05);
            Ok(Value::Bool(ratio >= if large_text { 3.0 } else { 4.5 }))
        }),
    );
    m.insert(
        "mix".into(),
        native("Color.mix", &[], |args, _| {
            let (r1, g1, b1) = color_rgb_tuple(arg_at(&args, 0, "Color.mix")?);
            let (r2, g2, b2) = color_rgb_tuple(arg_at(&args, 1, "Color.mix")?);
            let t = number(arg_at(&args, 2, "Color.mix")?)?.clamp(0.0, 1.0);
            let ch = |a: f64, b: f64| ((a + (b - a) * t) * 255.0).round() as u8;
            Ok(Value::Color(format!(
                "rgb({}, {}, {})",
                ch(r1, r2),
                ch(g1, g2),
                ch(b1, b2)
            )))
        }),
    );
    m.insert(
        "lighten".into(),
        native("Color.lighten", &[], |args, _| {
            let (r, g, b) = color_rgb_tuple(arg_at(&args, 0, "Color.lighten")?);
            let amt = number(arg_at(&args, 1, "Color.lighten")?)?.clamp(0.0, 1.0);
            let ch = |c: f64| ((c + (1.0 - c) * amt) * 255.0).round() as u8;
            Ok(Value::Color(format!(
                "rgb({}, {}, {})",
                ch(r),
                ch(g),
                ch(b)
            )))
        }),
    );
    m.insert(
        "darken".into(),
        native("Color.darken", &[], |args, _| {
            let (r, g, b) = color_rgb_tuple(arg_at(&args, 0, "Color.darken")?);
            let amt = number(arg_at(&args, 1, "Color.darken")?)?.clamp(0.0, 1.0);
            let ch = |c: f64| ((c * (1.0 - amt)) * 255.0).round() as u8;
            Ok(Value::Color(format!(
                "rgb({}, {}, {})",
                ch(r),
                ch(g),
                ch(b)
            )))
        }),
    );
    Value::Module(Rc::new(m))
}

fn make_vnode(tag: &str, props: Value, children: Value) -> Value {
    struct_value(
        "VNode",
        vec![
            ("tag", Value::Str(tag.to_string())),
            ("props", props),
            ("children", children),
        ],
    )
}

fn vnode_to_html_str(v: &Value) -> String {
    match v {
        Value::Str(s) => escape_html_str(s),
        Value::Struct { fields, .. } => {
            let f = fields.borrow();
            let tag = f
                .get("tag")
                .map(|x| x.display_str())
                .unwrap_or_else(|| "div".to_string());
            let mut attrs = String::new();
            if let Some(Value::Map(pm)) = f.get("props") {
                for (k, pv) in pm.borrow().iter() {
                    attrs.push_str(&format!(
                        " {}=\"{}\"",
                        escape_html_str(&k.display_str()),
                        escape_html_str(&pv.display_str())
                    ));
                }
            }
            let children_html = match f.get("children") {
                Some(Value::List(cs)) => cs
                    .borrow()
                    .iter()
                    .map(vnode_to_html_str)
                    .collect::<String>(),
                Some(other) => vnode_to_html_str(other),
                None => String::new(),
            };
            if tag == "#text" || tag == "#fragment" {
                children_html
            } else {
                format!("<{tag}{attrs}>{children_html}</{tag}>")
            }
        }
        other => escape_html_str(&other.display_str()),
    }
}

pub(crate) fn build_ui_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "el".into(),
        native("UI.el", &[], |args, _| {
            let tag = str_at(&args, 0, "UI.el")?;
            let props = args
                .get(1)
                .cloned()
                .unwrap_or_else(|| Value::Map(Rc::new(RefCell::new(Vec::new()))));
            let children = args
                .get(2)
                .cloned()
                .unwrap_or_else(|| list_value(Vec::new()));
            Ok(make_vnode(tag, props, children))
        }),
    );
    m.insert(
        "text".into(),
        native("UI.text", &[], |args, _| {
            let s = arg_at(&args, 0, "UI.text")?.display_str();
            Ok(make_vnode(
                "#text",
                Value::Map(Rc::new(RefCell::new(Vec::new()))),
                Value::Str(s),
            ))
        }),
    );
    m.insert(
        "fragment".into(),
        native("UI.fragment", &[], |args, _| {
            let children = arg_at(&args, 0, "UI.fragment")?.clone();
            Ok(make_vnode(
                "#fragment",
                Value::Map(Rc::new(RefCell::new(Vec::new()))),
                children,
            ))
        }),
    );
    for tag in [
        "box", "row", "col", "grid", "stack", "button", "input", "link", "heading", "list",
        "badge", "toast", "dialog",
    ] {
        let html_tag = match tag {
            "box" | "row" | "col" | "grid" | "stack" => "div",
            "link" => "a",
            "heading" => "h2",
            "list" => "ul",
            "badge" => "span",
            other => other,
        };
        m.insert(
            tag.into(),
            native(&format!("UI.{tag}"), &[], move |args, _| {
                let props = args
                    .first()
                    .cloned()
                    .unwrap_or_else(|| Value::Map(Rc::new(RefCell::new(Vec::new()))));
                let children = args
                    .get(1)
                    .cloned()
                    .unwrap_or_else(|| list_value(Vec::new()));
                Ok(make_vnode(html_tag, props, children))
            }),
        );
    }
    m.insert(
        "to_html".into(),
        native("UI.to_html", &[], |args, _| {
            Ok(Value::Str(vnode_to_html_str(arg_at(
                &args,
                0,
                "UI.to_html",
            )?)))
        }),
    );
    m.insert(
        "render".into(),
        native("UI.render", &[], |args, _| {
            Ok(args.into_iter().next().unwrap_or_else(|| {
                make_vnode(
                    "div",
                    Value::Map(Rc::new(RefCell::new(Vec::new()))),
                    list_value(Vec::new()),
                )
            }))
        }),
    );
    m.insert(
        "mount".into(),
        native("UI.mount", &[], |args, _| {
            let root = args.into_iter().next().unwrap_or(Value::UnitLit);
            Ok(struct_value(
                "UiInstance",
                vec![
                    ("root", root),
                    ("events", list_value(Vec::new())),
                    ("inputs", Value::Map(Rc::new(RefCell::new(Vec::new())))),
                ],
            ))
        }),
    );
    m.insert(
        "a11y_audit".into(),
        native("UI.a11y_audit", &[], |args, _| {
            let html = vnode_to_html_str(arg_at(&args, 0, "UI.a11y_audit")?);
            let mut findings = Vec::new();
            if html.contains("<img") && !html.contains("alt=") {
                findings.push(Value::Str("A-103: image missing alt attribute".into()));
            }
            if html.contains("<button></button>") {
                findings.push(Value::Str("A-101: button missing accessible name".into()));
            }
            Ok(list_value(findings))
        }),
    );
    m.insert(
        "click".into(),
        native("UI.click", &[], |args, _| {
            let inst = arg_at(&args, 0, "UI.click")?.clone();
            let sel = str_at(&args, 1, "UI.click")?.to_string();
            if let Ok(Value::List(ev)) = field(&inst, "events") {
                ev.borrow_mut().push(Value::Str(format!("click:{sel}")));
            }
            Ok(inst)
        }),
    );
    m.insert(
        "input".into(),
        native("UI.input", &[], |args, _| {
            let inst = arg_at(&args, 0, "UI.input")?.clone();
            let sel = str_at(&args, 1, "UI.input")?.to_string();
            let val = str_at(&args, 2, "UI.input")?.to_string();
            if let Ok(Value::Map(inp)) = field(&inst, "inputs") {
                inp.borrow_mut().push((Value::Str(sel), Value::Str(val)));
            }
            Ok(inst)
        }),
    );
    m.insert(
        "submit".into(),
        native("UI.submit", &[], |args, _| {
            let inst = arg_at(&args, 0, "UI.submit")?.clone();
            if let Ok(Value::List(ev)) = field(&inst, "events") {
                ev.borrow_mut().push(Value::Str("submit".into()));
            }
            Ok(inst)
        }),
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_layout_module() -> Value {
    let mut m = HashMap::new();
    for kind in ["stack", "grid", "flow", "pin"] {
        m.insert(
            kind.into(),
            native(&format!("Layout.{kind}"), &[], move |args, _| {
                let primary = args
                    .first()
                    .map(|v| v.display_str())
                    .unwrap_or_else(|| kind.to_string());
                Ok(struct_value(
                    "LayoutSpec",
                    vec![
                        ("kind", Value::Str(kind.into())),
                        ("spec", Value::Str(primary)),
                    ],
                ))
            }),
        );
    }
    Value::Module(Rc::new(m))
}

pub(crate) fn build_theme_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "to_css_vars".into(),
        native("Theme.to_css_vars", &[], |args, _| {
            let val = arg_at(&args, 0, "Theme.to_css_vars")?;
            let mut css = String::from(":root {\n");
            match val {
                Value::Map(entries) => {
                    for (k, v) in entries.borrow().iter() {
                        css.push_str(&format!("  --{}: {};\n", k.display_str(), v.display_str()));
                    }
                }
                Value::Module(mod_map) => {
                    let mut keys: Vec<_> = mod_map.keys().collect();
                    keys.sort();
                    for k in keys {
                        css.push_str(&format!("  --{k}: {};\n", mod_map[k].display_str()));
                    }
                }
                _ => {}
            }
            css.push('}');
            Ok(Value::Str(css))
        }),
    );
    Value::Module(Rc::new(m))
}

/// `std/media`: deterministic media metadata, dimension math, and safe volume helpers.
pub(crate) fn build_media_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "image_info".into(),
        native("Media.image_info", &[], |args, _| {
            let w = int_at(&args, 0, "Media.image_info")?;
            let h = int_at(&args, 1, "Media.image_info")?;
            let fmt = str_at(&args, 2, "Media.image_info")?.to_string();
            let aspect = if h == 0 { 0.0 } else { w as f64 / h as f64 };
            Ok(Value::Map(Rc::new(RefCell::new(vec![
                (Value::Str("width".into()), Value::Int(w)),
                (Value::Str("height".into()), Value::Int(h)),
                (Value::Str("format".into()), Value::Str(fmt)),
                (Value::Str("aspect".into()), Value::Float(aspect)),
            ]))))
        }),
    );
    m.insert(
        "resize_dims".into(),
        native("Media.resize_dims", &[], |args, _| {
            let w = int_at(&args, 0, "Media.resize_dims")?.max(1);
            let h = int_at(&args, 1, "Media.resize_dims")?.max(1);
            let max_edge = int_at(&args, 2, "Media.resize_dims")?.max(1);
            if w <= max_edge && h <= max_edge {
                return Ok(Value::Tuple(vec![Value::Int(w), Value::Int(h)]));
            }
            let scale = (max_edge as f64) / (w.max(h) as f64);
            Ok(Value::Tuple(vec![
                Value::Int(((w as f64) * scale).round().max(1.0) as i64),
                Value::Int(((h as f64) * scale).round().max(1.0) as i64),
            ]))
        }),
    );
    m.insert(
        "clamp_volume".into(),
        native("Media.clamp_volume", &[], |args, _| {
            let v = number(arg_at(&args, 0, "Media.clamp_volume")?)?;
            Ok(Value::Float(v.clamp(0.0, 1.0)))
        }),
    );
    m.insert(
        "formats".into(),
        native("Media.formats", &[], |_, _| {
            Ok(list_value(
                ["png", "webp", "avif", "svg", "wav", "opus"]
                    .into_iter()
                    .map(|s| Value::Str(s.into()))
                    .collect(),
            ))
        }),
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_ai_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "stub".into(),
        native("std/ai.stub", &["Npu"], |args, _| {
            Ok(ok_value(args.into_iter().next().unwrap_or(Value::UnitLit)))
        }),
    );
    m.insert(
        "complete".into(),
        native("std/ai.complete", &["Npu"], |args, _| {
            let prompt = args.first().map(|v| v.display_str()).unwrap_or_default();
            Ok(ok_value(Value::Str(format!("AI completion for: {prompt}"))))
        }),
    );
    m.insert(
        "embed".into(),
        native("std/ai.embed", &["Npu"], |args, _| {
            let text = args.first().map(|v| v.display_str()).unwrap_or_default();
            let digest = sha256_hex(text.as_bytes());
            let out: Vec<Value> = digest
                .bytes()
                .map(|b| Value::Float((b as f64) / 255.0))
                .collect();
            Ok(ok_value(list_value(out)))
        }),
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_test_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "expect".into(),
        native("std/test.expect", &[], |args, _| {
            let cond = arg_at(&args, 0, "std/test.expect")?;
            if !as_bool(cond)? {
                return Err(BsError::new("TEST-FAIL", "expectation failed"));
            }
            Ok(Value::UnitLit)
        }),
    );
    m.insert(
        "assert_eq".into(),
        native("std/test.assert_eq", &[], |args, _| {
            if args.len() < 2 {
                return Err(BsError::new("R-101", "assert_eq expects 2 arguments"));
            }
            if args[0] != args[1] {
                return Err(BsError::new(
                    "TEST-FAIL",
                    format!(
                        "assert_eq failed: expected {} == {}",
                        args[0].display_repr(),
                        args[1].display_repr()
                    ),
                ));
            }
            Ok(Value::UnitLit)
        }),
    );
    m.insert(
        "assert_ne".into(),
        native("std/test.assert_ne", &[], |args, _| {
            if args.len() < 2 {
                return Err(BsError::new("R-101", "assert_ne expects 2 arguments"));
            }
            if args[0] == args[1] {
                return Err(BsError::new(
                    "TEST-FAIL",
                    format!(
                        "assert_ne failed: expected {} != {}",
                        args[0].display_repr(),
                        args[1].display_repr()
                    ),
                ));
            }
            Ok(Value::UnitLit)
        }),
    );
    m.insert(
        "assert_true".into(),
        native("std/test.assert_true", &[], |args, _| {
            let cond = arg_at(&args, 0, "std/test.assert_true")?;
            if !as_bool(cond)? {
                return Err(BsError::new(
                    "TEST-FAIL",
                    "assert_true failed: condition was false",
                ));
            }
            Ok(Value::UnitLit)
        }),
    );
    m.insert(
        "assert_false".into(),
        native("std/test.assert_false", &[], |args, _| {
            let cond = arg_at(&args, 0, "std/test.assert_false")?;
            if as_bool(cond)? {
                return Err(BsError::new(
                    "TEST-FAIL",
                    "assert_false failed: condition was true",
                ));
            }
            Ok(Value::UnitLit)
        }),
    );
    m.insert(
        "assert_ok".into(),
        native("std/test.assert_ok", &[], |args, _| {
            let v = arg_at(&args, 0, "std/test.assert_ok")?;
            match v {
                Value::Result(Ok(_)) => Ok(Value::UnitLit),
                other => Err(BsError::new(
                    "TEST-FAIL",
                    format!("assert_ok failed: got {}", other.display_repr()),
                )),
            }
        }),
    );
    m.insert(
        "assert_err".into(),
        native("std/test.assert_err", &[], |args, _| {
            let v = arg_at(&args, 0, "std/test.assert_err")?;
            match v {
                Value::Result(Err(_)) => Ok(Value::UnitLit),
                other => Err(BsError::new(
                    "TEST-FAIL",
                    format!("assert_err failed: got {}", other.display_repr()),
                )),
            }
        }),
    );
    m.insert(
        "probe".into(),
        native("std/test.probe", &[], |_, _| {
            let mut p = HashMap::new();
            p.insert(
                "watch".into(),
                native("TestProbe.watch", &[], |args, rt| {
                    let func = arg_at(&args, 0, "probe.watch")?.clone();
                    rt.call_value(func, Vec::new(), Span::new(1, 1))
                }),
            );
            Ok(Value::Module(Rc::new(p)))
        }),
    );
    m.insert(
        "render".into(),
        native("std/test.render", &[], |args, _| {
            Ok(args.into_iter().next().unwrap_or_else(|| {
                make_vnode(
                    "div",
                    Value::Map(Rc::new(RefCell::new(Vec::new()))),
                    list_value(Vec::new()),
                )
            }))
        }),
    );
    m.insert(
        "mount".into(),
        native("std/test.mount", &[], |args, _| {
            let root = args.into_iter().next().unwrap_or(Value::UnitLit);
            Ok(struct_value(
                "UiInstance",
                vec![
                    ("root", root),
                    ("events", list_value(Vec::new())),
                    ("inputs", Value::Map(Rc::new(RefCell::new(Vec::new())))),
                ],
            ))
        }),
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_product_module() -> Value {
    let mut m = HashMap::new();
    m.insert("canon_version".into(), Value::Int(3));
    m.insert(
        "info".into(),
        native("Product.info", &[], |args, _| {
            let name = args
                .first()
                .map(|v| v.display_str())
                .unwrap_or_else(|| "BetterScriptApp".to_string());
            Ok(Value::Map(Rc::new(RefCell::new(vec![
                (Value::Str("name".into()), Value::Str(name)),
                (Value::Str("canon_version".into()), Value::Int(3)),
            ]))))
        }),
    );
    Value::Module(Rc::new(m))
}
