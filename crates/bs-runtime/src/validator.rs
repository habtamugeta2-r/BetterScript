//! Boundary Validator Registry, Cost-Fuel Meter, Runtime Refinements (`T-241`),
//! and R14 Atomic Bounded Frame Decoder (`T2` / §66.3).

use std::collections::BTreeMap;

use bs_diagnostics::{BsError, Span};
use bs_syntax::ast::{Block, Expr, Param};

use crate::value::Value;

#[derive(Debug, Clone)]
pub struct RefinementDef {
    pub name: String,
    pub base_type: bs_syntax::ast::TypeExpr,
    pub pred: Expr,
}

#[derive(Debug, Clone)]
pub struct ValidatorDef {
    pub type_name: String,
    pub fn_name: String,
    pub params: Vec<Param>,
    pub cost_budget: Option<i64>,
    pub body: Block,
}

#[derive(Debug, Default)]
pub struct ValidatorRegistry {
    pub refinements: BTreeMap<String, RefinementDef>,
    pub validators: BTreeMap<String, Vec<ValidatorDef>>,
}

/// R14 / T2: Structured atomic decoding error carrying byte offset, expected, and observed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodeError {
    pub offset: usize,
    pub expected: String,
    pub observed: String,
}

/// Normative R14 Atomic Bounded Frame Decoder (`frame := u8 count, count * (u16 len, len * u8)`).
///
/// Phase 1 walks headers & declared bounds BEFORE materializing any output vector,
/// guaranteeing zero partial values escape on truncated or oversized payloads.
pub fn decode_atomic(
    buf: &[u8],
    max_count: usize,
    max_len: usize,
) -> Result<(Vec<Vec<u8>>, usize), DecodeError> {
    if buf.is_empty() {
        return Err(DecodeError {
            offset: 0,
            expected: "count byte".to_string(),
            observed: "end of input".to_string(),
        });
    }
    let count = buf[0] as usize;
    if count > max_count {
        return Err(DecodeError {
            offset: 0,
            expected: format!("count <= {max_count}"),
            observed: count.to_string(),
        });
    }

    let mut spans = Vec::with_capacity(count);
    let mut pos = 1usize;
    for i in 0..count {
        if pos + 2 > buf.len() {
            return Err(DecodeError {
                offset: pos,
                expected: format!("u16 length for entry {i}"),
                observed: "end of input".to_string(),
            });
        }
        let ln = u16::from_be_bytes([buf[pos], buf[pos + 1]]) as usize;
        if ln > max_len {
            return Err(DecodeError {
                offset: pos,
                expected: format!("len <= {max_len}"),
                observed: ln.to_string(),
            });
        }
        let start = pos + 2;
        if start + ln > buf.len() {
            return Err(DecodeError {
                offset: start,
                expected: format!("{ln} bytes for entry {i}"),
                observed: (buf.len() - start).to_string(),
            });
        }
        spans.push((start, start + ln));
        pos = start + ln;
    }

    let out = spans.into_iter().map(|(a, b)| buf[a..b].to_vec()).collect();
    Ok((out, pos))
}

pub fn refinement_failed_error(type_name: &str, val: &Value, span: Span) -> BsError {
    BsError::new(
        "T-241",
        format!(
            "ValidationError: value {} fails refinement invariant for '{}'",
            val.display_repr(),
            type_name
        ),
    )
    .with_span(span)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t2_atomic_decoder_rejects_all_truncated_prefixes_and_bounds() {
        // Valid 2-frame payload: count=2, entry0=[0xAA, 0xBB], entry1=[0xCC]
        let payload = vec![2, 0, 2, 0xAA, 0xBB, 0, 1, 0xCC];
        let (frames, used) = decode_atomic(&payload, 8, 64).unwrap();
        assert_eq!(frames, vec![vec![0xAA, 0xBB], vec![0xCC]]);
        assert_eq!(used, payload.len());

        // Every strict prefix must fail cleanly with DecodeError!
        for k in 0..payload.len() {
            assert!(
                decode_atomic(&payload[..k], 8, 64).is_err(),
                "prefix len {k} should fail atomically"
            );
        }

        // Oversized count / len rejected before allocation
        assert!(decode_atomic(&[9, 0, 1, 0xAA], 8, 64).is_err());
        assert!(decode_atomic(&[1, 0, 65], 8, 64).is_err());
    }
}
