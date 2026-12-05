//! Stage 2 Desugaring & Normalization pass (Ch. 9.4 & Ch. 44).
//!
//! Ensures inline and block forms, ternary operators, and compound updates share
//! identical canonical AST/IR lowering before type inference and CFG construction.

use bs_syntax::ast::{
    Block, Expr, ExprKind, Item, ItemKind, Program, Stmt, StyleItem, ViewNode, ViewPropVal,
};

pub fn desugar_program(prog: &Program) -> Program {
    let mut out = prog.clone();
    for item in &mut out.items {
        desugar_item(item);
    }
    out
}

fn desugar_item(item: &mut Item) {
    match &mut item.kind {
        ItemKind::Const { value, .. }
        | ItemKind::Let { value, .. }
        | ItemKind::State { value, .. }
        | ItemKind::Lens { body: value, .. } => desugar_expr(value),
        ItemKind::Store {
            value, invariant, ..
        } => {
            desugar_expr(value);
            if let Some(inv) = invariant {
                desugar_expr(inv);
            }
        }
        ItemKind::Derived { body, .. } => desugar_expr(body),
        ItemKind::Effect {
            when_cond, body, ..
        } => {
            if let Some(w) = when_cond {
                desugar_expr(w);
            }
            desugar_block(body);
        }
        ItemKind::Validator { body, .. }
        | ItemKind::Test { body, .. }
        | ItemKind::Property { body, .. } => desugar_block(body),
        ItemKind::Fn(f) => desugar_expr(&mut f.body),
        ItemKind::Impl { methods, .. } => {
            for m in methods {
                desugar_expr(&mut m.body);
            }
        }
        ItemKind::Component(c) => {
            for it in &mut c.logic {
                desugar_item(it);
            }
            for n in &mut c.view {
                desugar_view_node(n);
            }
            for s in &mut c.style {
                desugar_style_item(s);
            }
        }
        ItemKind::ViewDecl(v) => {
            for n in &mut v.nodes {
                desugar_view_node(n);
            }
        }
        ItemKind::Mixin(m) => {
            for s in &mut m.items {
                desugar_style_item(s);
            }
        }
        ItemKind::TokensDecl(t) => {
            for (_, entries) in &mut t.groups {
                for (_, val) in entries {
                    desugar_expr(val);
                }
            }
        }
        ItemKind::Behavior(b) => {
            for it in &mut b.logic {
                desugar_item(it);
            }
        }
        ItemKind::ServiceDecl(s) => {
            for m in &mut s.methods {
                desugar_expr(&mut m.body);
            }
        }
        ItemKind::Stmt(s) => desugar_stmt(s),
        _ => {}
    }
}

fn desugar_block(block: &mut Block) {
    for stmt in &mut block.stmts {
        desugar_stmt(stmt);
    }
    if let Some(t) = &mut block.tail {
        desugar_expr(t);
    }
}

fn desugar_stmt(stmt: &mut Stmt) {
    match stmt {
        Stmt::Let { value, .. } | Stmt::State { value, .. } | Stmt::Derived { body: value, .. } => {
            desugar_expr(value);
        }
        Stmt::Effect {
            when_cond, body, ..
        }
        | Stmt::OnHandler {
            when_cond, body, ..
        } => {
            if let Some(w) = when_cond {
                desugar_expr(w);
            }
            desugar_block(body);
        }
        Stmt::Return(Some(e), _) | Stmt::Expr(e) | Stmt::Attest { expr: e, .. } => desugar_expr(e),
        Stmt::For { iter, body, .. } => {
            desugar_expr(iter);
            desugar_block(body);
        }
        Stmt::While { cond, body, .. } => {
            desugar_expr(cond);
            desugar_block(body);
        }
        Stmt::Loop { body, .. }
        | Stmt::Transaction { body, .. }
        | Stmt::ExpectValidationError { body, .. } => desugar_block(body),
        Stmt::Handle { handler, body, .. } => {
            desugar_expr(handler);
            desugar_block(body);
        }
        Stmt::HandleComponent { target, withs, .. } => {
            desugar_expr(target);
            for w in withs {
                desugar_expr(w);
            }
        }
        Stmt::Return(None, _) | Stmt::Break(_, _) | Stmt::Continue(_) | Stmt::RelDecl(_) => {}
    }
}

