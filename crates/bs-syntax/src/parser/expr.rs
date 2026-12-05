//! Pratt / precedence-climbing expression parser preserving full spans and generic type args.

use bs_diagnostics::{BsError, BsResult, Span};

use crate::ast::{
    Arg, AssignOp, BinOp, Block, Expr, ExprKind, MatchArm, Param, Pattern, StrInterpPart, TypeExpr,
    UnaryOp,
};
use crate::parser::Parser;
use crate::token::{StringPart, TokenKind};

impl Parser {
    pub fn parse_expr(&mut self) -> BsResult<Expr> {
        self.parse_assignment()
    }

    fn parse_assignment(&mut self) -> BsResult<Expr> {
        let expr = self.parse_ternary()?;
        let op = match self.peek() {
            TokenKind::Eq => AssignOp::Assign,
            TokenKind::PlusEq => AssignOp::AddAssign,
            TokenKind::MinusEq => AssignOp::SubAssign,
            TokenKind::StarEq => AssignOp::MulAssign,
            TokenKind::SlashEq => AssignOp::DivAssign,
            TokenKind::QEq => AssignOp::CoalesceAssign,
            _ => return Ok(expr),
        };
        let span = self.current_span();
        self.advance();
        let value = self.parse_assignment()?;
        Ok(Expr::new(
            ExprKind::Assign {
                op,
                target: Box::new(expr),
                value: Box::new(value),
            },
            span,
        ))
    }

    fn parse_ternary(&mut self) -> BsResult<Expr> {
        let cond = self.parse_coalesce()?;
        if self.at(&TokenKind::Question)
            && self.peek_n(1) != &TokenKind::Newline
            && !matches!(
                self.peek_n(1),
                TokenKind::RParen
                    | TokenKind::RBracket
                    | TokenKind::Comma
                    | TokenKind::Colon
                    | TokenKind::Dedent
                    | TokenKind::Eof
                    | TokenKind::Eq
                    | TokenKind::Dot
            )
        {
            // Disambiguate ternary `cond ? a : b` vs postfix `expr?` (try operator)
            let saved = self.pos;
            self.advance(); // ?
            if let Ok(then_expr) = self.parse_coalesce() {
                if self.at(&TokenKind::Colon) {
                    let span = cond.span;
                    self.advance();
                    let else_expr = self.parse_ternary()?;
                    return Ok(Expr::new(
                        ExprKind::Ternary {
                            cond: Box::new(cond),
                            then_expr: Box::new(then_expr),
                            else_expr: Box::new(else_expr),
                        },
                        span,
                    ));
                }
            }
            self.pos = saved;
        }
        Ok(cond)
    }

    fn parse_coalesce(&mut self) -> BsResult<Expr> {
        let mut expr = self.parse_or()?;
        while self.at(&TokenKind::QuestionQ) {
            let span = self.current_span();
            self.advance();
            let rhs = self.parse_or()?;
            expr = Expr::new(
                ExprKind::Binary {
                    op: BinOp::Coalesce,
                    left: Box::new(expr),
                    right: Box::new(rhs),
                },
                span,
            );
        }
        Ok(expr)
    }

    fn parse_or(&mut self) -> BsResult<Expr> {
        let mut expr = self.parse_and()?;
        while self.at(&TokenKind::Or) {
            let span = self.current_span();
            self.advance();
            let rhs = self.parse_and()?;
            expr = Expr::new(
                ExprKind::Binary {
                    op: BinOp::Or,
                    left: Box::new(expr),
                    right: Box::new(rhs),
                },
                span,
            );
        }
        Ok(expr)
    }

    fn parse_and(&mut self) -> BsResult<Expr> {
        let mut expr = self.parse_bit_or()?;
        while self.at(&TokenKind::And) {
            let span = self.current_span();
            self.advance();
            let rhs = self.parse_bit_or()?;
            expr = Expr::new(
                ExprKind::Binary {
                    op: BinOp::And,
                    left: Box::new(expr),
                    right: Box::new(rhs),
                },
                span,
            );
        }
        Ok(expr)
    }

    fn parse_bit_or(&mut self) -> BsResult<Expr> {
        let mut expr = self.parse_bit_xor()?;
        while self.at(&TokenKind::Pipe) {
            let span = self.current_span();
            self.advance();
            let rhs = self.parse_bit_xor()?;
            expr = Expr::new(
                ExprKind::Binary {
                    op: BinOp::BitOr,
                    left: Box::new(expr),
                    right: Box::new(rhs),
                },
                span,
            );
        }
        Ok(expr)
    }

