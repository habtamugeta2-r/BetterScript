//! Canonical, idempotent BetterScript source formatter (`bs fmt`).
//!
//! Enforces:
//! - Rejection of leading tabs (`P-102`)
//! - Check that discriminating declaration tokens (e.g. `at tier`, `open`, `uses`) remain on header line (`L-105`)
//! - Normalization to 4-space indentation, stripping trailing whitespace
//! - Three-tier alphabetical import ordering (`std/`, package, relative `./` or `../`)
//! - Consistent blank-line separation around top-level declarations
//! - Round-trip AST parse verification & idempotence

use std::collections::BTreeSet;

use bs_diagnostics::{BsError, BsResult, Span};

use crate::parser::Parser;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum ImportTier {
    Std,
    Package,
    Relative,
}

fn classify_import_line(line: &str) -> ImportTier {
    if let Some(pos) = line.find(" from ") {
        let spec = line[pos + 6..].trim().trim_matches('"');
        if spec.starts_with("std/") {
            ImportTier::Std
        } else if spec.starts_with("./") || spec.starts_with("../") {
            ImportTier::Relative
        } else {
            ImportTier::Package
        }
    } else {
        ImportTier::Package
    }
}

/// Format BetterScript source canonically and verify syntax round-trip.
pub fn format_source(src: &str) -> BsResult<String> {
    let raw_lines: Vec<&str> = src.lines().collect();

    // 1. Reject tabs in leading indentation (P-102)
    for (idx, line) in raw_lines.iter().enumerate() {
        for ch in line.chars() {
            if ch == ' ' {
                continue;
            }
            if ch == '\t' {
                return Err(BsError::new(
                    "P-102",
                    "tabs are forbidden in indentation; use 4 spaces",
                )
                .with_span(Span::with_len(idx + 1, 1, 1)));
            }
            break;
        }
    }

    // Check AST parseability first so broken syntax isn't silently rewritten
    let _ = Parser::parse_source(src)?;

    // 2. Check L-105: discriminating declaration tokens should not be split after line breaks
    for (idx, line) in raw_lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("@ ")
            || trimmed.starts_with("uses {") && trimmed == line.trim_start()
        {
            if let Some(prev) = idx.checked_sub(1).and_then(|p| raw_lines.get(p)) {
                let pt = prev.trim();
                if pt.starts_with("state ") {
                    return Err(BsError::new(
                        "L-105",
                        "discriminating '@tier' token must remain on the 'state' declaration line",
                    )
                    .with_span(Span::with_len(idx + 1, 1, trimmed.len())));
                }
            }
        }
    }

    // 3. Re-indent to canonical 4-space steps while preserving block nesting semantics
    let normalized = normalize_indentation(&raw_lines);
    // Normalize single-line spacing on safe structural tokens (trailing spaces stripped, operators padded? Careful inside strings!)
    let mut lines: Vec<String> = normalized
        .into_iter()
        .map(|l| l.trim_end().to_string())
        .collect();

    // 4. Collect and canonicalize top-level imports into 3 sorted deduplicated tiers
    let mut header_module = None;
    let mut leading_comments = Vec::new();
    let mut std_imports = BTreeSet::new();
    let mut pkg_imports = BTreeSet::new();
    let mut rel_imports = BTreeSet::new();
    let mut body_start = 0usize;

    for (i, line) in lines.iter().enumerate() {
        let t = line.trim();
        if t.is_empty() {
            body_start = i + 1;
            continue;
        }
        if t.starts_with('#')
            && header_module.is_none()
            && std_imports.is_empty()
            && pkg_imports.is_empty()
            && rel_imports.is_empty()
        {
            leading_comments.push(line.clone());
            body_start = i + 1;
            continue;
        }
        if t.starts_with("module ") && header_module.is_none() {
            header_module = Some(t.to_string());
            body_start = i + 1;
            continue;
        }
        if t.starts_with("import ") && !line.starts_with(' ') {
            let clean = t.split_whitespace().collect::<Vec<_>>().join(" ");
            match classify_import_line(&clean) {
                ImportTier::Std => {
                    std_imports.insert(clean);
                }
                ImportTier::Package => {
                    pkg_imports.insert(clean);
                }
                ImportTier::Relative => {
                    rel_imports.insert(clean);
                }
            }
            body_start = i + 1;
            continue;
        }
        break;
    }

    let mut out = Vec::new();
    if !leading_comments.is_empty() {
        out.extend(leading_comments);
        if header_module.is_some()
            || !std_imports.is_empty()
            || !pkg_imports.is_empty()
            || !rel_imports.is_empty()
        {
            out.push(String::new());
        }
    }
    if let Some(m) = header_module {
        out.push(m);
        if !std_imports.is_empty() || !pkg_imports.is_empty() || !rel_imports.is_empty() {
            out.push(String::new());
        }
    }
    let has_imports = !std_imports.is_empty() || !pkg_imports.is_empty() || !rel_imports.is_empty();
    for s in std_imports {
        out.push(s);
    }
    for s in pkg_imports {
        out.push(s);
    }
    for s in rel_imports {
        out.push(s);
    }
    if has_imports && body_start < lines.len() {
        out.push(String::new());
    }

    // 5. Emit body preserving top-level blank line spacing cleanly (max 1 consecutive blank line)
    let mut prev_blank = out.last().is_some_and(|l| l.is_empty());
    let mut prev_top_decl = false;
    for line in lines.drain(body_start..) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if !prev_blank {
                out.push(String::new());
                prev_blank = true;
            }
            continue;
        }
        let is_top_decl = !line.starts_with(' ') && is_major_top_decl(trimmed);
        if is_top_decl && !prev_blank && !out.is_empty() && !prev_top_decl {
            out.push(String::new());
        }
        prev_blank = false;
        prev_top_decl = trimmed.starts_with('@') || trimmed.starts_with("###");
        out.push(line);
    }

    while out.last().is_some_and(|l| l.is_empty()) {
        out.pop();
    }

    let mut result = out.join("\n");
    if !result.is_empty() {
        result.push('\n');
    }
    // Verify canonical result re-parses without error
    let _ = Parser::parse_source(&result)?;
    Ok(result)
}

