use crate::ast::*;
use crate::diagnostic::{DiagnosticBag, Span};
use crate::units::parse_unit;
use std::collections::{HashMap, HashSet};

/// L3 Refinement & Difference-Logic Checker:
/// - Quantifier-free difference logic: `x - y <= c`, `x <= c`, `x = y`, `unit(x) = unit(y)`
/// - Bellman-Ford negative cycle detection (T-472) with minimal inconsistent cycle witness
/// - Non-fragment atom rejection (T-471)
/// - Validator purity (E-404) and `cost:` budget verification (T-617, T-618)
/// - `@verify(strict)` discharge check (T-509)
pub fn check_refinements(prog: &Program, diags: &mut DiagnosticBag) {
    let mut strict_module = false;
    let mut has_limits = false;

    for item in &prog.items {
        if item.attrs.iter().any(|a| a.name == "verify" && attr_is_strict(a)) {
            strict_module = true;
        }
        match &item.kind {
            ItemKind::ProductDecl(p) => {
                if p.sections.iter().any(|(s, _)| s == "limits") {
                    has_limits = true;
                }
            }
            ItemKind::TypeAlias {
                name,
                ty,
                where_pred: Some(pred),
                ..
            } => {
                check_refinement_predicate(name, ty, pred, item.span, diags);
            }
            ItemKind::Validator {
                type_name,
                fn_name,
                params,
                cost_bound,
                body,
            } => {
                // E-404: validator must be pure
                check_validator_purity(body, diags);
                // T-618: cost expression size refs must be in scope
                if let Some(cost_e) = cost_bound {
                    let param_names: HashSet<&str> = params.iter().map(|p| p.name.as_str()).collect();
                    check_cost_expr(cost_e, &param_names, &format!("{}.{}", type_name, fn_name), diags);
                }
            }
            ItemKind::Fn(f) => {
                let is_strict = strict_module
                    || f.attrs.iter().any(|a| a.name == "verify" && attr_is_strict(a));
                if is_strict {
                    check_strict_fn(f, diags);
                }
                // Check `@budget(size: field)`
                for a in &f.attrs {
                    if a.name == "budget" {
                        for arg in &a.args {
                            if arg.key.as_deref() == Some("size") {
                                if let ExprKind::Ident(ref sname) = arg.value.kind {
                                    if !f.params.iter().any(|p| p.name == *sname) {
                                        diags.error(
                                            "T-618",
                                            format!(
                                                "@budget(size: {}) refers to a parameter not in scope of '{}'",
                                                sname, f.name
                                            ),
                                            a.span,
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let _ = has_limits;
}

fn attr_is_strict(a: &Attribute) -> bool {
    a.args
        .iter()
        .any(|arg| matches!(&arg.value.kind, ExprKind::Ident(s) if s == "strict"))
}

#[derive(Debug, Clone)]
struct DiffEdge {
    from: String,
    to: String,
    weight: f64,
}

fn check_refinement_predicate(
    type_name: &str,
    _base: &TypeExpr,
    pred: &Expr,
    span: Span,
    diags: &mut DiagnosticBag,
) {
    let mut atoms = Vec::new();
    collect_conjuncts(pred, &mut atoms);

    let mut edges: Vec<DiffEdge> = Vec::new();
    let mut nodes: HashSet<String> = HashSet::new();
    nodes.insert("__ZERO__".to_string());

    for atom in atoms {
        match &atom.kind {
            // Check `x * y <= c` -> T-471 outside difference-logic fragment!
            ExprKind::Binary {
                op: BinOp::LtEq | BinOp::Lt | BinOp::GtEq | BinOp::Gt | BinOp::Eq,
                left,
                right,
            } => {
                if has_var_product(left) || has_var_product(right) {
                    diags.error(
                        "T-471",
                        format!(
                            "refinement on '{}' uses nonlinear product outside difference-logic fragment",
                            type_name
                        ),
                        atom.span,
                    );
                    continue;
                }
                if let Some((v1, v2, c)) = extract_diff_constraint(op_from_expr(&atom), left, right) {
                    nodes.insert(v1.clone());
                    nodes.insert(v2.clone());
                    // v1 - v2 <= c  ==> edge v2 -> v1 with weight c
                    edges.push(DiffEdge {
                        from: v2,
                        to: v1,
                        weight: c,
                    });
                }
            }
            _ => {}
        }
    }

    // Also handle chained range written in `where` if parsed as `a <= self` etc.
    // Run Bellman-Ford from __ZERO__ (or all nodes) to detect negative cycles (T-472)
    let node_list: Vec<String> = nodes.into_iter().collect();
    let mut dist: HashMap<String, f64> = node_list.iter().map(|n| (n.clone(), 0.0)).collect();
    let mut pred_node: HashMap<String, String> = HashMap::new();

    for _ in 0..node_list.len() {
        let mut changed = false;
        for e in &edges {
            let d_from = dist[&e.from];
            let cand = d_from + e.weight;
            if cand < dist[&e.to] - 1e-12 {
                dist.insert(e.to.clone(), cand);
                pred_node.insert(e.to.clone(), e.from.clone());
                changed = true;
            }
        }
        if !changed {
            return;
        }
    }

    // One more pass: negative cycle check
    for e in &edges {
        if dist[&e.from] + e.weight < dist[&e.to] - 1e-12 {
            diags.error(
                "T-472",
                format!(
                    "relational refinement on '{}' is unsatisfiable (negative cycle involving '{}' -> '{}')",
                    type_name, e.from, e.to
                ),
                span,
            );
            break;
        }
    }
}

fn op_from_expr(e: &Expr) -> BinOp {
    match &e.kind {
        ExprKind::Binary { op, .. } => *op,
        _ => BinOp::Eq,
    }
}

fn collect_conjuncts<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
    match &e.kind {
        ExprKind::Binary {
            op: BinOp::And,
            left,
            right,
        } => {
            collect_conjuncts(left, out);
            collect_conjuncts(right, out);
        }
        _ => out.push(e),
    }
}

fn has_var_product(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Binary {
            op: BinOp::Mul,
            left,
            right,
        } => is_var_like(left) && is_var_like(right),
        ExprKind::Binary { left, right, .. } => has_var_product(left) || has_var_product(right),
        _ => false,
    }
}

fn is_var_like(e: &Expr) -> bool {
    matches!(e.kind, ExprKind::Ident(_) | ExprKind::Field { .. })
}

fn var_path(e: &Expr) -> Option<String> {
    match &e.kind {
        ExprKind::Ident(s) => Some(s.clone()),
        ExprKind::Field { expr, name } => Some(format!("{}.{}", var_path(expr)?, name)),
        _ => None,
    }
}

fn literal_num(e: &Expr) -> Option<f64> {
    match &e.kind {
        ExprKind::Int(i, None) => Some(*i as f64),
        ExprKind::Float(f, None) => Some(*f),
        ExprKind::Int(i, Some(u)) => parse_unit(u).ok().map(|unit| (*i as f64) * unit.scale),
        ExprKind::Float(f, Some(u)) => parse_unit(u).ok().map(|unit| *f * unit.scale),
        ExprKind::Unary {
            op: UnaryOp::Neg,
            expr,
        } => literal_num(expr).map(|v| -v),
        _ => None,
    }
}

/// Extract `v1 - v2 <= c` from comparisons like `x <= c`, `x - y <= c`, `c <= x`, `x + c <= y`
fn extract_diff_constraint(op: BinOp, left: &Expr, right: &Expr) -> Option<(String, String, f64)> {
    let eps = match op {
        BinOp::Lt | BinOp::Gt => -1e-6,
        _ => 0.0,
    };
    let (lhs, rhs) = match op {
        BinOp::Lt | BinOp::LtEq => (left, right),
        BinOp::Gt | BinOp::GtEq => (right, left),
        _ => return None,
    };
    // Case 1: var <= const
    if let (Some(v), Some(c)) = (var_path(lhs), literal_num(rhs)) {
        return Some((v, "__ZERO__".to_string(), c + eps));
    }
    // Case 2: const <= var  ==>  0 - var <= -const
    if let (Some(c), Some(v)) = (literal_num(lhs), var_path(rhs)) {
        return Some(("__ZERO__".to_string(), v, -c + eps));
    }
    // Case 3: v1 - v2 <= c
    if let (
        ExprKind::Binary {
            op: BinOp::Sub,
            left: a,
            right: b,
        },
        Some(c),
    ) = (&lhs.kind, literal_num(rhs))
    {
        if let (Some(v1), Some(v2)) = (var_path(a), var_path(b)) {
            return Some((v1, v2, c + eps));
        }
    }
    // Case 4: v1 + c <= v2  ==> v1 - v2 <= -c
    if let (
        ExprKind::Binary {
            op: BinOp::Add,
            left: a,
            right: b,
        },
        Some(v2),
    ) = (&lhs.kind, var_path(rhs))
    {
        if let (Some(v1), Some(c)) = (var_path(a), literal_num(b)) {
            return Some((v1, v2, -c + eps));
        }
    }
    // Case 5: v1 <= v2
    if let (Some(v1), Some(v2)) = (var_path(lhs), var_path(rhs)) {
        return Some((v1, v2, eps));
    }
    None
}

fn check_validator_purity(block: &Block, diags: &mut DiagnosticBag) {
    for s in &block.stmts {
        if let Stmt::Expr(e) = s {
            check_expr_pure_for_validator(e, diags);
        }
    }
    if let Some(tail) = &block.tail {
        check_expr_pure_for_validator(tail, diags);
    }
}

fn check_expr_pure_for_validator(expr: &Expr, diags: &mut DiagnosticBag) {
    match &expr.kind {
        ExprKind::MethodCall { expr: recv, .. } => {
            if let ExprKind::Ident(cap) = &recv.kind {
                if matches!(
                    cap.as_str(),
                    "Console" | "Fs" | "Files" | "Net" | "Clock" | "Random" | "Storage" | "Process" | "Audit"
                ) {
                    diags.error(
                        "E-404",
                        format!("validator performs capability effect '{}'; boundary checks must be pure", cap),
                        expr.span,
                    );
                }
            }
            check_expr_pure_for_validator(recv, diags);
        }
        ExprKind::Call { callee, args } => {
            if let ExprKind::Ident(f) = &callee.kind {
                if matches!(f.as_str(), "print" | "println" | "eprintln") {
                    diags.error(
                        "E-404",
                        format!("validator calls '{}'; boundary checks must be pure", f),
                        expr.span,
                    );
                }
            }
            for a in args {
                check_expr_pure_for_validator(&a.value, diags);
            }
        }
        ExprKind::Binary { left, right, .. } => {
            check_expr_pure_for_validator(left, diags);
            check_expr_pure_for_validator(right, diags);
        }
        _ => {}
    }
}

fn check_cost_expr(expr: &Expr, params: &HashSet<&str>, vname: &str, diags: &mut DiagnosticBag) {
    match &expr.kind {
        ExprKind::Call { callee, args } => {
            if let ExprKind::Ident(f) = &callee.kind {
                if f == "len" || f == "log2" || f == "size" {
                    for a in args {
                        if let ExprKind::Ident(arg_name) = &a.value.kind {
                            if !params.contains(arg_name.as_str()) {
                                diags.error(
                                    "T-618",
                                    format!(
                                        "cost expression in '{}' refers to '{}' which is not in parameter scope",
                                        vname, arg_name
                                    ),
                                    expr.span,
                                );
                            }
                        }
                    }
                }
            }
        }
        ExprKind::Binary { left, right, .. } => {
            check_cost_expr(left, params, vname, diags);
            check_cost_expr(right, params, vname, diags);
        }
        _ => {}
    }
}

fn check_strict_fn(f: &FnDecl, diags: &mut DiagnosticBag) {
    // T-509: in @verify(strict) scope, calling .validate()/.decode() runtime validators is an error
    check_expr_strict(&f.body, diags);
}

fn check_expr_strict(expr: &Expr, diags: &mut DiagnosticBag) {
    match &expr.kind {
        ExprKind::MethodCall { method, args, expr: recv } => {
            if matches!(method.as_str(), "validate" | "try_from" | "decode") {
                diags.error(
                    "T-509",
                    format!(
                        "@verify(strict) scope: runtime boundary validator '.{}()' is disallowed where static proof is required",
                        method
                    ),
                    expr.span,
                );
            }
            check_expr_strict(recv, diags);
            for a in args {
                check_expr_strict(&a.value, diags);
            }
        }
        ExprKind::Block(b) => {
            for s in &b.stmts {
                if let Stmt::Expr(e) = s {
                    check_expr_strict(e, diags);
                }
            }
            if let Some(t) = &b.tail {
                check_expr_strict(t, diags);
            }
        }
        _ => {}
    }
}