    fn parse_bit_xor(&mut self) -> BsResult<Expr> {
        let mut expr = self.parse_bit_and()?;
        while self.at(&TokenKind::Tilde) {
            let span = self.current_span();
            self.advance();
            let rhs = self.parse_bit_and()?;
            expr = Expr::new(
                ExprKind::Binary {
                    op: BinOp::BitXor,
                    left: Box::new(expr),
                    right: Box::new(rhs),
                },
                span,
            );
        }
        Ok(expr)
    }

    fn parse_bit_and(&mut self) -> BsResult<Expr> {
        let mut expr = self.parse_cmp()?;
        while self.at(&TokenKind::Amp) {
            let span = self.current_span();
            self.advance();
            let rhs = self.parse_cmp()?;
            expr = Expr::new(
                ExprKind::Binary {
                    op: BinOp::BitAnd,
                    left: Box::new(expr),
                    right: Box::new(rhs),
                },
                span,
            );
        }
        Ok(expr)
    }

    fn parse_cmp(&mut self) -> BsResult<Expr> {
        let expr = self.parse_range()?;
        let op = match self.peek() {
            TokenKind::EqEq => BinOp::Eq,
            TokenKind::NotEq => BinOp::NotEq,
            TokenKind::Lt => BinOp::Lt,
            TokenKind::LtEq => BinOp::LtEq,
            TokenKind::Gt => BinOp::Gt,
            TokenKind::GtEq => BinOp::GtEq,
            _ => return Ok(expr),
        };
        let span = self.current_span();
        self.advance();
        let rhs = self.parse_range()?;
        if matches!(
            self.peek(),
            TokenKind::EqEq
                | TokenKind::NotEq
                | TokenKind::Lt
                | TokenKind::LtEq
                | TokenKind::Gt
                | TokenKind::GtEq
        ) {
            return Err(BsError::new(
                "P-104",
                "chained comparisons are forbidden in BetterScript; use 'and' explicitly",
            )
            .with_span(self.current_span()));
        }
        Ok(Expr::new(
            ExprKind::Binary {
                op,
                left: Box::new(expr),
                right: Box::new(rhs),
            },
            span,
        ))
    }

    fn parse_range(&mut self) -> BsResult<Expr> {
        let expr = self.parse_add()?;
        if matches!(self.peek(), TokenKind::DotDot | TokenKind::DotDotEq) {
            let inclusive = self.at(&TokenKind::DotDotEq);
            let span = self.current_span();
            self.advance();
            let end = self.parse_add()?;
            return Ok(Expr::new(
                ExprKind::Range {
                    start: Box::new(expr),
                    end: Box::new(end),
                    inclusive,
                },
                span,
            ));
        }
        Ok(expr)
    }

    pub(crate) fn parse_add(&mut self) -> BsResult<Expr> {
        let mut expr = self.parse_mul()?;
        while matches!(self.peek(), TokenKind::Plus | TokenKind::Minus) {
            let op = if self.at(&TokenKind::Plus) {
                BinOp::Add
            } else {
                BinOp::Sub
            };
            let span = self.current_span();
            self.advance();
            let rhs = self.parse_mul()?;
            expr = Expr::new(
                ExprKind::Binary {
                    op,
                    left: Box::new(expr),
                    right: Box::new(rhs),
                },
                span,
            );
        }
        Ok(expr)
    }

    fn parse_mul(&mut self) -> BsResult<Expr> {
        let mut expr = self.parse_unary()?;
        while matches!(
            self.peek(),
            TokenKind::Star | TokenKind::Slash | TokenKind::Percent
        ) {
            let op = match self.peek() {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                _ => BinOp::Mod,
            };
            let span = self.current_span();
            self.advance();
            let rhs = self.parse_unary()?;
            expr = Expr::new(
                ExprKind::Binary {
                    op,
                    left: Box::new(expr),
                    right: Box::new(rhs),
                },
                span,
            );
        }
        Ok(expr)
    }

