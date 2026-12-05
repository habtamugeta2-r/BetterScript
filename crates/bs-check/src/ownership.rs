//! L3 CFG-Based Polonius/NLL Ownership, Borrow Liveness, Linearity & Static Typestate (`O-301`, `O-320`, `L-211`, `T-280`, `T-281`, `T-282`).

use std::collections::{BTreeMap, BTreeSet};

use bs_diagnostics::{DiagnosticBag, Span};
use bs_ir::cfg::{Cfg, CfgOp, LoanKind, Place, Terminator};
use bs_syntax::ast::{Expr, ExprKind, FnDecl, Item, ItemKind, Program, Stmt, TypeExpr};

#[derive(Debug, Clone)]
struct StructTypestateInfo {
    states: Vec<String>,
}

#[derive(Debug, Clone)]
struct MethodTypestateInfo {
    requires: Option<String>,
    transitions_to: Option<String>,
}

pub fn check_ownership(prog: &Program, diags: &mut DiagnosticBag) {
    let mut typestates: BTreeMap<String, StructTypestateInfo> = BTreeMap::new();
    let mut method_states: BTreeMap<(String, String), MethodTypestateInfo> = BTreeMap::new();
    let mut fn_return_types: BTreeMap<String, String> = BTreeMap::new();

    // Pass 1: Collect `@state(...)` typestate definitions & validate duplicates (`T-280`)
    for item in &prog.items {
        collect_typestate_defs(
            item,
            &mut typestates,
            &mut method_states,
            &mut fn_return_types,
            diags,
        );
    }

    // Top-level linear + borrow + typestate checking across items
    let mut top_linear = BTreeSet::new();
    let mut top_var_types: BTreeMap<String, String> = BTreeMap::new();
    let mut top_var_states: BTreeMap<String, String> = BTreeMap::new();

    for item in &prog.items {
        check_item_ownership(
            item,
            &typestates,
            &method_states,
            &fn_return_types,
            &mut top_linear,
            &mut top_var_types,
            &mut top_var_states,
            diags,
        );
    }
}

fn collect_typestate_defs(
    item: &Item,
    typestates: &mut BTreeMap<String, StructTypestateInfo>,
    method_states: &mut BTreeMap<(String, String), MethodTypestateInfo>,
    fn_return_types: &mut BTreeMap<String, String>,
    diags: &mut DiagnosticBag,
) {
    match &item.kind {
        ItemKind::Struct {
            name,
            state_transitions,
            fields,
            ..
        } => {
            if !state_transitions.is_empty() {
                let mut seen = BTreeSet::new();
                for s in state_transitions {
                    if !seen.insert(s.clone()) {
                        diags.error(
                            "T-280",
                            format!("duplicate typestate '{}' declared on struct '{}'", s, name),
                            item.span,
                        );
                    }
                }
                typestates.insert(
                    name.clone(),
                    StructTypestateInfo {
                        states: state_transitions.clone(),
                    },
                );
            }
            for f in fields {
                for a in &f.attrs {
                    if a.name == "sync" {
                        if let TypeExpr::Named(n, _) = &f.ty {
                            if n == "Linear" {
                                diags.error(
                                    "O-301",
                                    format!(
                                        "@sync store/field '{}' cannot hold Linear asset",
                                        f.name
                                    ),
                                    a.span,
                                );
                            }
                        }
                    }
                }
            }
        }
        ItemKind::Store { ty, name, .. } => {
            if item.attrs.iter().any(|a| a.name == "sync") {
                if let Some(te) = ty {
                    if type_contains_linear_expr(te) {
                        diags.error(
                            "O-301",
                            format!("@sync store '{name}' cannot contain Linear asset"),
                            item.span,
                        );
                    }
                }
            }
        }
        ItemKind::Impl {
            target, methods, ..
        } => {
            let declared = typestates.get(target).map(|t| &t.states);
            for m in methods {
                if let Some(req) = &m.requires_state {
                    if let Some(states) = declared {
                        if !states.contains(req) {
                            diags.error(
                                "T-282",
                                format!(
                                    "@requires({req}) on '{target}.{}' is not a declared @state",
                                    m.name
                                ),
                                m.span,
                            );
                        }
                    }
                }
                if let Some(to) = &m.transitions_to {
                    if let Some(states) = declared {
                        if !states.contains(to) {
                            diags.error(
                                "T-282",
                                format!(
                                    "@transitions(to: {to}) on '{target}.{}' is not a declared @state",
                                    m.name
                                ),
                                m.span,
                            );
                        }
                    }
                }
                method_states.insert(
                    (target.clone(), m.name.clone()),
                    MethodTypestateInfo {
                        requires: m.requires_state.clone(),
                        transitions_to: m.transitions_to.clone(),
                    },
                );
            }
        }
        ItemKind::Fn(f) => {
            if let Some(TypeExpr::Named(ret, _)) = &f.return_type {
                fn_return_types.insert(f.name.clone(), ret.clone());
            }
            if f.requires_state.is_some() || f.transitions_to.is_some() {
                // Associate top-level typestate function with its first typed parameter (e.g., `doc: &mut Document`)
                if let Some(first_p) = f.params.first() {
                    if let Some(te) = &first_p.ty {
                        let inner_name = match te {
                            TypeExpr::Borrow { inner, .. } => match inner.as_ref() {
                                TypeExpr::Named(n, _) => Some(n.clone()),
                                _ => None,
                            },
                            TypeExpr::Named(n, _) => Some(n.clone()),
                            _ => None,
                        };
                        if let Some(tn) = inner_name {
                            method_states.insert(
                                (tn, f.name.clone()),
                                MethodTypestateInfo {
                                    requires: f.requires_state.clone(),
                                    transitions_to: f.transitions_to.clone(),
                                },
                            );
                        }
                    }
                }
            }
        }
        ItemKind::Component(c) => {
            for sub in &c.logic {
                collect_typestate_defs(sub, typestates, method_states, fn_return_types, diags);
            }
        }
        _ => {}
    }
}