fn normalize_indentation(lines: &[&str]) -> Vec<String> {
    let mut indent_stack: Vec<usize> = vec![0];
    let mut result = Vec::with_capacity(lines.len());
    let mut last_was_continuation = false;

    for raw in lines {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            result.push(String::new());
            continue;
        }
        let spaces = raw.chars().take_while(|&c| c == ' ').count();
        if trimmed.starts_with('#') && !trimmed.starts_with("###") {
            let level = indent_stack.len().saturating_sub(1);
            let target_spaces = if spaces == 0 { 0 } else { level * 4 };
            result.push(format!("{}{}", " ".repeat(target_spaces), trimmed));
            continue;
        }

        if last_was_continuation {
            let cont_spaces = indent_stack.len().saturating_sub(1) * 4 + 4;
            result.push(format!("{}{}", " ".repeat(cont_spaces), trimmed));
            last_was_continuation = line_continues(trimmed);
            continue;
        }

        let top = *indent_stack.last().unwrap_or(&0);
        if spaces > top {
            indent_stack.push(spaces);
        } else if spaces < top {
            while spaces < *indent_stack.last().unwrap_or(&0) {
                indent_stack.pop();
            }
        }
        let canonical_spaces = (indent_stack.len() - 1) * 4;
        result.push(format!("{}{}", " ".repeat(canonical_spaces), trimmed));
        last_was_continuation = line_continues(trimmed);
    }

    result
}

fn line_continues(trimmed: &str) -> bool {
    let code = trimmed.split('#').next().unwrap_or("").trim();
    code.ends_with(',')
        || code.ends_with('(')
        || code.ends_with('[')
        || code.ends_with("and")
        || code.ends_with("or")
        || code.ends_with(" +")
        || code.ends_with(" -")
        || code.ends_with(" *")
        || code.ends_with(" /")
        || code.ends_with(" ??")
        || code.ends_with(" |>")
}

fn is_major_top_decl(t: &str) -> bool {
    t.starts_with("fn ")
        || t.starts_with("async fn ")
        || t.starts_with("export ")
        || t.starts_with("struct ")
        || t.starts_with("enum ")
        || t.starts_with("trait ")
        || t.starts_with("impl ")
        || t.starts_with("component ")
        || t.starts_with("view ")
        || t.starts_with("behavior ")
        || t.starts_with("mixin ")
        || t.starts_with("service ")
        || t.starts_with("session ")
        || t.starts_with("product ")
        || t.starts_with("catalogue ")
        || t.starts_with("tokens ")
        || t.starts_with("rel ")
        || t.starts_with("unit ")
        || t.starts_with("type ")
        || t.starts_with("const ")
        || t.starts_with("capability ")
        || t.starts_with("test ")
        || t.starts_with("property ")
        || t.starts_with("validator ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formatter_is_idempotent_and_sorts_imports() {
        let src = "import { z } from \"./z\"\nimport { b, a } from \"std/math\"\n\nfn hi():\n  let x=1\n  x\n";
        let once = format_source(src).unwrap();
        let twice = format_source(&once).unwrap();
        assert_eq!(once, twice);
        assert!(once.find("std/math").unwrap() < once.find("./z").unwrap());
    }

    #[test]
    fn formatter_rejects_tabs_p102() {
        let err = format_source("fn f():\n\t1\n").unwrap_err();
        assert_eq!(err.code, "P-102");
    }
}
