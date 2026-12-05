//! Type expression and generic/size-index parser.

use bs_diagnostics::{BsError, BsResult};

use crate::ast::TypeExpr;
use crate::parser::Parser;
use crate::token::TokenKind;

impl Parser {
    pub fn parse_type_expr(&mut self) -> BsResult<TypeExpr> {
        let mut ty = match self.peek().clone() {
            TokenKind::Bang => {
                self.advance();
                TypeExpr::Never
            }
            TokenKind::Streamed => {
                self.advance();
                TypeExpr::Streamed(Box::new(self.parse_type_expr()?))
            }
            TokenKind::LParen => {
                self.advance();
                if self.at(&TokenKind::RParen) {
                    self.advance();
                    TypeExpr::Unit
                } else {
                    let first = self.parse_type_expr()?;
                    if self.at(&TokenKind::Comma) {
                        let mut elems = vec![first];
                        while self.at(&TokenKind::Comma) {
                            self.advance();
                            if self.at(&TokenKind::RParen) {
                                break;
                            }
                            elems.push(self.parse_type_expr()?);
                        }
                        self.expect(&TokenKind::RParen, "expected ')'")?;
                        TypeExpr::Tuple(elems)
                    } else {
                        self.expect(&TokenKind::RParen, "expected ')'")?;
                        first
                    }
                }
            }
            TokenKind::LBracket => {
                self.advance();
                let first = self.parse_type_expr()?;
                if self.at(&TokenKind::Colon) {
                    self.advance();
                    let val = self.parse_type_expr()?;
                    self.expect(&TokenKind::RBracket, "expected ']'")?;
                    TypeExpr::Map(Box::new(first), Box::new(val))
                } else {
                    self.expect(&TokenKind::RBracket, "expected ']'")?;
                    TypeExpr::List(Box::new(first))
                }
            }
            TokenKind::Amp => {
                self.advance();
                TypeExpr::Borrow {
                    mutable: false,
                    inner: Box::new(self.parse_type_expr()?),
                }
            }
            TokenKind::AmpMut => {
                self.advance();
                TypeExpr::Borrow {
                    mutable: true,
                    inner: Box::new(self.parse_type_expr()?),
                }
            }
            TokenKind::Fn => {
                self.advance();
                self.expect(&TokenKind::LParen, "expected '(' in fn type")?;
                let mut params = Vec::new();
                while !self.at(&TokenKind::RParen) {
                    params.push(self.parse_type_expr()?);
                    if self.at(&TokenKind::Comma) {
                        self.advance();
                    } else {
                        break;
                    }
                }
                self.expect(&TokenKind::RParen, "expected ')' in fn type")?;
                let ret = if self.at(&TokenKind::Arrow) {
                    self.advance();
                    Some(Box::new(self.parse_type_expr()?))
                } else {
                    None
                };
                let uses = self.parse_optional_uses()?.unwrap_or_default();
                TypeExpr::Fn { params, ret, uses }
            }
            TokenKind::Ident(_) | TokenKind::UpperIdent(_) => {
                let mut name = self.expect_ident_any()?;
                while matches!(
                    self.peek(),
                    TokenKind::Star | TokenKind::Slash | TokenKind::Caret
                ) {
                    if self.at(&TokenKind::Caret) {
                        self.advance();
                        if self.at(&TokenKind::LParen) {
                            // Support rational unit exponents like `m^(1/2)` or `s^(-2)`
                            self.advance();
                            name.push_str("^(");
                            if self.at(&TokenKind::Minus) {
                                self.advance();
                                name.push('-');
                            }
                            if let TokenKind::IntLit(n, _) = self.peek().clone() {
                                self.advance();
                                name.push_str(&n.to_string());
                            }
                            if self.at(&TokenKind::Slash) {
                                self.advance();
                                name.push('/');
                                if let TokenKind::IntLit(d, _) = self.peek().clone() {
                                    self.advance();
                                    name.push_str(&d.to_string());
                                }
                            }
                            self.expect(&TokenKind::RParen, "expected ')' in unit exponent")?;
                            name.push(')');
                        } else {
                            let neg = if self.at(&TokenKind::Minus) {
                                self.advance();
                                "-"
                            } else {
                                ""
                            };
                            if let TokenKind::IntLit(n, _) = self.peek().clone() {
                                self.advance();
                                name.push('^');
                                name.push_str(neg);
                                name.push_str(&n.to_string());
                            }
                        }
                    } else {
                        let op = if self.at(&TokenKind::Star) { '*' } else { '/' };
                        self.advance();
                        let rhs = self.expect_ident_any()?;
                        name.push(op);
                        name.push_str(&rhs);
                    }
                }
                let args = if self.at(&TokenKind::Lt) {
                    self.advance();
                    let mut g = Vec::new();
                    while !self.at(&TokenKind::Gt) && !self.at(&TokenKind::Eof) {
                        if matches!(self.peek(), TokenKind::IntLit(_, _)) {
                            if let TokenKind::IntLit(n, _) = self.advance().kind {
                                g.push(TypeExpr::Named(n.to_string(), vec![]));
                            }
                        } else if matches!(
                            self.peek(),
                            TokenKind::Ident(s) if s == "by" || s == "index" || s == "max"
                        ) {
                            let _ = self.advance();
                            if self.at(&TokenKind::Colon) {
                                self.advance();
                            }
                            continue;
                        } else {
                            g.push(self.parse_type_expr()?);
                        }
                        if self.at(&TokenKind::Comma) {
                            self.advance();
                        } else if matches!(self.peek(), TokenKind::Ident(s) if s == "by") {
                            continue;
                        } else {
                            break;
                        }
                    }
                    self.expect(&TokenKind::Gt, "expected '>'")?;
                    g
                } else {
                    Vec::new()
                };
                TypeExpr::Named(name, args)
            }
            other => {
                return Err(BsError::new(
                    "P-103",
                    format!("expected type expression, found {other:?}"),
                )
                .with_span(self.current_span()));
            }
        };
        while self.at(&TokenKind::Question) {
            self.advance();
            ty = TypeExpr::Optional(Box::new(ty));
        }
        Ok(ty)
    }