fn check_item_ownership(
    item: &Item,
    typestates: &BTreeMap<String, StructTypestateInfo>,
    method_states: &BTreeMap<(String, String), MethodTypestateInfo>,
    fn_return_types: &BTreeMap<String, String>,
    linear_vars: &mut BTreeSet<String>,
    var_types: &mut BTreeMap<String, String>,
    var_states: &mut BTreeMap<String, String>,
    diags: &mut DiagnosticBag,
) {
    match &item.kind {
        ItemKind::Fn(f) => {
            check_fn_cfg_ownership(f, typestates, method_states, fn_return_types, diags);
        }
        ItemKind::Impl {
            target, methods, ..
        } => {
            for m in methods {
                let f_clone = m.clone();
                // Pre-populate self typestate from `@requires(State)` if present!
                check_fn_cfg_ownership_with_self(
                    &f_clone,
                    Some((target, m.requires_state.as_deref())),
                    typestates,
                    method_states,
                    fn_return_types,
                    diags,
                );
            }
        }
        ItemKind::Component(c) => {
            let mut clinear = linear_vars.clone();
            let mut cvtypes = var_types.clone();
            let mut cvstates = var_states.clone();
            for sub in &c.logic {
                check_item_ownership(
                    sub,
                    typestates,
                    method_states,
                    fn_return_types,
                    &mut clinear,
                    &mut cvtypes,
                    &mut cvstates,
                    diags,
                );
            }
        }
        ItemKind::Lens { body, .. } => check_lens_stability(body, diags, item.span),
        ItemKind::Let {
            name, ty, value, ..
        } => {
            if let Some(te) = ty {
                if type_contains_linear_expr(te) {
                    linear_vars.insert(name.clone());
                }
            }
            if expr_is_linear_constructor(value) {
                linear_vars.insert(name.clone());
            }
            infer_var_typestate(
                name,
                value,
                typestates,
                fn_return_types,
                var_types,
                var_states,
            );
            let cfg = Cfg::build_from_expr(value);
            analyze_cfg(
                &cfg,
                linear_vars,
                var_types,
                var_states,
                typestates,
                method_states,
                fn_return_types,
                false,
                diags,
            );
        }
        ItemKind::Stmt(s) => {
            check_top_stmt(
                s,
                typestates,
                method_states,
                fn_return_types,
                linear_vars,
                var_types,
                var_states,
                diags,
            );
        }
        ItemKind::Test { body, .. } | ItemKind::Property { body, .. } => {
            let cfg = Cfg::build_from_block(body);
            let mut l = BTreeSet::new();
            let mut vt = BTreeMap::new();
            let mut vs = BTreeMap::new();
            analyze_cfg(
                &cfg,
                &mut l,
                &mut vt,
                &mut vs,
                typestates,
                method_states,
                fn_return_types,
                true,
                diags,
            );
        }
        _ => {}
    }
}

