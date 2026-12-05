//! L3 Difference-Logic Refinements, Scope Fact Propagation, Size Finity,
//! Cost Algebra & Boundary Validator Synthesis (`T-471`, `T-472`, `T-509`, `T-617`, `T-618`, `E-404`).

use std::collections::{BTreeMap, BTreeSet};

use bs_diagnostics::{DiagnosticBag, Span};
use bs_ir::tir::{ProvenanceClass, Ty};
use bs_syntax::ast::{Block, Expr, ExprKind, Item, ItemKind, Program, Stmt, TypeExpr, UnaryOp};

use crate::env::TypeDefs;

#[derive(Debug, Clone)]
pub struct DiffEdge {
    pub from: String,
    pub to: String,
    pub weight: f64,
    pub label: String,
}

#[derive(Debug, Clone)]
pub struct RefinementSpec {
    pub name: String,
    pub min_bound: Option<f64>,
    pub max_bound: Option<f64>,
    pub min_inclusive: bool,
    pub max_inclusive: bool,
    pub min_len: Option<usize>,
    pub nonzero: bool,
    pub pred: Expr,
}

#[derive(Debug, Clone)]
pub struct BoundaryValidatorSpec {
    pub name: String,
    pub target_type: String,
    pub cost_steps: usize,
    pub cost_budget: Option<usize>,
    pub provenance: ProvenanceClass,
}

#[derive(Debug, Clone, Default)]
pub struct RefinementOutput {
    pub specs: BTreeMap<String, RefinementSpec>,
    pub validators: Vec<BoundaryValidatorSpec>,
    pub var_provenance: BTreeMap<String, ProvenanceClass>,
}

pub fn check_refinements(
    prog: &Program,
    defs: &TypeDefs,
    diags: &mut DiagnosticBag,
    strict_mode: bool,
) -> RefinementOutput {
    let mut out = RefinementOutput::default();

    // 1. Analyze every refined type alias (`type R = Base where P`) via difference logic + bounds
    for item in &prog.items {
        if let ItemKind::TypeAlias {
            name,
            ty,
            where_pred: Some(pred),
            ..
        } = &item.kind
        {
            let mut edges = Vec::new();
            let mut bounds: BTreeMap<String, (Option<(f64, bool)>, Option<(f64, bool)>)> =
                BTreeMap::new();
            collect_diff_constraints(pred, &mut edges, &mut bounds);

            // Convert upper/lower bounds into source-zero difference edges (`0 -> var <= max`, `var -> 0 <= -min`)
            for (var, (lb, ub)) in &bounds {
                if let Some((min_v, inc)) = lb {
                    let eps = if *inc { 0.0 } else { -1e-6 };
                    edges.push(DiffEdge {
                        from: var.clone(),
                        to: "__zero__".to_string(),
                        weight: -(*min_v) + eps,
                        label: format!("{var} >= {min_v}"),
                    });
                }
                if let Some((max_v, inc)) = ub {
                    let eps = if *inc { 0.0 } else { -1e-6 };
                    edges.push(DiffEdge {
                        from: "__zero__".to_string(),
                        to: var.clone(),
                        weight: *max_v + eps,
                        label: format!("{var} <= {max_v}"),
                    });
                }
            }

            if let Some(cycle) = find_negative_cycle(&edges) {
                diags.error(
                    "T-472",
                    format!(
                        "unsatisfiable refinement on '{}': negative cycle: {}",
                        name,
                        cycle.join(" -> ")
                    ),
                    item.span,
                );
            } else if pred_is_nonlinear(pred) {
                diags.error(
                    "T-471",
                    format!(
                        "refinement on '{}' falls outside decidable difference logic (non-linear arithmetic R3)",
                        name
                    ),
                    item.span,
                );
            } else {
                for (var, (lb, ub)) in &bounds {
                    if let (Some((min_v, min_inc)), Some((max_v, max_inc))) = (lb, ub) {
                        if min_v > max_v
                            || ((min_v - max_v).abs() < 1e-12 && (!*min_inc || !*max_inc))
                        {
                            diags.error(
                                "T-471",
                                format!(
                                    "contradictory range bounds on '{}' for '{}': [{min_v}, {max_v}]",
                                    name, var
                                ),
                                item.span,
                            );
                        }
                    }
                }
            }

            let self_bounds = bounds.get("self").cloned().unwrap_or((None, None));
            let min_len = extract_min_len(pred);
            let nonzero = pred_mentions_nonzero(pred);
            out.specs.insert(
                name.clone(),
                RefinementSpec {
                    name: name.clone(),
                    min_bound: self_bounds.0.map(|(v, _)| v),
                    max_bound: self_bounds.1.map(|(v, _)| v),
                    min_inclusive: self_bounds.0.map(|(_, i)| i).unwrap_or(true),
                    max_inclusive: self_bounds.1.map(|(_, i)| i).unwrap_or(true),
                    min_len,
                    nonzero,
                    pred: pred.clone(),
                },
            );
            let _ = ty;
        }
    }

    // 2. Check validators: purity (E-404), cost bounds (T-617 / T-618), and register specs
    for item in &prog.items {
        check_item_validators(item, &mut out, diags);
    }

    // 3. Size finity check on boundary declarations (`service`, `@budget(size)`) (T-617 / T-618)
    for item in &prog.items {
        check_boundary_sizes(item, defs, diags);
    }

    // 4. Flow-sensitive refinement discharge vs boundary synthesis over program items
    for item in &prog.items {
        let is_strict_fn = strict_mode || item.attrs.iter().any(|a| a.name == "verify");
        let mut facts = ScopeFacts::default();
        check_item_refinement_discharge(item, &mut facts, &mut out, defs, diags, is_strict_fn);
    }

    out
}

