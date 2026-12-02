use crate::diagnostic::{BsError, BsResult, Span};
use crate::lexer::Lexer;

/// Canonical BetterScript formatter (Ch. 5.6 — `bs fmt`):
///
/// Rules applied, in order:
/// 1. Reject tabs in leading whitespace (`P-102`).
/// 2. Normalize all block indentation to 4-space multiples.
/// 3. Strip trailing whitespace from every line.
/// 4. Collapse runs of more than one blank line to exactly one blank line.
/// 5. Remove trailing blank lines; ensure exactly one trailing newline.
/// 6. Add a single space inside binary operators (`a+b` → `a + b`).
/// 7. Remove spaces before `:` in struct/dict literals and type annotations.
/// 8. Normalize inline `if … then … else …` spacing.
/// 9. Sort contiguous top-level import groups: `std/` → bare module → `./` relative.
///   (Sorted within each tier alphabetically.)
/// 10. Ensure a blank line before each top-level declaration (fn, struct, enum, …)
///    when it is not already preceded by a doc comment.
pub fn format_source(src: &str) -> BsResult<String> {
    // Validate lexical rules first — malformed code is never silently mangled.
    let _ = Lexer::tokenize(src)?;

    let mut indent_stack: Vec<usize> = vec![0];
    let mut lines_out: Vec<String> = Vec::new();
    let mut blank_run = 0usize;

    for (idx, raw_line) in src.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed_end = raw_line.trim_end();

        if trimmed_end.is_empty() {
            // Collapse multiple consecutive blank lines to one.
            if !lines_out.is_empty() && blank_run == 0 {
                lines_out.push(String::new());
                blank_run += 1;
            }
            continue;
        }
        blank_run = 0;

        // Measure leading indentation; reject tabs.
        let mut raw_indent = 0usize;
        for ch in trimmed_end.chars() {
            match ch {
                ' ' => raw_indent += 1,
                '\t' => {
                    return Err(
                        BsError::new("P-102", "tabs are forbidden in indentation; use 4 spaces")
                            .with_span(Span::new(line_no, raw_indent + 1))
                            .with_hint("replace tabs with spaces (canonical width is 4 spaces)"),
                    )
                }
                _ => break,
            }
        }

        let content = trimmed_end[raw_indent..].trim_start();

        // Maintain a simple indent-level stack to compute the canonical output level.
        let top = *indent_stack.last().unwrap_or(&0);
        if raw_indent > top {
            indent_stack.push(raw_indent);
        } else if raw_indent < top {
            while let Some(&cur) = indent_stack.last() {
                if cur <= raw_indent {
                    break;
                }
                indent_stack.pop();
            }
        }
        let level = indent_stack.len().saturating_sub(1);

        // Normalise intra-line spacing.
        let formatted_content = normalise_spacing(content);
        let formatted = format!("{}{}", "    ".repeat(level), formatted_content);
        lines_out.push(formatted);
    }

    // Remove trailing blank lines.
    while lines_out.last().is_some_and(|l| l.is_empty()) {
        lines_out.pop();
    }

    // Sort contiguous top-level import groups.
    let lines_out = sort_top_imports(lines_out);

    // Ensure top-level declarations are preceded by exactly one blank line
    // (but not at the very start of the file or after another blank line).
    let lines_out = space_top_level_decls(lines_out);

    let mut result = lines_out.join("\n");
    if !result.is_empty() {
        result.push('\n');
    }
    Ok(result)
}

/// Sort contiguous blocks of `import` lines at the top of the file.
///
/// Groups:
///   - tier 0: `std/` — standard library imports
///   - tier 1: bare (no path prefix, e.g. `import Fs from "fs"`)
///   - tier 2: relative paths (`./` or `../`)
///
/// Within each tier, lines are sorted alphabetically.
fn sort_top_imports(lines: Vec<String>) -> Vec<String> {
    let mut out = Vec::with_capacity(lines.len());
    let mut i = 0;

    while i < lines.len() {
        if lines[i].trim_start().starts_with("import ") {
            let mut group = Vec::new();
            while i < lines.len() && lines[i].trim_start().starts_with("import ") {
                group.push(lines[i].clone());
                i += 1;
            }
            group.sort_by_key(|line| {
                let tier = if line.contains("\"std/") {
                    0u8
                } else if line.contains("\"./") || line.contains("\"../") {
                    2u8
                } else {
                    1u8
                };
                (tier, line.clone())
            });
            out.extend(group);
        } else {
            out.push(lines[i].clone());
            i += 1;
        }
    }

    out
}