fn check_top_stmt(
    s: &Stmt,
    typestates: &BTreeMap<String, StructTypestateInfo>,
    method_states: &BTreeMap<(String, String), MethodTypestateInfo>,
    fn_return_types: &BTreeMap<String, String>,
    linear_vars: &mut BTreeSet<String>,
    var_types: &mut BTreeMap<String, String>,
    var_states: &mut BTreeMap<String, String>,
    diags: &mut DiagnosticBag,
) {
    match s {
        Stmt::Let {
            name, ty, value, ..
        } => {
            if let Some(te) = ty {
                if type_contains_linear_expr(te) {
                    linear_vars.insert(name.clone());
                }
            }
            if expr_is_linear_constructor(value) {
                linear_vars.insert(name.clone());
            }
            let cfg = Cfg::build_from_expr(value);
            analyze_cfg(
                &cfg,
                linear_vars,
                var_types,
                var_states,
                typestates,
                method_states,
                fn_return_types,
                false,
                diags,
            );
            infer_var_typestate(
                name,
                value,
                typestates,
                fn_return_types,
                var_types,
                var_states,
            );
        }
        Stmt::Expr(e) => {
            let cfg = Cfg::build_from_expr(e);
            analyze_cfg(
                &cfg,
                linear_vars,
                var_types,
                var_states,
                typestates,
                method_states,
                fn_return_types,
                false,
                diags,
            );
        }
        Stmt::Transaction { body, .. } | Stmt::Handle { body, .. } | Stmt::Loop { body, .. } => {
            let cfg = Cfg::build_from_block(body);
            analyze_cfg(
                &cfg,
                linear_vars,
                var_types,
                var_states,
                typestates,
                method_states,
                fn_return_types,
                false,
                diags,
            );
        }
        _ => {}
    }
}

fn check_fn_cfg_ownership(
    f: &FnDecl,
    typestates: &BTreeMap<String, StructTypestateInfo>,
    method_states: &BTreeMap<(String, String), MethodTypestateInfo>,
    fn_return_types: &BTreeMap<String, String>,
    diags: &mut DiagnosticBag,
) {
    check_fn_cfg_ownership_with_self(f, None, typestates, method_states, fn_return_types, diags);
}

