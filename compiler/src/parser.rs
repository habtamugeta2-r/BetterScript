use crate::ast::*;
use crate::diagnostic::{BsError, BsResult, Span};
use crate::lexer::Lexer;
use crate::token::{StringPart, Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn parse_source(src: &str) -> BsResult<Program> {
        let tokens = Lexer::tokenize(src)?;
        let mut p = Parser::new(tokens);
        p.parse_program()
    }

    pub fn parse_expr_str(src: &str) -> BsResult<Expr> {
        let tokens = Lexer::tokenize(src)?;
        let mut p = Parser::new(tokens);
        p.skip_newlines();
        let expr = p.parse_expr()?;
        p.skip_newlines();
        if !p.at(&TokenKind::Eof) {
            return Err(
                BsError::new("P-103", "unexpected trailing tokens in expression")
                    .with_span(p.current_span()),
            );
        }
        Ok(expr)
    }

    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &TokenKind {
        self.tokens
            .get(self.pos)
            .map(|t| &t.kind)
            .unwrap_or(&TokenKind::Eof)
    }

    fn peek_n(&self, n: usize) -> &TokenKind {
        self.tokens
            .get(self.pos + n)
            .map(|t| &t.kind)
            .unwrap_or(&TokenKind::Eof)
    }

    fn current_span(&self) -> Span {
        self.tokens
            .get(self.pos)
            .map(|t| t.span)
            .unwrap_or_else(|| Span::new(1, 1))
    }

    fn at(&self, kind: &TokenKind) -> bool {
        self.peek() == kind
    }

    fn advance(&mut self) -> Token {
        let tok = self
            .tokens
            .get(self.pos)
            .cloned()
            .unwrap_or_else(|| Token::new(TokenKind::Eof, self.current_span()));
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    fn skip_newlines(&mut self) {
        while matches!(self.peek(), TokenKind::Newline) {
            self.advance();
        }
    }

    fn expect(&mut self, kind: &TokenKind, msg: &str) -> BsResult<Token> {
        if self.peek() == kind {
            Ok(self.advance())
        } else {
            Err(
                BsError::new("P-103", format!("{}, found {:?}", msg, self.peek()))
                    .with_span(self.current_span()),
            )
        }
    }

    fn expect_ident_any(&mut self) -> BsResult<String> {
        match self.peek().clone() {
            TokenKind::Ident(s) | TokenKind::UpperIdent(s) => {
                self.advance();
                Ok(s)
            }
            // Contextual keywords valid as field/property/param/method names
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
            other => Err(
                BsError::new("P-103", format!("expected identifier, found {:?}", other))
                    .with_span(self.current_span()),
            ),
        }
    }

    fn expect_upper_ident(&mut self) -> BsResult<String> {
        match self.peek().clone() {
            TokenKind::UpperIdent(s) => {
                self.advance();
                Ok(s)
            }
            other => Err(BsError::new(
                "P-103",
                format!("expected PascalCase identifier, found {:?}", other),
            )
            .with_span(self.current_span())),
        }
    }

    fn expect_str_literal(&mut self) -> BsResult<String> {
        match self.peek().clone() {
            TokenKind::StrLit(parts) => {
                self.advance();
                let mut out = String::new();
                for p in parts {
                    match p {
                        StringPart::Literal(s) => out.push_str(&s),
                        StringPart::Expr(e) => {
                            out.push('{');
                            out.push_str(&e);
                            out.push('}');
                        }
                    }
                }
                Ok(out)
            }
            TokenKind::RawStrLit(s) => {
                self.advance();
                Ok(s)
            }
            other => Err(BsError::new(
                "P-103",
                format!("expected string literal, found {:?}", other),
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
        } else {
            let name = self.expect_ident_any()?;
            self.expect(&TokenKind::From, "expected 'from' in import")?;
            ImportKind::Default(name)
        };
        let from = self.expect_str_literal()?;
        Ok(ImportDecl { kind, from, span })
    }

    fn parse_item(&mut self) -> BsResult<Item> {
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
            // Check for `@capability Name:` declaration
            if matches!(self.peek_n(1), TokenKind::Ident(s) if s == "capability") {
                let span = self.current_span();
                return Ok(Item {
                    attrs,
                    exported: false,
                    doc,
                    kind: self.parse_capability_decl()?,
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
        let kind = match self.peek() {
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

        // Extract `@state(Draft, Review, Published)` attribute into the struct's
        // declared typestates, and remove it from the item's attribute list.
        if let ItemKind::Struct { state_transitions, .. } = &mut kind {
            if let Some(idx) = attrs.iter().position(|a| a.name == "state") {
                let state_attr = attrs.remove(idx);
                for arg in &state_attr.args {
                    if let Expr::Ident(name) = &arg.value {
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

    fn parse_attr(&mut self) -> BsResult<Attribute> {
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
                    let key = self.expect_ident_any()?;
                    self.advance();
                    let value = self.parse_expr()?;
                    args.push(AttrArg {
                        key: Some(key),
                        value,
                    });
                } else {
                    let value = self.parse_expr()?;
                    args.push(AttrArg { key: None, value });
                }
                if self.at(&TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
            self.expect(&TokenKind::RParen, "expected ')' after attribute arguments")?;
        } else if self.at(&TokenKind::LBrace) {
            self.advance();
            while !self.at(&TokenKind::RBrace) {
                let key = self.expect_ident_any()?;
                self.expect(&TokenKind::Colon, "expected ':' in attribute block")?;
                let value = self.parse_expr()?;
                args.push(AttrArg {
                    key: Some(key),
                    value,
                });
                if self.at(&TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
            self.expect(&TokenKind::RBrace, "expected '}' closing attribute")?;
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
        self.expect(&TokenKind::Eq, "expected '=' in const declaration")?;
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
        self.expect(&TokenKind::Eq, "expected '=' in let declaration")?;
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
        self.advance(); // store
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
        }
        let when_cond = if self.at(&TokenKind::When) {
            self.advance();
            Some(self.parse_expr()?)
        } else {
            None
        };
        self.expect(&TokenKind::Colon, "expected ':' after effect header")?;
        let body = self.parse_block_or_inline()?;
        Ok((deps, when_cond, body))
    }

    fn parse_unit_decl(&mut self) -> BsResult<ItemKind> {
        self.advance(); // unit
        let name = self.expect_ident_any()?;
        self.expect(&TokenKind::Colon, "expected ':' after unit name")?;
        let dim = self.expect_ident_any()?;
        let (factor, base_unit) = if self.at(&TokenKind::Eq) {
            self.advance();
            let factor = self.parse_expr()?;
            let base = if matches!(self.peek(), TokenKind::Ident(_) | TokenKind::UpperIdent(_)) {
                Some(self.expect_ident_any()?)
            } else {
                None
            };
            (Some(factor), base)
        } else {
            (None, None)
        };
        Ok(ItemKind::UnitDecl {
            name,
            dim,
            factor,
            base_unit,
        })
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
        self.advance(); // validator
        let type_name = self.expect_upper_ident()?;
        self.expect(&TokenKind::Dot, "expected '.' in validator Name.fn")?;
        let fn_name = self.expect_ident_any()?;
        let params = self.parse_param_list()?;
        if self.at(&TokenKind::Arrow) {
            self.advance();
            let _ = self.parse_type_expr()?;
        }
        // cost: can appear inline on the signature line OR as first item in indented body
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
            // cost: may also appear as first item in indented body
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
            let tail = if let Some(Stmt::Expr(e)) = stmts.last() {
                let e = e.clone();
                stmts.pop();
                Some(Box::new(e))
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
            state_transitions: Vec::new(),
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
                self.expect(&TokenKind::RParen, "expected ')' after variant fields")?;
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
        self.expect(&TokenKind::Colon, "expected ':' after trait name")?;
        self.expect(&TokenKind::Newline, "expected newline after ':'")?;
        self.expect(&TokenKind::Indent, "expected indented trait methods")?;
        let mut assoc_types = Vec::new();
        let mut methods = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            while matches!(self.peek(), TokenKind::DocComment(_)) {
                self.advance();
                self.skip_newlines();
            }
            if self.at(&TokenKind::TypeKw) {
                self.advance();
                assoc_types.push(self.expect_upper_ident()?);
                self.skip_newlines();
                continue;
            }
            let is_async = if self.at(&TokenKind::Async) {
                self.advance();
                true
            } else {
                false
            };
            self.expect(&TokenKind::Fn, "expected 'fn' in trait")?;
            let mname = self.expect_ident_any()?;
            let params = self.parse_param_list()?;
            let return_type = if self.at(&TokenKind::Arrow) {
                self.advance();
                Some(self.parse_type_expr()?)
            } else {
                None
            };
            let uses = self.parse_optional_uses()?.unwrap_or_default();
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
                format!("[{}]", inner)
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

    fn parse_fn_decl_with_meta(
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
        let return_type = if self.at(&TokenKind::Arrow) {
            self.advance();
            Some(self.parse_type_expr()?)
        } else {
            None
        };
        let uses = self.parse_optional_uses()?;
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
        // Extract `@requires(State)` and `@transitions(to: State)` from attributes.
        let mut requires_state = None;
        let mut transitions_to = None;
        let mut filtered_attrs = Vec::new();
        for attr in attrs {
            if attr.name == "requires" {
                if let Some(Expr::Ident(state)) = attr.args.get(0).map(|a| &a.value) {
                    requires_state = Some(state.clone());
                }
            } else if attr.name == "transitions" {
                for arg in &attr.args {
                    if arg.key.as_deref() == Some("to") {
                        if let Expr::Ident(state) = &arg.value {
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

    // -----------------------------------------------------------------------
    // Component, Behavior, Mixin, View, Tokens
    // -----------------------------------------------------------------------

    fn parse_component_decl(&mut self) -> BsResult<ComponentDecl> {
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
                }
                self.expect(&TokenKind::Colon, "expected ':' after style")?;
                style.extend(self.parse_style_block()?);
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

    fn parse_logic_block(&mut self) -> BsResult<Vec<Item>> {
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

    fn parse_behavior_decl(&mut self) -> BsResult<BehaviorDecl> {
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
        })
    }

    fn parse_mixin_decl(&mut self) -> BsResult<MixinDecl> {
        self.advance();
        let name = self.expect_upper_ident()?;
        let params = if self.at(&TokenKind::LParen) {
            self.parse_param_list()?
        } else {
            Vec::new()
        };
        let extends = if self.at(&TokenKind::LParen) {
            self.advance();
            let b = self.expect_upper_ident()?;
            self.expect(&TokenKind::RParen, "expected ')'")?;
            Some(b)
        } else {
            None
        };
        self.expect(&TokenKind::Colon, "expected ':'")?;
        let rules = self.parse_style_block()?;
        Ok(MixinDecl {
            name,
            params,
            extends,
            rules,
        })
    }

    fn parse_view_def(&mut self) -> BsResult<ViewDef> {
        self.advance();
        let name = self.expect_upper_ident()?;
        let params = if self.at(&TokenKind::LParen) {
            self.parse_param_list()?
        } else {
            Vec::new()
        };
        self.expect(&TokenKind::Colon, "expected ':'")?;
        let nodes = self.parse_view_block()?;
        Ok(ViewDef {
            name,
            params,
            nodes,
        })
    }

    fn parse_view_block(&mut self) -> BsResult<Vec<ViewNode>> {
        self.expect(&TokenKind::Newline, "expected newline after ':'")?;
        self.expect(&TokenKind::Indent, "expected indented view nodes")?;
        let mut nodes = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            nodes.push(self.parse_view_node()?);
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected end of view block")?;
        Ok(nodes)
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
                self.expect(&TokenKind::Eq, "expected '=' after key")?;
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
            let cond = self.parse_expr()?;
            self.expect(&TokenKind::Colon, "expected ':'")?;
            let then_nodes = self.parse_view_block()?;
            let saved = self.pos;
            self.skip_newlines();
            let else_nodes = if self.at(&TokenKind::Else) {
                self.advance();
                self.expect(&TokenKind::Colon, "expected ':'")?;
                self.parse_view_block()?
            } else {
                self.pos = saved;
                Vec::new()
            };
            return Ok(ViewNode::If {
                cond,
                then_nodes,
                else_nodes,
                span,
            });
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
        if self.at(&TokenKind::Use) {
            self.advance();
            let name = self.expect_upper_ident()?;
            let args = if self.at(&TokenKind::LParen) {
                self.parse_arg_list()?
            } else {
                Vec::new()
            };
            return Ok(ViewNode::Use { name, args, span });
        }

        // Element node: `tag.class1.class2[prop=val] "text" on:click=...` or `:` block
        let tag = self.expect_ident_any()?;
        let mut classes = Vec::new();
        while self.at(&TokenKind::Dot) {
            self.advance();
            classes.push(self.expect_ident_any()?);
        }
        let mut inline_props = Vec::new();
        if self.at(&TokenKind::LBracket) {
            self.advance();
            while !self.at(&TokenKind::RBracket) {
                let pname = self.expect_ident_any()?;
                self.expect(&TokenKind::Eq, "expected '=' in inline view props")?;
                let pval = self.parse_expr()?;
                inline_props.push((pname, pval));
                if self.at(&TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
            self.expect(&TokenKind::RBracket, "expected ']'")?;
        }

        let mut text = None;
        let mut props = Vec::new();
        let mut children = Vec::new();
        let mut uses = Vec::new();

        // Check for inline properties like `label="Name"` or `kind=submit` or string literal `"Save"`
        loop {
            if matches!(self.peek(), TokenKind::StrLit(_) | TokenKind::RawStrLit(_)) {
                text = Some(self.parse_primary()?);
            } else if self.at(&TokenKind::On) && self.peek_n(1) == &TokenKind::Colon {
                self.advance(); // on
                self.advance(); // :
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
            } else if matches!(self.peek(), TokenKind::Ident(_) | TokenKind::UpperIdent(_))
                && self.peek_n(1) == &TokenKind::Eq
            {
                let pname = self.expect_ident_any()?;
                self.advance(); // =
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
                        uses.push((uname, uargs));
                    } else if self.at(&TokenKind::On) {
                        self.advance();
                        let hook = self.expect_ident_any()?;
                        let mut mods = Vec::new();
                        while self.at(&TokenKind::Dot) {
                            self.advance();
                            mods.push(self.expect_ident_any()?);
                        }
                        if self.at(&TokenKind::LParen) {
                            let _ = self.parse_arg_list()?;
                        }
                        self.expect(&TokenKind::Colon, "expected ':'")?;
                        let b = self.parse_block_or_inline()?;
                        props.push(ViewProp {
                            name: hook.clone(),
                            value: ViewPropVal::Event {
                                hook,
                                modifiers: mods,
                                handler: Expr::new(ExprKind::Block(b), cspan),
                            },
                            span: cspan,
                        });
                    } else if matches!(self.peek(), TokenKind::Ident(s) if s == "bind")
                        && self.peek_n(1) == &TokenKind::Colon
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
                        self.advance(); // :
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
                // Single-line child node like `field label="Name": input bind=&mut block.name`
                children.push(self.parse_view_node()?);
            }
        }

        Ok(ViewNode::Element(ViewElement {
            tag,
            classes,
            inline_props,
            text,
            props,
            children,
            uses,
            span,
        }))
    }

    fn parse_style_block(&mut self) -> BsResult<Vec<StyleItem>> {
        self.expect(&TokenKind::Newline, "expected newline after ':'")?;
        self.expect(&TokenKind::Indent, "expected indented style block")?;
        let mut items = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            if self.at(&TokenKind::AtSign) {
                self.advance();
                let name = self.expect_ident_any()?;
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
                                conds.push(buf.trim().to_string());
                                buf.clear();
                            }
                            other => buf.push_str(&format!("{:?} ", other)),
                        }
                    }
                    if !buf.trim().is_empty() {
                        conds.push(buf.trim().to_string());
                    }
                }
                let _ = name;
                self.expect(&TokenKind::Colon, "expected ':' after @env")?;
                let rules = self.parse_style_block()?;
                items.push(StyleItem::Env { conds, rules });
            } else if self.at(&TokenKind::When) {
                self.advance();
                let cond = self.parse_style_selector_or_cond()?;
                self.expect(&TokenKind::Colon, "expected ':' after when")?;
                let sub = self.parse_style_props_block()?;
                items.push(StyleItem::When { cond, props: sub });
            } else if self.at(&TokenKind::Dot)
                || (matches!(self.peek(), TokenKind::Ident(_))
                    && self.peek_n(1) == &TokenKind::Colon
                    && matches!(self.peek_n(2), TokenKind::Newline))
            {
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

    fn parse_style_selector_or_cond(&mut self) -> BsResult<String> {
        let mut s = String::new();
        while !matches!(
            self.peek(),
            TokenKind::Colon | TokenKind::Newline | TokenKind::Eof
        ) || (self.at(&TokenKind::Colon)
            && matches!(self.peek_n(1), TokenKind::Ident(_))
            && s.is_empty())
        {
            match self.advance().kind {
                TokenKind::Dot => s.push('.'),
                TokenKind::Colon => s.push(':'),
                TokenKind::Ident(id) | TokenKind::UpperIdent(id) => s.push_str(&id),
                _ => break,
            }
        }
        Ok(s)
    }

    fn parse_style_props_block(&mut self) -> BsResult<Vec<(String, Expr)>> {
        self.expect(&TokenKind::Newline, "expected newline")?;
        self.expect(&TokenKind::Indent, "expected indent")?;
        let mut out = Vec::new();
        while !self.at(&TokenKind::Dedent) && !self.at(&TokenKind::Eof) {
            self.skip_newlines();
            if self.at(&TokenKind::Dedent) {
                break;
            }
            let pname = self.expect_ident_any()?;
            self.expect(&TokenKind::Colon, "expected ':'")?;
            let pval = self.parse_expr()?;
            out.push((pname, pval));
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected dedent")?;
        Ok(out)
    }

    fn parse_tokens_def(&mut self) -> BsResult<TokensDef> {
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
            let entries = self.parse_style_props_block()?;
            groups.push((gname, entries));
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected end of tokens")?;
        Ok(TokensDef { name, groups })
    }

    // -----------------------------------------------------------------------
    // Datalog `rel`, `session`, `service`, `product`, `catalogue`, `@capability`, `migrate`
    // -----------------------------------------------------------------------

    fn parse_rel_def(&mut self) -> BsResult<RelDef> {
        let span = self.current_span();
        self.advance(); // rel
        let name = self.expect_ident_any()?;
        self.expect(&TokenKind::LParen, "expected '(' in rel")?;
        let mut params = Vec::new();
        let mut head_args = Vec::new();
        let mut is_typed_decl = false;
        while !self.at(&TokenKind::RParen) {
            if matches!(self.peek(), TokenKind::Ident(_)) && self.peek_n(1) == &TokenKind::Colon {
                is_typed_decl = true;
                let pname = self.expect_ident_any()?;
                self.advance(); // :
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
        let _ = is_typed_decl;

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
                    ExprKind::Call { callee, args } => {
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
                                ExprKind::Call { callee, args },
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
        } else {
            self.expect(&TokenKind::Colon, "expected ':' or ':-' in rel")?;
            let cond = if self.at(&TokenKind::Newline) {
                Expr::new(ExprKind::Block(self.parse_block()?), span)
            } else {
                self.parse_expr()?
            };
            RelKind::Extensional(cond)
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
            loop {
                if matches!(self.peek(), TokenKind::Ident(s) if s == "monotone") {
                    self.advance();
                    monotone = true;
                } else if self.at(&TokenKind::AtSign) {
                    self.advance();
                    let attr = self.expect_ident_any()?;
                    if attr == "nonmonotone" {
                        nonmonotone = true;
                    }
                } else if matches!(self.peek(), TokenKind::Ident(s) if s == "support_index") {
                    self.advance();
                    self.expect(&TokenKind::Colon, "expected ':'")?;
                    let v = self.expect_ident_any()?;
                    support_index = v == "on";
                } else {
                    break;
                }
            }
            aggregate = Some(AggregateClause {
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
        self.advance(); // session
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
        self.expect(&TokenKind::Dedent, "expected end of session block")?;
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
        self.advance(); // service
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
                methods.push(self.parse_fn_decl_with_meta(mattrs, None)?);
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
        self.advance(); // product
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
        self.advance(); // catalogue
        let name = self.expect_upper_ident()?;
        let mut locales = Vec::new();
        if self.at(&TokenKind::AtSign) {
            self.advance();
            let _ = self.expect_ident_any()?; // locales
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
                let _ = self.expect_ident_any()?; // one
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

    fn parse_capability_decl(&mut self) -> BsResult<ItemKind> {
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
            attrs: Vec::new(),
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
        self.advance(); // migrate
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
        let func = self.parse_fn_decl_with_meta(Vec::new(), None)?;
        self.skip_newlines();
        self.expect(&TokenKind::Dedent, "expected dedent")?;
        Ok(MigrateDef {
            target,
            from_ver,
            to_ver,
            func,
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

    fn parse_optional_generic_params(&mut self) -> BsResult<Vec<String>> {
        if !self.at(&TokenKind::Lt) {
            return Ok(Vec::new());
        }
        self.advance();
        let mut out = Vec::new();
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
            out.push(name);
            if self.at(&TokenKind::Comma) {
                self.advance();
            } else {
                break;
            }
        }
        self.expect(&TokenKind::Gt, "expected '>' closing generic parameters")?;
        Ok(out)
    }

    fn parse_param_list(&mut self) -> BsResult<Vec<Param>> {
        self.expect(&TokenKind::LParen, "expected '(' for parameter list")?;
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

    fn parse_optional_uses(&mut self) -> BsResult<Option<Vec<String>>> {
        if !self.at(&TokenKind::Uses) {
            return Ok(None);
        }
        self.advance();
        self.expect(&TokenKind::LBrace, "expected '{' after 'uses'")?;
        let mut caps = Vec::new();
        while !self.at(&TokenKind::RBrace) {
            let name = self.expect_upper_ident()?;
            if self.at(&TokenKind::Dot) {
                self.advance();
                let _op = self.expect_ident_any()?;
                if self.at(&TokenKind::LParen) {
                    self.advance();
                    let mut depth = 1usize;
                    while depth > 0 && !self.at(&TokenKind::Eof) {
                        match self.advance().kind {
                            TokenKind::LParen => depth += 1,
                            TokenKind::RParen => depth -= 1,
                            _ => {}
                        }
                    }
                }
            } else if self.at(&TokenKind::LParen) {
                let _ = self.parse_arg_list()?;
            }
            caps.push(name);
            if self.at(&TokenKind::Comma) {
                self.advance();
            } else {
                break;
            }
        }
        self.expect(&TokenKind::RBrace, "expected '}' closing 'uses'")?;
        Ok(Some(caps))
    }

    fn parse_type_expr(&mut self) -> BsResult<TypeExpr> {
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
                        // Support `table<Block by id, max: 50000>` and `str<256>`
                        if matches!(self.peek(), TokenKind::IntLit(_, _)) {
                            if let TokenKind::IntLit(n, _) = self.advance().kind {
                                g.push(TypeExpr::Named(n.to_string(), vec![]));
                            }
                        } else if matches!(self.peek(), TokenKind::Ident(s) if s == "by" || s == "index" || s == "max")
                        {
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
                    format!("expected type expression, found {:?}", other),
                )
                .with_span(self.current_span()))
            }
        };
        while self.at(&TokenKind::Question) {
            self.advance();
            ty = TypeExpr::Optional(Box::new(ty));
        }
        Ok(ty)
    }

    fn parse_block_or_inline(&mut self) -> BsResult<Block> {
        let span = self.current_span();
        if self.at(&TokenKind::Newline) {
            self.parse_block()
        } else {
            let expr = self.parse_expr()?;
            Ok(Block {
                stmts: Vec::new(),
                tail: Some(Box::new(expr)),
                span,
            })
        }
    }

    fn parse_block(&mut self) -> BsResult<Block> {
        let span = self.current_span();
        self.skip_newlines();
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
        self.expect(&TokenKind::Dedent, "expected end of indented block")?;
        let tail = if let Some(Stmt::Expr(e)) = stmts.last() {
            let e = e.clone();
            stmts.pop();
            Some(Box::new(e))
        } else {
            None
        };
        Ok(Block { stmts, tail, span })
    }

    fn parse_stmt(&mut self) -> BsResult<Stmt> {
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
                        if self.at(&TokenKind::Comma) | self.at(&TokenKind::Pipe) {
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
                // Both `handle Cap with handler:\n block` AND `handle Comp():\n with ...`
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
            _ => {
                let expr = self.parse_expr()?;
                Ok(Stmt::Expr(expr))
            }
        }
    }

    pub fn parse_expr(&mut self) -> BsResult<Expr> {
        self.parse_assignment()
    }

    fn parse_assignment(&mut self) -> BsResult<Expr> {
        let lhs = self.parse_ternary()?;
        let span = self.current_span();
        let op = match self.peek() {
            TokenKind::Eq => AssignOp::Assign,
            TokenKind::PlusEq => AssignOp::AddAssign,
            TokenKind::MinusEq => AssignOp::SubAssign,
            TokenKind::StarEq => AssignOp::MulAssign,
            TokenKind::SlashEq => AssignOp::DivAssign,
            TokenKind::QEq => AssignOp::CoalesceAssign,
            _ => return Ok(lhs),
        };
        self.advance();
        let rhs = self.parse_assignment()?;
        Ok(Expr::new(
            ExprKind::Assign {
                target: Box::new(lhs),
                op,
                value: Box::new(rhs),
            },
            span,
        ))
    }

    fn parse_ternary(&mut self) -> BsResult<Expr> {
        let expr = self.parse_coalesce()?;
        if self.at(&TokenKind::If) {
            let span = self.current_span();
            self.advance();
            let cond = self.parse_coalesce()?;
            self.expect(&TokenKind::Else, "expected 'else' in postfix conditional")?;
            let else_branch = self.parse_ternary()?;
            return Ok(Expr::new(
                ExprKind::If {
                    cond: Box::new(cond),
                    then_branch: Box::new(expr),
                    else_branch: Some(Box::new(else_branch)),
                },
                span,
            ));
        }
        Ok(expr)
    }

    fn parse_coalesce(&mut self) -> BsResult<Expr> {
        let mut expr = self.parse_or()?;
        if self.at(&TokenKind::QuestionQ) {
            let span = self.current_span();
            self.advance();
            let rhs = self.parse_coalesce()?;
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
        while self.at(&TokenKind::Bor) {
            let span = self.current_span();
            self.advance();
            let rhs = self.parse_bit_xor()?;
            expr = Expr::new(
                ExprKind::Binary {
                    op: BinOp::Bor,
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
        while self.at(&TokenKind::Bxor) {
            let span = self.current_span();
            self.advance();
            let rhs = self.parse_bit_and()?;
            expr = Expr::new(
                ExprKind::Binary {
                    op: BinOp::Bxor,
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
        while self.at(&TokenKind::Band) {
            let span = self.current_span();
            self.advance();
            let rhs = self.parse_cmp()?;
            expr = Expr::new(
                ExprKind::Binary {
                    op: BinOp::Band,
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

    fn parse_add(&mut self) -> BsResult<Expr> {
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
                let name = self.expect_ident_any()?;
                if self.at(&TokenKind::Lt) && self.looks_like_turbofish() {
                    self.skip_generic_args();
                }
                if self.at(&TokenKind::LParen) {
                    let args = self.parse_arg_list()?;
                    expr = Expr::new(
                        ExprKind::MethodCall {
                            expr: Box::new(expr),
                            method: name,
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
            } else if self.at(&TokenKind::LParen) {
                let args = self.parse_arg_list()?;
                expr = Expr::new(
                    ExprKind::Call {
                        callee: Box::new(expr),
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
            } else if self.at(&TokenKind::Question) {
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

    fn looks_like_turbofish(&self) -> bool {
        matches!(
            self.peek_n(1),
            TokenKind::UpperIdent(_) | TokenKind::Ident(_)
        ) && matches!(
            self.peek_n(2),
            TokenKind::Gt | TokenKind::Comma | TokenKind::Lt
        )
    }

    fn skip_generic_args(&mut self) {
        if !self.at(&TokenKind::Lt) {
            return;
        }
        self.advance();
        let mut depth = 1usize;
        while depth > 0 && !self.at(&TokenKind::Eof) {
            match self.advance().kind {
                TokenKind::Lt => depth += 1,
                TokenKind::Gt => depth -= 1,
                _ => {}
            }
        }
    }

    fn parse_arg_list(&mut self) -> BsResult<Vec<Arg>> {
        self.expect(&TokenKind::LParen, "expected '('")?;
        let mut args = Vec::new();
        while !self.at(&TokenKind::RParen) {
            if matches!(self.peek(), TokenKind::Ident(_) | TokenKind::UpperIdent(_))
                && self.peek_n(1) == &TokenKind::Colon
            {
                let name = self.expect_ident_any()?;
                self.advance();
                let value = self.parse_expr()?;
                args.push(Arg {
                    name: Some(name),
                    value,
                });
            } else {
                let value = self.parse_expr()?;
                args.push(Arg { name: None, value });
            }
            if self.at(&TokenKind::Comma) {
                self.advance();
            } else if self.at(&TokenKind::RParen) {
                break;
            } else {
                // Allow space-separated numeric color components e.g. oklch(65% 0.19 260)
                continue;
            }
        }
        self.expect(&TokenKind::RParen, "expected ')'")?;
        Ok(args)
    }

    fn parse_primary(&mut self) -> BsResult<Expr> {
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
                self.expect(&TokenKind::LParen, "expected '(' after start")?;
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
            TokenKind::Declassify => {
                self.advance();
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
                let expr = if self.at(&TokenKind::LParen) && tier.is_none() {
                    self.advance();
                    let inner = self.parse_expr()?;
                    let mut why = None;
                    while self.at(&TokenKind::Comma) {
                        self.advance();
                        let k = self.expect_ident_any()?;
                        self.expect(&TokenKind::Colon, "expected ':'")?;
                        let v = self.parse_expr()?;
                        if k == "why" || k == "reason" {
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
                } else {
                    self.parse_coalesce()?
                };
                let mut why = None;
                if self.at(&TokenKind::Comma) {
                    self.advance();
                    let _ = self.expect_ident_any()?; // why
                    self.expect(&TokenKind::Colon, "expected ':'")?;
                    let s = self.expect_str_literal()?;
                    why = Some(s);
                }
                if self.at(&TokenKind::Colon) {
                    self.advance();
                    let body = self.parse_expr()?;
                    return Ok(Expr::new(
                        ExprKind::Declassify {
                            tier,
                            expr: Box::new(body),
                            why,
                        },
                        span,
                    ));
                }
                Ok(Expr::new(
                    ExprKind::Declassify {
                        tier,
                        expr: Box::new(expr),
                        why,
                    },
                    span,
                ))
            }
            TokenKind::Async if matches!(self.peek_n(1), TokenKind::Pipe | TokenKind::PipePipe) => {
                self.advance();
                self.parse_closure(true, span)
            }
            TokenKind::Ident(s) => {
                self.advance();
                Ok(Expr::new(ExprKind::Ident(s), span))
            }
            TokenKind::UpperIdent(s) => {
                self.advance();
                if self.at(&TokenKind::LParen) && self.looks_like_struct_lit() {
                    let args = self.parse_arg_list()?;
                    let mut fields = Vec::new();
                    for a in args {
                        if let Some(k) = a.name {
                            fields.push((k, a.value));
                        }
                    }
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
                BsError::new("P-103", format!("expected expression, found {:?}", other))
                    .with_span(span),
            ),
        }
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
                params,
                is_async,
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
            let arm_span = self.current_span();
            if self.at(&TokenKind::Case) {
                self.advance();
                let pattern = self.parse_pattern()?;
                let guard = if self.at(&TokenKind::When) {
                    self.advance();
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                self.expect(&TokenKind::Colon, "expected ':' after case pattern")?;
                let body = Expr::new(ExprKind::Block(self.parse_block_or_inline()?), arm_span);
                arms.push(MatchArm {
                    pattern: Some(pattern),
                    guard,
                    body,
                    span: arm_span,
                });
            } else if self.at(&TokenKind::Default) {
                self.advance();
                self.expect(&TokenKind::Colon, "expected ':' after default")?;
                let body = Expr::new(ExprKind::Block(self.parse_block_or_inline()?), arm_span);
                arms.push(MatchArm {
                    pattern: None,
                    guard: None,
                    body,
                    span: arm_span,
                });
            } else {
                return Err(BsError::new(
                    "P-103",
                    format!(
                        "expected 'case' or 'default' in match, found {:?}",
                        self.peek()
                    ),
                )
                .with_span(arm_span));
            }
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected end of match block")?;
        Ok(Expr::new(
            ExprKind::Match {
                expr: Box::new(expr),
                arms,
            },
            span,
        ))
    }

    fn parse_pattern(&mut self) -> BsResult<Pattern> {
        let mut alts = vec![self.parse_atom_pattern()?];
        while self.at(&TokenKind::Pipe) {
            self.advance();
            alts.push(self.parse_atom_pattern()?);
        }
        if alts.len() == 1 {
            Ok(alts.pop().unwrap())
        } else {
            Ok(Pattern::Alt(alts))
        }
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
                        StringPart::Expr(e) => StrInterpPart::Literal(format!("{{{}}}", e)),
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
            other => Err(BsError::new(
                "P-103",
                format!("unexpected token in pattern: {:?}", other),
            )
            .with_span(span)),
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
        self.expect(&TokenKind::RParen, "expected ')' in pattern")?;
        Ok(fields)
    }
}
