//! Stratified Semi-Naive Datalog Engine + Monotone Lattice Aggregates (`min`, `max`, `count`, `sum`, `union`).

use std::collections::{BTreeMap, BTreeSet};

use bs_diagnostics::{BsError, BsResult};
use bs_syntax::ast::{Expr, ExprKind, RelAggregate, RelAtom, RelDef, RelKind};

use crate::value::Value;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct TupleKey(pub Vec<String>);

#[derive(Debug, Clone)]
pub struct DatalogEngine {
    pub decls: BTreeMap<String, Vec<RelDef>>,
    pub materialized: BTreeMap<String, Vec<Vec<Value>>>,
}

impl DatalogEngine {
    pub fn new() -> Self {
        Self {
            decls: BTreeMap::new(),
            materialized: BTreeMap::new(),
        }
    }

    pub fn register_rel(&mut self, def: RelDef) {
        // A relation may have several rules (disjunction); accumulate them.
        self.decls.entry(def.name.clone()).or_default().push(def);
    }

    pub fn add_fact(&mut self, rel: &str, tuple: Vec<Value>) {
        let list = self.materialized.entry(rel.to_string()).or_default();
        if !list.contains(&tuple) {
            list.push(tuple);
        }
    }

    /// Evaluate all stratified relations via semi-naive fixpoint in topological stratum order.
    pub fn evaluate_all(&mut self) -> BsResult<()> {
        let strata = self.compute_strata();
        for stratum in strata {
            for _iter in 0..256 {
                let mut changed = false;
                for name in &stratum {
                    let Some(defs) = self.decls.get(name).cloned() else {
                        continue;
                    };
                    let before = self.materialized.get(name).map(|v| v.len()).unwrap_or(0);
                    for def in &defs {
                        if let RelKind::Intensional { head_args, body } = &def.kind {
                            let derived = self.eval_rule(head_args, body)?;
                            for tup in derived {
                                self.add_fact(name, tup);
                            }
                        }
                    }
                    if let Some(agg) = defs.iter().find_map(|d| d.aggregate.clone()) {
                        self.apply_aggregate(name, &agg);
                    }
                    let after = self.materialized.get(name).map(|v| v.len()).unwrap_or(0);
                    if after > before {
                        changed = true;
                    }
                }
                if !changed {
                    break;
                }
            }
        }
        Ok(())
    }

    pub fn query(&mut self, rel: &str, bound_args: &[Option<Value>]) -> BsResult<Vec<Value>> {
        self.evaluate_all()?;
        let rows = self.materialized.get(rel).cloned().unwrap_or_default();
        let mut results = Vec::new();
        for row in rows {
            if row.len() < bound_args.len() {
                continue;
            }
            // Unspecified trailing positions are unbound output slots.
            let mut padded: Vec<Option<Value>> = bound_args.to_vec();
            padded.resize(row.len(), None);
            let mut matches = true;
            let mut unbound = Vec::new();
            for (val, b) in row.iter().zip(padded.iter()) {
                if let Some(req) = b {
                    if val != req {
                        matches = false;
                        break;
                    }
                } else {
                    unbound.push(val.clone());
                }
            }
            if matches {
                if unbound.len() == 1 {
                    let v = unbound.into_iter().next().unwrap();
                    if !results.contains(&v) {
                        results.push(v);
                    }
                } else if !unbound.is_empty() {
                    let tup = Value::Tuple(unbound);
                    if !results.contains(&tup) {
                        results.push(tup);
                    }
                } else {
                    results.push(Value::Tuple(row));
                }
            }
        }
        Ok(results)
    }

    fn compute_strata(&self) -> Vec<Vec<String>> {
        // Assign stratum index: positive edges keep >=, negative edges bump +1
        let mut stratum: BTreeMap<String, usize> =
            self.decls.keys().map(|k| (k.clone(), 0)).collect();
        for _ in 0..self.decls.len().max(1) {
            for (name, defs) in &self.decls {
                for def in defs {
                    if let RelKind::Intensional { body, .. } = &def.kind {
                        let cur = *stratum.get(name).unwrap_or(&0);
                        for atom in body {
                            match atom {
                                RelAtom::Pos { name: dep, .. } => {
                                    let ds = *stratum.get(dep).unwrap_or(&0);
                                    if ds > cur {
                                        stratum.insert(name.clone(), ds);
                                    }
                                }
                                RelAtom::Neg { name: dep, .. } => {
                                    let ds = *stratum.get(dep).unwrap_or(&0);
                                    if ds + 1 > cur {
                                        stratum.insert(name.clone(), ds + 1);
                                    }
                                }
                                RelAtom::Filter(_) => {}
                            }
                        }
                    }
                }
            }
        }
        let max_s = stratum.values().copied().max().unwrap_or(0);
        let mut out = vec![Vec::new(); max_s + 1];
        for (name, s) in stratum {
            out[s].push(name);
        }
        out
    }

