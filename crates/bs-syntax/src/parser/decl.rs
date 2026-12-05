//! Declarations, statements, relations, sessions, services, products, capabilities, and catalogues.

use bs_diagnostics::{BsError, BsResult};

use crate::ast::{
    AttrArg, Attribute, Block, CapabilityDef, CatalogueDef, CatalogueMsg, Expr, ExprKind,
    FieldDecl, FnDecl, FnSig, Item, ItemKind, MigrateDef, Param, ProductDef, RelAggregate, RelAtom,
    RelDef, RelKind, ServiceDef, SessionDef, SessionStmt, Stmt, TypeExpr, VariantDecl,
};
use crate::parser::Parser;
use crate::token::TokenKind;

impl Parser {
    pub(crate) fn parse_item(&mut self) -> BsResult<Item> {
        let mut docs = Vec::new();
        while let TokenKind::DocComment(text) = self.peek().clone() {
            docs.push(text);
            self.advance();
            self.skip_newlines();
        }
        let doc = if docs.is_empty() {
            None
        } else {
            Some(docs.join("\n"))
        };

        let mut attrs = Vec::new();
        while self.at(&TokenKind::AtSign) {
            if matches!(self.peek_n(1), TokenKind::Ident(s) if s == "capability") {
                let span = self.current_span();
                let kind = self.parse_capability_decl(attrs.clone())?;
                return Ok(Item {
                    attrs,
                    exported: false,
                    doc,
                    kind,
                    span,
                });
            }
            attrs.push(self.parse_attr()?);
            self.skip_newlines();
        }

        let exported = if self.at(&TokenKind::Export) {
            self.advance();
            true
        } else {
            false
        };

        let span = self.current_span();
        let mut kind = match self.peek() {
            TokenKind::Const => self.parse_const_item()?,
            TokenKind::Let => self.parse_let_item()?,
            TokenKind::State => self.parse_state_item()?,
            TokenKind::Store => self.parse_store_item()?,
            TokenKind::Derived => self.parse_derived_item()?,
            TokenKind::Lens => self.parse_lens_item()?,
            TokenKind::Effect => self.parse_effect_item()?,
            TokenKind::UnitKw => self.parse_unit_decl()?,
            TokenKind::TypeKw => self.parse_type_alias_item()?,
            TokenKind::Validator => self.parse_validator_item()?,
            TokenKind::Struct => self.parse_struct_item()?,
            TokenKind::Enum => self.parse_enum_item()?,
            TokenKind::Trait => self.parse_trait_item()?,
            TokenKind::Impl => self.parse_impl_item()?,
            TokenKind::Fn | TokenKind::Async => {
                ItemKind::Fn(self.parse_fn_decl_with_meta(attrs.clone(), doc.clone())?)
            }
            TokenKind::Component => ItemKind::Component(self.parse_component_decl()?),
            TokenKind::Behavior => ItemKind::Behavior(self.parse_behavior_decl()?),
            TokenKind::Mixin => ItemKind::Mixin(self.parse_mixin_decl()?),
            TokenKind::View => ItemKind::ViewDecl(self.parse_view_def()?),
            TokenKind::Tokens => ItemKind::TokensDecl(self.parse_tokens_def()?),
            TokenKind::Rel => ItemKind::RelDecl(self.parse_rel_def()?),
            TokenKind::Session => ItemKind::SessionDecl(self.parse_session_def()?),
            TokenKind::Service => ItemKind::ServiceDecl(self.parse_service_def()?),
            TokenKind::Product => ItemKind::ProductDecl(self.parse_product_def()?),
            TokenKind::Catalogue => ItemKind::CatalogueDecl(self.parse_catalogue_def()?),
            TokenKind::Migrate => ItemKind::MigrateDecl(self.parse_migrate_def()?),
            TokenKind::Test => self.parse_test_item()?,
            TokenKind::Property => self.parse_property_item()?,
            _ => ItemKind::Stmt(self.parse_stmt()?),
        };

        if let ItemKind::Struct {
            state_transitions, ..
        } = &mut kind
        {
            if let Some(idx) = attrs.iter().position(|a| a.name == "state") {
                let state_attr = attrs.remove(idx);
                for arg in &state_attr.args {
                    if let ExprKind::Ident(name) = &arg.value.kind {
                        state_transitions.push(name.clone());
                    }
                }
            }
        }

        Ok(Item {
            attrs,
            exported,
            doc,
            kind,
            span,
        })
    }