    pub(crate) fn parse_optional_generic_params(&mut self) -> BsResult<Vec<String>> {
        if !self.at(&TokenKind::Lt) {
            return Ok(Vec::new());
        }
        self.advance();
        let mut params = Vec::new();
        while !self.at(&TokenKind::Gt) && !self.at(&TokenKind::Eof) {
            let name = self.expect_ident_any()?;
            if self.at(&TokenKind::Colon) {
                self.advance();
                let _ = self.expect_ident_any()?;
                while self.at(&TokenKind::Plus) {
                    self.advance();
                    let _ = self.expect_ident_any()?;
                }
            }
            params.push(name);
            if self.at(&TokenKind::Comma) {
                self.advance();
            } else {
                break;
            }
        }
        self.expect(&TokenKind::Gt, "expected '>' closing generic parameters")?;
        Ok(params)
    }

    pub(crate) fn parse_optional_uses(&mut self) -> BsResult<Option<Vec<String>>> {
        if !self.at(&TokenKind::Uses) {
            return Ok(None);
        }
        self.advance();
        self.expect(&TokenKind::LBrace, "expected '{' after uses")?;
        let mut caps = Vec::new();
        while !self.at(&TokenKind::RBrace) {
            if self.at(&TokenKind::Star) {
                self.advance();
                caps.push("*".to_string());
            } else {
                caps.push(self.expect_ident_any()?);
            }
            if self.at(&TokenKind::Comma) {
                self.advance();
            } else {
                break;
            }
        }
        self.expect(&TokenKind::RBrace, "expected '}' closing uses")?;
        Ok(Some(caps))
    }
}