    fn parse_unary(&mut self) -> BsResult<Expr> {
        let span = self.current_span();
        match self.peek() {
            TokenKind::Minus => {
                self.advance();
                let inner = self.parse_unary()?;
                Ok(Expr::new(
                    ExprKind::Unary {
                        op: UnaryOp::Neg,
                        expr: Box::new(inner),
                    },
                    span,
                ))
            }
            TokenKind::Not => {
                self.advance();
                let inner = self.parse_unary()?;
                Ok(Expr::new(
                    ExprKind::Unary {
                        op: UnaryOp::Not,
                        expr: Box::new(inner),
                    },
                    span,
                ))
            }
            TokenKind::Bnot => {
                self.advance();
                let inner = self.parse_unary()?;
                Ok(Expr::new(
                    ExprKind::Unary {
                        op: UnaryOp::Bnot,
                        expr: Box::new(inner),
                    },
                    span,
                ))
            }
            TokenKind::Amp => {
                self.advance();
                let inner = self.parse_unary()?;
                Ok(Expr::new(
                    ExprKind::Unary {
                        op: UnaryOp::Borrow,
                        expr: Box::new(inner),
                    },
                    span,
                ))
            }
            TokenKind::AmpMut => {
                self.advance();
                let inner = self.parse_unary()?;
                Ok(Expr::new(
                    ExprKind::Unary {
                        op: UnaryOp::BorrowMut,
                        expr: Box::new(inner),
                    },
                    span,
                ))
            }
            _ => self.parse_pow(),
        }
    }

    fn parse_pow(&mut self) -> BsResult<Expr> {
        let base = self.parse_postfix()?;
        if self.at(&TokenKind::Caret) {
            let span = self.current_span();
            self.advance();
            let exp = self.parse_unary()?;
            return Ok(Expr::new(
                ExprKind::Binary {
                    op: BinOp::Pow,
                    left: Box::new(base),
                    right: Box::new(exp),
                },
                span,
            ));
        }
        Ok(base)
    }

    fn parse_postfix(&mut self) -> BsResult<Expr> {
        let mut expr = self.parse_primary()?;
        loop {
            let span = self.current_span();
            if self.at(&TokenKind::Dot) {
                self.advance();
                // Support tuple field index like `pair.0` as well as method/field names
                if let TokenKind::IntLit(idx, None) = self.peek().clone() {
                    self.advance();
                    expr = Expr::new(
                        ExprKind::Field {
                            expr: Box::new(expr),
                            name: idx.to_string(),
                        },
                        span,
                    );
                    continue;
                }
                let name = self.expect_ident_any()?;
                let type_args = self.try_parse_call_type_args();
                if self.at(&TokenKind::LParen) {
                    let args = self.parse_arg_list()?;
                    expr = Expr::new(
                        ExprKind::MethodCall {
                            expr: Box::new(expr),
                            method: name,
                            type_args,
                            args,
                        },
                        span,
                    );
                } else {
                    expr = Expr::new(
                        ExprKind::Field {
                            expr: Box::new(expr),
                            name,
                        },
                        span,
                    );
                }
            } else if self.at(&TokenKind::Lt) {
                let type_args = self.try_parse_call_type_args();
                if !type_args.is_empty() && self.at(&TokenKind::LParen) {
                    let args = self.parse_arg_list()?;
                    expr = Expr::new(
                        ExprKind::Call {
                            callee: Box::new(expr),
                            type_args,
                            args,
                        },
                        span,
                    );
                } else {
                    break;
                }
            } else if self.at(&TokenKind::LParen) {
                let args = self.parse_arg_list()?;
                expr = Expr::new(
                    ExprKind::Call {
                        callee: Box::new(expr),
                        type_args: Vec::new(),
                        args,
                    },
                    span,
                );
            } else if self.at(&TokenKind::LBracket) {
                self.advance();
                let idx = self.parse_expr()?;
                self.expect(&TokenKind::RBracket, "expected ']'")?;
                expr = Expr::new(
                    ExprKind::Index {
                        expr: Box::new(expr),
                        index: Box::new(idx),
                    },
                    span,
                );
            } else if self.at(&TokenKind::Question)
                && matches!(
                    self.peek_n(1),
                    TokenKind::Newline
                        | TokenKind::Dedent
                        | TokenKind::Eof
                        | TokenKind::RParen
                        | TokenKind::RBracket
                        | TokenKind::Comma
                        | TokenKind::Dot
                        | TokenKind::Eq
                )
            {
                self.advance();
                expr = Expr::new(ExprKind::Try(Box::new(expr)), span);
            } else if self.at(&TokenKind::Bang) {
                return Err(BsError::new(
                    "P-105",
                    "postfix '!' is reserved in expressions; use 'not' for negation or '?' for error propagation",
                )
                .with_span(span));
            } else {
                break;
            }
        }
        Ok(expr)
    }