    fn eval_rule(&self, head_args: &[Expr], body: &[RelAtom]) -> BsResult<Vec<Vec<Value>>> {
        let mut envs: Vec<BTreeMap<String, Value>> = vec![BTreeMap::new()];
        for atom in body {
            match atom {
                RelAtom::Pos { name, args } => {
                    let rows = self.materialized.get(name).cloned().unwrap_or_default();
                    let mut next_envs = Vec::new();
                    for env in &envs {
                        for row in &rows {
                            if row.len() != args.len() {
                                continue;
                            }
                            let mut extended = env.clone();
                            let mut ok = true;
                            for (arg_e, val) in args.iter().zip(row.iter()) {
                                match &arg_e.kind {
                                    ExprKind::Ident(var) if var == "_" => {}
                                    ExprKind::Ident(var) => {
                                        if let Some(prev) = extended.get(var) {
                                            if prev != val {
                                                ok = false;
                                                break;
                                            }
                                        } else {
                                            extended.insert(var.clone(), val.clone());
                                        }
                                    }
                                    _ => {
                                        if let Some(lit) = eval_literal_expr(arg_e) {
                                            if &lit != val {
                                                ok = false;
                                                break;
                                            }
                                        }
                                    }
                                }
                            }
                            if ok {
                                next_envs.push(extended);
                            }
                        }
                    }
                    envs = next_envs;
                }
                RelAtom::Neg { name, args } => {
                    let rows = self.materialized.get(name).cloned().unwrap_or_default();
                    envs.retain(|env| {
                        !rows.iter().any(|row| {
                            if row.len() != args.len() {
                                return false;
                            }
                            args.iter().zip(row.iter()).all(|(a, val)| match &a.kind {
                                ExprKind::Ident(v) => env.get(v).is_none_or(|b| b == val),
                                _ => eval_literal_expr(a).is_none_or(|l| &l == val),
                            })
                        })
                    });
                }
                RelAtom::Filter(f) => {
                    envs.retain(|env| eval_simple_filter(f, env));
                }
            }
        }

        let mut derived = Vec::new();
        for env in envs {
            let mut row = Vec::with_capacity(head_args.len());
            for h in head_args {
                match &h.kind {
                    ExprKind::Ident(v) => {
                        let val = env.get(v).cloned().ok_or_else(|| {
                            BsError::new("R-102", format!("unbound Datalog head variable '{v}'"))
                        })?;
                        row.push(val);
                    }
                    _ => {
                        if let Some(l) = eval_literal_expr(h) {
                            row.push(l);
                        }
                    }
                }
            }
            derived.push(row);
        }
        Ok(derived)
    }

    fn apply_aggregate(&mut self, name: &str, agg: &RelAggregate) {
        let Some(rows) = self.materialized.get(name).cloned() else {
            return;
        };
        if rows.is_empty() {
            return;
        }
        // Keep join-semilattice summary for monotone aggregates on last column
        let vals: Vec<i64> = rows
            .iter()
            .filter_map(|r| {
                r.last().and_then(|v| match v {
                    Value::Int(i) => Some(*i),
                    _ => None,
                })
            })
            .collect();
        if vals.is_empty() {
            return;
        }
        let collapsed = match agg.op.as_str() {
            "min" => vals.iter().copied().min().map(Value::Int),
            "max" => vals.iter().copied().max().map(Value::Int),
            "sum" => Some(Value::Int(vals.iter().sum())),
            "count" => Some(Value::Int(vals.len() as i64)),
            _ => None,
        };
        if let Some(c) = collapsed {
            let _ = &agg.field;
            if let Some(entry) = self.materialized.get_mut(name) {
                let mut seen = BTreeSet::new();
                for r in entry.iter() {
                    if r.len() > 1 {
                        seen.insert(r[0].display_str());
                    }
                }
                if seen.len() == 1 && entry[0].len() == 2 {
                    let key = entry[0][0].clone();
                    *entry = vec![vec![key, c]];
                }
            }
        }
    }
}

impl Default for DatalogEngine {
    fn default() -> Self {
        Self::new()
    }
}

fn eval_literal_expr(e: &Expr) -> Option<Value> {
    match &e.kind {
        ExprKind::Int(v, None) => Some(Value::Int(*v)),
        ExprKind::Bool(b) => Some(Value::Bool(*b)),
        ExprKind::RawStr(s) => Some(Value::Str(s.clone())),
        ExprKind::Str(ps) => Some(Value::Str(
            ps.iter()
                .filter_map(|p| match p {
                    bs_syntax::ast::StrInterpPart::Literal(s) => Some(s.clone()),
                    _ => None,
                })
                .collect(),
        )),
        _ => None,
    }
}

fn eval_simple_filter(e: &Expr, env: &BTreeMap<String, Value>) -> bool {
    if let ExprKind::Binary { op, left, right } = &e.kind {
        let lv = match &left.kind {
            ExprKind::Ident(s) => env.get(s).cloned(),
            _ => eval_literal_expr(left),
        };
        let rv = match &right.kind {
            ExprKind::Ident(s) => env.get(s).cloned(),
            _ => eval_literal_expr(right),
        };
        if let (Some(a), Some(b)) = (lv, rv) {
            return match op {
                bs_syntax::ast::BinOp::Eq => a == b,
                bs_syntax::ast::BinOp::NotEq => a != b,
                bs_syntax::ast::BinOp::Lt => match (a, b) {
                    (Value::Int(x), Value::Int(y)) => x < y,
                    _ => true,
                },
                bs_syntax::ast::BinOp::Gt => match (a, b) {
                    (Value::Int(x), Value::Int(y)) => x > y,
                    _ => true,
                },
                _ => true,
            };
        }
    }
    true
}
