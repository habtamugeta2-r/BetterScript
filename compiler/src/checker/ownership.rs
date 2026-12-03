use crate::ast::*;
use crate::diagnostic::{DiagnosticBag, Span};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Discipline {
    Copy,
    Affine,
    Linear,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OwnState {
    Live,
    Moved,
    Consumed,
}

pub fn check_ownership(prog: &Program, diags: &mut DiagnosticBag) {
    let mut linear_structs: HashSet<String> = HashSet::new();
    let mut copy_structs: HashSet<String> = HashSet::new();
    let mut sync_stores: Vec<(String, TypeExpr, Span)> = Vec::new();

    for item in &prog.items {
        match &item.kind {
            ItemKind::Struct { name, .. } => {
                if item.attrs.iter().any(|a| a.name == "linear") {
                    linear_structs.insert(name.clone());
                }
                if item.attrs.iter().any(|a| a.name == "copy") {
                    copy_structs.insert(name.clone());
                }
                // Validate @state typestate declarations: state names must be unique.
                if let ItemKind::Struct { state_transitions, .. } = &item.kind {
                    let mut seen: HashSet<String> = HashSet::new();
                    for state in state_transitions {
                        if !seen.insert(state.clone()) {
                            diags.error(
                                "T-280",
                                format!(
                                    "duplicate typestate '{}' in @state on struct '{}'",
                                    state, name
                                ),
                                item.span,
                            );
                        }
                    }
                }
            }
            ItemKind::Store {
                name, ty: Some(t), ..
            } => {
                if item.attrs.iter().any(|a| a.name == "sync") {
                    sync_stores.push((name.clone(), t.clone(), item.span));
                }
            }
            _ => {}
        }
    }

    // Ch. 16.6: Linear<T> inside a @sync store is a compile error
    for (sname, stype, span) in sync_stores {
        if type_contains_linear(stype, &linear_structs) {
            diags.error(
                "O-301",
                format!("@sync store '{}' cannot contain a Linear resource", sname),
                span,
            );
        }
    }

    let mut ctx = OwnChecker {
        linear_structs,
        copy_structs,
        vars: Vec::new(),
        active_mut_tables: HashSet::new(),
        active_borrows: HashMap::new(),
    };

    for item in &prog.items {
        ctx.check_item(item, diags);
    }
}

fn type_contains_linear(te: TypeExpr, linear_structs: &HashSet<String>) -> bool {
    match te {
        TypeExpr::Named(n, args) => {
            n == "Linear"
                || linear_structs.contains(&n)
                || args
                    .into_iter()
                    .any(|a| type_contains_linear(a, linear_structs))
        }
        TypeExpr::List(i) | TypeExpr::Optional(i) | TypeExpr::Streamed(i) => {
            type_contains_linear(*i, linear_structs)
        }
        TypeExpr::Map(k, v) => {
            type_contains_linear(*k, linear_structs) || type_contains_linear(*v, linear_structs)
        }
        TypeExpr::Tuple(ts) => ts
            .into_iter()
            .any(|t| type_contains_linear(t, linear_structs)),
        _ => false,
    }
}

struct OwnChecker {
    linear_structs: HashSet<String>,
    copy_structs: HashSet<String>,
    vars: Vec<HashMap<String, (Discipline, OwnState, Span)>>,
    active_mut_tables: HashSet<String>,
    active_borrows: HashMap<String, BorrowMode>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BorrowMode {
    Shared,
    Exclusive,
}

impl OwnChecker {
    fn push(&mut self) {
        self.vars.push(HashMap::new());
    }

    fn pop_and_verify_linear(&mut self, end_span: Span, diags: &mut DiagnosticBag) {
        if let Some(scope) = self.vars.pop() {
            for (name, (disc, state, def_span)) in scope {
                if disc == Discipline::Linear && state == OwnState::Live {
                    diags.error(
                        "O-301",
                        format!(
                            "linear resource '{}' (defined at line {}) not consumed on all paths",
                            name, def_span.line
                        ),
                        end_span,
                    );
                }
            }
        }
    }

    fn discipline_of(&self, te: Option<&TypeExpr>) -> Discipline {
        let Some(t) = te else {
            return Discipline::Copy;
        };
        match t {
            TypeExpr::Named(n, _) if n == "Linear" || self.linear_structs.contains(n) => {
                Discipline::Linear
            }
            TypeExpr::Named(n, _)
                if matches!(
                    n.as_str(),
                    "i8" | "i16"
                        | "i32"
                        | "i64"
                        | "u8"
                        | "u16"
                        | "u32"
                        | "u64"
                        | "f32"
                        | "f64"
                        | "bool"
                        | "char"
                        | "uid"
                        | "m"
                        | "s"
                        | "kg"
                ) || self.copy_structs.contains(n) =>
            {
                Discipline::Copy
            }
            TypeExpr::Borrow { .. } => Discipline::Copy,
            TypeExpr::List(_) | TypeExpr::Map(_, _) | TypeExpr::Named(_, _) => Discipline::Affine,
            _ => Discipline::Copy,
        }
    }

    fn check_item(&mut self, item: &Item, diags: &mut DiagnosticBag) {
        match &item.kind {
            ItemKind::Fn(f) => {
                self.active_mut_tables.clear();
                self.active_borrows.clear();
                self.push();
                for p in &f.params {
                    let disc = self.discipline_of(p.ty.as_ref());
                    self.vars
                        .last_mut()
                        .unwrap()
                        .insert(p.name.clone(), (disc, OwnState::Live, f.span));
                }
                self.check_expr(&f.body, false, diags);
                self.pop_and_verify_linear(f.span, diags);
            }
            ItemKind::Lens { name, body, .. } => {
                // L-211: detect unstable lens through search (`first_match` / `find`)
                if expr_uses_search(body) {
                    diags.error(
                        "L-211",
                        format!(
                            "unstable lens '{}': path resolves through a dynamic search",
                            name
                        ),
                        item.span,
                    );
                }
            }
            ItemKind::Component(c) => {
                for sub in &c.logic {
                    self.check_item(sub, diags);
                }
            }
            ItemKind::Behavior(b) => {
                for sub in &b.logic {
                    self.check_item(sub, diags);
                }
            }
            ItemKind::Impl { methods, .. } => {
                for m in methods {
                    self.active_mut_tables.clear();
                    self.push();
                    for p in &m.params {
                        let disc = self.discipline_of(p.ty.as_ref());
                        self.vars
                            .last_mut()
                            .unwrap()
                            .insert(p.name.clone(), (disc, OwnState::Live, m.span));
                    }
                    self.check_expr(&m.body, false, diags);
                    self.pop_and_verify_linear(m.span, diags);
                }
            }
            ItemKind::Test { body, .. } | ItemKind::Property { body, .. } => {
                self.check_block(body, diags);
            }
            ItemKind::Stmt(s) => {
                self.push();
                self.check_stmt(s, diags);
                self.pop_and_verify_linear(item.span, diags);
            }
            _ => {}
        }
    }

    fn check_block(&mut self, block: &Block, diags: &mut DiagnosticBag) {
        self.active_mut_tables.clear();
        self.active_borrows.clear();
        self.push();
        for s in &block.stmts {
            self.check_stmt(s, diags);
        }
        if let Some(t) = &block.tail {
            // Tail expression consumes a linear value if returned
            self.check_expr(t, true, diags);
        }
        self.pop_and_verify_linear(block.span, diags);
    }

    fn check_stmt(&mut self, stmt: &Stmt, diags: &mut DiagnosticBag) {
        self.active_mut_tables.clear();
        self.active_borrows.clear();
        match stmt {
            Stmt::Let {
                name,
                ty,
                value,
                span,
                ..
            } => {
                let is_move_source = matches!(value.kind, ExprKind::Ident(_));
                self.check_expr(value, is_move_source, diags);
                let disc = self.discipline_of(ty.as_ref());
                if let Some(scope) = self.vars.last_mut() {
                    scope.insert(name.clone(), (disc, OwnState::Live, *span));
                }
            }
            Stmt::Return(Some(e), span) => {
                self.check_expr(e, true, diags);
                // Early return checks any linear values NOT returned!
                for scope in &self.vars {
                    for (name, (disc, state, _)) in scope {
                        if *disc == Discipline::Linear && *state == OwnState::Live {
                            diags.error(
                                "O-301",
                                format!("linear resource '{}' leaks on early return", name),
                                *span,
                            );
                        }
                    }
                }
            }
            Stmt::For { body, .. }
            | Stmt::While { body, .. }
            | Stmt::Loop { body, .. }
            | Stmt::Transaction { body, .. }
            | Stmt::Handle { body, .. }
            | Stmt::Effect { body, .. }
            | Stmt::OnHandler { body, .. } => self.check_block(body, diags),
            Stmt::Expr(e) => self.check_expr(e, false, diags),
            _ => {}
        }
    }

    fn check_expr(&mut self, expr: &Expr, consume: bool, diags: &mut DiagnosticBag) {
        match &expr.kind {
            ExprKind::Ident(name) => {
                for scope in self.vars.iter_mut().rev() {
                    if let Some((disc, state, _)) = scope.get_mut(name) {
                        if *state == OwnState::Moved || *state == OwnState::Consumed {
                            diags.error(
                                "O-301",
                                format!("use of moved/consumed value '{}'", name),
                                expr.span,
                            );
                            return;
                        }
                        if consume && *disc != Discipline::Copy {
                            *state = if *disc == Discipline::Linear {
                                OwnState::Consumed
                            } else {
                                OwnState::Moved
                            };
                        }
                        return;
                    }
                }
            }
            ExprKind::Unary {
                op,
                expr: inner,
            } if matches!(op, UnaryOp::Borrow | UnaryOp::BorrowMut) => {
                // Borrowing does not consume, but exclusivity is enforced:
                // a `&mut` and a `&` (or two `&mut`) of the same place cannot
                // be simultaneously live (§15, O-320).
                let mode = if *op == UnaryOp::BorrowMut {
                    BorrowMode::Exclusive
                } else {
                    BorrowMode::Shared
                };
                let name = match &inner.kind {
                    ExprKind::Ident(n) => Some(n.clone()),
                    _ => None,
                };
                if let Some(n) = &name {
                    match (self.active_borrows.get(n).copied(), mode) {
                        (Some(_), BorrowMode::Exclusive) | (Some(BorrowMode::Exclusive), _) => {
                            diags.error(
                                "O-320",
                                format!("cannot borrow '{}': an overlapping borrow is live", n),
                                expr.span,
                            );
                        }
                        (None, _) => {
                            // Keep the borrow live until the enclosing
                            // statement completes (cleared at statement and
                            // block boundaries).
                            self.active_borrows.insert(n.clone(), mode);
                        }
                        _ => {}
                    }
                }
                self.check_expr(inner, false, diags);
            }
            ExprKind::Call { callee, args } => {
                self.check_expr(callee, false, diags);
                // Overlapping mutable paths are tracked in `active_mut_tables`;
                // the MethodCall arm inserts/removes as each argument is visited.
                for a in args {
                    let is_borrow = matches!(
                        a.value.kind,
                        ExprKind::Unary {
                            op: UnaryOp::Borrow | UnaryOp::BorrowMut,
                            ..
                        }
                    );
                    self.check_expr(&a.value, !is_borrow, diags);
                }
            }
            ExprKind::MethodCall {
                expr: recv,
                method,
                args,
            } => {
                let mut_table = if method == "get_mut" {
                    match &recv.kind {
                        ExprKind::Ident(tname) => Some(tname.clone()),
                        _ => None,
                    }
                } else {
                    None
                };
                if let Some(tname) = &mut_table {
                    if !self.active_mut_tables.insert(tname.clone()) {
                        diags.error(
                            "O-320",
                            format!(
                                "two overlapping mutable paths into the same table '{}'",
                                tname
                            ),
                            expr.span,
                        );
                    }
                }
                self.check_expr(recv, false, diags);
                for a in args {
                    self.check_expr(&a.value, true, diags);
                }
                // The entry stays live until the enclosing statement ends so
                // that two overlapping paths anywhere in that expression tree
                // are detected (the set is cleared per statement/block).
            }
            ExprKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                self.check_expr(cond, false, diags);
                let saved = self.vars.clone();
                self.check_expr(then_branch, consume, diags);
                let then_vars = std::mem::replace(&mut self.vars, saved);
                if let Some(eb) = else_branch {
                    self.check_expr(eb, consume, diags);
                    // Merge: if consumed in one branch and live in the other -> O-301 mismatch
                    for (si, scope) in self.vars.iter().enumerate() {
                        if let Some(tscope) = then_vars.get(si) {
                            for (name, (disc, e_state, _)) in scope {
                                if *disc == Discipline::Linear {
                                    if let Some((_, t_state, _)) = tscope.get(name) {
                                        if t_state != e_state {
                                            diags.error(
                                                "O-301",
                                                format!(
                                                    "linear resource '{}' consumed on one branch of 'if' but not the other",
                                                    name
                                                ),
                                                expr.span,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            ExprKind::Match { expr: scrut, arms } => {
                self.check_expr(scrut, false, diags);
                let saved = self.vars.clone();
                for arm in arms {
                    self.vars = saved.clone();
                    self.check_expr(&arm.body, consume, diags);
                }
            }
            ExprKind::Block(b) | ExprKind::Transaction(b) | ExprKind::Handle { body: b, .. } => {
                self.check_block(b, diags);
            }
            ExprKind::Binary { left, right, .. } => {
                self.check_expr(left, false, diags);
                self.check_expr(right, false, diags);
            }
            ExprKind::Try(inner) => {
                self.check_expr(inner, false, diags);
                // Check linear leak on `?` early error exit
                for scope in &self.vars {
                    for (name, (disc, state, _)) in scope {
                        if *disc == Discipline::Linear && *state == OwnState::Live {
                            diags.error(
                                "O-301",
                                format!("linear resource '{}' leaks if '?' returns early", name),
                                expr.span,
                            );
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

fn expr_uses_search(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::Call { callee, .. } => {
            matches!(&callee.kind, ExprKind::Ident(s) if s == "first_match" || s == "find")
        }
        ExprKind::MethodCall {
            method,
            expr: recv,
            args,
        } => {
            matches!(method.as_str(), "first_match" | "find")
                || expr_uses_search(recv)
                || args.iter().any(|a| expr_uses_search(&a.value))
        }
        ExprKind::Binary { left, right, .. } => expr_uses_search(left) || expr_uses_search(right),
        _ => false,
    }
}