    /// Backtracking parse of `<Type1, Type2>` ONLY when followed by `(`.
    /// Ensures `x < y` comparisons never get confused with generic calls.
    fn try_parse_call_type_args(&mut self) -> Vec<TypeExpr> {
        if !self.at(&TokenKind::Lt) {
            return Vec::new();
        }
        let saved = self.pos;
        self.advance(); // <
        let mut args = Vec::new();
        while !self.at(&TokenKind::Gt) && !self.at(&TokenKind::Eof) {
            match self.parse_type_expr() {
                Ok(t) => args.push(t),
                Err(_) => {
                    self.pos = saved;
                    return Vec::new();
                }
            }
            if self.at(&TokenKind::Comma) {
                self.advance();
            } else if matches!(
                self.peek(),
                TokenKind::IntLit(_, _) | TokenKind::FloatLit(_, _)
            ) {
                // Allow space-separated numeric color components e.g. oklch(65% 0.19 260)
                continue;
            } else {
                break;
            }
        }
        if self.at(&TokenKind::Gt) && self.peek_n(1) == &TokenKind::LParen {
            self.advance(); // >
            args
        } else {
            self.pos = saved;
            Vec::new()
        }
    }

    pub(crate) fn parse_arg_list(&mut self) -> BsResult<Vec<Arg>> {
        self.expect(&TokenKind::LParen, "expected '('")?;
        let mut args = Vec::new();
        while !self.at(&TokenKind::RParen) && !self.at(&TokenKind::Eof) {
            let name = if matches!(self.peek(), TokenKind::Ident(_))
                && self.peek_n(1) == &TokenKind::Colon
            {
                let n = self.expect_ident_any()?;
                self.advance();
                Some(n)
            } else {
                None
            };
            let value = self.parse_expr()?;
            args.push(Arg { name, value });
            if self.at(&TokenKind::Comma) {
                self.advance();
            } else if matches!(
                self.peek(),
                TokenKind::IntLit(_, _) | TokenKind::FloatLit(_, _)
            ) {
                // Allow space-separated numeric color components e.g. oklch(65% 0.19 260)
                continue;
            } else {
                break;
            }
        }
        self.expect(&TokenKind::RParen, "expected ')'")?;
        Ok(args)
    }

