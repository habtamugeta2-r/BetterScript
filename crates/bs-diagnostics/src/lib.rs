//! Source spans, severity levels, and rich rendered diagnostics for BetterScript.

use std::fmt;

/// Source byte/line/column span inside a compilation unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Span {
    pub line: usize,
    pub col: usize,
    pub len: usize,
}

impl Span {
    pub const fn new(line: usize, col: usize) -> Self {
        Self { line, col, len: 1 }
    }

    pub const fn with_len(line: usize, col: usize, len: usize) -> Self {
        Self { line, col, len }
    }

    pub const fn unknown() -> Self {
        Self {
            line: 0,
            col: 0,
            len: 0,
        }
    }

    pub fn merge(self, other: Span) -> Span {
        if self.line == 0 {
            return other;
        }
        if other.line == 0 {
            return self;
        }
        if self.line == other.line {
            let start = self.col.min(other.col);
            let end = (self.col + self.len).max(other.col + other.len);
            Span::with_len(self.line, start, end.saturating_sub(start).max(1))
        } else if self.line < other.line {
            self
        } else {
            other
        }
    }
}

/// Diagnostic severity level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Error,
    Warning,
    Note,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Severity::Error => write!(f, "error"),
            Severity::Warning => write!(f, "warning"),
            Severity::Note => write!(f, "note"),
        }
    }
}

/// A structured compiler or runtime diagnostic carrying code, span, notes, and hint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BsError {
    pub code: &'static str,
    pub severity: Severity,
    pub message: String,
    pub span: Option<Span>,
    pub file: Option<String>,
    pub hint: Option<String>,
    pub notes: Vec<String>,
}

pub type BsResult<T> = Result<T, BsError>;

impl BsError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            severity: Severity::Error,
            message: message.into(),
            span: None,
            file: None,
            hint: None,
            notes: Vec::new(),
        }
    }

    pub fn warning(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            severity: Severity::Warning,
            message: message.into(),
            span: None,
            file: None,
            hint: None,
            notes: Vec::new(),
        }
    }

    pub fn note(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            severity: Severity::Note,
            message: message.into(),
            span: None,
            file: None,
            hint: None,
            notes: Vec::new(),
        }
    }

    pub fn with_span(mut self, span: Span) -> Self {
        if span.line > 0 {
            self.span = Some(span);
        }
        self
    }

    pub fn with_opt_span(mut self, span: Option<Span>) -> Self {
        if let Some(s) = span {
            if s.line > 0 {
                self.span = Some(s);
            }
        }
        self
    }

    pub fn with_file(mut self, file: impl Into<String>) -> Self {
        self.file = Some(file.into());
        self
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }

    /// Render this diagnostic against an optional source snippet, with ANSI or plain styling.
    pub fn render(&self, source: Option<&str>, color: bool) -> String {
        let mut out = String::new();
        let (sev_start, sev_end, code_start, dim_start, cyan_start) = if color {
            let s = match self.severity {
                Severity::Error => "\x1b[1;31m",
                Severity::Warning => "\x1b[1;33m",
                Severity::Note => "\x1b[1;36m",
            };
            (s, "\x1b[0m", "\x1b[1m", "\x1b[2m", "\x1b[36m")
        } else {
            ("", "", "", "", "")
        };

        out.push_str(&format!(
            "{sev_start}{}[{}]{sev_end}: {code_start}{}{sev_end}\n",
            self.severity, self.code, self.message
        ));

        let loc_file = self.file.as_deref().unwrap_or("<source>");
        if let Some(sp) = self.span {
            out.push_str(&format!(
                "  {cyan_start}-->{sev_end} {}:{}:{}\n",
                loc_file, sp.line, sp.col
            ));
            if let Some(src) = source {
                if let Some(line_str) = src.lines().nth(sp.line.saturating_sub(1)) {
                    let gutter = sp.line.to_string();
                    let pad = " ".repeat(gutter.len());
                    let caret_col = sp.col.saturating_sub(1);
                    let caret_len = sp.len.max(1);
                    let spaces = " ".repeat(caret_col);
                    let carets = "^".repeat(caret_len);
                    out.push_str(&format!("  {pad} {cyan_start}|{sev_end}\n"));
                    out.push_str(&format!("  {cyan_start}{gutter} |{sev_end} {line_str}\n"));
                    out.push_str(&format!(
                        "  {pad} {cyan_start}|{sev_end} {spaces}{sev_start}{carets}{sev_end}\n"
                    ));
                }
            }
        } else if self.file.is_some() {
            out.push_str(&format!("  {cyan_start}-->{sev_end} {}\n", loc_file));
        }

        if let Some(hint) = &self.hint {
            out.push_str(&format!("  {dim_start}= hint:{sev_end} {hint}\n"));
        }
        for n in &self.notes {
            out.push_str(&format!("  {dim_start}= note:{sev_end} {n}\n"));
        }
        out
    }

    /// Render a structured JSON object string for machine tooling (`bs check --json`, IDE/CI).
    pub fn to_json(&self) -> String {
        let span_json = match self.span {
            Some(sp) => format!(
                "{{\"line\":{},\"col\":{},\"len\":{}}}",
                sp.line, sp.col, sp.len
            ),
            None => "null".to_string(),
        };
        let file_json = match &self.file {
            Some(f) => format!("\"{}\"", escape_json(f)),
            None => "null".to_string(),
        };
        let hint_json = match &self.hint {
            Some(h) => format!("\"{}\"", escape_json(h)),
            None => "null".to_string(),
        };
        let notes_json: Vec<String> = self
            .notes
            .iter()
            .map(|n| format!("\"{}\"", escape_json(n)))
            .collect();
        format!(
            "{{\"code\":\"{}\",\"severity\":\"{}\",\"message\":\"{}\",\"file\":{},\"span\":{},\"hint\":{},\"notes\":[{}]}}",
            escape_json(self.code),
            self.severity,
            escape_json(&self.message),
            file_json,
            span_json,
            hint_json,
            notes_json.join(",")
        )
    }
}

