//! Modular recursive-descent + layout-aware parser for BetterScript v52.0.

pub mod decl;
pub mod expr;
pub mod pattern;
pub mod type_expr;
pub mod view;

use bs_diagnostics::{BsError, BsResult, Span};

use crate::ast::{ImportDecl, ImportItem, ImportKind, Program};
use crate::lexer::Lexer;
use crate::token::{Token, TokenKind};

pub struct Parser {
    pub(crate) tokens: Vec<Token>,
    pub(crate) pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    pub fn parse_source(src: &str) -> BsResult<Program> {
        let tokens = Lexer::lex(src)?;
        let mut parser = Self::new(tokens);
        parser.parse_program()
    }

    pub fn parse_expr_str(src: &str) -> BsResult<crate::ast::Expr> {
        let tokens = Lexer::lex(src)?;
        let mut parser = Self::new(tokens);
        parser.skip_newlines();
        let e = parser.parse_expr()?;
        parser.skip_newlines();
        if !parser.at(&TokenKind::Eof) {
            return Err(
                BsError::new("P-103", "unexpected trailing tokens in expression")
                    .with_span(parser.current_span()),
            );
        }
        Ok(e)
    }

    pub(crate) fn peek(&self) -> &TokenKind {
        self.tokens
            .get(self.pos)
            .map(|t| &t.kind)
            .unwrap_or(&TokenKind::Eof)
    }

    pub(crate) fn peek_n(&self, n: usize) -> &TokenKind {
        self.tokens
            .get(self.pos + n)
            .map(|t| &t.kind)
            .unwrap_or(&TokenKind::Eof)
    }

    pub(crate) fn current_span(&self) -> Span {
        self.tokens
            .get(self.pos)
            .map(|t| t.span)
            .unwrap_or_else(Span::unknown)
    }

    pub(crate) fn at(&self, kind: &TokenKind) -> bool {
        self.peek() == kind
    }