    pub(crate) fn parse_primary(&mut self) -> BsResult<Expr> {
        let span = self.current_span();
        match self.peek().clone() {
            TokenKind::IntLit(v, unit) => {
                self.advance();
                Ok(Expr::new(ExprKind::Int(v, unit), span))
            }
            TokenKind::FloatLit(v, unit) => {
                self.advance();
                Ok(Expr::new(ExprKind::Float(v, unit), span))
            }
            TokenKind::DecimalLit(s, unit) => {
                self.advance();
                Ok(Expr::new(ExprKind::Decimal(s, unit), span))
            }
            TokenKind::BoolLit(b) => {
                self.advance();
                Ok(Expr::new(ExprKind::Bool(b), span))
            }
            TokenKind::CharLit(c) => {
                self.advance();
                Ok(Expr::new(ExprKind::Char(c), span))
            }
            TokenKind::RawStrLit(s) => {
                self.advance();
                Ok(Expr::new(ExprKind::RawStr(s), span))
            }
            TokenKind::BytesLit(b) => {
                self.advance();
                Ok(Expr::new(ExprKind::Bytes(b), span))
            }
            TokenKind::StrLit(parts) => {
                self.advance();
                let mut out = Vec::with_capacity(parts.len());
                for part in parts {
                    match part {
                        StringPart::Literal(s) => out.push(StrInterpPart::Literal(s)),
                        StringPart::Expr(src) => {
                            let e = Parser::parse_expr_str(&src)?;
                            out.push(StrInterpPart::Expr(e));
                        }
                    }
                }
                Ok(Expr::new(ExprKind::Str(out), span))
            }
            TokenKind::Dollar => {
                self.advance();
                let group = self.expect_ident_any()?;
                self.expect(&TokenKind::Dot, "expected '.' in $group.token")?;
                let name = self.expect_ident_any()?;
                Ok(Expr::new(ExprKind::TokenRef { group, name }, span))
            }
            TokenKind::Start if self.peek_n(1) == &TokenKind::LParen => {
                self.advance();
                self.advance();
                let inner = self.parse_expr()?;
                self.expect(&TokenKind::RParen, "expected ')' after start(expr)")?;
                Ok(Expr::new(ExprKind::Start(Box::new(inner)), span))
            }
            TokenKind::Start => {
                self.advance();
                Ok(Expr::new(ExprKind::Ident("start".into()), span))
            }
            TokenKind::Await => {
                self.advance();
                let inner = self.parse_unary()?;
                Ok(Expr::new(ExprKind::Await(Box::new(inner)), span))
            }
            TokenKind::Query if self.peek_n(1) == &TokenKind::LParen => self.parse_query_expr(span),
            TokenKind::Grad if self.peek_n(1) == &TokenKind::LParen => self.parse_grad_expr(span),
            TokenKind::Declassify => self.parse_declassify_expr(span),
            TokenKind::Async if matches!(self.peek_n(1), TokenKind::Pipe | TokenKind::PipePipe) => {
                self.advance();
                self.parse_closure(true, span)
            }
            TokenKind::Ident(s) => {
                self.advance();
                Ok(Expr::new(ExprKind::Ident(s), span))
            }
            TokenKind::Query
            | TokenKind::Grad
            | TokenKind::Plural
            | TokenKind::Open
            | TokenKind::Style
            | TokenKind::Logic
            | TokenKind::View
            | TokenKind::Default
            | TokenKind::Key
            | TokenKind::At
            | TokenKind::From
            | TokenKind::UnitKw
            | TokenKind::Route
            | TokenKind::Cost
            | TokenKind::Remove
            | TokenKind::Choice => {
                let name = self.expect_ident_any()?;
                Ok(Expr::new(ExprKind::Ident(name), span))
            }
            TokenKind::UpperIdent(s) => {
                self.advance();
                if self.at(&TokenKind::LParen) && self.looks_like_struct_lit() {
                    let args = self.parse_arg_list()?;
                    let fields = args
                        .into_iter()
                        .filter_map(|a| a.name.map(|k| (k, a.value)))
                        .collect();
                    return Ok(Expr::new(ExprKind::StructLit { name: s, fields }, span));
                }
                Ok(Expr::new(ExprKind::Ident(s), span))
            }
            TokenKind::Panic => {
                self.advance();
                self.expect(&TokenKind::LParen, "expected '(' after panic")?;
                let msg = self.parse_expr()?;
                self.expect(&TokenKind::RParen, "expected ')' after panic message")?;
                Ok(Expr::new(ExprKind::Panic(Box::new(msg)), span))
            }
            TokenKind::LParen => {
                self.advance();
                if self.at(&TokenKind::RParen) {
                    self.advance();
                    return Ok(Expr::new(ExprKind::UnitLit, span));
                }
                let first = self.parse_expr()?;
                if self.at(&TokenKind::Comma) {
                    let mut elems = vec![first];
                    while self.at(&TokenKind::Comma) {
                        self.advance();
                        if self.at(&TokenKind::RParen) {
                            break;
                        }
                        elems.push(self.parse_expr()?);
                    }
                    self.expect(&TokenKind::RParen, "expected ')'")?;
                    Ok(Expr::new(ExprKind::Tuple(elems), span))
                } else {
                    self.expect(&TokenKind::RParen, "expected ')'")?;
                    Ok(first)
                }
            }
            TokenKind::LBracket => {
                self.advance();
                if self.at(&TokenKind::RBracket) {
                    self.advance();
                    return Ok(Expr::new(ExprKind::List(Vec::new()), span));
                }
                if self.at(&TokenKind::Colon) {
                    self.advance();
                    self.expect(&TokenKind::RBracket, "expected ']' for empty map '[:]'")?;
                    return Ok(Expr::new(ExprKind::Map(Vec::new()), span));
                }
                let first = self.parse_expr()?;
                if self.at(&TokenKind::Colon) {
                    self.advance();
                    let v = self.parse_expr()?;
                    let mut entries = vec![(first, v)];
                    while self.at(&TokenKind::Comma) {
                        self.advance();
                        if self.at(&TokenKind::RBracket) {
                            break;
                        }
                        let k = self.parse_expr()?;
                        self.expect(&TokenKind::Colon, "expected ':' in map literal")?;
                        let val = self.parse_expr()?;
                        entries.push((k, val));
                    }
                    self.expect(&TokenKind::RBracket, "expected ']'")?;
                    Ok(Expr::new(ExprKind::Map(entries), span))
                } else {
                    let mut elems = vec![first];
                    while self.at(&TokenKind::Comma) {
                        self.advance();
                        if self.at(&TokenKind::RBracket) {
                            break;
                        }
                        elems.push(self.parse_expr()?);
                    }
                    self.expect(&TokenKind::RBracket, "expected ']'")?;
                    Ok(Expr::new(ExprKind::List(elems), span))
                }
            }
            TokenKind::If => self.parse_if_expr(),
            TokenKind::Match => self.parse_match_expr(),
            TokenKind::Pipe | TokenKind::PipePipe => self.parse_closure(false, span),
            TokenKind::Transaction => {
                self.advance();
                self.expect(&TokenKind::Colon, "expected ':' after transaction")?;
                let block = self.parse_block_or_inline()?;
                Ok(Expr::new(ExprKind::Transaction(block), span))
            }
            TokenKind::Handle => {
                self.advance();
                let cap = self.expect_upper_ident()?;
                self.expect(&TokenKind::With, "expected 'with' in handle")?;
                let handler = self.parse_expr()?;
                self.expect(&TokenKind::Colon, "expected ':' after handle header")?;
                let body = self.parse_block_or_inline()?;
                Ok(Expr::new(
                    ExprKind::Handle {
                        cap,
                        handler: Box::new(handler),
                        body,
                    },
                    span,
                ))
            }
            other => Err(
                BsError::new("P-103", format!("expected expression, found {other:?}"))
                    .with_span(span),
            ),
        }
    }

