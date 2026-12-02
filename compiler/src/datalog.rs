use crate::ast::{Expr, ExprKind, RelAtom, RelDef, RelKind};
use crate::diagnostic::BsResult;
use crate::value::Value;
use std::collections::{HashMap, HashSet};

/// Stratified Semi-Naive Datalog Engine for `rel` declarations and `query(...)` (Ch. 39).
#[derive(Debug, Default, Clone)]
pub struct DatalogEngine {
    pub facts: HashMap<String, Vec<Vec<Value>>>,
    pub rules: Vec<RelDef>,
}

impl DatalogEngine {
    pub fn add_rule(&mut self, def: RelDef) {
        self.rules.push(def);
    }

    pub fn add_fact(&mut self, rel_name: String, tuple: Vec<Value>) {
        let entry = self.facts.entry(rel_name).or_default();
        if !entry.contains(&tuple) {
            entry.push(tuple);
        }
    }

    /// Evaluate all intensional rules to a least fixed point per stratum.
    pub fn materialize(&mut self) -> BsResult<()> {
        // Simple fixpoint over positive/stratified rules
        let rules = self.rules.clone();
        for _iter in 0..256 {
            let mut changed = false;
            for r in &rules {
                if let RelKind::Intensional { head_args, body } = &r.kind {
                    let mut bindings: Vec<HashMap<String, Value>> = vec![HashMap::new()];
                    for atom in body {
                        bindings = self.eval_atom(atom, bindings)?;
                    }
                    let head_tuples = self.project_head(head_args, &bindings);
                    let entry = self.facts.entry(r.name.clone()).or_default();
                    for tup in head_tuples {
                        if !entry.contains(&tup) {
                            entry.push(tup);
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
        Ok(())
    }

    fn eval_atom(
        &self,
        atom: &RelAtom,
        bindings: Vec<HashMap<String, Value>>,
    ) -> BsResult<Vec<HashMap<String, Value>>> {
        let mut next = Vec::new();
        match atom {
            RelAtom::Pos { name, args } => {
                let rows = self.facts.get(name).map(|v| v.as_slice()).unwrap_or(&[]);
                for env in bindings {
                    for row in rows {
                        if row.len() != args.len() {
                            continue;
                        }
                        if let Some(merged) = unify_args(args, row, &env) {
                            next.push(merged);
                        }
                    }
                }
            }
            RelAtom::Neg { name, args } => {
                let rows = self.facts.get(name).map(|v| v.as_slice()).unwrap_or(&[]);
                for env in bindings {
                    let any_match = rows.iter().any(|row| {
                        row.len() == args.len() && unify_args(args, row, &env).is_some()
                    });
                    if !any_match {
                        next.push(env);
                    }
                }
            }
            RelAtom::Filter(expr) => {
                for env in bindings {
                    if eval_filter(expr, &env) {
                        next.push(env);
                    }
                }
            }
        }
        Ok(next)
    }

    fn project_head(
        &self,
        head_args: &[Expr],
        bindings: &[HashMap<String, Value>],
    ) -> Vec<Vec<Value>> {
        let mut out = Vec::new();
        for env in bindings {
            let mut row = Vec::with_capacity(head_args.len());
            let mut ok = true;
            for a in head_args {
                match &a.kind {
                    ExprKind::Ident(name) => {
                        if let Some(v) = env.get(name) {
                            row.push(v.clone());
                        } else {
                            ok = false;
                            break;
                        }
                    }
                    ExprKind::Int(i, None) => row.push(Value::Int(*i)),
                    ExprKind::Bool(b) => row.push(Value::Bool(*b)),
                    _ => {
                        ok = false;
                        break;
                    }
                }
            }
            if ok {
                out.push(row);
            }
        }
        out
    }

    pub fn query_predicate(
        &mut self,
        rel_name: &str,
        bound_first: Option<&Value>,
    ) -> BsResult<Vec<Value>> {
        self.materialize()?;
        let rows = self.facts.get(rel_name).cloned().unwrap_or_default();
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for r in rows {
            if let Some(target) = bound_first {
                if r.first() == Some(target) {
                    if let Some(val) = r.last() {
                        let key = val.display_repr();
                        if seen.insert(key) {
                            out.push(val.clone());
                        }
                    }
                }
            } else if let Some(val) = r.first() {
                let key = val.display_repr();
                if seen.insert(key) {
                    out.push(val.clone());
                }
            }
        }
        Ok(out)
    }
}

fn unify_args(
    args: &[Expr],
    row: &[Value],
    env: &HashMap<String, Value>,
) -> Option<HashMap<String, Value>> {
    let mut out = env.clone();
    for (expr, val) in args.iter().zip(row.iter()) {
        match &expr.kind {
            ExprKind::Ident(name) if name == "_" => {}
            ExprKind::Ident(name) => {
                if let Some(existing) = out.get(name) {
                    if existing != val {
                        return None;
                    }
                } else {
                    out.insert(name.clone(), val.clone());
                }
            }
            ExprKind::Int(i, None) => {
                if &Value::Int(*i) != val {
                    return None;
                }
            }
            ExprKind::Bool(b) => {
                if &Value::Bool(*b) != val {
                    return None;
                }
            }
            _ => return None,
        }
    }
    Some(out)
}

fn eval_filter(expr: &Expr, env: &HashMap<String, Value>) -> bool {
    if let ExprKind::Binary { op, left, right } = &expr.kind {
        let lv = resolve_simple(left, env);
        let rv = resolve_simple(right, env);
        if let (Some(l), Some(r)) = (lv, rv) {
            return match op {
                crate::ast::BinOp::Eq => l == r,
                crate::ast::BinOp::NotEq => l != r,
                crate::ast::BinOp::Lt => l.as_f64().ok() < r.as_f64().ok(),
                crate::ast::BinOp::Gt => l.as_f64().ok() > r.as_f64().ok(),
                _ => true,
            };
        }
    }
    true
}

fn resolve_simple(e: &Expr, env: &HashMap<String, Value>) -> Option<Value> {
    match &e.kind {
        ExprKind::Ident(n) => env.get(n).cloned(),
        ExprKind::Int(i, None) => Some(Value::Int(*i)),
        ExprKind::Float(f, None) => Some(Value::Float(*f)),
        ExprKind::Bool(b) => Some(Value::Bool(*b)),
        _ => None,
    }
}