    pub(crate) fn advance(&mut self) -> Token {
        let tok = self
            .tokens
            .get(self.pos)
            .cloned()
            .unwrap_or_else(|| Token::new(TokenKind::Eof, Span::unknown()));
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    pub(crate) fn skip_newlines(&mut self) {
        while self.at(&TokenKind::Newline) {
            self.advance();
        }
    }

    pub(crate) fn expect(&mut self, kind: &TokenKind, msg: &str) -> BsResult<Token> {
        if self.at(kind) {
            Ok(self.advance())
        } else {
            Err(
                BsError::new("P-103", format!("{msg}, found {:?}", self.peek()))
                    .with_span(self.current_span()),
            )
        }
    }

    pub(crate) fn expect_ident_any(&mut self) -> BsResult<String> {
        match self.peek().clone() {
            TokenKind::Ident(s) | TokenKind::UpperIdent(s) => {
                self.advance();
                Ok(s)
            }
            TokenKind::TypeKw => {
                self.advance();
                Ok("type".into())
            }
            TokenKind::UnitKw => {
                self.advance();
                Ok("unit".into())
            }
            TokenKind::From => {
                self.advance();
                Ok("from".into())
            }
            TokenKind::Default => {
                self.advance();
                Ok("default".into())
            }
            TokenKind::Open => {
                self.advance();
                Ok("open".into())
            }
            TokenKind::On => {
                self.advance();
                Ok("on".into())
            }
            TokenKind::Key => {
                self.advance();
                Ok("key".into())
            }
            TokenKind::At => {
                self.advance();
                Ok("at".into())
            }
            TokenKind::Style => {
                self.advance();
                Ok("style".into())
            }
            TokenKind::Logic => {
                self.advance();
                Ok("logic".into())
            }
            TokenKind::View => {
                self.advance();
                Ok("view".into())
            }
            TokenKind::State => {
                self.advance();
                Ok("state".into())
            }
            TokenKind::Store => {
                self.advance();
                Ok("store".into())
            }
            TokenKind::Route => {
                self.advance();
                Ok("route".into())
            }
            TokenKind::Cost => {
                self.advance();
                Ok("cost".into())
            }
            TokenKind::Remove => {
                self.advance();
                Ok("remove".into())
            }
            TokenKind::Invariant => {
                self.advance();
                Ok("invariant".into())
            }
            TokenKind::Choice => {
                self.advance();
                Ok("choice".into())
            }
            TokenKind::Plural => {
                self.advance();
                Ok("plural".into())
            }
            TokenKind::Use => {
                self.advance();
                Ok("use".into())
            }
            TokenKind::Start => {
                self.advance();
                Ok("start".into())
            }
            TokenKind::Query => {
                self.advance();
                Ok("query".into())
            }
            TokenKind::Grad => {
                self.advance();
                Ok("grad".into())
            }
            other => Err(
                BsError::new("P-103", format!("expected identifier, found {other:?}"))
                    .with_span(self.current_span()),
            ),
        }
    }

    pub(crate) fn expect_upper_ident(&mut self) -> BsResult<String> {
        match self.peek().clone() {
            TokenKind::UpperIdent(s) => {
                self.advance();
                Ok(s)
            }
            TokenKind::Ident(s) => {
                self.advance();
                Ok(s)
            }
            other => Err(BsError::new(
                "P-103",
                format!("expected type identifier, found {other:?}"),
            )
            .with_span(self.current_span())),
        }
    }

    pub(crate) fn expect_str_literal(&mut self) -> BsResult<String> {
        match self.peek().clone() {
            TokenKind::StrLit(parts) => {
                self.advance();
                let mut s = String::new();
                for p in parts {
                    match p {
                        crate::token::StringPart::Literal(l) => s.push_str(&l),
                        crate::token::StringPart::Expr(e) => s.push_str(&format!("{{{e}}}")),
                    }
                }
                Ok(s)
            }
            TokenKind::RawStrLit(s) => {
                self.advance();
                Ok(s)
            }
            other => Err(BsError::new(
                "P-103",
                format!("expected string literal, found {other:?}"),
            )
            .with_span(self.current_span())),
        }
    }

    fn parse_program(&mut self) -> BsResult<Program> {
        self.skip_newlines();
        let mut module = None;
        if self.at(&TokenKind::Module) {
            self.advance();
            let mut path = vec![self.expect_ident_any()?];
            while self.at(&TokenKind::Slash) {
                self.advance();
                path.push(self.expect_ident_any()?);
            }
            module = Some(path);
            self.skip_newlines();
        }

        let mut imports = Vec::new();
        while self.at(&TokenKind::Import) {
            imports.push(self.parse_import()?);
            self.skip_newlines();
        }

        let mut items = Vec::new();
        while !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Eof) {
                break;
            }
            items.push(self.parse_item()?);
            self.skip_newlines();
        }

        Ok(Program {
            module,
            imports,
            items,
        })
    }

    fn parse_import(&mut self) -> BsResult<ImportDecl> {
        let span = self.current_span();
        self.expect(&TokenKind::Import, "expected 'import'")?;
        let kind = if self.at(&TokenKind::LBrace) {
            self.advance();
            let mut list = Vec::new();
            while !self.at(&TokenKind::RBrace) {
                let is_type = if self.at(&TokenKind::TypeKw) {
                    self.advance();
                    true
                } else {
                    false
                };
                let name = self.expect_ident_any()?;
                let alias = if self.at(&TokenKind::As) {
                    self.advance();
                    Some(self.expect_ident_any()?)
                } else {
                    None
                };
                list.push(ImportItem {
                    name,
                    alias,
                    is_type,
                });
                if self.at(&TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
            self.expect(&TokenKind::RBrace, "expected '}' in import list")?;
            self.expect(&TokenKind::From, "expected 'from' in import")?;
            ImportKind::Named(list)
        } else if self.at(&TokenKind::Star) {
            self.advance();
            self.expect(&TokenKind::As, "expected 'as' after 'import *'")?;
            let ns = self.expect_ident_any()?;
            self.expect(&TokenKind::From, "expected 'from' in import")?;
            ImportKind::Namespace(ns)
        } else if matches!(self.peek(), TokenKind::StrLit(_)) {
            let from = self.expect_str_literal()?;
            return Ok(ImportDecl {
                kind: ImportKind::Named(Vec::new()),
                from,
                span,
            });
        } else {
            let name = self.expect_ident_any()?;
            self.expect(&TokenKind::From, "expected 'from' in import")?;
            ImportKind::Default(name)
        };
        let from = self.expect_str_literal()?;
        Ok(ImportDecl { kind, from, span })
    }
}