    fn parse_query_expr(&mut self, span: Span) -> BsResult<Expr> {
        self.advance(); // query
        self.expect(&TokenKind::LParen, "expected '(' after query")?;
        let mut vars = Vec::new();
        if self.at(&TokenKind::Pipe) {
            self.advance();
            while !self.at(&TokenKind::Pipe) {
                vars.push(self.expect_ident_any()?);
                if self.at(&TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
            self.expect(&TokenKind::Pipe, "expected '|' in query lambda")?;
        }
        let body = self.parse_expr()?;
        self.expect(&TokenKind::RParen, "expected ')' closing query")?;
        match body.kind {
            ExprKind::Call { callee, args, .. } => {
                let rel = match callee.kind {
                    ExprKind::Ident(name) => name,
                    _ => {
                        return Err(BsError::new(
                            "P-103",
                            "expected relation name inside query(...)",
                        )
                        .with_span(body.span))
                    }
                };
                let arg_exprs = args.into_iter().map(|a| a.value).collect();
                Ok(Expr::new(
                    ExprKind::Query {
                        vars,
                        rel,
                        args: arg_exprs,
                    },
                    span,
                ))
            }
            _ => Err(
                BsError::new("P-103", "expected relation call inside query(|v| rel(...))")
                    .with_span(span),
            ),
        }
    }

    fn parse_grad_expr(&mut self, span: Span) -> BsResult<Expr> {
        self.advance(); // grad
        self.expect(&TokenKind::LParen, "expected '(' after grad")?;
        let func = self.parse_expr()?;
        let at = if self.at(&TokenKind::Comma) {
            self.advance();
            if (self.at(&TokenKind::At) || matches!(self.peek(), TokenKind::Ident(s) if s == "at"))
                && self.peek_n(1) == &TokenKind::Colon
            {
                self.advance();
                self.advance();
            }
            Some(Box::new(self.parse_expr()?))
        } else {
            None
        };
        self.expect(&TokenKind::RParen, "expected ')' closing grad")?;
        Ok(Expr::new(
            ExprKind::Grad {
                func: Box::new(func),
                at,
            },
            span,
        ))
    }

    fn parse_declassify_expr(&mut self, span: Span) -> BsResult<Expr> {
        self.advance(); // declassify
        let tier = if self.at(&TokenKind::At) {
            self.advance();
            let _ = self.expect_ident_any()?; // tier
            self.expect(&TokenKind::LParen, "expected '('")?;
            let t = self.expect_ident_any()?;
            self.expect(&TokenKind::RParen, "expected ')'")?;
            Some(t)
        } else {
            None
        };
        if self.at(&TokenKind::LParen) && tier.is_none() {
            self.advance();
            let inner = self.parse_expr()?;
            let mut why = None;
            while self.at(&TokenKind::Comma) {
                self.advance();
                let k = self.expect_ident_any()?;
                self.expect(&TokenKind::Colon, "expected ':'")?;
                let v = self.parse_expr()?;
                if (k == "why" || k == "reason")
                    && matches!(&v.kind, ExprKind::Str(ps) if matches!(ps.first(), Some(StrInterpPart::Literal(_))))
                {
                    if let ExprKind::Str(ps) = &v.kind {
                        if let Some(StrInterpPart::Literal(s)) = ps.first() {
                            why = Some(s.clone());
                        }
                    }
                }
            }
            self.expect(&TokenKind::RParen, "expected ')'")?;
            return Ok(Expr::new(
                ExprKind::Declassify {
                    tier,
                    expr: Box::new(inner),
                    why,
                },
                span,
            ));
        }

        let expr = self.parse_coalesce()?;
        let mut why = None;
        if self.at(&TokenKind::Comma) {
            self.advance();
            let _ = self.expect_ident_any()?;
            self.expect(&TokenKind::Colon, "expected ':'")?;
            why = Some(self.expect_str_literal()?);
        }
        let body = if self.at(&TokenKind::Colon) {
            self.advance();
            self.parse_expr()?
        } else {
            expr
        };
        Ok(Expr::new(
            ExprKind::Declassify {
                tier,
                expr: Box::new(body),
                why,
            },
            span,
        ))
    }

    fn parse_closure(&mut self, is_async: bool, span: Span) -> BsResult<Expr> {
        let params = if self.at(&TokenKind::PipePipe) {
            self.advance();
            Vec::new()
        } else {
            self.expect(&TokenKind::Pipe, "expected '|'")?;
            let mut ps = Vec::new();
            while !self.at(&TokenKind::Pipe) {
                let pname = self.expect_ident_any()?;
                let pty = if self.at(&TokenKind::Colon) {
                    self.advance();
                    Some(self.parse_type_expr()?)
                } else {
                    None
                };
                ps.push(Param {
                    name: pname,
                    ty: pty,
                    default: None,
                });
                if self.at(&TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
            self.expect(&TokenKind::Pipe, "expected '|' closing closure parameters")?;
            ps
        };
        let body = if self.at(&TokenKind::Colon) {
            self.advance();
            Expr::new(ExprKind::Block(self.parse_block_or_inline()?), span)
        } else {
            self.parse_expr()?
        };
        Ok(Expr::new(
            ExprKind::Closure {
                is_async,
                params,
                body: Box::new(body),
            },
            span,
        ))
    }

    fn looks_like_struct_lit(&self) -> bool {
        if self.peek() != &TokenKind::LParen {
            return false;
        }
        matches!(self.peek_n(1), TokenKind::Ident(_)) && self.peek_n(2) == &TokenKind::Colon
    }

    fn parse_if_expr(&mut self) -> BsResult<Expr> {
        let span = self.current_span();
        self.expect(&TokenKind::If, "expected 'if'")?;
        if self.at(&TokenKind::Let) {
            self.advance();
            let pattern = self.parse_pattern()?;
            self.expect(&TokenKind::Eq, "expected '=' in if let")?;
            let expr = self.parse_expr()?;
            self.expect(&TokenKind::Colon, "expected ':' after if let")?;
            let then_block = self.parse_block_or_inline()?;
            let else_branch = self.parse_optional_else()?;
            return Ok(Expr::new(
                ExprKind::IfLet {
                    pattern,
                    expr: Box::new(expr),
                    then_block,
                    else_branch,
                },
                span,
            ));
        }

        let cond = self.parse_expr()?;
        if self.at(&TokenKind::Then) {
            self.advance();
            let then_branch = self.parse_expr()?;
            self.expect(
                &TokenKind::Else,
                "expected 'else' in 'if ... then ... else'",
            )?;
            let else_branch = self.parse_expr()?;
            return Ok(Expr::new(
                ExprKind::If {
                    cond: Box::new(cond),
                    then_branch: Box::new(then_branch),
                    else_branch: Some(Box::new(else_branch)),
                },
                span,
            ));
        }

        self.expect(
            &TokenKind::Colon,
            "expected ':' or 'then' after if condition",
        )?;
        let then_block = self.parse_block_or_inline()?;
        let then_branch = Expr::new(ExprKind::Block(then_block), span);
        let else_branch = self.parse_optional_else()?;
        Ok(Expr::new(
            ExprKind::If {
                cond: Box::new(cond),
                then_branch: Box::new(then_branch),
                else_branch,
            },
            span,
        ))
    }

    fn parse_optional_else(&mut self) -> BsResult<Option<Box<Expr>>> {
        let saved = self.pos;
        self.skip_newlines();
        if !self.at(&TokenKind::Else) {
            self.pos = saved;
            return Ok(None);
        }
        let span = self.current_span();
        self.advance();
        if self.at(&TokenKind::If) {
            Ok(Some(Box::new(self.parse_if_expr()?)))
        } else {
            self.expect(&TokenKind::Colon, "expected ':' after 'else'")?;
            let block = self.parse_block_or_inline()?;
            Ok(Some(Box::new(Expr::new(ExprKind::Block(block), span))))
        }
    }

    fn parse_match_expr(&mut self) -> BsResult<Expr> {
        let span = self.current_span();
        self.expect(&TokenKind::Match, "expected 'match'")?;
        let expr = self.parse_expr()?;
        self.expect(&TokenKind::Colon, "expected ':' after match expression")?;
        self.expect(&TokenKind::Newline, "expected newline after match ':'")?;
        self.expect(&TokenKind::Indent, "expected indented match arms")?;
        let mut arms = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) || self.at(&TokenKind::Eof) {
                break;
            }
            if self.at(&TokenKind::Case) {
                self.advance();
                let pattern = self.parse_pattern()?;
                let guard = if self.at(&TokenKind::When) {
                    self.advance();
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                self.expect(&TokenKind::Colon, "expected ':' after match case")?;
                let body = self.parse_arm_body()?;
                arms.push(MatchArm {
                    pattern,
                    guard,
                    body,
                });
            } else if self.at(&TokenKind::Default) {
                self.advance();
                self.expect(&TokenKind::Colon, "expected ':' after default")?;
                let body = self.parse_arm_body()?;
                arms.push(MatchArm {
                    pattern: Pattern::Wildcard,
                    guard: None,
                    body,
                });
            } else {
                return Err(
                    BsError::new("P-103", "expected 'case' or 'default' in match")
                        .with_span(self.current_span()),
                );
            }
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected dedent after match")?;
        Ok(Expr::new(
            ExprKind::Match {
                expr: Box::new(expr),
                arms,
            },
            span,
        ))
    }

    fn parse_arm_body(&mut self) -> BsResult<Expr> {
        let span = self.current_span();
        if self.at(&TokenKind::Newline) {
            Ok(Expr::new(ExprKind::Block(self.parse_block()?), span))
        } else {
            self.parse_expr()
        }
    }

    pub(crate) fn parse_block_or_inline(&mut self) -> BsResult<Block> {
        let span = self.current_span();
        if self.at(&TokenKind::Newline) {
            self.parse_block()
        } else {
            let s = self.parse_stmt()?;
            match s {
                crate::ast::Stmt::Expr(e) => Ok(Block {
                    stmts: Vec::new(),
                    tail: Some(Box::new(e)),
                    span,
                }),
                other => Ok(Block {
                    stmts: vec![other],
                    tail: None,
                    span,
                }),
            }
        }
    }

    pub(crate) fn parse_block(&mut self) -> BsResult<Block> {
        let span = self.current_span();
        self.expect(&TokenKind::Newline, "expected newline before block")?;
        self.expect(&TokenKind::Indent, "expected indented block")?;
        let mut stmts = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) || self.at(&TokenKind::Eof) {
                break;
            }
            stmts.push(self.parse_stmt()?);
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected dedent closing block")?;
        let tail = if let Some(crate::ast::Stmt::Expr(_)) = stmts.last() {
            if let Some(crate::ast::Stmt::Expr(e)) = stmts.pop() {
                Some(Box::new(e))
            } else {
                None
            }
        } else {
            None
        };
        Ok(Block { stmts, tail, span })
    }
}