#[derive(Debug, Clone, Default)]
struct ScopeFacts {
    numeric_bounds: BTreeMap<String, (Option<f64>, Option<f64>)>,
    nonempty_strs: BTreeSet<String>,
    nonzero_vars: BTreeSet<String>,
}

fn check_item_refinement_discharge(
    item: &Item,
    facts: &mut ScopeFacts,
    out: &mut RefinementOutput,
    defs: &TypeDefs,
    diags: &mut DiagnosticBag,
    strict: bool,
) {
    match &item.kind {
        ItemKind::Let {
            name, ty, value, ..
        }
        | ItemKind::Const { name, ty, value } => {
            if let Some(te) = ty {
                check_value_against_type(name, te, value, facts, out, diags, strict, item.span);
            }
            record_val_fact(name, value, facts);
        }
        ItemKind::Fn(f) => {
            let fn_strict = strict || f.attrs.iter().any(|a| a.name == "verify");
            let mut fn_facts = ScopeFacts::default();
            for p in &f.params {
                if let Some(TypeExpr::Named(tn, _)) = &p.ty {
                    if let Some(spec) = out.specs.get(tn) {
                        fn_facts
                            .numeric_bounds
                            .insert(p.name.clone(), (spec.min_bound, spec.max_bound));
                        if spec.min_len.is_some() {
                            fn_facts.nonempty_strs.insert(p.name.clone());
                        }
                        if spec.nonzero {
                            fn_facts.nonzero_vars.insert(p.name.clone());
                        }
                    }
                }
            }
            check_expr_refinements(&f.body, &mut fn_facts, out, defs, diags, fn_strict);
        }
        ItemKind::Component(c) => {
            for sub in &c.logic {
                check_item_refinement_discharge(sub, facts, out, defs, diags, strict);
            }
        }
        ItemKind::Impl { methods, .. } => {
            for m in methods {
                let mut mf = facts.clone();
                check_expr_refinements(&m.body, &mut mf, out, defs, diags, strict);
            }
        }
        ItemKind::Stmt(s) => check_stmt_refinements(s, facts, out, defs, diags, strict),
        ItemKind::Test { body, .. } => {
            // Inside `expect_validation_error:` negative tests are intentional!
            check_block_refinements(body, facts, out, defs, diags, strict, false);
        }
        _ => {}
    }
}

