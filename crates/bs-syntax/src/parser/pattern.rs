//! Pattern parser for `match`, `for`, `if let`, and `while let`.

use bs_diagnostics::{BsError, BsResult};

use crate::ast::{Expr, ExprKind, Pattern, StrInterpPart, UnaryOp};
use crate::parser::Parser;
use crate::token::{StringPart, TokenKind};

impl Parser {
    pub fn parse_pattern(&mut self) -> BsResult<Pattern> {
        let first = self.parse_atom_pattern()?;
        if !self.at(&TokenKind::Pipe) {
            return Ok(first);
        }
        let mut alts = vec![first];
        while self.at(&TokenKind::Pipe) {
            self.advance();
            alts.push(self.parse_atom_pattern()?);
        }
        Ok(Pattern::Alt(alts))
    }

    fn parse_atom_pattern(&mut self) -> BsResult<Pattern> {
        let span = self.current_span();
        match self.peek().clone() {
            TokenKind::Ident(s) if s == "_" => {
                self.advance();
                Ok(Pattern::Wildcard)
            }
            TokenKind::Minus => {
                self.advance();
                let inner = self.parse_atom_pattern()?;
                if let Pattern::Literal(e) = inner {
                    Ok(Pattern::Literal(Box::new(Expr::new(
                        ExprKind::Unary {
                            op: UnaryOp::Neg,
                            expr: e,
                        },
                        span,
                    ))))
                } else {
                    Err(
                        BsError::new("P-103", "expected literal after '-' in pattern")
                            .with_span(span),
                    )
                }
            }
            TokenKind::IntLit(v, u) => {
                self.advance();
                let start = Expr::new(ExprKind::Int(v, u), span);
                if matches!(self.peek(), TokenKind::DotDot | TokenKind::DotDotEq) {
                    let inclusive = self.at(&TokenKind::DotDotEq);
                    self.advance();
                    let end = self.parse_add()?;
                    Ok(Pattern::Range {
                        start: Box::new(start),
                        end: Box::new(end),
                        inclusive,
                    })
                } else {
                    Ok(Pattern::Literal(Box::new(start)))
                }
            }
            TokenKind::FloatLit(v, u) => {
                self.advance();
                Ok(Pattern::Literal(Box::new(Expr::new(
                    ExprKind::Float(v, u),
                    span,
                ))))
            }
            TokenKind::BoolLit(b) => {
                self.advance();
                Ok(Pattern::Literal(Box::new(Expr::new(
                    ExprKind::Bool(b),
                    span,
                ))))
            }
            TokenKind::CharLit(c) => {
                self.advance();
                Ok(Pattern::Literal(Box::new(Expr::new(
                    ExprKind::Char(c),
                    span,
                ))))
            }
            TokenKind::StrLit(parts) => {
                self.advance();
                let s = parts
                    .into_iter()
                    .map(|p| match p {
                        StringPart::Literal(l) => StrInterpPart::Literal(l),
                        StringPart::Expr(e) => StrInterpPart::Literal(format!("{{{e}}}")),
                    })
                    .collect();
                Ok(Pattern::Literal(Box::new(Expr::new(
                    ExprKind::Str(s),
                    span,
                ))))
            }
            TokenKind::LParen => {
                self.advance();
                let mut pats = Vec::new();
                while !self.at(&TokenKind::RParen) {
                    pats.push(self.parse_pattern()?);
                    if self.at(&TokenKind::Comma) {
                        self.advance();
                    } else {
                        break;
                    }
                }
                self.expect(&TokenKind::RParen, "expected ')' in tuple pattern")?;
                Ok(Pattern::Tuple(pats))
            }
            TokenKind::LBracket => {
                self.advance();
                let mut pats = Vec::new();
                while !self.at(&TokenKind::RBracket) {
                    pats.push(self.parse_pattern()?);
                    if self.at(&TokenKind::Comma) {
                        self.advance();
                    } else {
                        break;
                    }
                }
                self.expect(&TokenKind::RBracket, "expected ']' in list pattern")?;
                Ok(Pattern::List(pats))
            }
            TokenKind::UpperIdent(name) => {
                self.advance();
                if self.at(&TokenKind::Dot) {
                    self.advance();
                    let variant = self.expect_upper_ident()?;
                    let fields = self.parse_optional_variant_pat_fields()?;
                    Ok(Pattern::Variant {
                        enum_name: Some(name),
                        variant,
                        fields,
                    })
                } else if self.at(&TokenKind::LParen) {
                    let fields = self.parse_optional_variant_pat_fields()?;
                    Ok(Pattern::Variant {
                        enum_name: None,
                        variant: name,
                        fields,
                    })
                } else if self.at(&TokenKind::LBrace) {
                    self.advance();
                    let mut fields = Vec::new();
                    let mut rest = false;
                    while !self.at(&TokenKind::RBrace) {
                        if self.at(&TokenKind::DotDot) {
                            self.advance();
                            rest = true;
                            break;
                        }
                        let fname = self.expect_ident_any()?;
                        let pat = if self.at(&TokenKind::Colon) {
                            self.advance();
                            self.parse_pattern()?
                        } else {
                            Pattern::Ident(fname.clone())
                        };
                        fields.push((fname, pat));
                        if self.at(&TokenKind::Comma) {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    self.expect(&TokenKind::RBrace, "expected '}' in struct pattern")?;
                    Ok(Pattern::Struct { name, fields, rest })
                } else {
                    Ok(Pattern::Variant {
                        enum_name: None,
                        variant: name,
                        fields: Vec::new(),
                    })
                }
            }
            TokenKind::Ident(s) => {
                self.advance();
                if self.at(&TokenKind::AtSign) {
                    self.advance();
                    let sub = self.parse_atom_pattern()?;
                    Ok(Pattern::BindAt(s, Box::new(sub)))
                } else if self.at(&TokenKind::Colon) {
                    self.advance();
                    let ty = self.parse_type_expr()?;
                    Ok(Pattern::TypeTest { name: s, ty })
                } else {
                    Ok(Pattern::Ident(s))
                }
            }
            other => Err(
                BsError::new("P-103", format!("unexpected token in pattern: {other:?}"))
                    .with_span(span),
            ),
        }
    }

    fn parse_optional_variant_pat_fields(&mut self) -> BsResult<Vec<Pattern>> {
        if !self.at(&TokenKind::LParen) {
            return Ok(Vec::new());
        }
        self.advance();
        let mut fields = Vec::new();
        while !self.at(&TokenKind::RParen) {
            fields.push(self.parse_pattern()?);
            if self.at(&TokenKind::Comma) {
                self.advance();
            } else {
                break;
            }
        }
        self.expect(&TokenKind::RParen, "expected ')' in variant pattern")?;
        Ok(fields)
    }
}
