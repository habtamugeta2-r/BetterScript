//! Layout-sensitive UTF-8 lexer for BetterScript.
//!
//! Enforces:
//! - Spaces-only indentation (`P-102` on leading tabs)
//! - Consistent dedent alignment (`P-101`)
//! - Operator/comma/delimiter/`and`/`or`/`.` method-chain continuation
//! - Adjacent unit suffixes on numbers (`120m`, `45deg`, `50%`, `2.5kg`)
//! - Interpolated strings (`"hi {name}"`), raw strings (`r"..."`), byte strings (`b"..."`)

use bs_diagnostics::{BsError, BsResult, Span};

use crate::token::{keyword_from_str, StringPart, Token, TokenKind};

pub struct Lexer {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
}

impl Lexer {
    pub fn lex(source: &str) -> BsResult<Vec<Token>> {
        let mut lexer = Self {
            chars: source.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
        };
        lexer.tokenize()
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_n(&self, n: usize) -> Option<char> {
        self.chars.get(self.pos + n).copied()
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

    fn span_here(&self, len: usize) -> Span {
        Span::with_len(self.line, self.col, len.max(1))
    }

    pub fn tokenize_source(src: &str) -> BsResult<Vec<Token>> {
        Self::lex(src)
    }

    fn tokenize(&mut self) -> BsResult<Vec<Token>> {
        let mut tokens: Vec<Token> = Vec::new();
        let mut indent_stack: Vec<usize> = vec![0];
        let mut block_open_lines: Vec<usize> = vec![1];
        let mut delim_depth: usize = 0;
        let mut at_line_start = true;
        let mut continued_from_prev_line = false;

        while self.pos < self.chars.len() {
            if at_line_start {
                let line_num = self.line;
                let mut indent = 0usize;
                loop {
                    match self.peek() {
                        Some(' ') => {
                            self.advance();
                            indent += 1;
                        }
                        Some('\t') => {
                            return Err(BsError::new(
                                "P-102",
                                "tabs are forbidden in indentation; use spaces (canonical width: 4)",
                            )
                            .with_span(Span::with_len(line_num, indent + 1, 1)));
                        }
                        _ => break,
                    }
                }

                // Skip `\r\n` / empty lines / plain `#` comments without altering layout
                match self.peek() {
                    Some('\r') if self.peek_n(1) == Some('\n') => {
                        self.advance();
                        self.advance();
                        continue;
                    }
                    Some('\n') => {
                        self.advance();
                        continue;
                    }
                    Some('#') if self.peek_n(1) == Some('#') && self.peek_n(2) == Some('#') => {
                        // Doc comment `###` participates in layout when indented or at column 1
                    }
                    Some('#') => {
                        while let Some(c) = self.peek() {
                            if c == '\n' {
                                break;
                            }
                            self.advance();
                        }
                        if self.peek() == Some('\n') {
                            self.advance();
                        }
                        continue;
                    }
                    None => break,
                    _ => {}
                }

                let starts_with_dot = self.peek() == Some('.')
                    && self.peek_n(1) != Some('.')
                    && !self.line_ends_with_colon();
                let suppress_layout =
                    delim_depth > 0 || continued_from_prev_line || starts_with_dot;

                if !suppress_layout {
                    let top = *indent_stack.last().unwrap_or(&0);
                    if indent > top {
                        indent_stack.push(indent);
                        block_open_lines.push(line_num);
                        tokens.push(Token::new(
                            TokenKind::Indent,
                            Span::with_len(line_num, 1, indent.max(1)),
                        ));
                    } else if indent < top {
                        while indent < *indent_stack.last().unwrap_or(&0) {
                            indent_stack.pop();
                            block_open_lines.pop();
                            tokens.push(Token::new(
                                TokenKind::Dedent,
                                Span::with_len(line_num, 1, 1),
                            ));
                        }
                        if indent != *indent_stack.last().unwrap_or(&0) {
                            let open_line = *block_open_lines.last().unwrap_or(&1);
                            return Err(BsError::new(
                                "P-101",
                                format!(
                                    "inconsistent indentation (column {indent} does not match any outer block opened at line {open_line})"
                                ),
                            )
                            .with_span(Span::with_len(line_num, 1, indent.max(1))));
                        }
                    }
                }
                at_line_start = false;
            }

            // Skip horizontal whitespace within a line
            match self.peek() {
                Some(' ' | '\t' | '\r') => {
                    self.advance();
                    continue;
                }
                Some('\\') => {
                    let sp = Span::with_len(self.line, self.col, 1);
                    self.advance();
                    while matches!(self.peek(), Some(' ' | '\t' | '\r')) {
                        self.advance();
                    }
                    if self.peek() == Some('\n') {
                        self.advance();
                        at_line_start = true;
                        continued_from_prev_line = true;
                        continue;
                    }
                    return Err(BsError::new(
                        "L-101",
                        "unexpected '\\' outside string or line continuation",
                    )
                    .with_span(sp));
                }
                Some('\n') => {
                    let sp = Span::with_len(self.line, self.col, 1);
                    let last_kind = tokens.last().map(|t| &t.kind);
                    let after_colon = matches!(last_kind, Some(TokenKind::Colon));
                    let next_starts_dot = !after_colon && self.next_nonblank_starts_with_dot();
                    let continues = last_kind.is_some_and(is_continuation_token) || next_starts_dot;
                    continued_from_prev_line = continues;
                    self.advance();
                    at_line_start = true;
                    if delim_depth == 0
                        && !continues
                        && !matches!(
                            tokens.last().map(|t| &t.kind),
                            None | Some(TokenKind::Newline | TokenKind::Indent | TokenKind::Dedent)
                        )
                    {
                        tokens.push(Token::new(TokenKind::Newline, sp));
                    }
                    continue;
                }
                Some('#') => {
                    let sp = Span::with_len(self.line, self.col, 3);
                    if self.peek_n(1) == Some('#') && self.peek_n(2) == Some('#') {
                        self.advance();
                        self.advance();
                        self.advance();
                        if self.peek() == Some(' ') {
                            self.advance();
                        }
                        let mut text = String::new();
                        while let Some(c) = self.peek() {
                            if c == '\n' {
                                break;
                            }
                            text.push(c);
                            self.advance();
                        }
                        tokens.push(Token::new(TokenKind::DocComment(text), sp));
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
                None => break,
                _ => {}
            }

            let tok = self.lex_token()?;
            match tok.kind {
                TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace => delim_depth += 1,
                TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace => {
                    delim_depth = delim_depth.saturating_sub(1);
                }
                _ => {}
            }
            continued_from_prev_line = false;
            tokens.push(tok);
        }

        // Emit trailing newline if non-empty and not ending cleanly, then close all open blocks
        let eof_span = Span::with_len(self.line, self.col, 1);
        if !matches!(
            tokens.last().map(|t| &t.kind),
            None | Some(TokenKind::Newline | TokenKind::Dedent | TokenKind::Indent)
        ) {
            tokens.push(Token::new(TokenKind::Newline, eof_span));
        }
        while indent_stack.len() > 1 {
            indent_stack.pop();
            tokens.push(Token::new(TokenKind::Dedent, eof_span));
        }
        tokens.push(Token::new(TokenKind::Eof, eof_span));
        Ok(tokens)
    }

    fn lex_token(&mut self) -> BsResult<Token> {
        let start_line = self.line;
        let start_col = self.col;
        let start_pos = self.pos;
        let ch = self.peek().unwrap();

        // Prefixed strings: r"..." and b"..."
        if ch == 'r' && self.peek_n(1) == Some('"') {
            self.advance(); // r
            let s = self.lex_raw_string(start_line, start_col)?;
            return Ok(Token::new(
                TokenKind::RawStrLit(s),
                Span::with_len(start_line, start_col, self.pos - start_pos),
            ));
        }
        if ch == 'b' && self.peek_n(1) == Some('"') {
            self.advance(); // b
            let bytes = self.lex_bytes_string(start_line, start_col)?;
            return Ok(Token::new(
                TokenKind::BytesLit(bytes),
                Span::with_len(start_line, start_col, self.pos - start_pos),
            ));
        }

        // String literal with interpolation
        if ch == '"' {
            let parts = self.lex_interpolated_string(start_line, start_col)?;
            return Ok(Token::new(
                TokenKind::StrLit(parts),
                Span::with_len(start_line, start_col, self.pos - start_pos),
            ));
        }

        // Char literal
        if ch == '\'' {
            let c = self.lex_char_literal(start_line, start_col)?;
            return Ok(Token::new(
                TokenKind::CharLit(c),
                Span::with_len(start_line, start_col, self.pos - start_pos),
            ));
        }

        // Numeric literal + optional immediately adjacent unit suffix
        if ch.is_ascii_digit() {
            return self.lex_number(start_line, start_col, start_pos);
        }

        // Identifiers & keywords
        if is_ident_start(ch) {
            let mut ident = String::new();
            while let Some(c) = self.peek() {
                if is_ident_continue(c) || is_superscript_char(c) {
                    ident.push(c);
                    self.advance();
                } else {
                    break;
                }
            }
            let len = self.pos - start_pos;
            let sp = Span::with_len(start_line, start_col, len);
            let kind = if let Some(kw) = keyword_from_str(&ident) {
                kw
            } else if ident.chars().next().is_some_and(|c| c.is_uppercase()) {
                TokenKind::UpperIdent(ident)
            } else {
                TokenKind::Ident(ident)
            };
            return Ok(Token::new(kind, sp));
        }

        // Punctuation & operators
        self.advance();
        let kind = match ch {
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            '[' => TokenKind::LBracket,
            ']' => TokenKind::RBracket,
            '{' => TokenKind::LBrace,
            '}' => TokenKind::RBrace,
            ',' => TokenKind::Comma,
            '~' => TokenKind::Tilde,
            '^' => TokenKind::Caret,
            '%' => TokenKind::Percent,
            '@' => TokenKind::AtSign,
            '$' => TokenKind::Dollar,
            ':' => {
                if self.peek() == Some('-') {
                    self.advance();
                    TokenKind::ColonDash
                } else {
                    TokenKind::Colon
                }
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
            '*' | '·' => {
                if ch == '*' && self.peek() == Some('=') {
                    self.advance();
                    TokenKind::StarEq
                } else {
                    TokenKind::Star
                }
            }
            '/' => {
                if self.peek() == Some('*') {
                    return Err(BsError::new(
                        "L-101",
                        "block comments '/* ... */' are not supported; use '#' line comments",
                    )
                    .with_span(Span::with_len(start_line, start_col, 2)));
                } else if self.peek() == Some('=') {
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
                } else if self.peek() == Some('>') {
                    self.advance();
                    // Treat `|>` via pipe token + parse support or ident? Let's keep Pipe or handle in parser if needed
                    TokenKind::Pipe
                } else {
                    TokenKind::Pipe
                }
            }
            '&' => {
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
                        .with_span(Span::with_len(start_line, start_col, 1)),
                );
            }
        };
        let sp = Span::with_len(start_line, start_col, self.pos - start_pos);
        Ok(Token::new(kind, sp))
    }

    fn lex_number(&mut self, line: usize, col: usize, start_pos: usize) -> BsResult<Token> {
        // Hex / binary integer literals
        if self.peek() == Some('0') && matches!(self.peek_n(1), Some('x' | 'X')) {
            self.advance();
            self.advance();
            let mut hex = String::new();
            while let Some(c) = self.peek() {
                if c.is_ascii_hexdigit() || c == '_' {
                    if c != '_' {
                        hex.push(c);
                    }
                    self.advance();
                } else {
                    break;
                }
            }
            let val = i64::from_str_radix(&hex, 16).map_err(|_| {
                BsError::new("L-102", format!("invalid hex integer literal '0x{hex}'"))
                    .with_span(Span::with_len(line, col, self.pos - start_pos))
            })?;
            let unit = self.try_lex_unit_suffix();
            return Ok(Token::new(
                TokenKind::IntLit(val, unit),
                Span::with_len(line, col, self.pos - start_pos),
            ));
        }
        if self.peek() == Some('0') && matches!(self.peek_n(1), Some('b' | 'B')) {
            self.advance();
            self.advance();
            let mut bin = String::new();
            while let Some(c) = self.peek() {
                if c == '0' || c == '1' || c == '_' {
                    if c != '_' {
                        bin.push(c);
                    }
                    self.advance();
                } else {
                    break;
                }
            }
            let val = i64::from_str_radix(&bin, 2).map_err(|_| {
                BsError::new("L-102", format!("invalid binary integer literal '0b{bin}'"))
                    .with_span(Span::with_len(line, col, self.pos - start_pos))
            })?;
            let unit = self.try_lex_unit_suffix();
            return Ok(Token::new(
                TokenKind::IntLit(val, unit),
                Span::with_len(line, col, self.pos - start_pos),
            ));
        }

        let mut num_str = String::new();
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || c == '_' {
                if c != '_' {
                    num_str.push(c);
                }
                self.advance();
            } else {
                break;
            }
        }

        let mut is_float = false;
        if self.peek() == Some('.') && self.peek_n(1).is_some_and(|c| c.is_ascii_digit()) {
            is_float = true;
            num_str.push('.');
            self.advance();
            while let Some(c) = self.peek() {
                if c.is_ascii_digit() || c == '_' {
                    if c != '_' {
                        num_str.push(c);
                    }
                    self.advance();
                } else {
                    break;
                }
            }
        }

        // Optional scientific exponent `e+3` / `e-6` only when followed by digit or +/- digit
        if matches!(self.peek(), Some('e' | 'E')) {
            let has_exp = match (self.peek_n(1), self.peek_n(2)) {
                (Some(d), _) if d.is_ascii_digit() => true,
                (Some('+' | '-'), Some(d)) if d.is_ascii_digit() => true,
                _ => false,
            };
            if has_exp {
                is_float = true;
                num_str.push('e');
                self.advance();
                if matches!(self.peek(), Some('+' | '-')) {
                    num_str.push(self.advance().unwrap());
                }
                while let Some(c) = self.peek() {
                    if c.is_ascii_digit() {
                        num_str.push(c);
                        self.advance();
                    } else {
                        break;
                    }
                }
            }
        }

        // Explicit `dec` suffix for fixed-point decimals (`12.34dec`)
        if self.peek_word("dec") {
            for _ in 0..3 {
                self.advance();
            }
            let unit = self.try_lex_unit_suffix();
            return Ok(Token::new(
                TokenKind::DecimalLit(num_str, unit),
                Span::with_len(line, col, self.pos - start_pos),
            ));
        }

        let unit = self.try_lex_unit_suffix();
        let sp = Span::with_len(line, col, self.pos - start_pos);
        if is_float {
            let val: f64 = num_str.parse().map_err(|_| {
                BsError::new("L-102", format!("invalid float literal '{num_str}'")).with_span(sp)
            })?;
            Ok(Token::new(TokenKind::FloatLit(val, unit), sp))
        } else {
            let val: i64 = num_str.parse().map_err(|_| {
                BsError::new("L-102", format!("invalid integer literal '{num_str}'")).with_span(sp)
            })?;
            Ok(Token::new(TokenKind::IntLit(val, unit), sp))
        }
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
        let mut i = self.pos + 1;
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

    fn try_lex_unit_suffix(&mut self) -> Option<String> {
        match self.peek() {
            Some('%') if !self.peek_n(1).is_some_and(|c| c.is_alphanumeric()) => {
                self.advance();
                Some("%".to_string())
            }
            Some('°') => {
                self.advance();
                Some("deg".to_string())
            }
            Some(c) if c.is_alphabetic() || c == 'µ' || c == 'Ω' => {
                let mut probe_len = 0usize;
                let mut atom = String::new();
                while let Some(ch) = self.peek_n(probe_len) {
                    if ch.is_alphanumeric() || ch == '_' || ch == 'µ' || ch == 'Ω' {
                        atom.push(ch);
                        probe_len += 1;
                    } else {
                        break;
                    }
                }
                if !bs_units::is_known_unit_atom(&atom) {
                    return None;
                }
                let mut u = String::new();
                for _ in 0..probe_len {
                    u.push(self.advance().unwrap());
                }
                self.consume_unit_exponent(&mut u);
                // Compound suffix with NO whitespace: `9.81m/s^2`, `10kg*m/s^2`
                while matches!(self.peek(), Some('*' | '·' | '/')) {
                    let mut next_atom = String::new();
                    let mut k = 1usize;
                    while let Some(ch) = self.peek_n(k) {
                        if ch.is_alphanumeric() || ch == '_' || ch == 'µ' || ch == 'Ω' {
                            next_atom.push(ch);
                            k += 1;
                        } else {
                            break;
                        }
                    }
                    if next_atom.is_empty() || !bs_units::is_known_unit_atom(&next_atom) {
                        break;
                    }
                    let op = self.advance().unwrap();
                    u.push(if op == '·' { '*' } else { op });
                    for _ in 0..next_atom.chars().count() {
                        u.push(self.advance().unwrap());
                    }
                    self.consume_unit_exponent(&mut u);
                }
                Some(u)
            }
            _ => None,
        }
    }

    fn consume_unit_exponent(&mut self, u: &mut String) {
        if self.peek() != Some('^') {
            return;
        }
        if self.peek_n(1) == Some('(') {
            let saved = self.pos;
            let saved_col = self.col;
            self.advance(); // ^
            self.advance(); // (
            let mut exp = String::from("^(");
            if self.peek() == Some('-') {
                exp.push('-');
                self.advance();
            }
            let mut has_num = false;
            while let Some(d) = self.peek() {
                if d.is_ascii_digit() {
                    has_num = true;
                    exp.push(d);
                    self.advance();
                } else {
                    break;
                }
            }
            if has_num && self.peek() == Some('/') {
                exp.push('/');
                self.advance();
                let mut has_den = false;
                while let Some(d) = self.peek() {
                    if d.is_ascii_digit() {
                        has_den = true;
                        exp.push(d);
                        self.advance();
                    } else {
                        break;
                    }
                }
                if has_den && self.peek() == Some(')') {
                    exp.push(')');
                    self.advance();
                    u.push_str(&exp);
                    return;
                }
            } else if has_num && self.peek() == Some(')') {
                exp.push(')');
                self.advance();
                u.push_str(&exp);
                return;
            }
            self.pos = saved;
            self.col = saved_col;
        } else if self
            .peek_n(1)
            .is_some_and(|c| c.is_ascii_digit() || c == '-')
        {
            let saved = self.pos;
            let saved_col = self.col;
            self.advance(); // ^
            let mut exp = String::from("^");
            if self.peek() == Some('-') {
                exp.push('-');
                self.advance();
            }
            let mut has_digits = false;
            while let Some(d) = self.peek() {
                if d.is_ascii_digit() {
                    has_digits = true;
                    exp.push(d);
                    self.advance();
                } else {
                    break;
                }
            }
            if has_digits {
                u.push_str(&exp);
            } else {
                self.pos = saved;
                self.col = saved_col;
            }
        }
    }

    fn lex_raw_string(&mut self, line: usize, col: usize) -> BsResult<String> {
        self.advance(); // opening "
        let mut s = String::new();
        while let Some(c) = self.peek() {
            if c == '"' {
                self.advance();
                return Ok(s);
            }
            s.push(c);
            self.advance();
        }
        Err(BsError::new("L-103", "unterminated raw string literal")
            .with_span(Span::with_len(line, col, 2)))
    }

    fn lex_bytes_string(&mut self, line: usize, col: usize) -> BsResult<Vec<u8>> {
        self.advance(); // opening "
        let mut out = Vec::new();
        while let Some(c) = self.peek() {
            if c == '"' {
                self.advance();
                return Ok(out);
            }
            if c == '\\' {
                self.advance();
                let esc = self.lex_escape(line, col)?;
                let mut buf = [0u8; 4];
                out.extend_from_slice(esc.encode_utf8(&mut buf).as_bytes());
            } else {
                let mut buf = [0u8; 4];
                out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
                self.advance();
            }
        }
        Err(BsError::new("L-103", "unterminated byte string literal")
            .with_span(Span::with_len(line, col, 2)))
    }

    fn lex_char_literal(&mut self, line: usize, col: usize) -> BsResult<char> {
        self.advance(); // '
        let c = match self.peek() {
            Some('\\') => {
                self.advance();
                self.lex_escape(line, col)?
            }
            Some(ch) => {
                self.advance();
                ch
            }
            None => {
                return Err(BsError::new("L-103", "unterminated character literal")
                    .with_span(Span::with_len(line, col, 1)));
            }
        };
        if self.peek() != Some('\'') {
            return Err(
                BsError::new("L-103", "unterminated or multi-char character literal")
                    .with_span(Span::with_len(line, col, 2)),
            );
        }
        self.advance();
        Ok(c)
    }

    fn lex_interpolated_string(&mut self, line: usize, col: usize) -> BsResult<Vec<StringPart>> {
        self.advance(); // opening "
        let mut parts = Vec::new();
        let mut cur = String::new();
        while let Some(c) = self.peek() {
            if c == '"' {
                self.advance();
                if !cur.is_empty() || parts.is_empty() {
                    parts.push(StringPart::Literal(cur));
                }
                return Ok(parts);
            }
            if c == '\\' {
                self.advance();
                if self.peek() == Some('{') {
                    self.advance();
                    cur.push('{');
                } else if self.peek() == Some('}') {
                    self.advance();
                    cur.push('}');
                } else {
                    cur.push(self.lex_escape(line, col)?);
                }
                continue;
            }
            if c == '{' {
                self.advance();
                if self.peek() == Some('{') {
                    self.advance();
                    cur.push('{');
                    continue;
                }
                if !cur.is_empty() {
                    parts.push(StringPart::Literal(std::mem::take(&mut cur)));
                }
                let mut expr_src = String::new();
                let mut depth = 1usize;
                let mut in_quote = false;
                let mut in_escaped_str = false;
                let mut escape = false;
                while let Some(ec) = self.peek() {
                    self.advance();
                    if in_quote {
                        if in_escaped_str && !escape && ec == '\\' && self.peek() == Some('"') {
                            self.advance();
                            expr_src.push('"');
                            in_quote = false;
                            in_escaped_str = false;
                            continue;
                        }
                        expr_src.push(ec);
                        if escape {
                            escape = false;
                        } else if ec == '\\' {
                            escape = true;
                        } else if ec == '"' && !in_escaped_str {
                            in_quote = false;
                        }
                        continue;
                    }
                    if ec == '\\' && self.peek() == Some('"') {
                        self.advance();
                        in_quote = true;
                        in_escaped_str = true;
                        expr_src.push('"');
                    } else if ec == '"' {
                        in_quote = true;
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
                    return Err(
                        BsError::new("L-103", "unterminated string interpolation '{...}'")
                            .with_span(Span::with_len(line, col, 1)),
                    );
                }
                parts.push(StringPart::Expr(expr_src));
                continue;
            }
            if c == '}' && self.peek_n(1) == Some('}') {
                self.advance();
                self.advance();
                cur.push('}');
                continue;
            }
            cur.push(c);
            self.advance();
        }
        Err(BsError::new("L-103", "unterminated string literal")
            .with_span(Span::with_len(line, col, 1)))
    }

    fn lex_escape(&mut self, line: usize, col: usize) -> BsResult<char> {
        let ch = self.advance().ok_or_else(|| {
            BsError::new("L-103", "unterminated escape sequence")
                .with_span(Span::with_len(line, col, 1))
        })?;
        match ch {
            'n' => Ok('\n'),
            'r' => Ok('\r'),
            't' => Ok('\t'),
            '\\' => Ok('\\'),
            '"' => Ok('"'),
            '\'' => Ok('\''),
            '0' => Ok('\0'),
            'u' => {
                if self.peek() != Some('{') {
                    return Err(BsError::new("L-103", "expected '{' in \\u{...} escape")
                        .with_span(self.span_here(1)));
                }
                self.advance();
                let mut hex = String::new();
                while let Some(c) = self.peek() {
                    if c == '}' {
                        break;
                    }
                    hex.push(c);
                    self.advance();
                }
                if self.peek() != Some('}') {
                    return Err(BsError::new("L-103", "unterminated \\u{...} escape")
                        .with_span(self.span_here(1)));
                }
                self.advance();
                let code = u32::from_str_radix(&hex, 16).map_err(|_| {
                    BsError::new("L-103", format!("invalid unicode scalar '{hex}'"))
                        .with_span(Span::with_len(line, col, 2))
                })?;
                char::from_u32(code).ok_or_else(|| {
                    BsError::new("L-103", format!("invalid unicode scalar 0x{hex}"))
                        .with_span(Span::with_len(line, col, 2))
                })
            }
            other => Err(
                BsError::new("L-103", format!("unknown escape sequence '\\{other}'"))
                    .with_span(Span::with_len(line, col, 2)),
            ),
        }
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

fn is_superscript_char(c: char) -> bool {
    matches!(
        c,
        '⁻' | '⁰' | '¹' | '²' | '³' | '⁴' | '⁵' | '⁶' | '⁷' | '⁸' | '⁹'
    )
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
