//! Control-Flow Graph (CFG) IR for location-sensitive Polonius/NLL borrow analysis,
//! initialization/move tracking, and static typestate checking (S3 / P13).

use bs_diagnostics::Span;
use bs_syntax::ast::{Block, Expr, ExprKind, Stmt, UnaryOp};

pub type BlockId = usize;

/// Abstract memory location (`var`, `var.field`, `var[...]`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Place {
    pub root: String,
    pub fields: Vec<String>,
}

impl Place {
    pub fn var(name: impl Into<String>) -> Self {
        Self {
            root: name.into(),
            fields: Vec::new(),
        }
    }

    pub fn with_field(&self, field: impl Into<String>) -> Self {
        let mut next = self.clone();
        next.fields.push(field.into());
        next
    }

    /// True if `self` and `other` can alias (disjoint struct fields `.a` vs `.b` do NOT conflict!).
    pub fn conflicts_with(&self, other: &Place) -> bool {
        if self.root != other.root {
            return false;
        }
        let min_len = self.fields.len().min(other.fields.len());
        self.fields[..min_len] == other.fields[..min_len]
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoanKind {
    Shared,
    Mutable,
}

#[derive(Debug, Clone)]
pub enum CfgOp {
    DeclareVar {
        name: String,
        mutable: bool,
        init_type: Option<String>,
        has_type_state: Option<String>,
        span: Span,
    },
    UseVar {
        place: Place,
        span: Span,
    },
    MoveVar {
        place: Place,
        span: Span,
    },
    Assign {
        place: Place,
        span: Span,
    },
    Borrow {
        target_binding: Option<String>,
        kind: LoanKind,
        place: Place,
        span: Span,
    },
    MutateTableGetMut {
        table: String,
        key_expr: Option<String>,
        span: Span,
    },
    TypestateCall {
        receiver: Option<Place>,
        method: String,
        span: Span,
    },
    StoreKill {
        target: Place,
        span: Span,
    },
    FlushStatementLoans,
}

#[derive(Debug, Clone)]
pub enum Terminator {
    Goto(BlockId),
    Branch { then_bb: BlockId, else_bb: BlockId },
    Switch(Vec<BlockId>),
    Return,
    Unreachable,
}

#[derive(Debug, Clone)]
pub struct BasicBlock {
    pub id: BlockId,
    pub ops: Vec<CfgOp>,
    pub term: Terminator,
}

#[derive(Debug, Clone)]
pub struct Cfg {
    pub blocks: Vec<BasicBlock>,
    pub entry: BlockId,
}

impl Cfg {
    pub fn build_from_block(block: &Block) -> Self {
        let mut builder = CfgBuilder {
            blocks: vec![BasicBlock {
                id: 0,
                ops: Vec::new(),
                term: Terminator::Return,
            }],
        };
        let exit = builder.lower_block(0, block);
        if matches!(builder.blocks[exit].term, Terminator::Goto(_)) {
            builder.blocks[exit].term = Terminator::Return;
        }
        Cfg {
            blocks: builder.blocks,
            entry: 0,
        }
    }

    pub fn build_from_expr(expr: &Expr) -> Self {
        let mut builder = CfgBuilder {
            blocks: vec![BasicBlock {
                id: 0,
                ops: Vec::new(),
                term: Terminator::Return,
            }],
        };
        let exit = builder.lower_expr(0, expr);
        builder.blocks[exit].term = Terminator::Return;
        Cfg {
            blocks: builder.blocks,
            entry: 0,
        }
    }

    pub fn predecessors(&self) -> Vec<Vec<BlockId>> {
        let mut preds = vec![Vec::new(); self.blocks.len()];
        for b in &self.blocks {
            match &b.term {
                Terminator::Goto(n) => {
                    if *n < preds.len() {
                        preds[*n].push(b.id);
                    }
                }
                Terminator::Branch { then_bb, else_bb } => {
                    if *then_bb < preds.len() {
                        preds[*then_bb].push(b.id);
                    }
                    if *else_bb < preds.len() {
                        preds[*else_bb].push(b.id);
                    }
                }
                Terminator::Switch(targets) => {
                    for &t in targets {
                        if t < preds.len() {
                            preds[t].push(b.id);
                        }
                    }
                }
                Terminator::Return | Terminator::Unreachable => {}
            }
        }
        preds
    }
}

struct CfgBuilder {
    blocks: Vec<BasicBlock>,
}

impl CfgBuilder {
    fn new_block(&mut self) -> BlockId {
        let id = self.blocks.len();
        self.blocks.push(BasicBlock {
            id,
            ops: Vec::new(),
            term: Terminator::Unreachable,
        });
        id
    }

    fn emit(&mut self, bb: BlockId, op: CfgOp) {
        self.blocks[bb].ops.push(op);
    }

    fn lower_block(&mut self, mut bb: BlockId, block: &Block) -> BlockId {
        for stmt in &block.stmts {
            bb = self.lower_stmt(bb, stmt);
        }
        if let Some(tail) = &block.tail {
            bb = self.lower_expr(bb, tail);
        }
        bb
    }

    fn lower_stmt(&mut self, mut bb: BlockId, stmt: &Stmt) -> BlockId {
        match stmt {
            Stmt::Let {
                mutable,
                name,
                value,
                span,
                ..
            } => {
                // Record borrows stored into `let r = &x` or `let r = &mut x`
                let borrow_info = extract_borrow_target(value);
                if borrow_info.is_none() {
                    bb = self.lower_expr_for_binding(bb, Some(name), value);
                } else if let Some((kind, place)) = borrow_info {
                    self.emit(
                        bb,
                        CfgOp::Borrow {
                            target_binding: Some(name.clone()),
                            kind,
                            place,
                            span: value.span,
                        },
                    );
                }
                let init_type = match &value.kind {
                    ExprKind::StructLit { name: sname, .. } => Some(sname.clone()),
                    ExprKind::Call { callee, .. } => {
                        if let ExprKind::Ident(fn_name) = &callee.kind {
                            Some(format!("__fn_ret:{fn_name}"))
                        } else {
                            None
                        }
                    }
                    _ => None,
                };
                self.emit(
                    bb,
                    CfgOp::DeclareVar {
                        name: name.clone(),
                        mutable: *mutable,
                        init_type,
                        has_type_state: None,
                        span: *span,
                    },
                );
                self.emit(bb, CfgOp::FlushStatementLoans);
                bb
            }
            Stmt::State {
                name, value, span, ..
            } => {
                bb = self.lower_expr(bb, value);
                self.emit(
                    bb,
                    CfgOp::DeclareVar {
                        name: name.clone(),
                        mutable: true,
                        init_type: None,
                        has_type_state: None,
                        span: *span,
                    },
                );
                self.emit(bb, CfgOp::FlushStatementLoans);
                bb
            }
            Stmt::Return(opt, _) => {
                if let Some(e) = opt {
                    bb = self.lower_expr(bb, e);
                }
                self.blocks[bb].term = Terminator::Return;
                self.new_block()
            }
            Stmt::For {
                pattern: _,
                iter,
                body,
                ..
            } => {
                bb = self.lower_expr(bb, iter);
                let hdr = self.new_block();
                let body_bb = self.new_block();
                let join = self.new_block();
                self.blocks[bb].term = Terminator::Goto(hdr);
                self.blocks[hdr].term = Terminator::Branch {
                    then_bb: body_bb,
                    else_bb: join,
                };
                let body_exit = self.lower_block(body_bb, body);
                self.blocks[body_exit].term = Terminator::Goto(hdr);
                join
            }
            Stmt::While { cond, body, .. } => {
                let hdr = self.new_block();
                self.blocks[bb].term = Terminator::Goto(hdr);
                let hdr_after_cond = self.lower_expr(hdr, cond);
                let body_bb = self.new_block();
                let join = self.new_block();
                self.blocks[hdr_after_cond].term = Terminator::Branch {
                    then_bb: body_bb,
                    else_bb: join,
                };
                let body_exit = self.lower_block(body_bb, body);
                self.blocks[body_exit].term = Terminator::Goto(hdr);
                join
            }
            Stmt::Loop { body, .. } => {
                let hdr = self.new_block();
                let join = self.new_block();
                self.blocks[bb].term = Terminator::Goto(hdr);
                let body_exit = self.lower_block(hdr, body);
                if matches!(self.blocks[body_exit].term, Terminator::Unreachable) {
                    self.blocks[body_exit].term = Terminator::Goto(hdr);
                }
                join
            }
            Stmt::Transaction { body, .. }
            | Stmt::Handle { body, .. }
            | Stmt::Effect { body, .. }
            | Stmt::OnHandler { body, .. }
            | Stmt::ExpectValidationError { body, .. } => self.lower_block(bb, body),
            Stmt::Derived { body, .. } => self.lower_expr(bb, body),
            Stmt::Expr(e) => {
                bb = self.lower_expr(bb, e);
                self.emit(bb, CfgOp::FlushStatementLoans);
                bb
            }
            Stmt::Attest { expr, .. } => self.lower_expr(bb, expr),
            Stmt::HandleComponent { target, withs, .. } => {
                bb = self.lower_expr(bb, target);
                for w in withs {
                    bb = self.lower_expr(bb, w);
                }
                bb
            }
            Stmt::Break(_, _) | Stmt::Continue(_) | Stmt::RelDecl(_) => self.new_block(),
        }
    }

    fn lower_expr_for_binding(
        &mut self,
        bb: BlockId,
        _binding: Option<&str>,
        expr: &Expr,
    ) -> BlockId {
        self.lower_expr(bb, expr)
    }

    fn lower_expr(&mut self, mut bb: BlockId, expr: &Expr) -> BlockId {
        match &expr.kind {
            ExprKind::Ident(id) => {
                self.emit(
                    bb,
                    CfgOp::MoveVar {
                        place: Place::var(id),
                        span: expr.span,
                    },
                );
                bb
            }
            ExprKind::Field { expr: inner, name } => {
                if let Some(p) = extract_place(expr) {
                    self.emit(
                        bb,
                        CfgOp::UseVar {
                            place: p,
                            span: expr.span,
                        },
                    );
                    let _ = name;
                    bb
                } else {
                    self.lower_expr(bb, inner)
                }
            }
            ExprKind::Unary {
                op: UnaryOp::Borrow,
                expr: inner,
            } => {
                if let Some(place) = extract_place(inner) {
                    self.emit(
                        bb,
                        CfgOp::Borrow {
                            target_binding: None,
                            kind: LoanKind::Shared,
                            place,
                            span: expr.span,
                        },
                    );
                    bb
                } else {
                    self.lower_expr(bb, inner)
                }
            }
            ExprKind::Unary {
                op: UnaryOp::BorrowMut,
                expr: inner,
            } => {
                if let Some(place) = extract_place(inner) {
                    self.emit(
                        bb,
                        CfgOp::Borrow {
                            target_binding: None,
                            kind: LoanKind::Mutable,
                            place,
                            span: expr.span,
                        },
                    );
                    bb
                } else {
                    self.lower_expr(bb, inner)
                }
            }
            ExprKind::Assign { target, value, .. } => {
                bb = self.lower_expr(bb, value);
                if let Some(place) = extract_place(target) {
                    self.emit(
                        bb,
                        CfgOp::Assign {
                            place: place.clone(),
                            span: expr.span,
                        },
                    );
                    self.emit(
                        bb,
                        CfgOp::StoreKill {
                            target: place,
                            span: expr.span,
                        },
                    );
                } else {
                    bb = self.lower_expr(bb, target);
                }
                bb
            }
            ExprKind::Call { callee, args, .. } => {
                // Check for top-level typestate function call like `submit(d)` before args are consumed
                let first_arg_place = args.first().and_then(|a| extract_place(&a.value));
                for a in args {
                    bb = self.lower_expr(bb, &a.value);
                }
                if let ExprKind::Ident(c) = &callee.kind {
                    if let Some(rp) = first_arg_place {
                        self.emit(
                            bb,
                            CfgOp::TypestateCall {
                                receiver: Some(rp),
                                method: c.clone(),
                                span: expr.span,
                            },
                        );
                    }
                } else {
                    bb = self.lower_expr(bb, callee);
                }
                bb
            }
            ExprKind::MethodCall {
                expr: recv,
                method,
                args,
                ..
            } => {
                if method == "get_mut" {
                    if let ExprKind::Ident(tbl) = &recv.kind {
                        let key_s = args.first().map(|a| format!("{:?}", a.value.kind));
                        self.emit(
                            bb,
                            CfgOp::MutateTableGetMut {
                                table: tbl.clone(),
                                key_expr: key_s,
                                span: expr.span,
                            },
                        );
                    }
                }
                let recv_place = extract_place(recv);
                if recv_place.is_none() {
                    bb = self.lower_expr(bb, recv);
                }
                for a in args {
                    bb = self.lower_expr(bb, &a.value);
                }
                self.emit(
                    bb,
                    CfgOp::TypestateCall {
                        receiver: recv_place,
                        method: method.clone(),
                        span: expr.span,
                    },
                );
                bb
            }
            ExprKind::Binary { left, right, .. }
            | ExprKind::Range {
                start: left,
                end: right,
                ..
            } => {
                bb = self.lower_expr(bb, left);
                self.lower_expr(bb, right)
            }
            ExprKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                bb = self.lower_expr(bb, cond);
                let then_bb = self.new_block();
                let else_bb = self.new_block();
                let join = self.new_block();
                self.blocks[bb].term = Terminator::Branch { then_bb, else_bb };
                let t_exit = self.lower_expr(then_bb, then_branch);
                self.blocks[t_exit].term = Terminator::Goto(join);
                if let Some(eb) = else_branch {
                    let e_exit = self.lower_expr(else_bb, eb);
                    self.blocks[e_exit].term = Terminator::Goto(join);
                } else {
                    self.blocks[else_bb].term = Terminator::Goto(join);
                }
                join
            }
            ExprKind::Match { expr: scrut, arms } => {
                bb = self.lower_expr(bb, scrut);
                if arms.is_empty() {
                    return bb;
                }
                let join = self.new_block();
                let mut targets = Vec::new();
                for arm in arms {
                    let arm_bb = self.new_block();
                    targets.push(arm_bb);
                    let after_arm = if let Some(g) = &arm.guard {
                        self.lower_expr(arm_bb, g)
                    } else {
                        arm_bb
                    };
                    let exit = self.lower_expr(after_arm, &arm.body);
                    self.blocks[exit].term = Terminator::Goto(join);
                }
                self.blocks[bb].term = Terminator::Switch(targets);
                join
            }
            ExprKind::Block(b) | ExprKind::Transaction(b) => self.lower_block(bb, b),
            ExprKind::Handle { handler, body, .. } => {
                bb = self.lower_expr(bb, handler);
                self.lower_block(bb, body)
            }
            ExprKind::List(xs) | ExprKind::Tuple(xs) => {
                for x in xs {
                    bb = self.lower_expr(bb, x);
                }
                bb
            }
            ExprKind::Map(es) => {
                for (k, v) in es {
                    bb = self.lower_expr(bb, k);
                    bb = self.lower_expr(bb, v);
                }
                bb
            }
            ExprKind::StructLit { fields, .. } => {
                for (_, v) in fields {
                    bb = self.lower_expr(bb, v);
                }
                bb
            }
            ExprKind::Unary { expr: e, .. }
            | ExprKind::Try(e)
            | ExprKind::Start(e)
            | ExprKind::Await(e)
            | ExprKind::Declassify { expr: e, .. }
            | ExprKind::Panic(e) => self.lower_expr(bb, e),
            ExprKind::Index { expr: e, index } => {
                bb = self.lower_expr(bb, e);
                self.lower_expr(bb, index)
            }
            ExprKind::Str(parts) => {
                for p in parts {
                    if let bs_syntax::ast::StrInterpPart::Expr(e) = p {
                        bb = self.lower_expr(bb, e);
                    }
                }
                bb
            }
            _ => bb,
        }
    }
}

pub fn extract_place(expr: &Expr) -> Option<Place> {
    match &expr.kind {
        ExprKind::Ident(s) => Some(Place::var(s)),
        ExprKind::Field { expr: inner, name } => extract_place(inner).map(|p| p.with_field(name)),
        _ => None,
    }
}

fn extract_borrow_target(expr: &Expr) -> Option<(LoanKind, Place)> {
    match &expr.kind {
        ExprKind::Unary {
            op: UnaryOp::Borrow,
            expr: inner,
        } => extract_place(inner).map(|p| (LoanKind::Shared, p)),
        ExprKind::Unary {
            op: UnaryOp::BorrowMut,
            expr: inner,
        } => extract_place(inner).map(|p| (LoanKind::Mutable, p)),
        _ => None,
    }
}
