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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BsError {
    pub code: &'static str,
    pub severity: Severity,
    pub message: String,
    pub span: Option<Span>,
    pub file: Option<String>,
    pub hint: Option<String>,
}

impl BsError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            severity: Severity::Error,
            message: message.into(),
            span: None,
            file: None,
            hint: None,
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
        }
    }

    pub fn with_span(mut self, span: Span) -> Self {
        self.span = Some(span);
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

    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }

    pub fn render(&self, source: Option<&str>) -> String {
        let mut out = String::new();
        let kind = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        let loc = match (&self.file, self.span) {
            (Some(f), Some(s)) => format!("{}:{}:{}", f, s.line, s.col),
            (None, Some(s)) => format!("line {}:{}", s.line, s.col),
            (Some(f), None) => f.clone(),
            (None, None) => "<script>".to_string(),
        };
        out.push_str(&format!("{}[{}]: {}\n  --> {}\n", kind, self.code, self.message, loc));
        if let (Some(src), Some(span)) = (source, self.span) {
            if span.line > 0 {
                if let Some(line_text) = src.lines().nth(span.line - 1) {
                    let gutter = format!("{}", span.line);
                    let pad = " ".repeat(gutter.len());
                    let caret_pad = " ".repeat(span.col.saturating_sub(1));
                    out.push_str(&format!("{} |\n", pad));
                    out.push_str(&format!("{} | {}\n", gutter, line_text));
                    out.push_str(&format!("{} | {}^\n", pad, caret_pad));
                }
            }
        }
        if let Some(hint) = &self.hint {
            out.push_str(&format!("  = hint: {}\n", hint));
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

    pub fn warn(&mut self, code: &'static str, msg: impl Into<String>, span: Span) {
        self.items.push(BsError::warning(code, msg).with_span(span));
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
}
