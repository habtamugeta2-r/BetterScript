use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub line: usize,
    pub col: usize,
}

impl Span {
    pub fn new(line: usize, col: usize) -> Self {
        Self { line, col }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Note,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BsError {
    pub code: &'static str,
    pub severity: Severity,
    pub message: String,
    pub span: Option<Span>,
    pub end_span: Option<Span>,
    pub file: Option<String>,
    pub hint: Option<String>,
    pub notes: Vec<String>,
}

impl BsError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            severity: Severity::Error,
            message: message.into(),
            span: None,
            end_span: None,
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
            end_span: None,
            file: None,
            hint: None,
            notes: Vec::new(),
        }
    }

    pub fn with_span(mut self, span: Span) -> Self {
        self.span = Some(span);
        self
    }

    pub fn with_end_span(mut self, span: Span) -> Self {
        self.end_span = Some(span);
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

    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }

    /// Render a rich diagnostic with source context, caret, and annotations.
    pub fn render(&self, source: Option<&str>) -> String {
        let mut out = String::new();

        // Header: `error[T-214]: dimension mismatch`
        let (kind_str, kind_color) = match self.severity {
            Severity::Error => ("error", "\x1b[1;31m"),
            Severity::Warning => ("warning", "\x1b[1;33m"),
            Severity::Note => ("note", "\x1b[1;36m"),
        };
        let reset = "\x1b[0m";
        let bold = "\x1b[1m";

        // Detect whether stdout likely supports ANSI — skip colours in CI/non-tty contexts.
        // We always render with ANSI; callers that need plain text can strip them.
        out.push_str(&format!(
            "{}{kind_str}[{}]{reset}{bold}: {}{reset}\n",
            kind_color, self.code, self.message
        ));

        // Source location arrow
        let loc = match (&self.file, self.span) {
            (Some(f), Some(s)) => format!("{}:{}:{}", f, s.line, s.col),
            (None, Some(s)) => format!("line {}:{}", s.line, s.col),
            (Some(f), None) => f.clone(),
            (None, None) => "<script>".to_string(),
        };
        out.push_str(&format!("  \x1b[1;34m-->\x1b[0m {}\n", loc));

        // Source snippet with gutter and caret
        if let (Some(src), Some(span)) = (source, self.span) {
            if span.line > 0 {
                let lines: Vec<&str> = src.lines().collect();
                let gutter_width = format!("{}", span.line + 1).len().max(2);
                let pad = " ".repeat(gutter_width);

                // Optionally show the line before for context
                if span.line > 1 {
                    if let Some(prev) = lines.get(span.line - 2) {
                        out.push_str(&format!(
                            "\x1b[1;34m{:>w$} |\x1b[0m {}\n",
                            span.line - 1,
                            prev,
                            w = gutter_width
                        ));
                    }
                }

                // The error line
                if let Some(line_text) = lines.get(span.line - 1) {
                    out.push_str(&format!(
                        "\x1b[1;34m{:>w$} |\x1b[0m {}\n",
                        span.line,
                        line_text,
                        w = gutter_width
                    ));

                    // Caret(s)
                    let caret_start = span.col.saturating_sub(1);
                    let caret_len = if let Some(end) = self.end_span {
                        if end.line == span.line {
                            end.col.saturating_sub(span.col).max(1)
                        } else {
                            line_text.len().saturating_sub(caret_start).max(1)
                        }
                    } else {
                        1
                    };
                    let caret_str = match self.severity {
                        Severity::Error => format!("\x1b[1;31m{}\x1b[0m", "^".repeat(caret_len)),
                        Severity::Warning => format!("\x1b[1;33m{}\x1b[0m", "^".repeat(caret_len)),
                        Severity::Note => format!("\x1b[1;36m{}\x1b[0m", "-".repeat(caret_len)),
                    };
                    out.push_str(&format!(
                        "\x1b[1;34m{} |\x1b[0m {}{}\n",
                        pad,
                        " ".repeat(caret_start),
                        caret_str
                    ));
                }
            }
        }

        // Hint
        if let Some(hint) = &self.hint {
            out.push_str(&format!("  \x1b[1;32m= hint:\x1b[0m {}\n", hint));
        }

        // Notes
        for note in &self.notes {
            out.push_str(&format!("  \x1b[1;36m= note:\x1b[0m {}\n", note));
        }

        out
    }

    /// Plain-text render (no ANSI escape codes) for tests and log files.
    pub fn render_plain(&self, source: Option<&str>) -> String {
        // Strip ANSI escapes from the rich render.
        let rich = self.render(source);
        let mut out = String::with_capacity(rich.len());
        let mut chars = rich.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\x1b' {
                // consume up to and including 'm'
                for ec in chars.by_ref() {
                    if ec == 'm' {
                        break;
                    }
                }
            } else {
                out.push(c);
            }
        }
        out
    }
}

impl fmt::Display for BsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.render(None))
    }
}

impl std::error::Error for BsError {}

pub type BsResult<T> = Result<T, BsError>;

#[derive(Debug, Default, Clone)]
pub struct DiagnosticBag {
    pub items: Vec<BsError>,
}

impl DiagnosticBag {
    pub fn push(&mut self, diag: BsError) {
        self.items.push(diag);
    }

    pub fn error(&mut self, code: &'static str, msg: impl Into<String>, span: Span) {
        self.items.push(BsError::new(code, msg).with_span(span));
    }

    pub fn error_hint(
        &mut self,
        code: &'static str,
        msg: impl Into<String>,
        span: Span,
        hint: impl Into<String>,
    ) {
        self.items
            .push(BsError::new(code, msg).with_span(span).with_hint(hint));
    }

    pub fn warn(&mut self, code: &'static str, msg: impl Into<String>, span: Span) {
        self.items
            .push(BsError::warning(code, msg).with_span(span));
    }

    pub fn has_errors(&self) -> bool {
        self.items.iter().any(|d| d.is_error())
    }

    pub fn errors(&self) -> Vec<&BsError> {
        self.items.iter().filter(|d| d.is_error()).collect()
    }

    pub fn warnings(&self) -> Vec<&BsError> {
        self.items.iter().filter(|d| !d.is_error()).collect()
    }

    /// Return a formatted summary suitable for a one-line status bar.
    pub fn summary(&self) -> String {
        let errors = self.errors().len();
        let warnings = self.warnings().len();
        match (errors, warnings) {
            (0, 0) => "ok".to_string(),
            (0, w) => format!("{} warning{}", w, if w == 1 { "" } else { "s" }),
            (e, 0) => format!("{} error{}", e, if e == 1 { "" } else { "s" }),
            (e, w) => format!(
                "{} error{}, {} warning{}",
                e,
                if e == 1 { "" } else { "s" },
                w,
                if w == 1 { "" } else { "s" }
            ),
        }
    }
}