fn desugar_expr(expr: &mut Expr) {
    let sp = expr.span;
    match &mut expr.kind {
        ExprKind::Ternary {
            cond,
            then_expr,
            else_expr,
        } => {
            desugar_expr(cond);
            desugar_expr(then_expr);
            desugar_expr(else_expr);
            // Lower `c ? a : b` cleanly into canonical `ExprKind::If` so Ch. 9.4 equivalence holds!
            let c = cond.clone();
            let t = then_expr.clone();
            let e = else_expr.clone();
            expr.kind = ExprKind::If {
                cond: c,
                then_branch: t,
                else_branch: Some(e),
            };
        }
        ExprKind::List(xs) | ExprKind::Tuple(xs) => {
            for x in xs {
                desugar_expr(x);
            }
        }
        ExprKind::Map(es) => {
            for (k, v) in es {
                desugar_expr(k);
                desugar_expr(v);
            }
        }
        ExprKind::StructLit { fields, .. } => {
            for (_, v) in fields {
                desugar_expr(v);
            }
        }
        ExprKind::Field { expr: e, .. }
        | ExprKind::Unary { expr: e, .. }
        | ExprKind::Try(e)
        | ExprKind::Start(e)
        | ExprKind::Await(e)
        | ExprKind::Panic(e)
        | ExprKind::Closure { body: e, .. }
        | ExprKind::Declassify { expr: e, .. } => desugar_expr(e),
        ExprKind::Index { expr: e, index } => {
            desugar_expr(e);
            desugar_expr(index);
        }
        ExprKind::Call { callee, args, .. } => {
            desugar_expr(callee);
            for a in args {
                desugar_expr(&mut a.value);
            }
        }
        ExprKind::MethodCall { expr: e, args, .. } => {
            desugar_expr(e);
            for a in args {
                desugar_expr(&mut a.value);
            }
        }
        ExprKind::Binary { left, right, .. }
        | ExprKind::Range {
            start: left,
            end: right,
            ..
        } => {
            desugar_expr(left);
            desugar_expr(right);
        }
        ExprKind::Assign { target, value, .. } => {
            desugar_expr(target);
            desugar_expr(value);
        }
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            desugar_expr(cond);
            desugar_expr(then_branch);
            if let Some(eb) = else_branch {
                desugar_expr(eb);
            }
        }
        ExprKind::IfLet {
            expr: e,
            then_block,
            else_branch,
            ..
        } => {
            desugar_expr(e);
            desugar_block(then_block);
            if let Some(eb) = else_branch {
                desugar_expr(eb);
            }
        }
        ExprKind::Match { expr: e, arms } => {
            desugar_expr(e);
            for arm in arms {
                if let Some(g) = &mut arm.guard {
                    desugar_expr(g);
                }
                desugar_expr(&mut arm.body);
            }
        }
        ExprKind::Block(b) | ExprKind::Transaction(b) => desugar_block(b),
        ExprKind::Handle { handler, body, .. } => {
            desugar_expr(handler);
            desugar_block(body);
        }
        ExprKind::Query { args, .. } => {
            for a in args {
                desugar_expr(a);
            }
        }
        ExprKind::Grad { func, at } => {
            desugar_expr(func);
            if let Some(a) = at {
                desugar_expr(a);
            }
        }
        ExprKind::Str(parts) => {
            for p in parts {
                if let bs_syntax::ast::StrInterpPart::Expr(e) = p {
                    desugar_expr(e);
                }
            }
        }
        _ => {
            let _ = sp;
        }
    }
}

fn desugar_view_node(node: &mut ViewNode) {
    match node {
        ViewNode::Element {
            inline_props,
            text,
            props,
            children,
            uses,
            ..
        } => {
            for (_, v) in inline_props {
                desugar_expr(v);
            }
            if let Some(t) = text {
                desugar_expr(t);
            }
            for p in props {
                match &mut p.value {
                    ViewPropVal::Expr(e) | ViewPropVal::Bind(e) => desugar_expr(e),
                    ViewPropVal::Event { handler, .. } => desugar_expr(handler),
                }
            }
            for (_, args) in uses {
                for a in args {
                    desugar_expr(&mut a.value);
                }
            }
            for ch in children {
                desugar_view_node(ch);
            }
        }
        ViewNode::For {
            iter, key, body, ..
        } => {
            desugar_expr(iter);
            if let Some(k) = key {
                desugar_expr(k);
            }
            for ch in body {
                desugar_view_node(ch);
            }
        }
        ViewNode::If {
            cond,
            then_nodes,
            else_nodes,
            ..
        } => {
            desugar_expr(cond);
            for ch in then_nodes {
                desugar_view_node(ch);
            }
            for ch in else_nodes {
                desugar_view_node(ch);
            }
        }
        ViewNode::Match { expr, arms, .. } => {
            desugar_expr(expr);
            for (_, nodes) in arms {
                for ch in nodes {
                    desugar_view_node(ch);
                }
            }
        }
        ViewNode::Use { args, children, .. } => {
            for a in args {
                desugar_expr(&mut a.value);
            }
            for ch in children {
                desugar_view_node(ch);
            }
        }
        ViewNode::Text { expr, .. } | ViewNode::Let { value: expr, .. } => {
            desugar_expr(expr);
        }
        ViewNode::Slot { fallback, .. } => {
            for ch in fallback {
                desugar_view_node(ch);
            }
        }
    }
}

fn desugar_style_item(item: &mut StyleItem) {
    match item {
        StyleItem::Env { rules, .. } => {
            for r in rules {
                desugar_style_item(r);
            }
        }
        StyleItem::When { props, .. } => {
            for (_, e) in props {
                desugar_expr(e);
            }
        }
        StyleItem::Prop { value, .. } => {
            desugar_expr(value);
        }
        StyleItem::Rule {
            props, whens, uses, ..
        } => {
            for (_, e) in props {
                desugar_expr(e);
            }
            for (_, wp) in whens {
                for (_, e) in wp {
                    desugar_expr(e);
                }
            }
            for (_, args) in uses {
                for a in args {
                    desugar_expr(&mut a.value);
                }
            }
        }
        StyleItem::Use { args, .. } => {
            for a in args {
                desugar_expr(&mut a.value);
            }
        }
    }
}
