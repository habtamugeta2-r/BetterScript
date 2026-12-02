use crate::diagnostic::{BsError, BsResult, Span};
use crate::token::{keyword_from_str, StringPart, Token, TokenKind};
use crate::units::is_known_unit_atom;

pub struct Lexer<'a> {
    src: &'a str,
    chars: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self {
        Self {
            src,
            chars: src.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    pub fn tokenize(src: &str) -> BsResult<Vec<Token>> {
        let mut lexer = Lexer::new(src);
        lexer.run()
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_n(&self, offset: usize) -> Option<char> {
        self.chars.get(self.pos + offset).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.chars.get(self.pos).copied()?;
        self.pos += 1;
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(ch)
    }

    fn span(&self) -> Span {
        Span::new(self.line, self.col)
    }

    fn run(&mut self) -> BsResult<Vec<Token>> {
        let mut tokens = Vec::new();
        let mut indent_stack: Vec<usize> = vec![0];
        let mut delimiter_depth: usize = 0;
        let mut at_line_start = true;
        let mut pending_continuation = false;

        while self.pos < self.chars.len() {
            if at_line_start {
                // Consume leading spaces; reject tabs (P-102).
                let line_start_span = self.span();
                let mut indent = 0usize;
                let mut saw_cr = false;
                while let Some(ch) = self.peek() {
                    match ch {
                        ' ' => {
                            indent += 1;
                            self.advance();
                        }
                        '\t' => {
                            return Err(BsError::new(
                                "P-102",
                                "tabs are forbidden in indentation; use 4 spaces",
                            )
                            .with_span(self.span())
                            .with_hint("replace tabs with spaces (BetterScript canonical width is 4 spaces)"));
                        }
                        '\r' => {
                            saw_cr = true;
                            self.advance();
                        }
                        _ => break,
                    }
                }
                let _ = saw_cr;

                // Blank line or comment-only line: ignore for layout!
                match self.peek() {
                    Some('\n') => {
                        self.advance();
                        continue;
                    }
                    None => break,
                    Some('#') => {
                        if self.peek_n(1) == Some('#') && self.peek_n(2) == Some('#') {
                            // Doc comment: emit if at module/block indent? Still track indent first if doc comment.
                            // Fall through to normal token processing after handling indentation!
                        } else {
                            while let Some(ch) = self.peek() {
                                if ch == '\n' {
                                    break;
                                }
                                self.advance();
                            }
                            if self.peek() == Some('\n') {
                                self.advance();
                            }
                            continue;
                        }
                    }
                    _ => {}
                }

                // Line beginning with '.' continues previous line (A.9) unless it is a style rule (`.cls:`).
                let starts_with_dot = self.peek() == Some('.') && !self.line_ends_with_colon();

                if delimiter_depth == 0 && !pending_continuation && !starts_with_dot {
                    let top = *indent_stack.last().unwrap_or(&0);
                    if indent > top {
                        indent_stack.push(indent);
                        tokens.push(Token::new(TokenKind::Indent, line_start_span));
                    } else if indent < top {
                        while let Some(&cur) = indent_stack.last() {
                            if cur == indent {
                                break;
                            }
                            if cur < indent {
                                return Err(BsError::new(
                                    "P-101",
                                    format!(
                                        "inconsistent dedent: indentation {} does not match any outer block level",
                                        indent
                                    ),
                                )
                                .with_span(line_start_span));
                            }
                            indent_stack.pop();
                            tokens.push(Token::new(TokenKind::Dedent, line_start_span));
                        }
                    }
                }

                at_line_start = false;
                pending_continuation = false;
            }

            // Skip horizontal whitespace within a line
            while let Some(ch) = self.peek() {
                if ch == ' ' || ch == '\t' || ch == '\r' {
                    self.advance();
                } else {
                    break;
                }
            }

            let sp = self.span();
            let Some(ch) = self.peek() else {
                break;
            };

            // Explicit backslash line continuation
            if ch == '\\' {
                self.advance();
                while let Some(c) = self.peek() {
                    if c == ' ' || c == '\t' || c == '\r' {
                        self.advance();
                    } else {
                        break;
                    }
                }
                if self.peek() == Some('\n') {
                    self.advance();
                    at_line_start = true;
                    pending_continuation = true;
                    continue;
                }
                return Err(BsError::new(
                    "L-101",
                    "unexpected '\\' outside string or line continuation",
                )
                .with_span(sp));
            }

            // End of line
            if ch == '\n' {
                self.advance();
                at_line_start = true;
                if delimiter_depth == 0 {
                    // Check if previous token triggers continuation (A.9)
                    let cont = tokens
                        .last()
                        .map(|t| is_continuation_token(&t.kind))
                        .unwrap_or(false);
                    // Also peek ahead to see if next non-blank line starts with '.' (method chain, not `.cls:`)
                    let after_colon =
                        matches!(tokens.last().map(|t| &t.kind), Some(TokenKind::Colon));
                    let next_starts_dot = !after_colon && self.next_nonblank_starts_with_dot();
                    if cont || next_starts_dot {
                        pending_continuation = true;
                    } else if !matches!(
                        tokens.last().map(|t| &t.kind),
                        None | Some(TokenKind::Newline)
                            | Some(TokenKind::Indent)
                            | Some(TokenKind::Dedent)
                    ) {
                        tokens.push(Token::new(TokenKind::Newline, sp));
                    }
                }
                continue;
            }

            // Comments
            if ch == '#' {
                if self.peek_n(1) == Some('#') && self.peek_n(2) == Some('#') {
                    self.advance();
                    self.advance();
                    self.advance();
                    let mut text = String::new();
                    while let Some(c) = self.peek() {
                        if c == '\n' {
                            break;
                        }
                        text.push(c);
                        self.advance();
                    }
                    tokens.push(Token::new(
                        TokenKind::DocComment(text.trim().to_string()),
                        sp,
                    ));
                } else {
                    while let Some(c) = self.peek() {
                        if c == '\n' {
                            break;
                        }
                        self.advance();
                    }
                }
                continue;
            }

            // Raw strings r"..." and byte strings b"..."
            if ch == 'r' && self.peek_n(1) == Some('"') {
                self.advance();
                self.advance();
                let s = self.lex_raw_string(sp)?;
                tokens.push(Token::new(TokenKind::RawStrLit(s), sp));
                continue;
            }
            if ch == 'b' && self.peek_n(1) == Some('"') {
                self.advance();
                self.advance();
                let bytes = self.lex_bytes_string(sp)?;
                tokens.push(Token::new(TokenKind::BytesLit(bytes), sp));
                continue;
            }

            // String literal (with {expr} interpolation)
            if ch == '"' {
                self.advance();
                let parts = self.lex_string(sp)?;
                tokens.push(Token::new(TokenKind::StrLit(parts), sp));
                continue;
            }

            // Char literal
            if ch == '\'' {
                self.advance();
                let c = self.lex_char(sp)?;
                tokens.push(Token::new(TokenKind::CharLit(c), sp));
                continue;
            }

            // Numbers (with optional unit suffixes)
            if ch.is_ascii_digit() {
                let tok = self.lex_number(sp)?;
                tokens.push(tok);
                continue;
            }

            // Identifiers & keywords
            if is_ident_start(ch) {
                let tok = self.lex_ident(sp);
                tokens.push(tok);
                continue;
            }

            // Multi-char and single-char punctuation
            let tok = self.lex_punct(sp, &mut delimiter_depth)?;
            tokens.push(tok);
        }

        let eof_span = self.span();
        if !matches!(
            tokens.last().map(|t| &t.kind),
            None | Some(TokenKind::Newline) | Some(TokenKind::Indent) | Some(TokenKind::Dedent)
        ) {
            tokens.push(Token::new(TokenKind::Newline, eof_span));
        }
        while indent_stack.len() > 1 {
            indent_stack.pop();
            tokens.push(Token::new(TokenKind::Dedent, eof_span));
        }
        tokens.push(Token::new(TokenKind::Eof, eof_span));
        let _ = self.src;
        Ok(tokens)
    }

    fn line_ends_with_colon(&self) -> bool {
        let mut i = self.pos;
        let mut last_non_ws = None;
        while i < self.chars.len() {
            let c = self.chars[i];
            if c == '\n' || c == '#' {
                break;
            }
            if c != ' ' && c != '\t' && c != '\r' {
                last_non_ws = Some(c);
            }
            i += 1;
        }
        last_non_ws == Some(':')
    }

    fn next_nonblank_starts_with_dot(&self) -> bool {
        let mut i = self.pos;
        while i < self.chars.len() {
            let c = self.chars[i];
            if c == ' ' || c == '\t' || c == '\r' || c == '\n' {
                i += 1;
                continue;
            }
            if c == '#' {
                while i < self.chars.len() && self.chars[i] != '\n' {
                    i += 1;
                }
                continue;
            }
            if c == '.' && self.chars.get(i + 1).copied() != Some('.') {
                // Check if this `.sel:` line ends with ':' (style rule, not method chain)
                let mut j = i;
                let mut last_non_ws = None;
                while j < self.chars.len() && self.chars[j] != '\n' && self.chars[j] != '#' {
                    if !matches!(self.chars[j], ' ' | '\t' | '\r') {
                        last_non_ws = Some(self.chars[j]);
                    }
                    j += 1;
                }
                return last_non_ws != Some(':');
            }
            return false;
        }
        false
    }

    fn lex_raw_string(&mut self, start: Span) -> BsResult<String> {
        let mut out = String::new();
        while let Some(c) = self.advance() {
            if c == '"' {
                return Ok(out);
            }
            out.push(c);
        }
        Err(BsError::new("L-102", "unterminated raw string literal").with_span(start))
    }

    fn lex_bytes_string(&mut self, start: Span) -> BsResult<Vec<u8>> {
        let mut out = Vec::new();
        while let Some(c) = self.advance() {
            match c {
                '"' => return Ok(out),
                '\\' => {
                    let esc = self.lex_escape(start)?;
                    let mut buf = [0u8; 4];
                    out.extend_from_slice(esc.encode_utf8(&mut buf).as_bytes());
                }
                other => {
                    let mut buf = [0u8; 4];
                    out.extend_from_slice(other.encode_utf8(&mut buf).as_bytes());
                }
            }
        }
        Err(BsError::new("L-102", "unterminated byte string literal").with_span(start))
    }

    fn lex_string(&mut self, start: Span) -> BsResult<Vec<StringPart>> {
        let mut parts = Vec::new();
        let mut buf = String::new();
        while let Some(c) = self.advance() {
            match c {
                '"' => {
                    if !buf.is_empty() || parts.is_empty() {
                        parts.push(StringPart::Literal(buf));
                    }
                    return Ok(parts);
                }
                '\\' => {
                    let esc = self.lex_escape(start)?;
                    buf.push(esc);
                }
                '{' => {
                    if !buf.is_empty() {
                        parts.push(StringPart::Literal(std::mem::take(&mut buf)));
                    }
                    let mut expr_src = String::new();
                    let mut depth = 1usize;
                    let mut in_str = false;
                    let mut in_escaped_str = false;
                    let mut escape = false;
                    while let Some(ec) = self.advance() {
                        if in_str {
                            if in_escaped_str && !escape && ec == '\\' && self.peek() == Some('"') {
                                self.advance();
                                expr_src.push('"');
                                in_str = false;
                                in_escaped_str = false;
                                continue;
                            }
                            expr_src.push(ec);
                            if escape {
                                escape = false;
                            } else if ec == '\\' {
                                escape = true;
                            } else if ec == '"' && !in_escaped_str {
                                in_str = false;
                            }
                            continue;
                        }
                        if ec == '\\' && self.peek() == Some('"') {
                            self.advance();
                            in_str = true;
                            in_escaped_str = true;
                            expr_src.push('"');
                        } else if ec == '"' {
                            in_str = true;
                            in_escaped_str = false;
                            expr_src.push(ec);
                        } else if ec == '{' {
                            depth += 1;
                            expr_src.push(ec);
                        } else if ec == '}' {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                            expr_src.push(ec);
                        } else {
                            expr_src.push(ec);
                        }
                    }
                    if depth != 0 {
                        return Err(BsError::new(
                            "L-103",
                            "unterminated string interpolation '{...}'",
                        )
                        .with_span(start));
                    }
                    parts.push(StringPart::Expr(expr_src));
                }
                other => buf.push(other),
            }
        }
        Err(BsError::new("L-102", "unterminated string literal").with_span(start))
    }

    fn lex_escape(&mut self, start: Span) -> BsResult<char> {
        let Some(c) = self.advance() else {
            return Err(
                BsError::new("L-102", "unexpected end of file in escape sequence").with_span(start),
            );
        };
        match c {
            '"' => Ok('"'),
            '\'' => Ok('\''),
            '\\' => Ok('\\'),
            'n' => Ok('\n'),
            't' => Ok('\t'),
            'r' => Ok('\r'),
            '0' => Ok('\0'),
            '{' => Ok('{'),
            '}' => Ok('}'),
            other => Err(
                BsError::new("L-104", format!("unknown escape sequence '\\{}'", other))
                    .with_span(start),
            ),
        }
    }

    fn lex_char(&mut self, start: Span) -> BsResult<char> {
        let ch = match self.advance() {
            Some('\\') => self.lex_escape(start)?,
            Some('\'') => {
                return Err(BsError::new("L-102", "empty character literal").with_span(start))
            }
            Some(c) => c,
            None => {
                return Err(BsError::new("L-102", "unterminated character literal").with_span(start))
            }
        };
        if self.advance() != Some('\'') {
            return Err(BsError::new("L-102", "unterminated character literal").with_span(start));
        }
        Ok(ch)
    }

    fn lex_number(&mut self, start: Span) -> BsResult<Token> {
        if self.peek() == Some('0') && matches!(self.peek_n(1), Some('x') | Some('X')) {
            self.advance();
            self.advance();
            let mut hex = String::new();
            while let Some(c) = self.peek() {
                if c.is_ascii_hexdigit() {
                    hex.push(c);
                    self.advance();
                } else if c == '_' {
                    self.advance();
                } else {
                    break;
                }
            }
            if hex.is_empty() {
                return Err(BsError::new("L-105", "expected hex digits after 0x").with_span(start));
            }
            let val = i64::from_str_radix(&hex, 16)
                .map_err(|_| BsError::new("L-105", "integer literal overflow").with_span(start))?;
            let unit = self.lex_optional_unit();
            return Ok(Token::new(TokenKind::IntLit(val, unit), start));
        }

        if self.peek() == Some('0') && matches!(self.peek_n(1), Some('b') | Some('B')) {
            self.advance();
            self.advance();
            let mut bin = String::new();
            while let Some(c) = self.peek() {
                if c == '0' || c == '1' {
                    bin.push(c);
                    self.advance();
                } else if c == '_' {
                    self.advance();
                } else {
                    break;
                }
            }
            if bin.is_empty() {
                return Err(
                    BsError::new("L-105", "expected binary digits after 0b").with_span(start)
                );
            }
            let val = i64::from_str_radix(&bin, 2)
                .map_err(|_| BsError::new("L-105", "integer literal overflow").with_span(start))?;
            let unit = self.lex_optional_unit();
            return Ok(Token::new(TokenKind::IntLit(val, unit), start));
        }

        let mut num = String::new();
        let mut is_float = false;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                num.push(c);
                self.advance();
            } else if c == '_' {
                self.advance();
            } else {
                break;
            }
        }

        // Only treat '.' as decimal if followed by an ASCII digit (preserves 0..10 and 1.abs())
        if self.peek() == Some('.') && self.peek_n(1).is_some_and(|c| c.is_ascii_digit()) {
            is_float = true;
            num.push('.');
            self.advance();
            while let Some(c) = self.peek() {
                if c.is_ascii_digit() {
                    num.push(c);
                    self.advance();
                } else if c == '_' {
                    self.advance();
                } else {
                    break;
                }
            }
        }

        // Exponent
        if matches!(self.peek(), Some('e') | Some('E'))
            && (self.peek_n(1).is_some_and(|c| c.is_ascii_digit())
                || (matches!(self.peek_n(1), Some('+') | Some('-'))
                    && self.peek_n(2).is_some_and(|c| c.is_ascii_digit())))
        {
            is_float = true;
            num.push(self.advance().unwrap());
            if matches!(self.peek(), Some('+') | Some('-')) {
                num.push(self.advance().unwrap());
            }
            while let Some(c) = self.peek() {
                if c.is_ascii_digit() {
                    num.push(c);
                    self.advance();
                } else if c == '_' {
                    self.advance();
                } else {
                    break;
                }
            }
        }

        let unit = self.lex_optional_unit();
        if is_float {
            let val: f64 = num
                .parse()
                .map_err(|_| BsError::new("L-105", "invalid float literal").with_span(start))?;
            Ok(Token::new(TokenKind::FloatLit(val, unit), start))
        } else {
            let val: i64 = num
                .parse()
                .map_err(|_| BsError::new("L-105", "integer literal overflow").with_span(start))?;
            Ok(Token::new(TokenKind::IntLit(val, unit), start))
        }
    }

    fn lex_optional_unit(&mut self) -> Option<String> {
        let first = self.peek()?;
        if first == '%' {
            self.advance();
            return Some("pct".to_string());
        }
        if !first.is_ascii_alphabetic() && first != 'µ' {
            return None;
        }
        // Peek ahead at the first atom to verify it is a valid unit atom and not e.g. `and` or unknown suffix.
        let mut probe_len = 0;
        let mut atom = String::new();
        while let Some(c) = self.peek_n(probe_len) {
            if c.is_ascii_alphanumeric() || c == 'µ' {
                atom.push(c);
                probe_len += 1;
            } else {
                break;
            }
        }
        if !is_known_unit_atom(&atom) {
            return None;
        }
        // Consume first atom
        let mut unit = String::new();
        for _ in 0..probe_len {
            unit.push(self.advance().unwrap());
        }
        // Optional ^exp
        self.consume_unit_exponent(&mut unit);
        // Optional (*|/) atom [^exp] with NO spaces
        while matches!(self.peek(), Some('*') | Some('/')) {
            if !self.peek_n(1).is_some_and(|c| c.is_ascii_alphabetic()) {
                break;
            }
            // Check atom after operator
            let mut next_atom = String::new();
            let mut k = 1usize;
            while let Some(c) = self.peek_n(k) {
                if c.is_ascii_alphanumeric() {
                    next_atom.push(c);
                    k += 1;
                } else {
                    break;
                }
            }
            if !is_known_unit_atom(&next_atom) {
                break;
            }
            unit.push(self.advance().unwrap()); // * or /
            for _ in 0..next_atom.len() {
                unit.push(self.advance().unwrap());
            }
            self.consume_unit_exponent(&mut unit);
        }
        Some(unit)
    }

    fn consume_unit_exponent(&mut self, unit: &mut String) {
        if self.peek() != Some('^') {
            return;
        }
        if self.peek_n(1).is_some_and(|c| c.is_ascii_digit()) {
            unit.push(self.advance().unwrap());
            while let Some(c) = self.peek() {
                if c.is_ascii_digit() {
                    unit.push(self.advance().unwrap());
                } else {
                    break;
                }
            }
        } else if self.peek_n(1) == Some('-') && self.peek_n(2).is_some_and(|c| c.is_ascii_digit())
        {
            unit.push(self.advance().unwrap());
            unit.push(self.advance().unwrap());
            while let Some(c) = self.peek() {
                if c.is_ascii_digit() {
                    unit.push(self.advance().unwrap());
                } else {
                    break;
                }
            }
        }
    }

    fn lex_ident(&mut self, start: Span) -> Token {
        let mut s = String::new();
        while let Some(c) = self.peek() {
            if is_ident_continue(c) {
                s.push(c);
                self.advance();
            } else {
                break;
            }
        }
        if let Some(kw) = keyword_from_str(&s) {
            return Token::new(kw, start);
        }
        let first = s.chars().next().unwrap();
        if first.is_uppercase() {
            Token::new(TokenKind::UpperIdent(s), start)
        } else {
            Token::new(TokenKind::Ident(s), start)
        }
    }

    fn lex_punct(&mut self, sp: Span, delim_depth: &mut usize) -> BsResult<Token> {
        let ch = self.advance().unwrap();
        let kind = match ch {
            ':' => {
                if self.peek() == Some('-') {
                    self.advance();
                    TokenKind::ColonDash
                } else {
                    TokenKind::Colon
                }
            }
            ',' => TokenKind::Comma,
            '@' => TokenKind::AtSign,
            '$' => TokenKind::Dollar,
            '≤' => TokenKind::LtEq,
            '^' => TokenKind::Caret,
            '%' => TokenKind::Percent,
            '(' => {
                *delim_depth += 1;
                TokenKind::LParen
            }
            ')' => {
                *delim_depth = delim_depth.saturating_sub(1);
                TokenKind::RParen
            }
            '[' => {
                *delim_depth += 1;
                TokenKind::LBracket
            }
            ']' => {
                *delim_depth = delim_depth.saturating_sub(1);
                TokenKind::RBracket
            }
            '{' => {
                *delim_depth += 1;
                TokenKind::LBrace
            }
            '}' => {
                *delim_depth = delim_depth.saturating_sub(1);
                TokenKind::RBrace
            }
            '.' => {
                if self.peek() == Some('.') {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        TokenKind::DotDotEq
                    } else {
                        TokenKind::DotDot
                    }
                } else {
                    TokenKind::Dot
                }
            }
            '+' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenKind::PlusEq
                } else {
                    TokenKind::Plus
                }
            }
            '-' => {
                if self.peek() == Some('>') {
                    self.advance();
                    TokenKind::Arrow
                } else if self.peek() == Some('=') {
                    self.advance();
                    TokenKind::MinusEq
                } else {
                    TokenKind::Minus
                }
            }
            '*' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenKind::StarEq
                } else {
                    TokenKind::Star
                }
            }
            '/' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenKind::SlashEq
                } else {
                    TokenKind::Slash
                }
            }
            '=' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenKind::EqEq
                } else if self.peek() == Some('>') {
                    self.advance();
                    TokenKind::FatArrow
                } else {
                    TokenKind::Eq
                }
            }
            '!' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenKind::NotEq
                } else {
                    TokenKind::Bang
                }
            }
            '<' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenKind::LtEq
                } else {
                    TokenKind::Lt
                }
            }
            '>' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenKind::GtEq
                } else {
                    TokenKind::Gt
                }
            }
            '|' => {
                if self.peek() == Some('|') {
                    self.advance();
                    TokenKind::PipePipe
                } else {
                    TokenKind::Pipe
                }
            }
            '&' => {
                // Check for &mut
                if self.peek_word("mut") {
                    for _ in 0..3 {
                        self.advance();
                    }
                    TokenKind::AmpMut
                } else {
                    TokenKind::Amp
                }
            }
            '?' => {
                if self.peek() == Some('?') {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        TokenKind::QEq
                    } else {
                        TokenKind::QuestionQ
                    }
                } else {
                    TokenKind::Question
                }
            }
            other => {
                return Err(
                    BsError::new("L-101", format!("unexpected character '{}'", other))
                        .with_span(sp),
                );
            }
        };
        Ok(Token::new(kind, sp))
    }

    fn peek_word(&self, word: &str) -> bool {
        let chars: Vec<char> = word.chars().collect();
        for (i, &c) in chars.iter().enumerate() {
            if self.peek_n(i) != Some(c) {
                return false;
            }
        }
        !self.peek_n(chars.len()).is_some_and(is_ident_continue)
    }
}

fn is_ident_start(c: char) -> bool {
    c == '_' || c.is_alphabetic()
}

fn is_ident_continue(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

fn is_continuation_token(kind: &TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Comma
            | TokenKind::And
            | TokenKind::Or
            | TokenKind::QuestionQ
            | TokenKind::Eq
            | TokenKind::PlusEq
            | TokenKind::MinusEq
            | TokenKind::StarEq
            | TokenKind::SlashEq
            | TokenKind::QEq
            | TokenKind::Arrow
            | TokenKind::Uses
            | TokenKind::Plus
            | TokenKind::Minus
            | TokenKind::Star
            | TokenKind::Slash
            | TokenKind::Percent
            | TokenKind::Caret
            | TokenKind::EqEq
            | TokenKind::NotEq
            | TokenKind::Lt
            | TokenKind::LtEq
            | TokenKind::Gt
            | TokenKind::GtEq
            | TokenKind::DotDot
            | TokenKind::DotDotEq
            | TokenKind::Pipe
    )
}
