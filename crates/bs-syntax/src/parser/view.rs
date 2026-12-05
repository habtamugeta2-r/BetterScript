//! Parser for components, behaviors, mixins, view nodes, styles, and design tokens.

use bs_diagnostics::{BsError, BsResult};

use crate::ast::{
    BehaviorDecl, ComponentDecl, Expr, ExprKind, MixinDecl, StyleItem, TokensDef, ViewDef,
    ViewNode, ViewProp, ViewPropVal,
};
use crate::parser::Parser;
use crate::token::TokenKind;

impl Parser {
    pub(crate) fn parse_component_decl(&mut self) -> BsResult<ComponentDecl> {
        self.advance(); // component
        let name = self.expect_upper_ident()?;
        let params = if self.at(&TokenKind::LParen) {
            self.parse_param_list()?
        } else {
            Vec::new()
        };
        let uses = self.parse_optional_uses()?.unwrap_or_default();
        self.expect(&TokenKind::Colon, "expected ':' after component header")?;
        self.expect(&TokenKind::Newline, "expected newline")?;
        self.expect(&TokenKind::Indent, "expected indented component facets")?;

        let mut logic = Vec::new();
        let mut view = Vec::new();
        let mut style_theme = None;
        let mut style = Vec::new();

        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            if self.at(&TokenKind::Logic) {
                self.advance();
                self.expect(&TokenKind::Colon, "expected ':' after logic")?;
                logic.extend(self.parse_logic_block()?);
            } else if self.at(&TokenKind::View) {
                self.advance();
                self.expect(&TokenKind::Colon, "expected ':' after view")?;
                view.extend(self.parse_view_block()?);
            } else if self.at(&TokenKind::Style) {
                self.advance();
                if self.at(&TokenKind::Using) {
                    self.advance();
                    style_theme = Some(self.expect_upper_ident()?);
                } else if matches!(self.peek(), TokenKind::UpperIdent(_)) {
                    style_theme = Some(self.expect_upper_ident()?);
                }
                self.expect(&TokenKind::Colon, "expected ':' after style")?;
                style.extend(self.parse_style_block()?);
            } else if matches!(
                self.peek(),
                TokenKind::State
                    | TokenKind::Derived
                    | TokenKind::Store
                    | TokenKind::Effect
                    | TokenKind::Invariant
                    | TokenKind::Fn
                    | TokenKind::Async
                    | TokenKind::On
                    | TokenKind::Const
                    | TokenKind::Let
                    | TokenKind::Lens
                    | TokenKind::TypeKw
                    | TokenKind::Rel
            ) {
                logic.push(self.parse_item()?);
            } else {
                return Err(BsError::new(
                    "P-103",
                    format!(
                        "expected 'logic', 'view', or 'style' facet in component, found {:?}",
                        self.peek()
                    ),
                )
                .with_span(self.current_span()));
            }
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected end of component")?;
        Ok(ComponentDecl {
            name,
            params,
            uses,
            logic,
            view,
            style_theme,
            style,
        })
    }

    pub(crate) fn parse_logic_block(&mut self) -> BsResult<Vec<crate::ast::Item>> {
        self.expect(&TokenKind::Newline, "expected newline after logic:")?;
        self.expect(&TokenKind::Indent, "expected indented logic items")?;
        let mut items = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            items.push(self.parse_item()?);
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected end of logic facet")?;
        Ok(items)
    }

    pub(crate) fn parse_behavior_decl(&mut self) -> BsResult<BehaviorDecl> {
        let span = self.current_span();
        self.advance();
        let name = self.expect_upper_ident()?;
        let generics = self.parse_optional_generic_params()?;
        let params = if self.at(&TokenKind::LParen) {
            self.parse_param_list()?
        } else {
            Vec::new()
        };
        let uses = self.parse_optional_uses()?.unwrap_or_default();
        self.expect(&TokenKind::Colon, "expected ':'")?;
        self.expect(&TokenKind::Newline, "expected newline")?;
        self.expect(&TokenKind::Indent, "expected indent")?;
        let mut logic = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            if self.at(&TokenKind::Logic) {
                self.advance();
                self.expect(&TokenKind::Colon, "expected ':'")?;
                logic.extend(self.parse_logic_block()?);
            } else {
                logic.push(self.parse_item()?);
            }
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected dedent")?;
        Ok(BehaviorDecl {
            name,
            generics,
            params,
            uses,
            logic,
            span,
        })
    }

