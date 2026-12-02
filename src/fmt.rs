use crate::diagnostic::{BsError, BsResult, Span};
use crate::lexer::Lexer;

/// Canonical BetterScript formatter (Ch. 5.6):
/// - rejects tabs in leading whitespace (P-102)
/// - normalizes indentation levels to 4 spaces
/// - sorts contiguous import lines by group (std -> external -> relative)
/// - strips trailing whitespace, collapses >1 blank lines, ensures trailing newline
pub fn format_source(src: &str) -> BsResult<String> {
    // Validate lexical and layout rules first so malformed code is never mangled.
    let _ = Lexer::tokenize(src)?;

    let mut indent_stack: Vec<usize> = vec![0];
    let mut lines_out: Vec<String> = Vec::new();
    let mut blank_run = 0usize;

    for (idx, raw_line) in src.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed_end = raw_line.trim_end();
        if trimmed_end.is_empty() {
            if !lines_out.is_empty() && blank_run == 0 {
                lines_out.push(String::new());
                blank_run += 1;
            }
            continue;
        }
        blank_run = 0;

        let mut raw_indent = 0usize;
        for ch in trimmed_end.chars() {
            if ch == ' ' {
                raw_indent += 1;
            } else if ch == '\t' {
                return Err(BsError::new(
                    "P-102",
                    "tabs are forbidden in indentation; use 4 spaces",
                )
                .with_span(Span::new(line_no, raw_indent + 1)));
            } else {
                break;
            }
        }

        let content = trimmed_end[raw_indent..].trim_start();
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
        let formatted = format!("{}{}", "    ".repeat(level), content);
        lines_out.push(formatted);
    }

    // Remove trailing blank lines
    while lines_out.last().is_some_and(|l| l.is_empty()) {
        lines_out.pop();
    }

    // Sort contiguous top-level import groups (std/ -> bare -> ./)
    let lines_out = sort_top_imports(lines_out);

    let mut result = lines_out.join("\n");
    if !result.is_empty() {
        result.push('\n');
    }
    Ok(result)
}

fn sort_top_imports(lines: Vec<String>) -> Vec<String> {
    let mut out = Vec::with_capacity(lines.len());
    let mut i = 0;
    while i < lines.len() {
        if lines[i].starts_with("import ") {
            let mut group = Vec::new();
            while i < lines.len() && lines[i].starts_with("import ") {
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