fn check_stmt_refinements(
    stmt: &Stmt,
    facts: &mut ScopeFacts,
    out: &mut RefinementOutput,
    defs: &TypeDefs,
    diags: &mut DiagnosticBag,
    strict: bool,
) {
    match stmt {
        Stmt::Let {
            name,
            ty,
            value,
            span,
            ..
        } => {
            check_expr_refinements(value, facts, out, defs, diags, strict);
            if let Some(te) = ty {
                check_value_against_type(name, te, value, facts, out, diags, strict, *span);
            }
            record_val_fact(name, value, facts);
        }
        Stmt::State {
            name,
            ty,
            value,
            span,
            ..
        } => {
            if let Some(te) = ty {
                check_value_against_type(name, te, value, facts, out, diags, strict, *span);
            }
        }
        Stmt::Expr(e) | Stmt::Return(Some(e), _) => {
            check_expr_refinements(e, facts, out, defs, diags, strict);
        }
        Stmt::For { iter, body, .. } => {
            check_expr_refinements(iter, facts, out, defs, diags, strict);
            check_block_refinements(body, facts, out, defs, diags, strict, false);
        }
        Stmt::While { cond, body, .. } => {
            check_expr_refinements(cond, facts, out, defs, diags, strict);
            let mut body_facts = facts.clone();
            apply_cond_facts(cond, true, &mut body_facts);
            check_block_refinements(body, &mut body_facts, out, defs, diags, strict, false);
        }
        Stmt::ExpectValidationError { .. } => {
            // Intentionally tests runtime validation error! Do not report static T-471/T-509 here.
        }
        Stmt::Transaction { body, .. }
        | Stmt::Handle { body, .. }
        | Stmt::Effect { body, .. }
        | Stmt::OnHandler { body, .. }
        | Stmt::Loop { body, .. } => {
            check_block_refinements(body, facts, out, defs, diags, strict, false);
        }
        _ => {}
    }
}

fn check_block_refinements(
    block: &Block,
    facts: &mut ScopeFacts,
    out: &mut RefinementOutput,
    defs: &TypeDefs,
    diags: &mut DiagnosticBag,
    strict: bool,
    suppress_static: bool,
) {
    if suppress_static {
        return;
    }
    let mut local = facts.clone();
    for s in &block.stmts {
        check_stmt_refinements(s, &mut local, out, defs, diags, strict);
    }
    if let Some(t) = &block.tail {
        check_expr_refinements(t, &mut local, out, defs, diags, strict);
    }
}

