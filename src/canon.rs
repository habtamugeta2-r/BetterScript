use crate::ast::{ItemKind, Program, TypeExpr};
use crate::units::parse_unit;
use std::collections::BTreeMap;

/// Pure-Rust SHA-256 implementation (no external crate dependencies).
pub fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64) * 8;
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, word) in chunk.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..(i + 1) * 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_nist_abc_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn canonical_row_is_sorted_and_deduped() {
        let a = canonical_row(&["Net".into(), "Clock".into(), "Net".into()]);
        let b = canonical_row(&["Clock".into(), "Net".into()]);
        assert_eq!(a, b);
        assert_eq!(a, "row[Clock|Net]");
        assert_eq!(canonical_row(&[]), "row[⊥]");
    }
}

pub fn sha256_hex(data: &[u8]) -> String {
    let digest = sha256(data);
    let mut s = String::with_capacity(64);
    for b in digest {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

/// Normative K1–K7 Canonical Encoding for BetterScript types and exported surfaces.
/// Implements:
/// - K1: fields & variants sorted by Unicode code point
/// - K2: quantities normalized to base dimensions + shortest decimal factor
/// - K3: defaulted presence
/// - K4: canonical refinement representation
/// - K5: Pinned<Principal> canonical form
/// - K6: explicit bottom row[⊥]
/// - K7: UTF-8 grammar without whitespace
#[derive(Debug, Clone)]
pub struct ContractFingerprint {
    pub name: String,
    pub canonical: String,
    pub sha256: String,
}

pub fn canonical_type(ty: &TypeExpr) -> String {
    match ty {
        TypeExpr::Unit => "unit".to_string(),
        TypeExpr::Never => "!".to_string(),
        TypeExpr::Streamed(inner) => format!("streamed({})", canonical_type(inner)),
        TypeExpr::Optional(inner) => format!("option({})", canonical_type(inner)),
        TypeExpr::List(inner) => format!("list({})", canonical_type(inner)),
        TypeExpr::Map(k, v) => format!("map({}:{})", canonical_type(k), canonical_type(v)),
        TypeExpr::Tuple(elems) => {
            let parts: Vec<String> = elems.iter().map(canonical_type).collect();
            format!("tuple({})", parts.join(","))
        }
        TypeExpr::Borrow { mutable, inner } => {
            if *mutable {
                format!("&mut({})", canonical_type(inner))
            } else {
                format!("&({})", canonical_type(inner))
            }
        }
        TypeExpr::Fn { params, ret, uses } => {
            let ps: Vec<String> = params.iter().map(canonical_type).collect();
            let r = ret
                .as_ref()
                .map(|t| canonical_type(t))
                .unwrap_or_else(|| "unit".to_string());
            let row = canonical_row(uses);
            format!("fn({})->{}{}", ps.join(","), r, row)
        }
        TypeExpr::Named(name, args) => {
            if let Ok(u) = parse_unit(name) {
                if !u.is_dimensionless() {
                    let dims = u.to_string();
                    let factor = format_factor(u.scale);
                    return format!("quantity({};{};scalar)", dims, factor);
                }
            }
            match name.as_str() {
                "uid" if args.len() == 1 => format!("uid({})", canonical_type(&args[0])),
                "str" => {
                    if args.is_empty() {
                        "str()".to_string()
                    } else {
                        let a: Vec<String> = args.iter().map(canonical_type).collect();
                        format!("str({})", a.join(","))
                    }
                }
                "Bytes" | "bytes" => {
                    if let Some(TypeExpr::Named(n, _)) = args.first() {
                        format!("bytes({})", n)
                    } else {
                        "bytes(unbounded)".to_string()
                    }
                }
                "Pinned" => "pinned(did;0)".to_string(),
                "vec2" | "vec3" | "vec4" => {
                    let u = args
                        .first()
                        .map(canonical_type)
                        .unwrap_or_else(|| "scalar".to_string());
                    format!("quantity({};1;{})", u, name)
                }
                _ if args.is_empty() => name.clone(),
                _ => {
                    let a: Vec<String> = args.iter().map(canonical_type).collect();
                    format!("{}<{}>", name, a.join(","))
                }
            }
        }
    }
}

pub fn canonical_row(caps: &[String]) -> String {
    if caps.is_empty() {
        "row[⊥]".to_string()
    } else {
        let mut sorted: Vec<String> = caps.to_vec();
        sorted.sort();
        sorted.dedup();
        format!("row[{}]", sorted.join("|"))
    }
}

fn format_factor(f: f64) -> String {
    if (f - f.round()).abs() < 1e-12 {
        format!("{}", f.round() as i64)
    } else {
        let s = format!("{:.12}", f);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

pub fn compute_contract_fingerprints(prog: &Program) -> Vec<ContractFingerprint> {
    let mut out = Vec::new();
    let mut surface_parts = Vec::new();

    for item in &prog.items {
        match &item.kind {
            ItemKind::Struct { name, fields, .. } => {
                // K1: fields sorted by Unicode code point
                let mut sorted_fields = BTreeMap::new();
                for f in fields {
                    let presence = if f.default.is_some() {
                        "defaulted"
                    } else if matches!(f.ty, TypeExpr::Optional(_)) {
                        "optional"
                    } else {
                        "required"
                    };
                    let def_c = if f.default.is_some() { "default" } else { "-" };
                    sorted_fields.insert(
                        f.name.clone(),
                        format!(
                            "{}:{}:{}:{}",
                            f.name,
                            presence,
                            def_c,
                            canonical_type(&f.ty)
                        ),
                    );
                }
                let body: Vec<String> = sorted_fields.into_values().collect();
                let canon = format!("record({}){{{}}}", name, body.join(","));
                let hash = sha256_hex(canon.as_bytes());
                surface_parts.push(canon.clone());
                out.push(ContractFingerprint {
                    name: name.clone(),
                    canonical: canon,
                    sha256: hash,
                });
            }
            ItemKind::Enum { name, variants, .. } => {
                // K1: variants sorted by Unicode code point
                let mut sorted_vars = BTreeMap::new();
                for v in variants {
                    if v.fields.is_empty() {
                        sorted_vars.insert(v.name.clone(), v.name.clone());
                    } else {
                        let fs: Vec<String> =
                            v.fields.iter().map(|(_, t)| canonical_type(t)).collect();
                        sorted_vars.insert(v.name.clone(), format!("{}({})", v.name, fs.join(",")));
                    }
                }
                let vs: Vec<String> = sorted_vars.into_values().collect();
                let canon = format!("enum[{}]", vs.join("|"));
                let hash = sha256_hex(canon.as_bytes());
                surface_parts.push(format!("{}:{}", name, canon));
                out.push(ContractFingerprint {
                    name: name.clone(),
                    canonical: canon,
                    sha256: hash,
                });
            }
            ItemKind::TypeAlias {
                name,
                ty,
                where_pred,
                ..
            } => {
                let pred = if where_pred.is_some() { ";refined" } else { "" };
                let canon = format!("type({};{}{})", name, canonical_type(ty), pred);
                let hash = sha256_hex(canon.as_bytes());
                surface_parts.push(canon.clone());
                out.push(ContractFingerprint {
                    name: name.clone(),
                    canonical: canon,
                    sha256: hash,
                });
            }
            ItemKind::Fn(f) if item.exported => {
                let ps: Vec<String> = f
                    .params
                    .iter()
                    .map(|p| {
                        p.ty.as_ref()
                            .map(canonical_type)
                            .unwrap_or_else(|| "any".to_string())
                    })
                    .collect();
                let ret = f
                    .return_type
                    .as_ref()
                    .map(canonical_type)
                    .unwrap_or_else(|| "unit".to_string());
                let row = canonical_row(f.uses.as_deref().unwrap_or(&[]));
                let canon = format!("fn:{}({})->{}{}", f.name, ps.join(","), ret, row);
                let hash = sha256_hex(canon.as_bytes());
                surface_parts.push(canon.clone());
                out.push(ContractFingerprint {
                    name: f.name.clone(),
                    canonical: canon,
                    sha256: hash,
                });
            }
            _ => {}
        }
    }

    if !surface_parts.is_empty() {
        surface_parts.sort();
        let whole = format!("surface{{{}}}", surface_parts.join(";"));
        let hash = sha256_hex(whole.as_bytes());
        out.push(ContractFingerprint {
            name: "<module-surface>".to_string(),
            canonical: whole,
            sha256: hash,
        });
    }

    out
}