    pub(crate) fn parse_attr(&mut self) -> BsResult<Attribute> {
        let span = self.current_span();
        self.expect(&TokenKind::AtSign, "expected '@'")?;
        let name = self.expect_ident_any()?;
        let mut args = Vec::new();
        if self.at(&TokenKind::LParen) {
            self.advance();
            while !self.at(&TokenKind::RParen) {
                if matches!(self.peek(), TokenKind::Ident(_) | TokenKind::UpperIdent(_))
                    && self.peek_n(1) == &TokenKind::Colon
                {
                    let k = self.expect_ident_any()?;
                    self.advance();
                    let v = self.parse_expr()?;
                    args.push(AttrArg {
                        key: Some(k),
                        value: v,
                    });
                } else {
                    let v = self.parse_expr()?;
                    args.push(AttrArg {
                        key: None,
                        value: v,
                    });
                }
                if self.at(&TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
            self.expect(&TokenKind::RParen, "expected ')' closing attribute")?;
        }
        Ok(Attribute { name, args, span })
    }

    fn parse_const_item(&mut self) -> BsResult<ItemKind> {
        self.advance();
        let name = self.expect_ident_any()?;
        let ty = if self.at(&TokenKind::Colon) {
            self.advance();
            Some(self.parse_type_expr()?)
        } else {
            None
        };
        self.expect(&TokenKind::Eq, "expected '=' in const")?;
        let value = self.parse_expr()?;
        Ok(ItemKind::Const { name, ty, value })
    }

    fn parse_let_item(&mut self) -> BsResult<ItemKind> {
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
        self.expect(&TokenKind::Eq, "expected '=' in let")?;
        let value = self.parse_expr()?;
        Ok(ItemKind::Let {
            mutable,
            name,
            ty,
            value,
        })
    }

    fn parse_state_item(&mut self) -> BsResult<ItemKind> {
        self.advance();
        let name = self.expect_ident_any()?;
        let ty = if self.at(&TokenKind::Colon) {
            self.advance();
            Some(self.parse_type_expr()?)
        } else {
            None
        };
        let tier = if self.at(&TokenKind::At) {
            self.advance();
            Some(self.expect_ident_any()?)
        } else {
            None
        };
        self.expect(&TokenKind::Eq, "expected '=' in state declaration")?;
        let value = self.parse_expr()?;
        Ok(ItemKind::State {
            name,
            ty,
            tier,
            value,
        })
    }

    fn parse_store_item(&mut self) -> BsResult<ItemKind> {
        self.advance();
        let name = self.expect_ident_any()?;
        let ty = if self.at(&TokenKind::Colon) {
            self.advance();
            Some(self.parse_type_expr()?)
        } else {
            None
        };
        self.expect(&TokenKind::Eq, "expected '=' in store declaration")?;
        let value = self.parse_expr()?;
        let mut invariant = None;
        let mut cascade = None;
        let saved = self.pos;
        self.skip_newlines();
        if self.at(&TokenKind::Indent) {
            self.advance();
            while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
                self.skip_newlines();
                if self.at(&TokenKind::Dedent) {
                    break;
                }
                if self.at(&TokenKind::Invariant) {
                    self.advance();
                    self.expect(&TokenKind::Colon, "expected ':' after invariant")?;
                    invariant = Some(self.parse_expr()?);
                } else if self.at(&TokenKind::On) {
                    self.advance();
                    self.expect(&TokenKind::Remove, "expected 'remove' after 'on'")?;
                    self.expect(&TokenKind::Colon, "expected ':' after 'on remove'")?;
                    self.expect(&TokenKind::Cascade, "expected 'cascade'")?;
                    self.expect(&TokenKind::LParen, "expected '('")?;
                    let child = self.expect_ident_any()?;
                    self.expect(&TokenKind::Via, "expected 'via'")?;
                    let via_field = self.expect_ident_any()?;
                    self.expect(&TokenKind::RParen, "expected ')'")?;
                    cascade = Some((child, via_field));
                } else {
                    break;
                }
                self.skip_newlines();
            }
            self.expect(&TokenKind::Dedent, "expected end of store clauses")?;
        } else {
            self.pos = saved;
        }
        Ok(ItemKind::Store {
            name,
            ty,
            value,
            invariant,
            cascade,
        })
    }

    fn parse_derived_item(&mut self) -> BsResult<ItemKind> {
        self.advance();
        let name = self.expect_ident_any()?;
        let ty = if self.at(&TokenKind::Colon) {
            self.advance();
            Some(self.parse_type_expr()?)
        } else {
            None
        };
        self.expect(&TokenKind::Eq, "expected '=' in derived declaration")?;
        let body = if matches!(self.peek(), TokenKind::Newline) {
            self.skip_newlines();
            Expr::new(ExprKind::Block(self.parse_block()?), self.current_span())
        } else {
            self.parse_expr()?
        };
        Ok(ItemKind::Derived { name, ty, body })
    }

    fn parse_lens_item(&mut self) -> BsResult<ItemKind> {
        self.advance();
        let name = self.expect_ident_any()?;
        let ty = if self.at(&TokenKind::Colon) {
            self.advance();
            Some(self.parse_type_expr()?)
        } else {
            None
        };
        self.expect(&TokenKind::Eq, "expected '=' in lens declaration")?;
        let body = self.parse_expr()?;
        Ok(ItemKind::Lens { name, ty, body })
    }

    fn parse_effect_item(&mut self) -> BsResult<ItemKind> {
        let (deps, when_cond, body) = self.parse_effect_parts()?;
        Ok(ItemKind::Effect {
            deps,
            when_cond,
            body,
        })
    }

    fn parse_effect_parts(&mut self) -> BsResult<(Vec<String>, Option<Expr>, Block)> {
        self.advance(); // effect
        let mut deps = Vec::new();
        if self.at(&TokenKind::On) {
            self.advance();
            deps.push(self.expect_ident_any()?);
            while self.at(&TokenKind::Comma) {
                self.advance();
                deps.push(self.expect_ident_any()?);
            }
        } else if self.at(&TokenKind::LParen) {
            self.advance();
            while !self.at(&TokenKind::RParen) {
                deps.push(self.expect_ident_any()?);
                if self.at(&TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
            self.expect(&TokenKind::RParen, "expected ')'")?;
        }
        let when_cond = if self.at(&TokenKind::When) {
            self.advance();
            Some(self.parse_expr()?)
        } else {
            None
        };
        self.expect(&TokenKind::Colon, "expected ':' after effect")?;
        let body = self.parse_block_or_inline()?;
        Ok((deps, when_cond, body))
    }

    fn parse_unit_decl(&mut self) -> BsResult<ItemKind> {
        self.advance(); // unit
        let name = self.expect_ident_any()?;
        self.expect(&TokenKind::Eq, "expected '=' in unit declaration")?;
        let mut expr = String::new();
        while !matches!(
            self.peek(),
            TokenKind::Newline | TokenKind::Dedent | TokenKind::Eof
        ) {
            match self.advance().kind {
                TokenKind::Ident(s) | TokenKind::UpperIdent(s) => expr.push_str(&s),
                TokenKind::IntLit(n, Some(u)) => {
                    expr.push_str(&n.to_string());
                    expr.push_str(&u);
                }
                TokenKind::IntLit(n, None) => expr.push_str(&n.to_string()),
                TokenKind::FloatLit(f, Some(u)) => {
                    expr.push_str(&f.to_string());
                    expr.push_str(&u);
                }
                TokenKind::FloatLit(f, None) => expr.push_str(&f.to_string()),
                TokenKind::Star => expr.push('*'),
                TokenKind::Slash => expr.push('/'),
                TokenKind::Caret => expr.push('^'),
                TokenKind::LParen => expr.push('('),
                TokenKind::RParen => expr.push(')'),
                _ => {}
            }
        }
        Ok(ItemKind::UnitDecl { name, expr })
    }

    fn parse_type_alias_item(&mut self) -> BsResult<ItemKind> {
        self.advance();
        let name = self.expect_upper_ident()?;
        let generics = self.parse_optional_generic_params()?;
        self.expect(&TokenKind::Eq, "expected '=' in type declaration")?;
        let ty = self.parse_type_expr()?;
        let where_pred = if self.at(&TokenKind::Where) {
            self.advance();
            Some(self.parse_expr()?)
        } else {
            None
        };
        Ok(ItemKind::TypeAlias {
            name,
            generics,
            ty,
            where_pred,
        })
    }

    fn parse_validator_item(&mut self) -> BsResult<ItemKind> {
        self.advance();
        let type_name = self.expect_upper_ident()?;
        self.expect(&TokenKind::Dot, "expected '.' in validator Name.fn")?;
        let fn_name = self.expect_ident_any()?;
        let params = self.parse_param_list()?;
        if self.at(&TokenKind::Arrow) {
            self.advance();
            let _ = self.parse_type_expr()?;
        }
        let mut cost_bound = None;
        if self.at(&TokenKind::Cost) {
            self.advance();
            self.expect(&TokenKind::Colon, "expected ':' after cost")?;
            if matches!(self.peek(), TokenKind::LtEq) {
                self.advance();
            }
            cost_bound = Some(self.parse_expr()?);
            if matches!(self.peek(), TokenKind::Ident(_)) {
                self.advance();
            }
        }
        let saved = self.pos;
        self.skip_newlines();
        if self.at(&TokenKind::Indent) {
            self.advance();
            if cost_bound.is_none() && self.at(&TokenKind::Cost) {
                self.advance();
                self.expect(&TokenKind::Colon, "expected ':' after cost")?;
                if matches!(self.peek(), TokenKind::LtEq) {
                    self.advance();
                }
                cost_bound = Some(self.parse_expr()?);
                if matches!(self.peek(), TokenKind::Ident(_)) {
                    self.advance();
                }
            }
            let mut stmts = Vec::new();
            while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
                self.skip_newlines();
                if self.at(&TokenKind::Dedent) {
                    break;
                }
                stmts.push(self.parse_stmt()?);
                self.skip_newlines();
            }
            self.expect(&TokenKind::Dedent, "expected end of validator")?;
            let tail = if let Some(Stmt::Expr(_)) = stmts.last() {
                if let Some(Stmt::Expr(e)) = stmts.pop() {
                    Some(Box::new(e))
                } else {
                    None
                }
            } else {
                None
            };
            return Ok(ItemKind::Validator {
                type_name,
                fn_name,
                params,
                cost_bound,
                body: Block {
                    stmts,
                    tail,
                    span: self.current_span(),
                },
            });
        }
        self.pos = saved;
        self.expect(&TokenKind::Colon, "expected ':' before validator body")?;
        let body = self.parse_block_or_inline()?;
        Ok(ItemKind::Validator {
            type_name,
            fn_name,
            params,
            cost_bound,
            body,
        })
    }

    fn parse_struct_item(&mut self) -> BsResult<ItemKind> {
        self.advance();
        let name = self.expect_upper_ident()?;
        let generics = self.parse_optional_generic_params()?;
        self.expect(&TokenKind::Colon, "expected ':' after struct name")?;
        self.expect(&TokenKind::Newline, "expected newline after ':'")?;
        self.expect(&TokenKind::Indent, "expected indented struct fields")?;
        let mut fields = Vec::new();
        let mut inner_states = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            let mut fattrs = Vec::new();
            while self.at(&TokenKind::AtSign) {
                fattrs.push(self.parse_attr()?);
                self.skip_newlines();
            }
            if self.at(&TokenKind::Dedent) {
                for a in fattrs {
                    if a.name == "state" {
                        for arg in &a.args {
                            if let ExprKind::Ident(n) = &arg.value.kind {
                                inner_states.push(n.clone());
                            }
                        }
                    }
                }
                break;
            }
            let fname = self.expect_ident_any()?;
            self.expect(&TokenKind::Colon, "expected ':' after field name")?;
            let ty = self.parse_type_expr()?;
            let default = if self.at(&TokenKind::Eq) {
                self.advance();
                Some(self.parse_expr()?)
            } else {
                None
            };
            fields.push(FieldDecl {
                attrs: fattrs,
                name: fname,
                ty,
                default,
            });
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected end of struct block")?;
        Ok(ItemKind::Struct {
            name,
            generics,
            fields,
            state_transitions: inner_states,
        })
    }

    fn parse_enum_item(&mut self) -> BsResult<ItemKind> {
        self.advance();
        let name = self.expect_upper_ident()?;
        let generics = self.parse_optional_generic_params()?;
        let open = if self.at(&TokenKind::Open) {
            self.advance();
            true
        } else {
            false
        };
        self.expect(&TokenKind::Colon, "expected ':' after enum header")?;
        self.expect(&TokenKind::Newline, "expected newline after ':'")?;
        self.expect(&TokenKind::Indent, "expected indented enum variants")?;
        let mut variants = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            let vname = self.expect_upper_ident()?;
            let mut fields = Vec::new();
            if self.at(&TokenKind::LParen) {
                self.advance();
                while !self.at(&TokenKind::RParen) {
                    let fname = if matches!(self.peek(), TokenKind::Ident(_))
                        && self.peek_n(1) == &TokenKind::Colon
                    {
                        let n = self.expect_ident_any()?;
                        self.advance();
                        Some(n)
                    } else {
                        None
                    };
                    let ty = self.parse_type_expr()?;
                    fields.push((fname, ty));
                    if self.at(&TokenKind::Comma) {
                        self.advance();
                    } else {
                        break;
                    }
                }
                self.expect(&TokenKind::RParen, "expected ')'")?;
            }
            variants.push(VariantDecl {
                name: vname,
                fields,
            });
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected end of enum block")?;
        Ok(ItemKind::Enum {
            name,
            generics,
            open,
            variants,
        })
    }

    fn parse_trait_item(&mut self) -> BsResult<ItemKind> {
        self.advance();
        let name = self.expect_upper_ident()?;
        let _gen = self.parse_optional_generic_params()?;
        self.expect(&TokenKind::Colon, "expected ':' after trait header")?;
        self.expect(&TokenKind::Newline, "expected newline")?;
        self.expect(&TokenKind::Indent, "expected indented trait block")?;
        let mut assoc_types = Vec::new();
        let mut methods = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            if self.at(&TokenKind::TypeKw) {
                self.advance();
                assoc_types.push(self.expect_upper_ident()?);
            } else {
                let is_async = if self.at(&TokenKind::Async) {
                    self.advance();
                    true
                } else {
                    false
                };
                self.expect(&TokenKind::Fn, "expected 'fn' in trait")?;
                let mname = self.expect_ident_any()?;
                let _mgen = self.parse_optional_generic_params()?;
                let params = self.parse_param_list()?;
                let pre_uses = self.parse_optional_uses()?;
                let return_type = if self.at(&TokenKind::Arrow) {
                    self.advance();
                    Some(self.parse_type_expr()?)
                } else {
                    None
                };
                let post_uses = self.parse_optional_uses()?;
                let mut uses = pre_uses.unwrap_or_default();
                if let Some(p) = post_uses {
                    uses.extend(p);
                }
                let default_body = if self.at(&TokenKind::Colon) {
                    let sp = self.current_span();
                    self.advance();
                    Some(Expr::new(
                        ExprKind::Block(self.parse_block_or_inline()?),
                        sp,
                    ))
                } else if self.at(&TokenKind::Eq) {
                    self.advance();
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                methods.push(FnSig {
                    is_async,
                    name: mname,
                    params,
                    return_type,
                    uses,
                    default_body,
                });
            }
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected end of trait block")?;
        Ok(ItemKind::Trait {
            name,
            assoc_types,
            methods,
        })
    }

    fn parse_impl_item(&mut self) -> BsResult<ItemKind> {
        self.advance();
        let _gen = self.parse_optional_generic_params()?;
        let first = self.expect_upper_ident()?;
        if self.at(&TokenKind::Lt) {
            let _ = self.parse_optional_generic_params()?;
        }
        let (trait_name, target) = if self.at(&TokenKind::For) {
            self.advance();
            let t = if self.at(&TokenKind::LBracket) {
                self.advance();
                let inner = self.expect_ident_any()?;
                self.expect(&TokenKind::RBracket, "expected ']'")?;
                format!("[{inner}]")
            } else {
                self.expect_upper_ident()?
            };
            if self.at(&TokenKind::Lt) {
                let _ = self.parse_optional_generic_params()?;
            }
            (Some(first), t)
        } else {
            (None, first)
        };
        self.expect(&TokenKind::Colon, "expected ':' after impl header")?;
        self.expect(&TokenKind::Newline, "expected newline after ':'")?;
        self.expect(&TokenKind::Indent, "expected indented impl methods")?;
        let mut methods = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            let mut mdoc = Vec::new();
            while let TokenKind::DocComment(d) = self.peek().clone() {
                mdoc.push(d);
                self.advance();
                self.skip_newlines();
            }
            let mut mattrs = Vec::new();
            while self.at(&TokenKind::AtSign) {
                mattrs.push(self.parse_attr()?);
                self.skip_newlines();
            }
            let doc_opt = if mdoc.is_empty() {
                None
            } else {
                Some(mdoc.join("\n"))
            };
            methods.push(self.parse_fn_decl_with_meta(mattrs, doc_opt)?);
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected end of impl block")?;
        Ok(ItemKind::Impl {
            trait_name,
            target,
            methods,
        })
    }

    pub(crate) fn parse_fn_decl_with_meta(
        &mut self,
        attrs: Vec<Attribute>,
        doc: Option<String>,
    ) -> BsResult<FnDecl> {
        let span = self.current_span();
        let is_async = if self.at(&TokenKind::Async) {
            self.advance();
            true
        } else {
            false
        };
        self.expect(&TokenKind::Fn, "expected 'fn'")?;
        let name = self.expect_ident_any()?;
        let generics = self.parse_optional_generic_params()?;
        let params = self.parse_param_list()?;
        let pre_uses = self.parse_optional_uses()?;
        let return_type = if self.at(&TokenKind::Arrow) {
            self.advance();
            Some(self.parse_type_expr()?)
        } else {
            None
        };
        let post_uses = self.parse_optional_uses()?;
        let uses = match (pre_uses, post_uses) {
            (Some(mut a), Some(b)) => {
                a.extend(b);
                Some(a)
            }
            (Some(a), None) | (None, Some(a)) => Some(a),
            (None, None) => None,
        };
        let bspan = self.current_span();
        let body = if self.at(&TokenKind::Colon) {
            self.advance();
            Expr::new(ExprKind::Block(self.parse_block_or_inline()?), bspan)
        } else if self.at(&TokenKind::Eq) {
            self.advance();
            self.parse_expr()?
        } else {
            return Err(
                BsError::new("P-103", "expected ':' or '=' before function body").with_span(bspan),
            );
        };
        let mut requires_state = None;
        let mut transitions_to = None;
        let mut filtered_attrs = Vec::new();
        for attr in attrs {
            if attr.name == "requires" {
                if let Some(ExprKind::Ident(state)) = attr.args.first().map(|a| &a.value.kind) {
                    requires_state = Some(state.clone());
                }
            } else if attr.name == "transitions" {
                for arg in &attr.args {
                    if arg.key.as_deref() == Some("to") {
                        if let ExprKind::Ident(state) = &arg.value.kind {
                            transitions_to = Some(state.clone());
                        }
                    }
                }
            } else {
                filtered_attrs.push(attr);
            }
        }
        Ok(FnDecl {
            is_async,
            name,
            generics,
            params,
            return_type,
            uses,
            body,
            attrs: filtered_attrs,
            doc,
            span,
            requires_state,
            transitions_to,
        })
    }

    pub(crate) fn parse_param_list(&mut self) -> BsResult<Vec<Param>> {
        self.expect(&TokenKind::LParen, "expected '('")?;
        let mut params = Vec::new();
        while !self.at(&TokenKind::RParen) {
            let name = self.expect_ident_any()?;
            let ty = if self.at(&TokenKind::Colon) {
                self.advance();
                Some(self.parse_type_expr()?)
            } else {
                None
            };
            let default = if self.at(&TokenKind::Eq) {
                self.advance();
                Some(self.parse_expr()?)
            } else {
                None
            };
            params.push(Param { name, ty, default });
            if self.at(&TokenKind::Comma) {
                self.advance();
            } else {
                break;
            }
        }
        self.expect(&TokenKind::RParen, "expected ')' closing parameters")?;
        Ok(params)
    }

    fn parse_rel_def(&mut self) -> BsResult<RelDef> {
        let span = self.current_span();
        self.advance();
        let name = self.expect_ident_any()?;
        self.expect(&TokenKind::LParen, "expected '(' in rel")?;
        let mut params = Vec::new();
        let mut head_args = Vec::new();
        while !self.at(&TokenKind::RParen) {
            if matches!(self.peek(), TokenKind::Ident(_)) && self.peek_n(1) == &TokenKind::Colon {
                let pname = self.expect_ident_any()?;
                self.advance();
                let ty = self.parse_type_expr()?;
                params.push((pname.clone(), Some(ty)));
                head_args.push(Expr::new(ExprKind::Ident(pname), span));
            } else {
                let arg = self.parse_expr()?;
                if let ExprKind::Ident(ref id) = arg.kind {
                    params.push((id.clone(), None));
                }
                head_args.push(arg);
            }
            if self.at(&TokenKind::Comma) {
                self.advance();
            } else {
                break;
            }
        }
        self.expect(&TokenKind::RParen, "expected ')' in rel")?;

        let kind = if self.at(&TokenKind::ColonDash) {
            self.advance();
            let mut body = Vec::new();
            loop {
                let negated = if self.at(&TokenKind::Not) {
                    self.advance();
                    true
                } else {
                    false
                };
                let e = self.parse_expr()?;
                match e.kind {
                    ExprKind::Call { callee, args, .. } => {
                        if let ExprKind::Ident(pred) = callee.kind {
                            let arg_exprs = args.into_iter().map(|a| a.value).collect();
                            if negated {
                                body.push(RelAtom::Neg {
                                    name: pred,
                                    args: arg_exprs,
                                });
                            } else {
                                body.push(RelAtom::Pos {
                                    name: pred,
                                    args: arg_exprs,
                                });
                            }
                        } else {
                            body.push(RelAtom::Filter(Expr::new(
                                ExprKind::Call {
                                    callee,
                                    type_args: Vec::new(),
                                    args,
                                },
                                e.span,
                            )));
                        }
                    }
                    _ => body.push(RelAtom::Filter(e)),
                }
                if self.at(&TokenKind::Comma) {
                    self.advance();
                    self.skip_newlines();
                } else {
                    break;
                }
            }
            RelKind::Intensional { head_args, body }
        } else if self.at(&TokenKind::Colon) {
            self.advance();
            let cond = if self.at(&TokenKind::Newline) {
                Expr::new(ExprKind::Block(self.parse_block()?), span)
            } else {
                self.parse_expr()?
            };
            RelKind::Extensional(cond)
        } else {
            // Bare `rel name(params)` declares an empty extensional relation;
            // facts are added later via `name.assert(...)`. Equivalent to
            // `rel name(params): false`.
            RelKind::Extensional(Expr::new(ExprKind::Bool(false), span))
        };

        let mut aggregate = None;
        let saved = self.pos;
        self.skip_newlines();
        if self.at(&TokenKind::Aggregate) {
            self.advance();
            let field = self.expect_ident_any()?;
            self.expect(&TokenKind::Colon, "expected ':' after aggregate field")?;
            let op = self.expect_ident_any()?;
            let mut monotone = false;
            let mut nonmonotone = false;
            let mut support_index = true;
            while matches!(self.peek(), TokenKind::Ident(_) | TokenKind::AtSign) {
                if self.at(&TokenKind::AtSign) {
                    let a = self.parse_attr()?;
                    if a.name == "monotone" {
                        monotone = true;
                    } else if a.name == "nonmonotone" {
                        nonmonotone = true;
                    }
                } else {
                    let w = self.expect_ident_any()?;
                    if w == "monotone" {
                        monotone = true;
                    } else if w == "nonmonotone" {
                        nonmonotone = true;
                    } else if w == "support_index" && self.at(&TokenKind::Eq) {
                        self.advance();
                        if let TokenKind::BoolLit(b) = self.peek().clone() {
                            self.advance();
                            support_index = b;
                        }
                    }
                }
            }
            aggregate = Some(RelAggregate {
                field,
                op,
                monotone,
                nonmonotone,
                support_index,
            });
        } else {
            self.pos = saved;
        }

        Ok(RelDef {
            name,
            params,
            kind,
            aggregate,
            span,
        })
    }

    fn parse_session_def(&mut self) -> BsResult<SessionDef> {
        let span = self.current_span();
        self.advance();
        let name = self.expect_upper_ident()?;
        self.expect(&TokenKind::LParen, "expected '('")?;
        let mut participants = Vec::new();
        while !self.at(&TokenKind::RParen) {
            let pname = self.expect_ident_any()?;
            self.expect(&TokenKind::Colon, "expected ':'")?;
            let pty = self.parse_type_expr()?;
            participants.push((pname, pty));
            if self.at(&TokenKind::Comma) {
                self.advance();
            } else {
                break;
            }
        }
        self.expect(&TokenKind::RParen, "expected ')'")?;
        self.expect(&TokenKind::Colon, "expected ':'")?;
        let stmts = self.parse_session_block()?;
        Ok(SessionDef {
            name,
            participants,
            stmts,
            span,
        })
    }

    fn parse_session_block(&mut self) -> BsResult<Vec<SessionStmt>> {
        self.expect(&TokenKind::Newline, "expected newline")?;
        self.expect(&TokenKind::Indent, "expected indent")?;
        let mut out = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            let sp = self.current_span();
            if self.at(&TokenKind::Choice) {
                self.advance();
                self.expect(&TokenKind::At, "expected 'at' after choice")?;
                let at = self.expect_ident_any()?;
                self.expect(&TokenKind::Colon, "expected ':'")?;
                self.expect(&TokenKind::Newline, "expected newline")?;
                self.expect(&TokenKind::Indent, "expected indent")?;
                let mut branches = Vec::new();
                while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
                    self.skip_newlines();
                    if self.at(&TokenKind::Dedent) {
                        break;
                    }
                    self.expect(&TokenKind::Case, "expected 'case' in session choice")?;
                    let label = self.expect_upper_ident()?;
                    self.expect(&TokenKind::Colon, "expected ':'")?;
                    let bstmts = self.parse_session_block()?;
                    branches.push((label, bstmts));
                    self.skip_newlines();
                }
                self.expect(&TokenKind::Dedent, "expected dedent")?;
                out.push(SessionStmt::Choice {
                    at,
                    branches,
                    span: sp,
                });
            } else if self.at(&TokenKind::Loop) {
                self.advance();
                self.expect(&TokenKind::Colon, "expected ':'")?;
                let body = self.parse_session_block()?;
                out.push(SessionStmt::Loop { body, span: sp });
            } else {
                let from = self.expect_ident_any()?;
                self.expect(&TokenKind::Arrow, "expected '->' in session send")?;
                let to = self.expect_ident_any()?;
                self.expect(&TokenKind::Colon, "expected ':' after recipient")?;
                self.skip_newlines();
                if self.at(&TokenKind::Indent) {
                    self.advance();
                    while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
                        self.skip_newlines();
                        if self.at(&TokenKind::Dedent) {
                            break;
                        }
                        let msg = self.expect_upper_ident()?;
                        let payload = self.parse_session_payload()?;
                        out.push(SessionStmt::Send {
                            from: from.clone(),
                            to: to.clone(),
                            msg,
                            payload,
                            span: sp,
                        });
                        self.skip_newlines();
                    }
                    self.expect(&TokenKind::Dedent, "expected dedent")?;
                } else {
                    let msg = self.expect_upper_ident()?;
                    let payload = self.parse_session_payload()?;
                    out.push(SessionStmt::Send {
                        from,
                        to,
                        msg,
                        payload,
                        span: sp,
                    });
                }
            }
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected dedent")?;
        Ok(out)
    }

    fn parse_session_payload(&mut self) -> BsResult<Vec<(String, TypeExpr)>> {
        if !self.at(&TokenKind::LParen) {
            return Ok(Vec::new());
        }
        self.advance();
        let mut fields = Vec::new();
        while !self.at(&TokenKind::RParen) {
            let fname = self.expect_ident_any()?;
            self.expect(&TokenKind::Colon, "expected ':'")?;
            let fty = self.parse_type_expr()?;
            fields.push((fname, fty));
            if self.at(&TokenKind::Comma) {
                self.advance();
            } else {
                break;
            }
        }
        self.expect(&TokenKind::RParen, "expected ')'")?;
        Ok(fields)
    }

    fn parse_service_def(&mut self) -> BsResult<ServiceDef> {
        let span = self.current_span();
        self.advance();
        let name = self.expect_upper_ident()?;
        self.expect(&TokenKind::Colon, "expected ':'")?;
        self.expect(&TokenKind::Newline, "expected newline")?;
        self.expect(&TokenKind::Indent, "expected indent")?;
        let mut methods = Vec::new();
        let mut routes = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            if self.at(&TokenKind::Route) {
                self.advance();
                let path = self.expect_str_literal()?;
                let kw = self.expect_ident_any()?;
                if kw != "to" {
                    return Err(BsError::new("P-103", "expected 'to' in route")
                        .with_span(self.current_span()));
                }
                let target = self.expect_upper_ident()?;
                routes.push((path, target));
            } else {
                let mut mattrs = Vec::new();
                while self.at(&TokenKind::AtSign) {
                    mattrs.push(self.parse_attr()?);
                    self.skip_newlines();
                }
                let fspan = self.current_span();
                let is_async = if self.at(&TokenKind::Async) {
                    self.advance();
                    true
                } else {
                    false
                };
                self.expect(&TokenKind::Fn, "expected 'fn' in service")?;
                let mname = self.expect_ident_any()?;
                let generics = self.parse_optional_generic_params()?;
                let params = self.parse_param_list()?;
                let return_type = if self.at(&TokenKind::Arrow) {
                    self.advance();
                    Some(self.parse_type_expr()?)
                } else {
                    None
                };
                let uses = self.parse_optional_uses()?;
                let body = if self.at(&TokenKind::Colon) {
                    self.advance();
                    Expr::new(ExprKind::Block(self.parse_block_or_inline()?), fspan)
                } else {
                    Expr::new(ExprKind::UnitLit, fspan)
                };
                methods.push(FnDecl {
                    is_async,
                    name: mname,
                    generics,
                    params,
                    return_type,
                    uses,
                    body,
                    attrs: mattrs,
                    doc: None,
                    span: fspan,
                    requires_state: None,
                    transitions_to: None,
                });
            }
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected dedent")?;
        Ok(ServiceDef {
            name,
            methods,
            routes,
            span,
        })
    }

    fn parse_product_def(&mut self) -> BsResult<ProductDef> {
        let span = self.current_span();
        self.advance();
        let name = self.expect_upper_ident()?;
        self.expect(&TokenKind::Colon, "expected ':'")?;
        self.expect(&TokenKind::Newline, "expected newline")?;
        self.expect(&TokenKind::Indent, "expected indent")?;
        let mut sections = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            let sec = self.expect_ident_any()?;
            self.expect(&TokenKind::Colon, "expected ':'")?;
            let entries = self.parse_style_props_block()?;
            sections.push((sec, entries));
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected dedent")?;
        Ok(ProductDef {
            name,
            sections,
            span,
        })
    }

    fn parse_catalogue_def(&mut self) -> BsResult<CatalogueDef> {
        let span = self.current_span();
        self.advance();
        let name = self.expect_upper_ident()?;
        let mut locales = Vec::new();
        if self.at(&TokenKind::AtSign) {
            self.advance();
            let _ = self.expect_ident_any()?;
            self.expect(&TokenKind::Colon, "expected ':'")?;
            self.expect(&TokenKind::LBracket, "expected '['")?;
            while !self.at(&TokenKind::RBracket) {
                locales.push(self.expect_ident_any()?);
                if self.at(&TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
            self.expect(&TokenKind::RBracket, "expected ']'")?;
        }
        self.expect(&TokenKind::Colon, "expected ':'")?;
        self.expect(&TokenKind::Newline, "expected newline")?;
        self.expect(&TokenKind::Indent, "expected indent")?;
        let mut messages = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            let mspan = self.current_span();
            let mname = self.expect_ident_any()?;
            let params = self.parse_param_list()?;
            self.expect(&TokenKind::Colon, "expected ':'")?;
            let is_plural = if self.at(&TokenKind::Plural) {
                self.advance();
                true
            } else {
                let _ = self.expect_ident_any()?;
                false
            };
            self.expect(&TokenKind::Colon, "expected ':'")?;
            self.expect(&TokenKind::Newline, "expected newline")?;
            self.expect(&TokenKind::Indent, "expected indent")?;
            let mut arms = Vec::new();
            while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
                self.skip_newlines();
                if self.at(&TokenKind::Dedent) {
                    break;
                }
                let cat = self.expect_ident_any()?;
                self.expect(&TokenKind::Arrow, "expected '->'")?;
                let txt = self.parse_expr()?;
                arms.push((cat, txt));
                self.skip_newlines();
            }
            self.expect(&TokenKind::Dedent, "expected dedent")?;
            messages.push(CatalogueMsg {
                name: mname,
                params,
                is_plural,
                arms,
                span: mspan,
            });
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected dedent")?;
        Ok(CatalogueDef {
            name,
            locales,
            messages,
            span,
        })
    }

    fn parse_capability_decl(&mut self, attrs: Vec<Attribute>) -> BsResult<ItemKind> {
        let span = self.current_span();
        self.expect(&TokenKind::AtSign, "expected '@'")?;
        let _ = self.expect_ident_any()?; // capability
        let name = self.expect_upper_ident()?;
        self.expect(&TokenKind::Colon, "expected ':'")?;
        self.expect(&TokenKind::Newline, "expected newline")?;
        self.expect(&TokenKind::Indent, "expected indent")?;
        let mut scope = None;
        let mut grant_source = None;
        let mut ops = Vec::new();
        let mut attenuation = Vec::new();
        let mut audit = Vec::new();
        let mut expires = None;
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            let key = self.expect_ident_any()?;
            self.expect(&TokenKind::Colon, "expected ':'")?;
            match key.as_str() {
                "scope" => scope = Some(self.expect_str_literal()?),
                "grant_source" => {
                    let gs = self.expect_upper_ident()?;
                    if self.at(&TokenKind::LParen) {
                        let _ = self.parse_arg_list()?;
                    }
                    grant_source = Some(gs);
                }
                "ops" => ops = self.parse_ident_bracket_list()?,
                "attenuation" => attenuation = self.parse_ident_bracket_list()?,
                "audit" => {
                    if self.at(&TokenKind::LBracket) {
                        audit = self.parse_ident_bracket_list()?;
                    } else {
                        while !matches!(
                            self.peek(),
                            TokenKind::Newline | TokenKind::Dedent | TokenKind::Eof
                        ) {
                            audit.push(self.expect_ident_any()?);
                            if self.at(&TokenKind::Comma) {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                    }
                }
                "expires" => {
                    let e = self.parse_expr()?;
                    expires = Some(format!("{:?}", e.kind));
                }
                _ => {
                    let _ = self.parse_expr()?;
                }
            }
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected dedent")?;
        Ok(ItemKind::CapabilityDecl(CapabilityDef {
            name,
            attrs,
            scope,
            grant_source,
            ops,
            attenuation,
            audit,
            expires,
            span,
        }))
    }

    fn parse_ident_bracket_list(&mut self) -> BsResult<Vec<String>> {
        self.expect(&TokenKind::LBracket, "expected '['")?;
        let mut out = Vec::new();
        while !self.at(&TokenKind::RBracket) {
            out.push(self.expect_ident_any()?);
            if self.at(&TokenKind::Comma) {
                self.advance();
            } else {
                break;
            }
        }
        self.expect(&TokenKind::RBracket, "expected ']'")?;
        Ok(out)
    }

    fn parse_migrate_def(&mut self) -> BsResult<MigrateDef> {
        let span = self.current_span();
        self.advance();
        let target = self.expect_upper_ident()?;
        self.expect(&TokenKind::From, "expected 'from'")?;
        let from_ver = format!("{:?}", self.advance().kind);
        let kw = self.expect_ident_any()?;
        if kw != "to" {
            return Err(
                BsError::new("P-103", "expected 'to' in migrate").with_span(self.current_span())
            );
        }
        let to_ver = format!("{:?}", self.advance().kind);
        self.expect(&TokenKind::Colon, "expected ':'")?;
        self.expect(&TokenKind::Newline, "expected newline")?;
        self.expect(&TokenKind::Indent, "expected indent")?;
        let mut steps = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            steps.push(self.parse_stmt()?);
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected dedent")?;
        Ok(MigrateDef {
            target,
            from_ver,
            to_ver,
            steps,
            span,
        })
    }

    fn parse_test_item(&mut self) -> BsResult<ItemKind> {
        self.advance();
        let name = self.expect_str_literal()?;
        self.expect(&TokenKind::Colon, "expected ':' after test name")?;
        let body = self.parse_block_or_inline()?;
        Ok(ItemKind::Test { name, body })
    }

    fn parse_property_item(&mut self) -> BsResult<ItemKind> {
        self.advance();
        let name = self.expect_str_literal()?;
        self.expect(&TokenKind::Colon, "expected ':' after property name")?;
        let body = self.parse_block_or_inline()?;
        Ok(ItemKind::Property { name, body })
    }

    pub(crate) fn parse_stmt(&mut self) -> BsResult<Stmt> {
        let span = self.current_span();
        match self.peek() {
            TokenKind::Let => {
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
                self.expect(&TokenKind::Eq, "expected '=' in let binding")?;
                let value = self.parse_expr()?;
                Ok(Stmt::Let {
                    mutable,
                    name,
                    ty,
                    value,
                    span,
                })
            }
            TokenKind::State => {
                self.advance();
                let name = self.expect_ident_any()?;
                let ty = if self.at(&TokenKind::Colon) {
                    self.advance();
                    Some(self.parse_type_expr()?)
                } else {
                    None
                };
                let tier = if self.at(&TokenKind::At) {
                    self.advance();
                    Some(self.expect_ident_any()?)
                } else {
                    None
                };
                self.expect(&TokenKind::Eq, "expected '=' in state declaration")?;
                let value = self.parse_expr()?;
                Ok(Stmt::State {
                    name,
                    ty,
                    tier,
                    value,
                    span,
                })
            }
            TokenKind::Derived => {
                self.advance();
                let name = self.expect_ident_any()?;
                let ty = if self.at(&TokenKind::Colon) {
                    self.advance();
                    Some(self.parse_type_expr()?)
                } else {
                    None
                };
                self.expect(&TokenKind::Eq, "expected '=' in derived declaration")?;
                let body = if self.at(&TokenKind::Newline) {
                    Expr::new(ExprKind::Block(self.parse_block()?), self.current_span())
                } else {
                    self.parse_expr()?
                };
                Ok(Stmt::Derived {
                    name,
                    ty,
                    body,
                    span,
                })
            }
            TokenKind::Effect => {
                let (deps, when_cond, body) = self.parse_effect_parts()?;
                Ok(Stmt::Effect {
                    deps,
                    when_cond,
                    body,
                    span,
                })
            }
            TokenKind::On => {
                self.advance();
                let mut hook = self.expect_ident_any()?;
                while self.at(&TokenKind::Dot) {
                    self.advance();
                    hook.push('.');
                    hook.push_str(&self.expect_ident_any()?);
                }
                let mut args = Vec::new();
                while self.at(&TokenKind::LParen) {
                    self.advance();
                    while !self.at(&TokenKind::RParen) {
                        args.push(self.expect_ident_any()?);
                        if self.at(&TokenKind::Colon) {
                            self.advance();
                            let _ = self.parse_type_expr()?;
                        }
                        if self.at(&TokenKind::Comma) || self.at(&TokenKind::Pipe) {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    self.expect(&TokenKind::RParen, "expected ')'")?;
                }
                let when_cond = if self.at(&TokenKind::When) {
                    self.advance();
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                self.expect(&TokenKind::Colon, "expected ':' after on handler")?;
                let body = self.parse_block_or_inline()?;
                Ok(Stmt::OnHandler {
                    hook,
                    args,
                    when_cond,
                    body,
                    span,
                })
            }
            TokenKind::Attest => {
                self.advance();
                self.expect(&TokenKind::LParen, "expected '(' after attest")?;
                let expr = self.parse_expr()?;
                self.expect(&TokenKind::Comma, "expected ','")?;
                self.expect(&TokenKind::As, "expected 'as'")?;
                self.expect(&TokenKind::Colon, "expected ':'")?;
                let as_label = self.expect_upper_ident()?;
                let mut evidence = None;
                let mut audit = None;
                while self.at(&TokenKind::Comma) {
                    self.advance();
                    let k = self.expect_ident_any()?;
                    self.expect(&TokenKind::Colon, "expected ':'")?;
                    let v = self.parse_expr()?;
                    if k == "evidence" {
                        evidence = Some(v);
                    } else if k == "audit" {
                        audit = Some(v);
                    }
                }
                self.expect(&TokenKind::RParen, "expected ')'")?;
                Ok(Stmt::Attest {
                    expr,
                    as_label,
                    evidence,
                    audit,
                    span,
                })
            }
            TokenKind::Ident(s) if s == "expect_validation_error" => {
                self.advance();
                self.expect(
                    &TokenKind::Colon,
                    "expected ':' after expect_validation_error",
                )?;
                let body = self.parse_block_or_inline()?;
                Ok(Stmt::ExpectValidationError { body, span })
            }
            TokenKind::Return => {
                self.advance();
                let val = if matches!(
                    self.peek(),
                    TokenKind::Newline | TokenKind::Dedent | TokenKind::Eof
                ) {
                    None
                } else {
                    Some(self.parse_expr()?)
                };
                Ok(Stmt::Return(val, span))
            }
            TokenKind::Break => {
                self.advance();
                let label = if let TokenKind::Ident(s) = self.peek().clone() {
                    self.advance();
                    Some(s)
                } else {
                    None
                };
                Ok(Stmt::Break(label, span))
            }
            TokenKind::Continue => {
                self.advance();
                Ok(Stmt::Continue(span))
            }
            TokenKind::For => {
                self.advance();
                let is_await = if self.at(&TokenKind::Await) {
                    self.advance();
                    true
                } else {
                    false
                };
                let pattern = self.parse_pattern()?;
                self.expect(&TokenKind::In, "expected 'in' in for loop")?;
                let iter = self.parse_expr()?;
                let key = if self.at(&TokenKind::Key) {
                    self.advance();
                    self.expect(&TokenKind::Eq, "expected '=' after key")?;
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                self.expect(&TokenKind::Colon, "expected ':' after for header")?;
                let body = self.parse_block_or_inline()?;
                Ok(Stmt::For {
                    pattern,
                    iter,
                    key,
                    is_await,
                    body,
                    span,
                })
            }
            TokenKind::While => {
                self.advance();
                if self.at(&TokenKind::Let) {
                    self.advance();
                    let pat = self.parse_pattern()?;
                    self.expect(&TokenKind::Eq, "expected '=' in while let")?;
                    let cond = self.parse_expr()?;
                    self.expect(&TokenKind::Colon, "expected ':' after while let")?;
                    let body = self.parse_block_or_inline()?;
                    Ok(Stmt::While {
                        pattern: Some(pat),
                        cond,
                        body,
                        span,
                    })
                } else {
                    let cond = self.parse_expr()?;
                    self.expect(&TokenKind::Colon, "expected ':' after while condition")?;
                    let body = self.parse_block_or_inline()?;
                    Ok(Stmt::While {
                        pattern: None,
                        cond,
                        body,
                        span,
                    })
                }
            }
            TokenKind::Loop => {
                self.advance();
                self.expect(&TokenKind::Colon, "expected ':' after loop")?;
                let body = self.parse_block_or_inline()?;
                Ok(Stmt::Loop {
                    label: None,
                    body,
                    span,
                })
            }
            TokenKind::Transaction => {
                self.advance();
                self.expect(&TokenKind::Colon, "expected ':' after transaction")?;
                let body = self.parse_block_or_inline()?;
                Ok(Stmt::Transaction { body, span })
            }
            TokenKind::Handle => {
                if matches!(self.peek_n(1), TokenKind::UpperIdent(_))
                    && self.peek_n(2) == &TokenKind::With
                {
                    self.advance();
                    let cap = self.expect_upper_ident()?;
                    self.expect(&TokenKind::With, "expected 'with' in handle")?;
                    let handler = self.parse_expr()?;
                    self.expect(&TokenKind::Colon, "expected ':' after handle header")?;
                    let body = self.parse_block_or_inline()?;
                    Ok(Stmt::Handle {
                        cap,
                        handler,
                        body,
                        span,
                    })
                } else {
                    self.advance();
                    let target = self.parse_expr()?;
                    self.expect(&TokenKind::Colon, "expected ':' after handle target")?;
                    self.expect(&TokenKind::Newline, "expected newline")?;
                    self.expect(&TokenKind::Indent, "expected indent")?;
                    let mut withs = Vec::new();
                    while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
                        self.skip_newlines();
                        if self.at(&TokenKind::Dedent) {
                            break;
                        }
                        self.expect(&TokenKind::With, "expected 'with' in handle block")?;
                        withs.push(self.parse_expr()?);
                        self.skip_newlines();
                    }
                    self.expect(&TokenKind::Dedent, "expected dedent")?;
                    Ok(Stmt::HandleComponent {
                        target,
                        withs,
                        span,
                    })
                }
            }
            TokenKind::Rel => Ok(Stmt::RelDecl(Box::new(self.parse_rel_def()?))),
            TokenKind::Ident(_) if self.peek_n(1) == &TokenKind::Colon => {
                let label = self.expect_ident_any()?;
                self.advance();
                let inner = self.parse_block()?;
                Ok(Stmt::Loop {
                    label: Some(label),
                    body: inner,
                    span,
                })
            }
            _ => Ok(Stmt::Expr(self.parse_expr()?)),
        }
    }
}