fn check_expr_refinements(
    expr: &Expr,
    facts: &mut ScopeFacts,
    out: &mut RefinementOutput,
    defs: &TypeDefs,
    diags: &mut DiagnosticBag,
    strict: bool,
) {
    match &expr.kind {
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            check_expr_refinements(cond, facts, out, defs, diags, strict);
            let mut then_facts = facts.clone();
            apply_cond_facts(cond, true, &mut then_facts);
            check_expr_refinements(then_branch, &mut then_facts, out, defs, diags, strict);
            if let Some(eb) = else_branch {
                let mut else_facts = facts.clone();
                apply_cond_facts(cond, false, &mut else_facts);
                check_expr_refinements(eb, &mut else_facts, out, defs, diags, strict);
            }
        }
        ExprKind::Block(b) | ExprKind::Transaction(b) => {
            check_block_refinements(b, facts, out, defs, diags, strict, false);
        }
        ExprKind::Binary { left, right, .. } => {
            check_expr_refinements(left, facts, out, defs, diags, strict);
            check_expr_refinements(right, facts, out, defs, diags, strict);
        }
        ExprKind::StructLit { name, fields } => {
            if let Some(sd) = defs.structs.get(name) {
                for (fname, fexpr) in fields {
                    if let Some((fty, _)) = sd.fields.get(fname) {
                        if let Ty::Refined { alias, .. } = fty {
                            if let Some(spec) = out.specs.get(alias).cloned() {
                                let prov = verify_refinement_value(
                                    fexpr, &spec, facts, diags, strict, fexpr.span,
                                );
                                out.var_provenance.insert(format!("{name}.{fname}"), prov);
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

fn check_value_against_type(
    var_name: &str,
    te: &TypeExpr,
    value: &Expr,
    facts: &ScopeFacts,
    out: &mut RefinementOutput,
    diags: &mut DiagnosticBag,
    strict: bool,
    span: Span,
) {
    if let TypeExpr::Named(tname, _) = te {
        if let Some(spec) = out.specs.get(tname).cloned() {
            let prov = verify_refinement_value(value, &spec, facts, diags, strict, span);
            out.var_provenance.insert(var_name.to_string(), prov);
            if prov == ProvenanceClass::Validated {
                out.validators.push(BoundaryValidatorSpec {
                    name: format!("__validate_{tname}"),
                    target_type: tname.clone(),
                    cost_steps: 4,
                    cost_budget: Some(1024),
                    provenance: ProvenanceClass::Validated,
                });
            }
        }
    }
}

fn verify_refinement_value(
    value: &Expr,
    spec: &RefinementSpec,
    facts: &ScopeFacts,
    diags: &mut DiagnosticBag,
    strict: bool,
    span: Span,
) -> ProvenanceClass {
    // 1. Try literal constant evaluation
    if let Some(v) = eval_const_num(value) {
        if let Some(min_v) = spec.min_bound {
            if v < min_v || (!spec.min_inclusive && (v - min_v).abs() < 1e-12) {
                diags.error(
                    "T-241",
                    format!(
                        "ValidationError: value {} for '{}' violates lower bound {}",
                        v, spec.name, min_v
                    ),
                    span,
                );
                return ProvenanceClass::Assumed;
            }
        }
        if let Some(max_v) = spec.max_bound {
            if v > max_v || (!spec.max_inclusive && (v - max_v).abs() < 1e-12) {
                diags.error(
                    "T-241",
                    format!(
                        "ValidationError: value {} for '{}' violates upper bound {}",
                        v, spec.name, max_v
                    ),
                    span,
                );
                return ProvenanceClass::Assumed;
            }
        }
        if spec.nonzero && v.abs() < 1e-12 {
            diags.error(
                "T-241",
                format!(
                    "ValidationError: value for '{}' must be non-zero",
                    spec.name
                ),
                span,
            );
            return ProvenanceClass::Assumed;
        }
        return ProvenanceClass::Proven;
    }

    if let Some(slen) = eval_const_str_len(value) {
        if let Some(min_l) = spec.min_len {
            if slen < min_l {
                diags.error(
                    "T-241",
                    format!(
                        "ValidationError: string length {} for '{}' is below minimum {}",
                        slen, spec.name, min_l
                    ),
                    span,
                );
                return ProvenanceClass::Assumed;
            }
            return ProvenanceClass::Proven;
        }
    }

    // 2. Try discharging via scope facts from dominating `if`/`match`/params
    if let ExprKind::Ident(id) = &value.kind {
        let mut discharged = true;
        if spec.min_bound.is_some() || spec.max_bound.is_some() {
            if let Some((fmin, fmax)) = facts.numeric_bounds.get(id) {
                if let Some(rmin) = spec.min_bound {
                    if !fmin.is_some_and(|v| v >= rmin) {
                        discharged = false;
                    }
                }
                if let Some(rmax) = spec.max_bound {
                    if !fmax.is_some_and(|v| v <= rmax) {
                        discharged = false;
                    }
                }
            } else {
                discharged = false;
            }
        }
        if spec.min_len.is_some() && !facts.nonempty_strs.contains(id) {
            discharged = false;
        }
        if spec.nonzero && !facts.nonzero_vars.contains(id) {
            discharged = false;
        }
        if discharged {
            return ProvenanceClass::Proven;
        }
    }

    // 3. Could not prove statically -> under `@verify(strict)` reject with T-509, else Validated boundary!
    if strict {
        diags.error(
            "T-509",
            format!(
                "@verify(strict) requires static proof for refinement '{}', but solver could not discharge predicate",
                spec.name
            ),
            span,
        );
        ProvenanceClass::Assumed
    } else {
        ProvenanceClass::Validated
    }
}

fn check_item_validators(item: &Item, out: &mut RefinementOutput, diags: &mut DiagnosticBag) {
    match &item.kind {
        ItemKind::Validator {
            type_name,
            fn_name,
            cost_bound,
            body,
            ..
        } => {
            // Check purity: validators cannot perform Net/Fs/Clock/Random/Process/Deploy/Storage effects
            check_validator_purity_block(body, diags);
            let steps = count_block_steps(body);
            let budget = cost_bound.as_ref().and_then(eval_const_int);

            // Check explicit `@budget(size: field)` or `cost: <= N`
            if cost_bound.is_none() {
                diags.warn(
                    "T-617",
                    format!(
                        "validator {}.{} has unbounded cost; declare 'cost: <= N' (measured {} static steps)",
                        type_name, fn_name, steps
                    ),
                    item.span,
                );
            } else if let Some(b) = budget {
                if (steps as i64) > b {
                    diags.error(
                        "T-617",
                        format!(
                            "validator {}.{} static cost ({} static steps) exceeds declared cost bound ({})",
                            type_name, fn_name, steps, b
                        ),
                        item.span,
                    );
                }
            }

            out.validators.push(BoundaryValidatorSpec {
                name: format!("{type_name}.{fn_name}"),
                target_type: type_name.clone(),
                cost_steps: steps,
                cost_budget: budget.map(|v| v.max(0) as usize),
                provenance: ProvenanceClass::Validated,
            });
        }
        ItemKind::Component(c) => {
            for sub in &c.logic {
                check_item_validators(sub, out, diags);
            }
        }
        _ => {}
    }
}

fn check_validator_purity_block(block: &Block, diags: &mut DiagnosticBag) {
    for s in &block.stmts {
        match s {
            Stmt::Let {
                mutable,
                value: e,
                span,
                ..
            } => {
                if *mutable {
                    diags.error(
                        "E-404",
                        "validator must be pure; mutable bindings (`let mut`) are forbidden",
                        *span,
                    );
                }
                check_validator_purity_expr(e, diags);
            }
            Stmt::Expr(e) | Stmt::Return(Some(e), _) => {
                check_validator_purity_expr(e, diags);
            }
            Stmt::For { iter, body, .. } => {
                check_validator_purity_expr(iter, diags);
                check_validator_purity_block(body, diags);
            }
            Stmt::While { cond, body, .. } => {
                check_validator_purity_expr(cond, diags);
                check_validator_purity_block(body, diags);
            }
            _ => {}
        }
    }
    if let Some(t) = &block.tail {
        check_validator_purity_expr(t, diags);
    }
}

fn check_validator_purity_expr(expr: &Expr, diags: &mut DiagnosticBag) {
    match &expr.kind {
        ExprKind::Assign { value, .. } => {
            diags.error(
                "E-404",
                "validator must be pure; mutation/assignment is forbidden",
                expr.span,
            );
            check_validator_purity_expr(value, diags);
        }
        ExprKind::MethodCall {
            expr: recv, args, ..
        } => {
            if let ExprKind::Ident(m) = &recv.kind {
                if matches!(
                    m.as_str(),
                    "Fs" | "Net"
                        | "Clock"
                        | "Random"
                        | "Storage"
                        | "Process"
                        | "Env"
                        | "Deploy"
                        | "Ai"
                ) {
                    diags.error(
                        "E-404",
                        format!("validator must be pure; effectful call '{m}.*' is forbidden"),
                        expr.span,
                    );
                }
            }
            check_validator_purity_expr(recv, diags);
            for a in args {
                check_validator_purity_expr(&a.value, diags);
            }
        }
        ExprKind::Call { callee, args, .. } => {
            if let ExprKind::Ident(f) = &callee.kind {
                if matches!(f.as_str(), "println" | "print" | "read_file" | "write_file") {
                    diags.error(
                        "E-404",
                        format!("validator must be pure; effectful call '{f}' is forbidden"),
                        expr.span,
                    );
                }
            }
            check_validator_purity_expr(callee, diags);
            for a in args {
                check_validator_purity_expr(&a.value, diags);
            }
        }
        ExprKind::Binary { left, right, .. } => {
            check_validator_purity_expr(left, diags);
            check_validator_purity_expr(right, diags);
        }
        ExprKind::Block(b) => check_validator_purity_block(b, diags),
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            check_validator_purity_expr(cond, diags);
            check_validator_purity_expr(then_branch, diags);
            if let Some(eb) = else_branch {
                check_validator_purity_expr(eb, diags);
            }
        }
        _ => {}
    }
}

fn check_boundary_sizes(item: &Item, defs: &TypeDefs, diags: &mut DiagnosticBag) {
    // Check `@budget(size: field)` refers to a finite-sized parameter or field (T-618)
    for attr in &item.attrs {
        if attr.name == "budget" {
            if let ItemKind::Fn(f) = &item.kind {
                for arg in &attr.args {
                    if arg.key.as_deref() == Some("size") {
                        if let ExprKind::Ident(sz_name) = &arg.value.kind {
                            if !f.params.iter().any(|p| &p.name == sz_name) {
                                diags.error(
                                    "T-618",
                                    format!(
                                        "@budget(size: {sz_name}) refers to a parameter not in scope on '{}'",
                                        f.name
                                    ),
                                    attr.span,
                                );
                            } else {
                                let param = f.params.iter().find(|p| &p.name == sz_name).unwrap();
                                if let Some(te) = &param.ty {
                                    if !type_has_finite_size(te, defs) {
                                        diags.error(
                                            "T-617",
                                            format!(
                                                "unbounded boundary type '{}' in @budget(size: {sz_name}); add Size index like Bytes<4096>",
                                                f.name
                                            ),
                                            attr.span,
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn type_has_finite_size(te: &TypeExpr, defs: &TypeDefs) -> bool {
    if te.declared_max_size().is_some() {
        return true;
    }
    match te {
        TypeExpr::Unit | TypeExpr::Never => true,
        TypeExpr::Tuple(ts) => ts.iter().all(|t| type_has_finite_size(t, defs)),
        TypeExpr::Optional(t) => type_has_finite_size(t, defs),
        TypeExpr::Named(n, _) => match n.as_str() {
            "bool" | "i64" | "i32" | "u64" | "u32" | "f64" | "f32" | "char" | "uid" => true,
            _ => defs.aliases.get(n).is_some_and(|a| a.has_size_bound),
        },
        _ => false,
    }
}

fn collect_diff_constraints(
    expr: &Expr,
    edges: &mut Vec<DiffEdge>,
    bounds: &mut BTreeMap<String, (Option<(f64, bool)>, Option<(f64, bool)>)>,
) {
    match &expr.kind {
        ExprKind::Binary { op, left, right } if *op == bs_syntax::ast::BinOp::And => {
            collect_diff_constraints(left, edges, bounds);
            collect_diff_constraints(right, edges, bounds);
        }
        ExprKind::Binary { op, left, right }
            if matches!(
                op,
                bs_syntax::ast::BinOp::Lt
                    | bs_syntax::ast::BinOp::LtEq
                    | bs_syntax::ast::BinOp::Gt
                    | bs_syntax::ast::BinOp::GtEq
            ) =>
        {
            let (lhs, rhs, inclusive, is_le) = match op {
                bs_syntax::ast::BinOp::Lt => (left, right, false, true),
                bs_syntax::ast::BinOp::LtEq => (left, right, true, true),
                bs_syntax::ast::BinOp::Gt => (right, left, false, true),
                bs_syntax::ast::BinOp::GtEq => (right, left, true, true),
                _ => return,
            };
            let _ = is_le;
            let l = as_linear_term(lhs);
            let r = as_linear_term(rhs);
            match (l, r) {
                // `var + c1 <= var2 + c2` -> `var - var2 <= c2 - c1` -> edge(var2 -> var, c2 - c1)
                ((Some(v1), c1), (Some(v2), c2)) => {
                    let eps = if inclusive { 0.0 } else { -1e-6 };
                    let w = c2 - c1 + eps;
                    edges.push(DiffEdge {
                        from: v2.clone(),
                        to: v1.clone(),
                        weight: w,
                        label: format!("{v1} - {v2} <= {w}"),
                    });
                }
                // `var + c <= k` -> upper bound on `var` is `k - c`
                ((Some(v), c), (None, k)) => {
                    let ub = k - c;
                    let entry = bounds.entry(v).or_insert((None, None));
                    entry.1 = Some((ub, inclusive));
                }
                // `k <= var + c` -> lower bound on `var` is `k - c`
                ((None, k), (Some(v), c)) => {
                    let lb = k - c;
                    let entry = bounds.entry(v).or_insert((None, None));
                    entry.0 = Some((lb, inclusive));
                }
                _ => {}
            }
        }
        _ => {}
    }
}

fn as_linear_term(expr: &Expr) -> (Option<String>, f64) {
    match &expr.kind {
        ExprKind::Ident(s) => (Some(s.clone()), 0.0),
        ExprKind::Int(v, _) => (None, *v as f64),
        ExprKind::Float(v, _) => (None, *v),
        ExprKind::Unary {
            op: UnaryOp::Neg,
            expr: inner,
        } => {
            if let Some(v) = eval_const_num(inner) {
                (None, -v)
            } else {
                (None, 0.0)
            }
        }
        ExprKind::Binary {
            op: bs_syntax::ast::BinOp::Add,
            left,
            right,
        } => {
            let (lv, lc) = as_linear_term(left);
            let (rv, rc) = as_linear_term(right);
            match (lv, rv) {
                (Some(v), None) | (None, Some(v)) => (Some(v), lc + rc),
                _ => (None, lc + rc),
            }
        }
        ExprKind::Binary {
            op: bs_syntax::ast::BinOp::Sub,
            left,
            right,
        } => {
            let (lv, lc) = as_linear_term(left);
            let (rv, rc) = as_linear_term(right);
            match (lv, rv) {
                (Some(v), None) => (Some(v), lc - rc),
                _ => (None, lc - rc),
            }
        }
        _ => (None, 0.0),
    }
}

/// Bellman-Ford negative cycle detector returning minimal cycle node witness (`T-472`).
fn find_negative_cycle(edges: &[DiffEdge]) -> Option<Vec<String>> {
    if edges.is_empty() {
        return None;
    }
    let mut nodes = BTreeSet::new();
    for e in edges {
        nodes.insert(e.from.clone());
        nodes.insert(e.to.clone());
    }
    let node_list: Vec<String> = nodes.into_iter().collect();
    let mut dist: BTreeMap<String, f64> = node_list.iter().map(|n| (n.clone(), 0.0)).collect();
    let mut pred: BTreeMap<String, String> = BTreeMap::new();

    let mut last_updated = None;
    for iter in 0..node_list.len() {
        last_updated = None;
        for e in edges {
            let d_u = dist[&e.from];
            let cand = d_u + e.weight;
            if cand + 1e-9 < dist[&e.to] {
                dist.insert(e.to.clone(), cand);
                pred.insert(e.to.clone(), e.from.clone());
                if iter + 1 == node_list.len() {
                    last_updated = Some(e.to.clone());
                }
            }
        }
    }

    let mut cur = last_updated?;
    for _ in 0..node_list.len() {
        if let Some(p) = pred.get(&cur) {
            cur = p.clone();
        }
    }
    let cycle_start = cur.clone();
    let mut cycle = vec![cycle_start.clone()];
    let mut v = pred.get(&cur).cloned().unwrap_or_else(|| cur.clone());
    let mut guard = 0usize;
    while v != cycle_start && guard <= node_list.len() {
        cycle.push(v.clone());
        v = match pred.get(&v) {
            Some(p) => p.clone(),
            None => break,
        };
        guard += 1;
    }
    cycle.push(cycle_start);
    cycle.reverse();
    Some(cycle)
}

fn count_block_steps(block: &Block) -> usize {
    let mut n = 0usize;
    for s in &block.stmts {
        n += match s {
            Stmt::Let { value, .. } | Stmt::State { value, .. } => 1 + count_expr_steps(value),
            Stmt::Expr(e) | Stmt::Return(Some(e), _) => count_expr_steps(e),
            Stmt::For { iter, body, .. } => {
                2 + count_expr_steps(iter) + 8 * count_block_steps(body)
            }
            Stmt::While { cond, body, .. } => {
                2 + count_expr_steps(cond) + 8 * count_block_steps(body)
            }
            Stmt::Loop { body, .. } => 16 * count_block_steps(body).max(1),
            _ => 1,
        };
    }
    if let Some(t) = &block.tail {
        n += count_expr_steps(t);
    }
    n.max(1)
}

fn count_expr_steps(expr: &Expr) -> usize {
    match &expr.kind {
        ExprKind::Int(_, _)
        | ExprKind::Float(_, _)
        | ExprKind::Decimal(_, _)
        | ExprKind::Bool(_)
        | ExprKind::Char(_)
        | ExprKind::Ident(_)
        | ExprKind::UnitLit => 1,
        ExprKind::Str(_) | ExprKind::RawStr(_) | ExprKind::Bytes(_) => 1,
        ExprKind::Binary { left, right, .. } => {
            1 + count_expr_steps(left) + count_expr_steps(right)
        }
        ExprKind::Unary { expr: e, .. } | ExprKind::Try(e) => 1 + count_expr_steps(e),
        ExprKind::Call { args, .. } => {
            1 + args
                .iter()
                .map(|a| count_expr_steps(&a.value))
                .sum::<usize>()
        }
        ExprKind::MethodCall { expr: e, args, .. } => {
            1 + count_expr_steps(e)
                + args
                    .iter()
                    .map(|a| count_expr_steps(&a.value))
                    .sum::<usize>()
        }
        ExprKind::Field { expr: e, .. } => 1 + count_expr_steps(e),
        ExprKind::Index { expr: e, index } => 1 + count_expr_steps(e) + count_expr_steps(index),
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            1 + count_expr_steps(cond)
                + count_expr_steps(then_branch)
                + else_branch.as_deref().map_or(0, count_expr_steps)
        }
        ExprKind::Block(b) => count_block_steps(b),
        _ => 1,
    }
}

fn pred_is_nonlinear(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::Binary {
            op: bs_syntax::ast::BinOp::Mul | bs_syntax::ast::BinOp::Div,
            left,
            right,
        } => eval_const_num(left).is_none() && eval_const_num(right).is_none(),
        ExprKind::Binary { left, right, .. } => pred_is_nonlinear(left) || pred_is_nonlinear(right),
        _ => false,
    }
}

fn eval_const_num(expr: &Expr) -> Option<f64> {
    match &expr.kind {
        ExprKind::Int(v, _) => Some(*v as f64),
        ExprKind::Float(v, _) => Some(*v),
        ExprKind::Unary {
            op: UnaryOp::Neg,
            expr: inner,
        } => eval_const_num(inner).map(|v| -v),
        _ => None,
    }
}

fn eval_const_int(expr: &Expr) -> Option<i64> {
    match &expr.kind {
        ExprKind::Int(v, _) => Some(*v),
        _ => None,
    }
}

fn eval_const_str_len(expr: &Expr) -> Option<usize> {
    match &expr.kind {
        ExprKind::RawStr(s) => Some(s.len()),
        ExprKind::Str(parts) => {
            if parts
                .iter()
                .all(|p| matches!(p, bs_syntax::ast::StrInterpPart::Literal(_)))
            {
                let total: usize = parts
                    .iter()
                    .map(|p| match p {
                        bs_syntax::ast::StrInterpPart::Literal(s) => s.len(),
                        _ => 0,
                    })
                    .sum();
                Some(total)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn extract_min_len(pred: &Expr) -> Option<usize> {
    match &pred.kind {
        ExprKind::Binary {
            op: bs_syntax::ast::BinOp::Gt,
            left,
            right,
        } => {
            if matches!(&left.kind, ExprKind::Field { name, .. } if name == "len") {
                return eval_const_int(right).map(|n| (n + 1).max(0) as usize);
            }
            None
        }
        ExprKind::Binary {
            op: bs_syntax::ast::BinOp::GtEq,
            left,
            right,
        } => {
            if matches!(&left.kind, ExprKind::Field { name, .. } if name == "len") {
                return eval_const_int(right).map(|n| n.max(0) as usize);
            }
            None
        }
        _ => None,
    }
}

fn pred_mentions_nonzero(pred: &Expr) -> bool {
    matches!(
        &pred.kind,
        ExprKind::Binary {
            op: bs_syntax::ast::BinOp::NotEq,
            left,
            right
        } if matches!(&left.kind, ExprKind::Ident(s) if s == "self") && eval_const_int(right) == Some(0)
    )
}

fn record_val_fact(name: &str, value: &Expr, facts: &mut ScopeFacts) {
    if let Some(v) = eval_const_num(value) {
        facts
            .numeric_bounds
            .insert(name.to_string(), (Some(v), Some(v)));
        if v.abs() > 1e-12 {
            facts.nonzero_vars.insert(name.to_string());
        }
    }
    if let Some(l) = eval_const_str_len(value) {
        if l > 0 {
            facts.nonempty_strs.insert(name.to_string());
        }
    }
}

fn apply_cond_facts(cond: &Expr, truth: bool, facts: &mut ScopeFacts) {
    match &cond.kind {
        ExprKind::Binary {
            op: bs_syntax::ast::BinOp::And,
            left,
            right,
        } if truth => {
            apply_cond_facts(left, true, facts);
            apply_cond_facts(right, true, facts);
        }
        ExprKind::Binary { op, left, right } => {
            if let (ExprKind::Ident(v), Some(k)) = (&left.kind, eval_const_num(right)) {
                let entry = facts
                    .numeric_bounds
                    .entry(v.clone())
                    .or_insert((None, None));
                match (op, truth) {
                    (bs_syntax::ast::BinOp::Gt, true)
                    | (bs_syntax::ast::BinOp::GtEq, true)
                    | (bs_syntax::ast::BinOp::Lt, false)
                    | (bs_syntax::ast::BinOp::LtEq, false) => {
                        let lb = if matches!(op, bs_syntax::ast::BinOp::Gt) && truth {
                            k + 1e-9
                        } else {
                            k
                        };
                        entry.0 = Some(entry.0.map_or(lb, |old| old.max(lb)));
                    }
                    (bs_syntax::ast::BinOp::Lt, true)
                    | (bs_syntax::ast::BinOp::LtEq, true)
                    | (bs_syntax::ast::BinOp::Gt, false)
                    | (bs_syntax::ast::BinOp::GtEq, false) => {
                        let ub = if matches!(op, bs_syntax::ast::BinOp::Lt) && truth {
                            k - 1e-9
                        } else {
                            k
                        };
                        entry.1 = Some(entry.1.map_or(ub, |old| old.min(ub)));
                    }
                    (bs_syntax::ast::BinOp::NotEq, true) | (bs_syntax::ast::BinOp::Eq, false)
                        if k.abs() < 1e-12 =>
                    {
                        facts.nonzero_vars.insert(v.clone());
                    }
                    _ => {}
                }
            }
            if truth {
                if let ExprKind::Field { expr: inner, name } = &left.kind {
                    if name == "len" {
                        if let ExprKind::Ident(s) = &inner.kind {
                            facts.nonempty_strs.insert(s.clone());
                        }
                    }
                }
            }
        }
        _ => {}
    }
}