    pub(crate) fn parse_mixin_decl(&mut self) -> BsResult<MixinDecl> {
        let span = self.current_span();
        self.advance();
        let name = self.expect_upper_ident()?;
        let mut base = None;
        let params = if self.at(&TokenKind::LParen) {
            if matches!(self.peek_n(1), TokenKind::UpperIdent(_))
                && !matches!(self.peek_n(2), TokenKind::Colon)
            {
                self.advance(); // '('
                base = Some(self.expect_upper_ident()?);
                let mut rest = Vec::new();
                if self.at(&TokenKind::Comma) {
                    self.advance();
                    while !self.at(&TokenKind::RParen) && !self.at(&TokenKind::Eof) {
                        let pname = self.expect_ident_any()?;
                        let pty = if self.at(&TokenKind::Colon) {
                            self.advance();
                            Some(self.parse_type_expr()?)
                        } else {
                            None
                        };
                        let pdef = if self.at(&TokenKind::Eq) {
                            self.advance();
                            Some(self.parse_expr()?)
                        } else {
                            None
                        };
                        rest.push(crate::ast::Param {
                            name: pname,
                            ty: pty,
                            default: pdef,
                        });
                        if self.at(&TokenKind::Comma) {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                }
                self.expect(&TokenKind::RParen, "expected ')' after mixin header")?;
                rest
            } else {
                self.parse_param_list()?
            }
        } else {
            Vec::new()
        };
        self.expect(&TokenKind::Colon, "expected ':'")?;
        let items = self.parse_style_block()?;
        Ok(MixinDecl {
            name,
            base,
            params,
            items,
            span,
        })
    }

    pub(crate) fn parse_view_def(&mut self) -> BsResult<ViewDef> {
        let span = self.current_span();
        self.advance(); // view
        let (name, params, uses) = if matches!(self.peek(), TokenKind::UpperIdent(_)) {
            let vname = self.expect_upper_ident()?;
            let vparams = if self.at(&TokenKind::LParen) {
                self.parse_param_list()?
            } else {
                Vec::new()
            };
            let vuses = self.parse_optional_uses()?.unwrap_or_default();
            (Some(vname), vparams, vuses)
        } else {
            (None, Vec::new(), Vec::new())
        };
        self.expect(&TokenKind::Colon, "expected ':' after view")?;
        let nodes = self.parse_view_block()?;
        Ok(ViewDef {
            name,
            params,
            uses,
            nodes,
            span,
        })
    }

    pub(crate) fn parse_view_block(&mut self) -> BsResult<Vec<ViewNode>> {
        self.expect(&TokenKind::Newline, "expected newline before view block")?;
        self.expect(&TokenKind::Indent, "expected indented view tree")?;
        let mut nodes = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            nodes.push(self.parse_view_node()?);
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected dedent after view block")?;
        Ok(nodes)
    }

    fn parse_if_view_node(&mut self, span: bs_diagnostics::Span) -> BsResult<ViewNode> {
        let cond = self.parse_expr()?;
        self.expect(&TokenKind::Colon, "expected ':'")?;
        let then_nodes = self.parse_view_block()?;
        let saved = self.pos;
        self.skip_newlines();
        let else_nodes = if matches!(self.peek(), TokenKind::Ident(s) if s == "elif") {
            let elif_span = self.current_span();
            self.advance();
            vec![self.parse_if_view_node(elif_span)?]
        } else if self.at(&TokenKind::Else) {
            self.advance();
            if self.at(&TokenKind::If) {
                let elif_span = self.current_span();
                self.advance();
                vec![self.parse_if_view_node(elif_span)?]
            } else {
                self.expect(&TokenKind::Colon, "expected ':'")?;
                self.parse_view_block()?
            }
        } else {
            self.pos = saved;
            Vec::new()
        };
        Ok(ViewNode::If {
            cond,
            then_nodes,
            else_nodes,
            span,
        })
    }

    fn parse_view_node(&mut self) -> BsResult<ViewNode> {
        let span = self.current_span();
        if self.at(&TokenKind::For) {
            self.advance();
            let pattern = self.parse_pattern()?;
            self.expect(&TokenKind::In, "expected 'in'")?;
            let iter = self.parse_expr()?;
            let key = if self.at(&TokenKind::Key) {
                self.advance();
                if self.at(&TokenKind::Eq) || self.at(&TokenKind::Colon) {
                    self.advance();
                }
                Some(self.parse_expr()?)
            } else {
                None
            };
            self.expect(&TokenKind::Colon, "expected ':'")?;
            let body = self.parse_view_block()?;
            return Ok(ViewNode::For {
                pattern,
                iter,
                key,
                body,
                span,
            });
        }
        if self.at(&TokenKind::If) {
            self.advance();
            return self.parse_if_view_node(span);
        }
        if self.at(&TokenKind::Match) {
            self.advance();
            let expr = self.parse_expr()?;
            self.expect(&TokenKind::Colon, "expected ':'")?;
            self.expect(&TokenKind::Newline, "expected newline")?;
            self.expect(&TokenKind::Indent, "expected indent")?;
            let mut arms = Vec::new();
            while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
                self.skip_newlines();
                if self.at(&TokenKind::Dedent) {
                    break;
                }
                let pat = if self.at(&TokenKind::Case) {
                    self.advance();
                    Some(self.parse_pattern()?)
                } else {
                    self.expect(&TokenKind::Default, "expected 'case' or 'default'")?;
                    None
                };
                self.expect(&TokenKind::Colon, "expected ':'")?;
                let body = self.parse_view_block()?;
                arms.push((pat, body));
                self.skip_newlines();
            }
            self.expect(&TokenKind::Dedent, "expected dedent")?;
            return Ok(ViewNode::Match { expr, arms, span });
        }
        if matches!(self.peek(), TokenKind::StrLit(_) | TokenKind::RawStrLit(_)) {
            let expr = self.parse_primary()?;
            return Ok(ViewNode::Text { expr, span });
        }
        if self.at(&TokenKind::LBrace) {
            self.advance();
            let expr = self.parse_expr()?;
            self.expect(
                &TokenKind::RBrace,
                "expected '}' closing view text interpolation",
            )?;
            return Ok(ViewNode::Text { expr, span });
        }
        if self.at(&TokenKind::Let) {
            self.advance();
            let mutable = if self.at(&TokenKind::Mut) {
                self.advance();
                true
            } else {
                false
            };
            let name = self.expect_ident_any()?;
            let ty = if self.at(&TokenKind::Colon) {
                self.advance();
                Some(self.parse_type_expr()?)
            } else {
                None
            };
            self.expect(&TokenKind::Eq, "expected '=' in view let binding")?;
            let value = self.parse_expr()?;
            return Ok(ViewNode::Let {
                mutable,
                name,
                ty,
                value,
                span,
            });
        }
        if matches!(self.peek(), TokenKind::Ident(s) if s == "slot") {
            self.advance();
            let name = if matches!(self.peek(), TokenKind::Ident(_)) {
                Some(self.expect_ident_any()?)
            } else {
                None
            };
            let fallback = if self.at(&TokenKind::Colon) {
                self.advance();
                self.parse_view_block()?
            } else {
                Vec::new()
            };
            return Ok(ViewNode::Slot {
                name,
                fallback,
                span,
            });
        }
        if self.at(&TokenKind::Use) {
            self.advance();
            let name = self.expect_upper_ident()?;
            let args = if self.at(&TokenKind::LParen) {
                self.parse_arg_list()?
            } else {
                Vec::new()
            };
            let children = if self.at(&TokenKind::Colon) {
                self.advance();
                self.parse_view_block()?
            } else {
                Vec::new()
            };
            return Ok(ViewNode::Use {
                name,
                args,
                children,
                span,
            });
        }
        if let TokenKind::UpperIdent(name) = self.peek().clone() {
            if matches!(self.peek_n(1), TokenKind::LParen | TokenKind::Colon) {
                self.advance();
                let args = if self.at(&TokenKind::LParen) {
                    self.parse_arg_list()?
                } else {
                    Vec::new()
                };
                let children = if self.at(&TokenKind::Colon) {
                    self.advance();
                    self.parse_view_block()?
                } else {
                    Vec::new()
                };
                return Ok(ViewNode::Use {
                    name,
                    args,
                    children,
                    span,
                });
            }
        }

        let tag = self.expect_ident_any()?;
        let mut classes = Vec::new();
        while self.at(&TokenKind::Dot) {
            self.advance();
            classes.push(self.expect_ident_any()?);
        }
        let mut inline_props = Vec::new();
        let mut text = None;
        let mut props = Vec::new();
        let mut children = Vec::new();
        let mut uses = Vec::new();

        if self.at(&TokenKind::LBracket) {
            self.advance();
            while !self.at(&TokenKind::RBracket) && !self.at(&TokenKind::Eof) {
                self.parse_inline_view_attr(
                    &mut props,
                    &mut inline_props,
                    &mut text,
                    &mut children,
                    false,
                )?;
                if self.at(&TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
            self.expect(&TokenKind::RBracket, "expected ']'")?;
        }

        if self.at(&TokenKind::LParen) {
            self.advance();
            while !self.at(&TokenKind::RParen) && !self.at(&TokenKind::Eof) {
                self.parse_inline_view_attr(
                    &mut props,
                    &mut inline_props,
                    &mut text,
                    &mut children,
                    true,
                )?;
                if self.at(&TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
            self.expect(&TokenKind::RParen, "expected ')' closing element props")?;
        }

        loop {
            if matches!(self.peek(), TokenKind::StrLit(_) | TokenKind::RawStrLit(_)) {
                text = Some(self.parse_primary()?);
            } else if self.at(&TokenKind::LBrace) {
                self.advance();
                let e = self.parse_expr()?;
                self.expect(
                    &TokenKind::RBrace,
                    "expected '}' closing inline view expression",
                )?;
                text = Some(e);
            } else if self.at(&TokenKind::On) && self.peek_n(1) == &TokenKind::Colon {
                self.advance();
                self.advance();
                let hook = self.expect_ident_any()?;
                let mut mods = Vec::new();
                while self.at(&TokenKind::Dot) {
                    self.advance();
                    mods.push(self.expect_ident_any()?);
                }
                self.expect(&TokenKind::Eq, "expected '=' after on:event")?;
                let handler = self.parse_expr()?;
                props.push(ViewProp {
                    name: hook.clone(),
                    value: ViewPropVal::Event {
                        hook,
                        modifiers: mods,
                        handler,
                    },
                    span,
                });
            } else if matches!(self.peek(), TokenKind::Ident(s) if s == "bind")
                && matches!(self.peek_n(1), TokenKind::Colon | TokenKind::Eq)
            {
                self.advance();
                self.advance();
                let target = self.parse_expr()?;
                props.push(ViewProp {
                    name: "bind".into(),
                    value: ViewPropVal::Bind(target),
                    span,
                });
            } else if matches!(self.peek(), TokenKind::Ident(_) | TokenKind::UpperIdent(_))
                && self.has_inline_attr_eq()
            {
                let pname = self.parse_view_attr_name()?;
                self.advance(); // '='
                let pval = self.parse_expr()?;
                inline_props.push((pname, pval));
            } else {
                break;
            }
        }

        if self.at(&TokenKind::Colon) {
            self.advance();
            if self.at(&TokenKind::Newline) {
                self.advance();
                self.expect(&TokenKind::Indent, "expected indented view node body")?;
                while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
                    self.skip_newlines();
                    if self.at(&TokenKind::Dedent) {
                        break;
                    }
                    let cspan = self.current_span();
                    if self.at(&TokenKind::Use) {
                        self.advance();
                        let uname = self.expect_upper_ident()?;
                        let uargs = if self.at(&TokenKind::LParen) {
                            self.parse_arg_list()?
                        } else {
                            Vec::new()
                        };
                        if self.at(&TokenKind::Colon) {
                            self.advance();
                            let sub = self.parse_view_block()?;
                            children.push(ViewNode::Use {
                                name: uname,
                                args: uargs,
                                children: sub,
                                span: cspan,
                            });
                        } else {
                            uses.push((uname, uargs));
                        }
                    } else if self.at(&TokenKind::On) {
                        self.advance();
                        if self.at(&TokenKind::Colon) {
                            self.advance();
                        }
                        let hook = self.expect_ident_any()?;
                        let mut mods = Vec::new();
                        while self.at(&TokenKind::Dot) {
                            self.advance();
                            mods.push(self.expect_ident_any()?);
                        }
                        let params = if self.at(&TokenKind::LParen) {
                            self.parse_param_list()?
                        } else {
                            Vec::new()
                        };
                        let handler = if self.at(&TokenKind::Eq) {
                            self.advance();
                            self.parse_expr()?
                        } else {
                            self.expect(&TokenKind::Colon, "expected ':' or '=' in event handler")?;
                            let b = self.parse_block_or_inline()?;
                            let block_expr = Expr::new(ExprKind::Block(b), cspan);
                            if params.is_empty() {
                                block_expr
                            } else {
                                Expr::new(
                                    ExprKind::Closure {
                                        is_async: false,
                                        params,
                                        body: Box::new(block_expr),
                                    },
                                    cspan,
                                )
                            }
                        };
                        props.push(ViewProp {
                            name: hook.clone(),
                            value: ViewPropVal::Event {
                                hook,
                                modifiers: mods,
                                handler,
                            },
                            span: cspan,
                        });
                    } else if matches!(self.peek(), TokenKind::Ident(s) if s == "bind")
                        && matches!(self.peek_n(1), TokenKind::Colon | TokenKind::Eq)
                    {
                        self.advance();
                        self.advance();
                        let e = self.parse_expr()?;
                        props.push(ViewProp {
                            name: "bind".into(),
                            value: ViewPropVal::Bind(e),
                            span: cspan,
                        });
                    } else if matches!(self.peek(), TokenKind::Ident(_) | TokenKind::UpperIdent(_))
                        && self.peek_n(1) == &TokenKind::Colon
                        && !matches!(self.peek_n(2), TokenKind::Newline)
                    {
                        let pname = self.expect_ident_any()?;
                        self.advance();
                        let pval = self.parse_expr()?;
                        props.push(ViewProp {
                            name: pname,
                            value: ViewPropVal::Expr(pval),
                            span: cspan,
                        });
                    } else {
                        children.push(self.parse_view_node()?);
                    }
                    self.skip_newlines();
                }
                self.expect(&TokenKind::Dedent, "expected end of view element")?;
            } else {
                children.push(self.parse_view_node()?);
            }
        }

        Ok(ViewNode::Element {
            tag,
            classes,
            inline_props,
            text,
            props,
            children,
            uses,
            span,
        })
    }

    fn parse_inline_view_attr(
        &mut self,
        props: &mut Vec<ViewProp>,
        inline_props: &mut Vec<(String, Expr)>,
        text: &mut Option<Expr>,
        children: &mut Vec<ViewNode>,
        allow_positional: bool,
    ) -> BsResult<()> {
        let pspan = self.current_span();
        if self.at(&TokenKind::On) {
            self.advance();
            if self.at(&TokenKind::Colon) {
                self.advance();
            }
            let hook = self.expect_ident_any()?;
            let mut mods = Vec::new();
            while self.at(&TokenKind::Dot) {
                self.advance();
                mods.push(self.expect_ident_any()?);
            }
            if self.at(&TokenKind::Eq) || self.at(&TokenKind::Colon) {
                self.advance();
            } else {
                return Err(BsError::new("P-103", "expected '=' or ':' after on:event")
                    .with_span(self.current_span()));
            }
            let handler = self.parse_expr()?;
            props.push(ViewProp {
                name: hook.clone(),
                value: ViewPropVal::Event {
                    hook,
                    modifiers: mods,
                    handler,
                },
                span: pspan,
            });
        } else if matches!(self.peek(), TokenKind::Ident(s) if s == "bind")
            && matches!(self.peek_n(1), TokenKind::Colon | TokenKind::Eq)
        {
            self.advance();
            self.advance();
            let e = self.parse_expr()?;
            props.push(ViewProp {
                name: "bind".into(),
                value: ViewPropVal::Bind(e),
                span: pspan,
            });
        } else if !allow_positional
            || (matches!(self.peek(), TokenKind::Ident(_) | TokenKind::UpperIdent(_))
                && matches!(self.peek_n(1), TokenKind::Colon | TokenKind::Eq))
        {
            let pname = self.expect_ident_any()?;
            if self.at(&TokenKind::Colon) || self.at(&TokenKind::Eq) {
                self.advance();
            } else {
                return Err(BsError::new(
                    "P-103",
                    format!("expected '=' or ':' after view attribute '{pname}'"),
                )
                .with_span(self.current_span()));
            }
            let pval = self.parse_expr()?;
            if allow_positional && pname == "text" && text.is_none() {
                *text = Some(pval);
            } else {
                inline_props.push((pname, pval));
            }
        } else {
            let arg_expr = self.parse_expr()?;
            if text.is_none() {
                *text = Some(arg_expr);
            } else {
                children.push(ViewNode::Text {
                    expr: arg_expr,
                    span: pspan,
                });
            }
        }
        Ok(())
    }

    pub(crate) fn parse_style_block(&mut self) -> BsResult<Vec<StyleItem>> {
        self.expect(&TokenKind::Newline, "expected newline before style block")?;
        self.expect(&TokenKind::Indent, "expected indented style block")?;
        let mut items = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            if self.at(&TokenKind::AtSign) {
                self.advance();
                let env_kw = self.expect_ident_any()?;
                let mut conds = Vec::new();
                if self.at(&TokenKind::LParen) {
                    self.advance();
                    let mut buf = String::new();
                    let mut depth = 1usize;
                    while depth > 0 && !self.at(&TokenKind::Eof) {
                        let t = self.advance();
                        match t.kind {
                            TokenKind::LParen => {
                                depth += 1;
                                buf.push('(');
                            }
                            TokenKind::RParen => {
                                depth -= 1;
                                if depth > 0 {
                                    buf.push(')');
                                }
                            }
                            TokenKind::Comma if depth == 1 => {
                                let entry = buf.trim().to_string();
                                if !entry.is_empty() {
                                    conds.push(if env_kw == "env" {
                                        entry
                                    } else {
                                        format!("@{env_kw}:{entry}")
                                    });
                                }
                                buf.clear();
                            }
                            TokenKind::Ident(id) | TokenKind::UpperIdent(id) => {
                                buf.push_str(&id);
                                buf.push(' ');
                            }
                            TokenKind::IntLit(n, u) => {
                                buf.push_str(&n.to_string());
                                if let Some(u) = u {
                                    buf.push_str(&u);
                                }
                                buf.push(' ');
                            }
                            TokenKind::FloatLit(f, u) => {
                                buf.push_str(&f.to_string());
                                if let Some(u) = u {
                                    buf.push_str(&u);
                                }
                                buf.push(' ');
                            }
                            TokenKind::StrLit(parts) => {
                                buf.push('"');
                                for p in parts {
                                    match p {
                                        crate::token::StringPart::Literal(s) => buf.push_str(&s),
                                        crate::token::StringPart::Expr(e) => {
                                            buf.push('{');
                                            buf.push_str(&e);
                                            buf.push('}');
                                        }
                                    }
                                }
                                buf.push_str("\" ");
                            }
                            TokenKind::RawStrLit(s) => {
                                buf.push('"');
                                buf.push_str(&s);
                                buf.push_str("\" ");
                            }
                            TokenKind::BoolLit(b) => {
                                buf.push_str(if b { "true " } else { "false " });
                            }
                            TokenKind::Lt => buf.push_str("< "),
                            TokenKind::LtEq => buf.push_str("<= "),
                            TokenKind::Gt => buf.push_str("> "),
                            TokenKind::GtEq => buf.push_str(">= "),
                            TokenKind::EqEq => buf.push_str("== "),
                            TokenKind::NotEq => buf.push_str("!= "),
                            TokenKind::Eq => buf.push_str("= "),
                            TokenKind::Plus => buf.push_str("+ "),
                            TokenKind::Minus => buf.push_str("- "),
                            TokenKind::Star => buf.push_str("* "),
                            TokenKind::Slash => buf.push_str("/ "),
                            TokenKind::Percent => buf.push_str("% "),
                            TokenKind::And => buf.push_str("and "),
                            TokenKind::Or => buf.push_str("or "),
                            TokenKind::Not => buf.push_str("not "),
                            TokenKind::DotDot => buf.push_str(".."),
                            TokenKind::DotDotEq => buf.push_str("..="),
                            TokenKind::LBracket => buf.push('['),
                            TokenKind::RBracket => buf.push_str("] "),
                            TokenKind::Dot => {
                                if buf.ends_with(' ') {
                                    buf.pop();
                                }
                                buf.push('.');
                            }
                            TokenKind::Colon => {
                                if buf.ends_with(' ') {
                                    buf.pop();
                                }
                                buf.push_str(": ");
                            }
                            _ => {}
                        }
                    }
                    let tail = buf.trim().to_string();
                    if !tail.is_empty() {
                        conds.push(if env_kw == "env" {
                            tail
                        } else {
                            format!("@{env_kw}:{tail}")
                        });
                    }
                }
                self.expect(&TokenKind::Colon, "expected ':' after @env")?;
                let rules = self.parse_style_block()?;
                items.push(StyleItem::Env { conds, rules });
            } else if self.at(&TokenKind::Use) {
                self.advance();
                let mname = self.expect_upper_ident()?;
                let args = if self.at(&TokenKind::LParen) {
                    self.parse_arg_list()?
                } else {
                    Vec::new()
                };
                items.push(StyleItem::Use { name: mname, args });
            } else if self.at(&TokenKind::When) {
                self.advance();
                let cond = self.parse_style_selector_or_cond()?;
                self.expect(&TokenKind::Colon, "expected ':' after when")?;
                let sub = self.parse_style_props_block()?;
                items.push(StyleItem::When { cond, props: sub });
            } else if self.is_style_rule_header() {
                let sel = self.parse_style_selector_or_cond()?;
                self.expect(&TokenKind::Colon, "expected ':' after selector")?;
                self.expect(&TokenKind::Newline, "expected newline")?;
                self.expect(&TokenKind::Indent, "expected indent")?;
                let mut props = Vec::new();
                let mut whens = Vec::new();
                let mut uses = Vec::new();
                while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
                    self.skip_newlines();
                    if self.at(&TokenKind::Dedent) {
                        break;
                    }
                    if self.at(&TokenKind::When) {
                        self.advance();
                        let wcond = self.parse_style_selector_or_cond()?;
                        self.expect(&TokenKind::Colon, "expected ':'")?;
                        let wprops = self.parse_style_props_block()?;
                        whens.push((wcond, wprops));
                    } else if self.at(&TokenKind::Use) {
                        self.advance();
                        let mname = self.expect_upper_ident()?;
                        let args = if self.at(&TokenKind::LParen) {
                            self.parse_arg_list()?
                        } else {
                            Vec::new()
                        };
                        uses.push((mname, args));
                    } else {
                        let pname = self.expect_ident_any()?;
                        self.expect(&TokenKind::Colon, "expected ':'")?;
                        let pval = self.parse_expr()?;
                        props.push((pname, pval));
                    }
                    self.skip_newlines();
                }
                self.expect(&TokenKind::Dedent, "expected dedent")?;
                items.push(StyleItem::Rule {
                    selector: sel,
                    props,
                    whens,
                    uses,
                });
            } else {
                let pname = self.expect_ident_any()?;
                self.expect(&TokenKind::Colon, "expected ':'")?;
                let pval = self.parse_expr()?;
                items.push(StyleItem::Prop {
                    name: pname,
                    value: pval,
                });
            }
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected end of style block")?;
        Ok(items)
    }

    fn has_inline_attr_eq(&self) -> bool {
        let mut i = 1usize;
        while matches!(self.peek_n(i), TokenKind::Minus)
            && matches!(
                self.peek_n(i + 1),
                TokenKind::Ident(_) | TokenKind::UpperIdent(_)
            )
        {
            i += 2;
        }
        self.peek_n(i) == &TokenKind::Eq
    }

    fn parse_view_attr_name(&mut self) -> BsResult<String> {
        let mut name = self.expect_ident_any()?;
        while self.at(&TokenKind::Minus)
            && matches!(
                self.peek_n(1),
                TokenKind::Ident(_) | TokenKind::UpperIdent(_)
            )
        {
            self.advance();
            name.push('-');
            name.push_str(&self.expect_ident_any()?);
        }
        Ok(name)
    }

    fn is_style_rule_header(&self) -> bool {
        let mut i = 0usize;
        let mut last_was_colon = false;
        let mut count = 0usize;
        loop {
            match self.peek_n(i) {
                TokenKind::Newline | TokenKind::Eof | TokenKind::Dedent => {
                    return count > 1 && last_was_colon;
                }
                TokenKind::Colon => {
                    last_was_colon = true;
                    count += 1;
                    i += 1;
                }
                _ => {
                    last_was_colon = false;
                    count += 1;
                    i += 1;
                }
            }
        }
    }

    fn parse_style_selector_or_cond(&mut self) -> BsResult<String> {
        let mut s = String::new();
        while !matches!(self.peek(), TokenKind::Newline | TokenKind::Eof) {
            if self.at(&TokenKind::Colon)
                && matches!(
                    self.peek_n(1),
                    TokenKind::Newline | TokenKind::Eof | TokenKind::Dedent
                )
            {
                break;
            }
            match self.advance().kind {
                TokenKind::Dot => s.push('.'),
                TokenKind::Colon => s.push(':'),
                TokenKind::Ident(id) | TokenKind::UpperIdent(id) => {
                    if s.ends_with(']') || s.ends_with(',') {
                        s.push(' ');
                    }
                    s.push_str(&id);
                }
                TokenKind::Minus => s.push('-'),
                TokenKind::LBracket => s.push('['),
                TokenKind::RBracket => s.push(']'),
                TokenKind::Eq => s.push('='),
                TokenKind::Comma => s.push_str(", "),
                TokenKind::Gt => s.push_str(" > "),
                TokenKind::Plus => s.push_str(" + "),
                TokenKind::StrLit(parts) => {
                    s.push('"');
                    for p in parts {
                        match p {
                            crate::token::StringPart::Literal(lit) => s.push_str(&lit),
                            crate::token::StringPart::Expr(e) => {
                                s.push('{');
                                s.push_str(&e);
                                s.push('}');
                            }
                        }
                    }
                    s.push('"');
                }
                TokenKind::RawStrLit(v) => {
                    s.push('"');
                    s.push_str(&v);
                    s.push('"');
                }
                _ => break,
            }
        }
        Ok(s)
    }

    pub(crate) fn parse_style_props_block(&mut self) -> BsResult<Vec<(String, Expr)>> {
        self.parse_style_props_block_inner(false)
    }

    pub(crate) fn parse_style_props_block_inner(
        &mut self,
        allow_eq: bool,
    ) -> BsResult<Vec<(String, Expr)>> {
        self.expect(&TokenKind::Newline, "expected newline")?;
        self.expect(&TokenKind::Indent, "expected indent")?;
        let mut out = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            let pname = self.expect_ident_any()?;
            if allow_eq && self.at(&TokenKind::Eq) {
                self.advance();
            } else {
                self.expect(&TokenKind::Colon, "expected ':'")?;
            }
            let pval = self.parse_expr()?;
            out.push((pname, pval));
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected dedent")?;
        Ok(out)
    }

    pub(crate) fn parse_tokens_def(&mut self) -> BsResult<TokensDef> {
        let span = self.current_span();
        self.advance(); // tokens
        let name = self.expect_upper_ident()?;
        self.expect(&TokenKind::Colon, "expected ':' after tokens name")?;
        self.expect(&TokenKind::Newline, "expected newline")?;
        self.expect(&TokenKind::Indent, "expected indented token groups")?;
        let mut groups = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            let gname = self.expect_ident_any()?;
            self.expect(&TokenKind::Colon, "expected ':' after token group")?;
            let entries = self.parse_style_props_block_inner(true)?;
            groups.push((gname, entries));
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected dedent")?;
        Ok(TokensDef { name, groups, span })
    }
}