impl fmt::Display for BsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(sp) = self.span {
            write!(
                f,
                "{}[{}] ({}:{}): {}",
                self.severity, self.code, sp.line, sp.col, self.message
            )
        } else {
            write!(f, "{}[{}]: {}", self.severity, self.code, self.message)
        }
    }
}

impl std::error::Error for BsError {}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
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

/// Deterministic ordered collection of diagnostics emitted across compilation stages.
#[derive(Debug, Clone, Default)]
pub struct DiagnosticBag {
    pub items: Vec<BsError>,
}

impl DiagnosticBag {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn push(&mut self, err: BsError) {
        // Deduplicate identical code+span+message diagnostics across cascading passes.
        let dup = self
            .items
            .iter()
            .any(|e| e.code == err.code && e.span == err.span && e.message == err.message);
        if !dup {
            self.items.push(err);
        }
    }

    pub fn error(&mut self, code: &'static str, message: impl Into<String>, span: Span) {
        self.push(BsError::new(code, message).with_span(span));
    }

    pub fn warn(&mut self, code: &'static str, message: impl Into<String>, span: Span) {
        self.push(BsError::warning(code, message).with_span(span));
    }

    pub fn extend(&mut self, other: DiagnosticBag) {
        for item in other.items {
            self.push(item);
        }
    }

    pub fn errors(&self) -> Vec<&BsError> {
        self.items
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .collect()
    }

    pub fn warnings(&self) -> Vec<&BsError> {
        self.items
            .iter()
            .filter(|d| d.severity == Severity::Warning)
            .collect()
    }

    pub fn has_errors(&self) -> bool {
        self.items.iter().any(|d| d.severity == Severity::Error)
    }

    pub fn sort_deterministic(&mut self) {
        self.items.sort_by(|a, b| {
            let sa = a.span.unwrap_or_default();
            let sb = b.span.unwrap_or_default();
            (sa.line, sa.col, &a.code, &a.message).cmp(&(sb.line, sb.col, &b.code, &b.message))
        });
    }

    pub fn render_all(&self, source: Option<&str>, color: bool) -> String {
        self.items
            .iter()
            .map(|d| d.render(source, color))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn to_json(&self) -> String {
        let items: Vec<String> = self.items.iter().map(|d| d.to_json()).collect();
        format!("[{}]", items.join(","))
    }

    pub fn summary(&self) -> String {
        let errs = self.errors().len();
        let warns = self.warnings().len();
        format!("{errs} error(s), {warns} warning(s)")
    }
}