fn check_fn_cfg_ownership_with_self(
    f: &FnDecl,
    self_info: Option<(&str, Option<&str>)>,
    typestates: &BTreeMap<String, StructTypestateInfo>,
    method_states: &BTreeMap<(String, String), MethodTypestateInfo>,
    fn_return_types: &BTreeMap<String, String>,
    diags: &mut DiagnosticBag,
) {
    let mut linear_vars = BTreeSet::new();
    let mut var_types = BTreeMap::new();
    let mut var_states = BTreeMap::new();

    for p in &f.params {
        if let Some(te) = &p.ty {
            if type_contains_linear_expr(te) {
                linear_vars.insert(p.name.clone());
            }
            if let TypeExpr::Named(tn, _) = te {
                if let Some(info) = typestates.get(tn) {
                    var_types.insert(p.name.clone(), tn.clone());
                    if let Some(init_s) = info.states.first() {
                        var_states.insert(p.name.clone(), init_s.clone());
                    }
                }
            }
        }
    }
    if let Some((st, req_state)) = self_info {
        var_types.insert("self".to_string(), st.to_string());
        if let Some(s) = req_state {
            var_states.insert("self".to_string(), s.to_string());
        } else if let Some(info) = typestates.get(st) {
            if let Some(s0) = info.states.first() {
                var_states.insert("self".to_string(), s0.clone());
            }
        }
    }

    let cfg = Cfg::build_from_expr(&f.body);
    analyze_cfg(
        &cfg,
        &mut linear_vars,
        &mut var_types,
        &mut var_states,
        typestates,
        method_states,
        fn_return_types,
        true,
        diags,
    );
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Loan {
    kind: LoanKind,
    place: Place,
    holder: Option<String>,
    last_use_loc: (usize, usize), // Polonius NLL end-point `(bb_id, op_idx)`!
    span: Span,
}

/// Perform CFG location-sensitive Polonius NLL borrow analysis, linear move checking, and typestate verification.
fn analyze_cfg(
    cfg: &Cfg,
    linear_vars: &mut BTreeSet<String>,
    var_types: &mut BTreeMap<String, String>,
    var_states: &mut BTreeMap<String, String>,
    typestates: &BTreeMap<String, StructTypestateInfo>,
    method_states: &BTreeMap<(String, String), MethodTypestateInfo>,
    fn_return_types: &BTreeMap<String, String>,
    check_unconsumed_at_exit: bool,
    diags: &mut DiagnosticBag,
) {
    // 1. Pre-compute last reachable use `(bb, op_idx)` of every named variable across the CFG
    //    (Polonius NLL liveness: a loan bound to `let r = &mut x` stays live ONLY up to last use of `r`!)
    let mut last_use: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for bb in &cfg.blocks {
        for (op_idx, op) in bb.ops.iter().enumerate() {
            match op {
                CfgOp::UseVar { place, .. }
                | CfgOp::MoveVar { place, .. }
                | CfgOp::Assign { place, .. }
                | CfgOp::Borrow { place, .. } => {
                    last_use.insert(place.root.clone(), (bb.id, op_idx));
                }
                CfgOp::TypestateCall {
                    receiver: Some(place),
                    ..
                } => {
                    last_use.insert(place.root.clone(), (bb.id, op_idx));
                }
                _ => {}
            }
        }
    }

    let mut moved_linear: BTreeSet<String> = BTreeSet::new();
    let mut mut_vars: BTreeSet<String> = BTreeSet::new();
    let mut all_declared: Vec<(String, bool, Span)> = Vec::new();
    let mut visited = BTreeSet::new();
    let mut order = Vec::new();
    rpo(cfg, cfg.entry, &mut visited, &mut order);
    order.reverse();

    let mut active_loans: Vec<Loan> = Vec::new();

    for bb_id in order {
        let bb = &cfg.blocks[bb_id];
        let mut stmt_loans: Vec<Loan> = Vec::new();
        let mut stmt_table_muts: BTreeMap<String, (Option<String>, Span)> = BTreeMap::new();

        for (op_idx, op) in bb.ops.iter().enumerate() {
            // Expire Polonius loans whose holder has NO later reachable use!
            active_loans.retain(|loan| {
                if let Some(h) = &loan.holder {
                    match last_use.get(h) {
                        Some(&(lubb, luop)) => (bb_id, op_idx) <= (lubb, luop),
                        None => false,
                    }
                } else {
                    false
                }
            });

            match op {
                CfgOp::DeclareVar {
                    name,
                    mutable,
                    init_type,
                    span,
                    ..
                } => {
                    moved_linear.remove(name);
                    if *mutable {
                        mut_vars.insert(name.clone());
                    } else {
                        all_declared.push((name.clone(), *mutable, *span));
                    }
                    if let Some(hint) = init_type {
                        let resolved = if let Some(fn_name) = hint.strip_prefix("__fn_ret:") {
                            fn_return_types.get(fn_name).cloned()
                        } else {
                            Some(hint.clone())
                        };
                        if let Some(tn) = resolved {
                            if let Some(info) = typestates.get(&tn) {
                                var_types.insert(name.clone(), tn);
                                if let Some(s0) = info.states.first() {
                                    var_states.insert(name.clone(), s0.clone());
                                }
                            }
                        }
                    }
                }
                CfgOp::Borrow {
                    target_binding,
                    kind,
                    place,
                    span,
                } => {
                    // Check conflict against live NLL loans OR same-statement loans
                    for loan in active_loans.iter().chain(stmt_loans.iter()) {
                        if loan.place.conflicts_with(place)
                            && (*kind == LoanKind::Mutable || loan.kind == LoanKind::Mutable)
                        {
                            diags.error(
                                "O-320",
                                format!(
                                    "conflicting borrow of '{}' while a conflicting borrow is active",
                                    place.root
                                ),
                                *span,
                            );
                        }
                    }
                    let loan = Loan {
                        kind: kind.clone(),
                        place: place.clone(),
                        holder: target_binding.clone(),
                        last_use_loc: target_binding
                            .as_ref()
                            .and_then(|h| last_use.get(h).copied())
                            .unwrap_or((bb_id, op_idx)),
                        span: *span,
                    };
                    if target_binding.is_some() {
                        active_loans.push(loan);
                    } else {
                        stmt_loans.push(loan);
                    }
                }
                CfgOp::MutateTableGetMut {
                    table,
                    key_expr,
                    span,
                } => {
                    if let Some((prev_key, _)) = stmt_table_muts.get(table) {
                        if prev_key != key_expr || key_expr.is_none() || prev_key.is_some() {
                            diags.error(
                                "O-320",
                                format!(
                                    "multiple overlapping mutable borrows on table '{table}' via get_mut in same expression"
                                ),
                                *span,
                            );
                        }
                    } else {
                        stmt_table_muts.insert(table.clone(), (key_expr.clone(), *span));
                    }
                }
                CfgOp::MoveVar { place, span } => {
                    // Check write/move while borrowed
                    if linear_vars.contains(&place.root) && !moved_linear.insert(place.root.clone())
                    {
                        diags.error(
                            "O-301",
                            format!("use of moved Linear asset '{}'", place.root),
                            *span,
                        );
                    }
                }
                CfgOp::Assign { place, span } => {
                    if place.fields.is_empty()
                        && all_declared.iter().any(|(n, m, _)| n == &place.root && !*m)
                    {
                        diags.error(
                            "O-301",
                            format!(
                                "cannot assign to immutable binding '{}'; declare with 'let mut'",
                                place.root
                            ),
                            *span,
                        );
                    }
                    for loan in &active_loans {
                        if loan.place.conflicts_with(place) {
                            diags.error(
                                "O-320",
                                format!("cannot mutate '{}' while borrowed", place.root),
                                *span,
                            );
                        }
                    }
                    active_loans.retain(|l| !l.place.conflicts_with(place));
                    moved_linear.remove(&place.root);
                }
                CfgOp::StoreKill {
                    target: place,
                    span,
                } => {
                    for loan in &active_loans {
                        if loan.place.conflicts_with(place) {
                            diags.error(
                                "O-320",
                                format!("cannot mutate '{}' while borrowed", place.root),
                                *span,
                            );
                        }
                    }
                    active_loans.retain(|l| !l.place.conflicts_with(place));
                }
                CfgOp::UseVar { place, span } => {
                    if linear_vars.contains(&place.root) && moved_linear.contains(&place.root) {
                        diags.error(
                            "O-301",
                            format!("use of moved Linear asset '{}'", place.root),
                            *span,
                        );
                    }
                }
                CfgOp::TypestateCall {
                    receiver: Some(place),
                    method,
                    span,
                } => {
                    if let Some(ty_name) = var_types.get(&place.root).cloned() {
                        if let Some(ms) = method_states.get(&(ty_name.clone(), method.clone())) {
                            if let Some(req) = &ms.requires {
                                if let Some(cur_state) = var_states.get(&place.root) {
                                    if cur_state != req {
                                        diags.error(
                                            "T-281",
                                            format!(
                                                "typestate error calling '{method}': '{ty_name}' is in state '{cur_state}', expected '{req}'"
                                            ),
                                            *span,
                                        );
                                    }
                                }
                            }
                            if let Some(next_s) = &ms.transitions_to {
                                var_states.insert(place.root.clone(), next_s.clone());
                            }
                        }
                    }
                    let _ = typestates;
                    let _ = fn_return_types;
                }
                CfgOp::FlushStatementLoans => {
                    stmt_loans.clear();
                    stmt_table_muts.clear();
                }
                _ => {}
            }
        }
    }

    // Verify all Linear<T> bindings were consumed/moved before leaving scope (`O-301`)
    if check_unconsumed_at_exit {
        for lv in linear_vars.iter() {
            if !moved_linear.contains(lv) {
                diags.error(
                    "O-301",
                    format!("Linear asset '{lv}' leaves scope without being consumed"),
                    Span::unknown(),
                );
            }
        }
    }
    let _ = mut_vars;
}

fn rpo(cfg: &Cfg, bb: usize, visited: &mut BTreeSet<usize>, order: &mut Vec<usize>) {
    if !visited.insert(bb) {
        return;
    }
    match &cfg.blocks[bb].term {
        Terminator::Goto(n) => rpo(cfg, *n, visited, order),
        Terminator::Branch { then_bb, else_bb } => {
            rpo(cfg, *then_bb, visited, order);
            rpo(cfg, *else_bb, visited, order);
        }
        Terminator::Switch(ts) => {
            for &t in ts {
                rpo(cfg, t, visited, order);
            }
        }
        Terminator::Return | Terminator::Unreachable => {}
    }
    order.push(bb);
}

fn check_lens_stability(expr: &Expr, diags: &mut DiagnosticBag, span: Span) {
    match &expr.kind {
        ExprKind::Index { .. } => {
            diags.error(
                "L-211",
                "unstable lens path: positional index '[i]' cannot form a stable reactive lens",
                span,
            );
        }
        ExprKind::MethodCall { expr: r, args, .. } => {
            check_lens_stability(r, diags, span);
            for a in args {
                check_lens_stability(&a.value, diags, span);
            }
        }
        ExprKind::Field { expr: inner, .. } => check_lens_stability(inner, diags, span),
        _ => {}
    }
}

fn type_contains_linear_expr(te: &TypeExpr) -> bool {
    match te {
        TypeExpr::Named(n, args) => n == "Linear" || args.iter().any(type_contains_linear_expr),
        TypeExpr::Optional(a) | TypeExpr::List(a) | TypeExpr::Streamed(a) => {
            type_contains_linear_expr(a)
        }
        TypeExpr::Tuple(ts) => ts.iter().any(type_contains_linear_expr),
        TypeExpr::Map(k, v) => type_contains_linear_expr(k) || type_contains_linear_expr(v),
        _ => false,
    }
}

fn expr_is_linear_constructor(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::Call { callee, .. } => {
            matches!(&callee.kind, ExprKind::Ident(s) if s == "Linear")
        }
        ExprKind::MethodCall { expr: recv, .. } => {
            matches!(&recv.kind, ExprKind::Ident(s) if s == "Linear")
        }
        _ => false,
    }
}

fn infer_var_typestate(
    var: &str,
    init: &Expr,
    typestates: &BTreeMap<String, StructTypestateInfo>,
    fn_return_types: &BTreeMap<String, String>,
    var_types: &mut BTreeMap<String, String>,
    var_states: &mut BTreeMap<String, String>,
) {
    let type_name = match &init.kind {
        ExprKind::StructLit { name, .. } => Some(name.clone()),
        ExprKind::Call { callee, .. } => {
            if let ExprKind::Ident(f) = &callee.kind {
                fn_return_types.get(f).cloned()
            } else {
                None
            }
        }
        _ => None,
    };
    if let Some(tn) = type_name {
        if let Some(info) = typestates.get(&tn) {
            var_types.insert(var.to_string(), tn);
            if let Some(initial) = info.states.first() {
                var_states.insert(var.to_string(), initial.clone());
            }
        }
    }
}