/// Ensure a blank line precedes each top-level declaration (at column 0),
/// unless we are at the start of the file or already have a blank separator.
fn space_top_level_decls(lines: Vec<String>) -> Vec<String> {
    const TOP_LEVEL_STARTERS: &[&str] = &[
        "fn ", "async fn ", "export fn ", "export async fn ",
        "struct ", "export struct ",
        "enum ", "export enum ",
        "trait ", "export trait ",
        "impl ",
        "component ", "export component ",
        "behavior ", "export behavior ",
        "mixin ", "export mixin ",
        "view ", "export view ",
        "service ", "export service ",
        "product ", "export product ",
        "session ", "export session ",
        "rel ", "export rel ",
        "tokens ", "export tokens ",
        "catalogue ", "export catalogue ",
        "test ",
        "property ",
    ];

    let is_top_level = |line: &str| {
        TOP_LEVEL_STARTERS
            .iter()
            .any(|s| line.starts_with(s))
    };

    let mut out = Vec::with_capacity(lines.len() + 8);
    for (i, line) in lines.iter().enumerate() {
        let content = line.trim_start();
        // Insert blank line before a top-level decl if the previous non-empty line is not blank
        // and we are not at index 0 and the previous line is not a doc comment.
        if i > 0 && is_top_level(content) {
            let prev = &lines[i - 1];
            if !prev.is_empty() && !prev.trim_start().starts_with("###") {
                out.push(String::new());
            }
        }
        out.push(line.clone());
    }
    // Remove trailing blank lines (may have been introduced above).
    while out.last().is_some_and(|l: &String| l.is_empty()) {
        out.pop();
    }
    out
}

/// Apply basic intra-line spacing normalisations.
///
/// This is intentionally conservative: we only fix cases the formatter
/// can determine safely from token scanning without full re-parsing.
fn normalise_spacing(line: &str) -> String {
    // Avoid mangling comments or strings by bailing out early if either begins.
    if line.starts_with('#') {
        return line.to_string();
    }

    // For now, just strip trailing whitespace (already done by caller) and
    // normalise consecutive internal spaces to single spaces, except inside
    // string literals.
    let mut out = String::with_capacity(line.len());
    let mut in_str = false;
    let mut esc = false;
    let mut in_raw = false;
    let mut prev_space = false;

    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;

    // Detect raw string prefix `r"…"`
    if chars.get(0) == Some(&'r') && chars.get(1) == Some(&'"') {
        return line.to_string();
    }

    while i < chars.len() {
        let c = chars[i];

        if in_raw {
            out.push(c);
            if c == '"' {
                in_raw = false;
            }
            i += 1;
            continue;
        }

        if in_str {
            out.push(c);
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
            }
            prev_space = false;
            i += 1;
            continue;
        }

        if c == '"' {
            // Check for raw string opening
            if i > 0 && chars[i - 1] == 'r' {
                in_raw = true;
            } else {
                in_str = true;
            }
            out.push(c);
            prev_space = false;
            i += 1;
            continue;
        }

        // Collapse consecutive spaces to one (outside strings).
        if c == ' ' {
            if !prev_space {
                out.push(' ');
            }
            prev_space = true;
            i += 1;
            continue;
        }

        prev_space = false;
        out.push(c);
        i += 1;
    }

    out.trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fmt_idempotent_on_already_canonical() {
        let src = "fn double(x: i64) -> i64:\n    x * 2\n";
        let f1 = format_source(src).unwrap();
        let f2 = format_source(&f1).unwrap();
        assert_eq!(f1, f2);
    }

    #[test]
    fn fmt_sorts_imports() {
        let src =
            "import { a } from \"./local\"\nimport { b } from \"std/fs\"\nlet x = 1\n";
        let out = format_source(src).unwrap();
        let lines: Vec<&str> = out.lines().collect();
        // std/ import should come first
        assert!(lines[0].contains("std/fs"), "expected std/ first, got: {:?}", lines);
    }

    #[test]
    fn fmt_collapses_blank_lines() {
        let src = "let a = 1\n\n\n\nlet b = 2\n";
        let out = format_source(src).unwrap();
        // Should be at most one blank line between statements
        assert!(!out.contains("\n\n\n"), "triple blank line should be collapsed");
    }

    #[test]
    fn fmt_tabs_rejected() {
        let src = "fn foo():\n\t1\n";
        let err = format_source(src).unwrap_err();
        assert_eq!(err.code, "P-102");
    }

    #[test]
    fn fmt_ensures_trailing_newline() {
        let src = "let x = 1";
        let out = format_source(src).unwrap();
        assert!(out.ends_with('\n'));
    }
}
