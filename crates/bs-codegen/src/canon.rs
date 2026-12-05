//! Normative K1-K7 canonical structural encoding, SHA-256 contract fingerprints,
//! and schema compatibility checking (`canon_version: 3`, S13, C-501, C-502).

use std::collections::BTreeSet;

use bs_diagnostics::{BsError, BsResult};
use bs_ir::tir::ProvenanceClass;
use bs_syntax::ast::{Expr, ExprKind, ItemKind, Program, TypeExpr};
use bs_units::{parse_unit, Unit};

pub const CANON_VERSION: u32 = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractFingerprint {
    pub name: String,
    pub canonical: String,
    pub sha256_short: String,
    pub sha256_full: String,
    pub canon_version: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompatibilityClass {
    Identical,
    BackwardCompatible,
    Breaking,
}

/// Format conversion factor according to K7: shortest decimal, <= 12 sig digits, no trailing zeros.
pub fn fmt_factor(f: f64) -> String {
    if f == 0.0 {
        return "0".to_string();
    }
    if (f - f.round()).abs() < 1e-12 && f.abs() < 1e12 {
        return format!("{}", f.round() as i64);
    }
    let s = format!("{:.12e}", f);
    if let Some((mant, exp_s)) = s.split_once('e') {
        let exp: i32 = exp_s.parse().unwrap_or(0);
        if (-4..12).contains(&exp) {
            let trimmed_dec = format!("{:.12}", f);
            let t = trimmed_dec.trim_end_matches('0').trim_end_matches('.');
            return t.to_string();
        }
        let m_trim = mant.trim_end_matches('0').trim_end_matches('.');
        return format!("{m_trim}e{exp:+}");
    }
    f.to_string()
}

/// Normative K2 + K7 rendering for a dimensional `Unit` + shape (`scalar`, `vec2`, `vec3`, `vec4`).
pub fn canonical_quantity(u: &Unit, shape: &str) -> String {
    format!(
        "quantity({};{};{})",
        u.k2_dims_string(),
        fmt_factor(u.scale),
        shape
    )
}

/// Normative K1-K7 canonical encoding of a `TypeExpr`.
pub fn canonical_type(ty: &TypeExpr) -> String {
    match ty {
        TypeExpr::Unit => "()".to_string(),
        TypeExpr::Never => "!".to_string(),
        TypeExpr::Tuple(ts) => {
            let parts: Vec<String> = ts.iter().map(canonical_type).collect();
            format!("tuple({})", parts.join(","))
        }
        TypeExpr::List(inner) => format!("list({})", canonical_type(inner)),
        TypeExpr::Map(k, v) => format!("map({};{})", canonical_type(k), canonical_type(v)),
        TypeExpr::Optional(inner) => format!("option({})", canonical_type(inner)),
        TypeExpr::Streamed(inner) => format!("streamed({})", canonical_type(inner)),
        TypeExpr::Borrow {
            mutable: true,
            inner,
        } => format!("&mut({})", canonical_type(inner)),
        TypeExpr::Borrow {
            mutable: false,
            inner,
        } => format!("&({})", canonical_type(inner)),
        TypeExpr::Fn { params, ret, uses } => {
            let ps: Vec<String> = params.iter().map(canonical_type).collect();
            let r = ret
                .as_deref()
                .map(canonical_type)
                .unwrap_or_else(|| "()".to_string());
            let mut eff: Vec<String> = uses.to_vec();
            eff.sort();
            eff.dedup();
            let row = if eff.is_empty() {
                "row[⊥]".to_string()
            } else {
                format!("row[{}]", eff.join("|"))
            };
            format!("fn({})->{}:{}", ps.join(","), r, row)
        }
        TypeExpr::Named(name, args) => {
            // Sized `Bytes<N>` / `bytes<N>` / `str<N>`
            if (name == "Bytes" || name == "bytes") && args.len() == 1 {
                if let Some(n) = ty.declared_max_size() {
                    return format!("bytes({n})");
                }
            }
            if name == "str" {
                if let Some(n) = ty.declared_max_size() {
                    return format!("str(len <= {n})");
                }
                return "str()".to_string();
            }
            match name.as_str() {
                "Option" => format!(
                    "option({})",
                    args.first()
                        .map(canonical_type)
                        .unwrap_or_else(|| "⊥".into())
                ),
                "uid" => format!(
                    "uid({})",
                    args.first()
                        .map(|a| match a {
                            TypeExpr::Named(s, _) => s.clone(),
                            _ => canonical_type(a),
                        })
                        .unwrap_or_else(|| "Entity".into())
                ),
                "Pinned" => format!(
                    "pinned({};0)",
                    args.first()
                        .map(|a| match a {
                            TypeExpr::Named(s, _) => s.clone(),
                            _ => canonical_type(a),
                        })
                        .unwrap_or_else(|| "Principal".into())
                ),
                "vec2" | "vec3" | "vec4" => {
                    if let Some(arg) = args.first() {
                        if let TypeExpr::Named(u_str, _) = arg {
                            if let Ok(u) = parse_unit(u_str) {
                                return canonical_quantity(&u, name);
                            }
                        }
                        return format!("{name}({})", canonical_type(arg));
                    }
                    format!("{name}()")
                }
                "i64" | "i32" | "u64" | "u32" | "f64" | "f32" | "bool" | "char" | "decimal" => {
                    name.clone()
                }
                _ => {
                    if args.is_empty() {
                        if let Ok(u) = parse_unit(name) {
                            return canonical_quantity(&u, "scalar");
                        }
                        name.clone()
                    } else {
                        let ps: Vec<String> = args.iter().map(canonical_type).collect();
                        format!("{name}<{}>", ps.join(","))
                    }
                }
            }
        }
    }
}

/// Normative K6/K7 canonical encoding of an effect row (`row[⊥]` if empty, sorted pipes otherwise).
pub fn canonical_row(effects: &[String]) -> String {
    let sorted: BTreeSet<&str> = effects.iter().map(|s| s.as_str()).collect();
    if sorted.is_empty() {
        "row[⊥]".to_string()
    } else {
        let items: Vec<&str> = sorted.into_iter().collect();
        format!("row[{}]", items.join("|"))
    }
}

/// Normative K4 normalization of a refinement predicate (`&&` conjuncts sorted lexicographically).
pub fn canonical_refinement(expr: &Expr) -> String {
    let mut parts = Vec::new();
    collect_conjuncts(expr, &mut parts);
    parts.sort();
    parts.dedup();
    parts.join("&")
}

fn collect_conjuncts(expr: &Expr, out: &mut Vec<String>) {
    match &expr.kind {
        ExprKind::Binary {
            op: bs_syntax::ast::BinOp::And,
            left,
            right,
        } => {
            collect_conjuncts(left, out);
            collect_conjuncts(right, out);
        }
        _ => out.push(canon_expr(expr)),
    }
}

fn canon_expr(expr: &Expr) -> String {
    match &expr.kind {
        ExprKind::Int(v, Some(u)) => {
            if let Ok(unit) = parse_unit(u) {
                format!(
                    "quantity({};{};scalar)",
                    unit.k2_dims_string(),
                    fmt_factor((*v as f64) * unit.scale)
                )
            } else {
                format!("{v}{u}")
            }
        }
        ExprKind::Int(v, None) => v.to_string(),
        ExprKind::Float(v, Some(u)) => {
            if let Ok(unit) = parse_unit(u) {
                format!(
                    "quantity({};{};scalar)",
                    unit.k2_dims_string(),
                    fmt_factor(*v * unit.scale)
                )
            } else {
                format!("{}{u}", fmt_factor(*v))
            }
        }
        ExprKind::Float(v, None) => fmt_factor(*v),
        ExprKind::Bool(b) => b.to_string(),
        ExprKind::Ident(s) => s.clone(),
        ExprKind::Field { expr: inner, name } => format!("{}.{name}", canon_expr(inner)),
        ExprKind::Binary { op, left, right } => {
            let op_s = match op {
                bs_syntax::ast::BinOp::Add => "+",
                bs_syntax::ast::BinOp::Sub => "-",
                bs_syntax::ast::BinOp::Mul => "*",
                bs_syntax::ast::BinOp::Div => "/",
                bs_syntax::ast::BinOp::Mod => "%",
                bs_syntax::ast::BinOp::Pow => "^",
                bs_syntax::ast::BinOp::Eq => "==",
                bs_syntax::ast::BinOp::NotEq => "!=",
                bs_syntax::ast::BinOp::Lt => "<",
                bs_syntax::ast::BinOp::LtEq => "<=",
                bs_syntax::ast::BinOp::Gt => ">",
                bs_syntax::ast::BinOp::GtEq => ">=",
                bs_syntax::ast::BinOp::And => "&&",
                bs_syntax::ast::BinOp::Or => "||",
                bs_syntax::ast::BinOp::Coalesce => "??",
                bs_syntax::ast::BinOp::BitAnd => "&",
                bs_syntax::ast::BinOp::BitOr => "|",
                bs_syntax::ast::BinOp::BitXor => "^",
            };
            format!("{} {op_s} {}", canon_expr(left), canon_expr(right))
        }
        _ => format!("{expr:?}"),
    }
}

/// Compute normative K1-K7 contract fingerprints for all structs, enums, refined types, and sessions in a program.
pub fn compute_contract_fingerprints(prog: &Program) -> Vec<ContractFingerprint> {
    let mut fps = Vec::new();
    for item in &prog.items {
        match &item.kind {
            ItemKind::Struct { name, fields, .. } => {
                // K1: sort fields strictly by Unicode code point (UTF-8 Ord in Rust is code-point order!)
                let mut rows: Vec<String> = fields
                    .iter()
                    .map(|f| {
                        let presence = if f.default.is_some() {
                            "defaulted"
                        } else if matches!(f.ty, TypeExpr::Optional(_)) {
                            "optional"
                        } else {
                            "required"
                        };
                        let def_str = f
                            .default
                            .as_ref()
                            .map(canon_expr)
                            .unwrap_or_else(|| "-".to_string());
                        let fty = canonical_type(&f.ty);
                        format!("{}:{}:{}:{}", f.name, presence, def_str, fty)
                    })
                    .collect();
                rows.sort();
                let canon = format!("record({}){{{}}}", name, rows.join(""));
                let full = sha256_hex(canon.as_bytes());
                fps.push(ContractFingerprint {
                    name: name.clone(),
                    canonical: canon,
                    sha256_short: full[..16].to_string(),
                    sha256_full: full,
                    canon_version: CANON_VERSION,
                });
            }
            ItemKind::Enum { name, variants, .. } => {
                let mut vs: Vec<String> = variants
                    .iter()
                    .map(|v| {
                        if v.fields.is_empty() {
                            v.name.clone()
                        } else {
                            let fs: Vec<String> =
                                v.fields.iter().map(|(_, t)| canonical_type(t)).collect();
                            format!("{}({})", v.name, fs.join(","))
                        }
                    })
                    .collect();
                vs.sort();
                let canon = format!("enum[{}]", vs.join("|"));
                let full = sha256_hex(canon.as_bytes());
                fps.push(ContractFingerprint {
                    name: name.clone(),
                    canonical: canon,
                    sha256_short: full[..16].to_string(),
                    sha256_full: full,
                    canon_version: CANON_VERSION,
                });
            }
            ItemKind::TypeAlias {
                name,
                ty,
                where_pred,
                ..
            } => {
                let base = canonical_type(ty);
                let canon = if let Some(pred) = where_pred {
                    if base == "str()" {
                        format!("str({})", canonical_refinement(pred))
                    } else {
                        format!("{base}@where({})", canonical_refinement(pred))
                    }
                } else {
                    base
                };
                let full = sha256_hex(canon.as_bytes());
                fps.push(ContractFingerprint {
                    name: name.clone(),
                    canonical: canon,
                    sha256_short: full[..16].to_string(),
                    sha256_full: full,
                    canon_version: CANON_VERSION,
                });
            }
            ItemKind::SessionDecl(s) => {
                let mut ps: Vec<String> = s
                    .participants
                    .iter()
                    .map(|(n, t)| format!("{n}:{}", canonical_type(t)))
                    .collect();
                ps.sort();
                let canon = format!("session({}){{{}}}", s.name, ps.join(","));
                let full = sha256_hex(canon.as_bytes());
                fps.push(ContractFingerprint {
                    name: format!("session:{}", s.name),
                    canonical: canon,
                    sha256_short: full[..16].to_string(),
                    sha256_full: full,
                    canon_version: CANON_VERSION,
                });
            }
            _ => {}
        }
    }
    fps.sort_by(|a, b| a.name.cmp(&b.name));
    fps
}

/// Compare two contract versions under S13 + C-501 cross-version refusal.
pub fn compare_fingerprints(
    a: &ContractFingerprint,
    b: &ContractFingerprint,
) -> BsResult<CompatibilityClass> {
    if a.canon_version != b.canon_version {
        return Err(BsError::new(
            "C-501",
            format!(
                "cannot compare fingerprints across canon_version {} and {}",
                a.canon_version, b.canon_version
            ),
        ));
    }
    if a.sha256_full == b.sha256_full && a.canonical == b.canonical {
        Ok(CompatibilityClass::Identical)
    } else {
        Ok(CompatibilityClass::Breaking)
    }
}

/// Compute aggregate evidence class join across surfaces (S16).
pub fn aggregate_evidence(classes: &[ProvenanceClass]) -> ProvenanceClass {
    classes
        .iter()
        .copied()
        .fold(ProvenanceClass::Proven, ProvenanceClass::join)
}

// ---------------------------------------------------------------------------
// SHA-256 helpers re-exported from `bs_util::hash`
// ---------------------------------------------------------------------------

pub use bs_util::hash::{sha256_bytes, sha256_hex};

#[cfg(test)]
mod tests {
    use super::*;
    use bs_syntax::parser::Parser;

    #[test]
    fn sha256_matches_nist_abc_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn k1_k7_canonical_form_is_field_order_invariant() {
        let a = Parser::parse_source("struct Block:\n    id: uid<Block>\n    name: str\n").unwrap();
        let b = Parser::parse_source("struct Block:\n    name: str\n    id: uid<Block>\n").unwrap();
        let fa = compute_contract_fingerprints(&a);
        let fb = compute_contract_fingerprints(&b);
        assert_eq!(fa[0].canonical, fb[0].canonical);
        assert_eq!(fa[0].sha256_full, fb[0].sha256_full);
        assert!(fa[0]
            .canonical
            .starts_with("record(Block){id:required:-:uid(Block)name:required:-:str()}"));
    }

    #[test]
    fn k2_unit_equivalence_matches_k7() {
        let mps = parse_unit("m/s").unwrap();
        let m_inv_s = parse_unit("m*s^-1").unwrap();
        assert_eq!(
            canonical_quantity(&mps, "scalar"),
            canonical_quantity(&m_inv_s, "scalar")
        );
        let a = Parser::parse_source("fn f(x: m/s):\n    x\n").unwrap();
        let b = Parser::parse_source("fn f(x: m·s⁻¹):\n    x\n").unwrap();
        if let (ItemKind::Fn(fa), ItemKind::Fn(fb)) = (&a.items[0].kind, &b.items[0].kind) {
            assert_eq!(
                canonical_type(fa.params[0].ty.as_ref().unwrap()),
                canonical_type(fb.params[0].ty.as_ref().unwrap())
            );
        }
    }

    #[test]
    fn canonical_row_is_sorted_and_marked() {
        assert_eq!(canonical_row(&[]), "row[⊥]");
        assert_eq!(
            canonical_row(&["Storage".into(), "Audit".into(), "Storage".into()]),
            "row[Audit|Storage]"
        );
    }
}
