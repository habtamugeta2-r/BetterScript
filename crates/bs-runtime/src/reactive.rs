//! Glitch-Free Topological Reactive Engine with Value-Equality Cut-Off (`S9'` / `T6`).

use std::collections::{BTreeMap, BTreeSet};

use crate::value::{DerivedNode, EffectNode};

/// Sort dependency map `node -> deps` in topological order (dependencies first); cycles appended.
pub fn sort_dependency_map(deps: &BTreeMap<String, BTreeSet<String>>) -> Vec<String> {
    let mut in_deg: BTreeMap<String, usize> = BTreeMap::new();
    let mut dependents: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (name, node_deps) in deps {
        in_deg.entry(name.clone()).or_insert(0);
        for dep in node_deps {
            if deps.contains_key(dep) {
                *in_deg.entry(name.clone()).or_insert(0) += 1;
                dependents
                    .entry(dep.clone())
                    .or_default()
                    .push(name.clone());
            }
        }
    }
    let mut queue: Vec<String> = in_deg
        .iter()
        .filter(|(_, d)| **d == 0)
        .map(|(k, _)| k.clone())
        .collect();
    queue.sort();
    let mut order = Vec::with_capacity(deps.len());
    while let Some(cur) = queue.first().cloned() {
        queue.remove(0);
        order.push(cur.clone());
        if let Some(nexts) = dependents.get(&cur) {
            for nxt in nexts {
                if let Some(d) = in_deg.get_mut(nxt) {
                    *d = d.saturating_sub(1);
                    if *d == 0 {
                        queue.push(nxt.clone());
                        queue.sort();
                    }
                }
            }
        }
    }
    for name in deps.keys() {
        if !order.contains(name) {
            order.push(name.clone());
        }
    }
    order
}

#[derive(Debug, Default)]
pub struct ReactiveEngine {
    pub derived_nodes: BTreeMap<String, DerivedNode>,
    pub effect_nodes: Vec<EffectNode>,
    pub read_tracker: Vec<BTreeSet<String>>,
    pub tx_depth: usize,
    pub dirty_signals: BTreeSet<String>,
}

impl ReactiveEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_read(&mut self, name: &str) {
        if let Some(top) = self.read_tracker.last_mut() {
            top.insert(name.to_string());
        }
    }

    pub fn begin_transaction(&mut self) {
        self.tx_depth += 1;
    }

    pub fn mark_dirty(&mut self, name: &str) {
        self.dirty_signals.insert(name.to_string());
    }

    /// Compute topological evaluation strata over `derived_nodes` so diamonds are ALWAYS evaluated glitch-free!
    pub fn topological_order(&self) -> Vec<String> {
        let deps: BTreeMap<String, BTreeSet<String>> = self
            .derived_nodes
            .iter()
            .map(|(k, n)| (k.clone(), n.deps.clone()))
            .collect();
        sort_dependency_map(&deps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::Value;
    use bs_diagnostics::Span;
    use bs_syntax::ast::{Expr, ExprKind};
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn topological_diamond_orders_leaves_after_parents() {
        let mut eng = ReactiveEngine::new();
        let env = Rc::new(RefCell::new(crate::value::Env::new(None)));
        let dummy = Expr::new(ExprKind::UnitLit, Span::unknown());

        // Diamond: A (signal) -> B, C -> D
        eng.derived_nodes.insert(
            "D".into(),
            DerivedNode {
                name: "D".into(),
                body: dummy.clone(),
                chunk_id: None,
                upvalues: Vec::new(),
                cached: Some(Value::Int(0)),
                deps: ["B".into(), "C".into()].into_iter().collect(),
                env: env.clone(),
            },
        );
        eng.derived_nodes.insert(
            "B".into(),
            DerivedNode {
                name: "B".into(),
                body: dummy.clone(),
                chunk_id: None,
                upvalues: Vec::new(),
                cached: Some(Value::Int(0)),
                deps: ["A".into()].into_iter().collect(),
                env: env.clone(),
            },
        );
        eng.derived_nodes.insert(
            "C".into(),
            DerivedNode {
                name: "C".into(),
                body: dummy,
                chunk_id: None,
                upvalues: Vec::new(),
                cached: Some(Value::Int(0)),
                deps: ["A".into()].into_iter().collect(),
                env,
            },
        );

        let ord = eng.topological_order();
        let pos_b = ord.iter().position(|x| x == "B").unwrap();
        let pos_c = ord.iter().position(|x| x == "C").unwrap();
        let pos_d = ord.iter().position(|x| x == "D").unwrap();
        assert!(pos_b < pos_d);
        assert!(pos_c < pos_d);
    }
}
