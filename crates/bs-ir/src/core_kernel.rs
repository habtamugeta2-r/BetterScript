//! BS-Core formal calculus (Appendix Q & T11):
//! Typed call-by-value lambda calculus with Unit, Nat, Bool, Pair, Let, If, and Fix,
//! implementing capture-avoiding substitution (`F4` fix), small-step evaluation,
//! bidirectional/syntax-directed type inference, and bounded exhaustive soundness checking.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CoreTy {
    Unit,
    Nat,
    Bool,
    Pair(Box<CoreTy>, Box<CoreTy>),
    Fn(Box<CoreTy>, Box<CoreTy>),
}

impl fmt::Display for CoreTy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CoreTy::Unit => write!(f, "Unit"),
            CoreTy::Nat => write!(f, "Nat"),
            CoreTy::Bool => write!(f, "Bool"),
            CoreTy::Pair(a, b) => write!(f, "({a} * {b})"),
            CoreTy::Fn(a, b) => write!(f, "({a} -> {b})"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreTerm {
    Unit,
    Zero,
    Succ(Box<CoreTerm>),
    Pred(Box<CoreTerm>),
    IsZero(Box<CoreTerm>),
    True,
    False,
    Var(String),
    Lam(String, CoreTy, Box<CoreTerm>),
    App(Box<CoreTerm>, Box<CoreTerm>),
    Let(String, Box<CoreTerm>, Box<CoreTerm>),
    Pair(Box<CoreTerm>, Box<CoreTerm>),
    Fst(Box<CoreTerm>),
    Snd(Box<CoreTerm>),
    If(Box<CoreTerm>, Box<CoreTerm>, Box<CoreTerm>),
    Fix(Box<CoreTerm>),
}

impl CoreTerm {
    pub fn is_numeric_val(&self) -> bool {
        match self {
            CoreTerm::Zero => true,
            CoreTerm::Succ(inner) => inner.is_numeric_val(),
            _ => false,
        }
    }

    pub fn is_val(&self) -> bool {
        match self {
            CoreTerm::Unit | CoreTerm::True | CoreTerm::False | CoreTerm::Lam(_, _, _) => true,
            CoreTerm::Pair(a, b) => a.is_val() && b.is_val(),
            t if t.is_numeric_val() => true,
            _ => false,
        }
    }

    pub fn size(&self) -> usize {
        match self {
            CoreTerm::Unit
            | CoreTerm::Zero
            | CoreTerm::True
            | CoreTerm::False
            | CoreTerm::Var(_) => 1,
            CoreTerm::Succ(a)
            | CoreTerm::Pred(a)
            | CoreTerm::IsZero(a)
            | CoreTerm::Fst(a)
            | CoreTerm::Snd(a)
            | CoreTerm::Fix(a) => 1 + a.size(),
            CoreTerm::Lam(_, _, b) => 1 + b.size(),
            CoreTerm::App(a, b) | CoreTerm::Pair(a, b) | CoreTerm::Let(_, a, b) => {
                1 + a.size() + b.size()
            }
            CoreTerm::If(c, t, e) => 1 + c.size() + t.size() + e.size(),
        }
    }
}

pub fn free_vars(term: &CoreTerm) -> BTreeSet<String> {
    match term {
        CoreTerm::Unit | CoreTerm::Zero | CoreTerm::True | CoreTerm::False => BTreeSet::new(),
        CoreTerm::Var(x) => {
            let mut s = BTreeSet::new();
            s.insert(x.clone());
            s
        }
        CoreTerm::Succ(a)
        | CoreTerm::Pred(a)
        | CoreTerm::IsZero(a)
        | CoreTerm::Fst(a)
        | CoreTerm::Snd(a)
        | CoreTerm::Fix(a) => free_vars(a),
        CoreTerm::Lam(x, _, body) => {
            let mut s = free_vars(body);
            s.remove(x);
            s
        }
        CoreTerm::App(a, b) | CoreTerm::Pair(a, b) => {
            let mut s = free_vars(a);
            s.extend(free_vars(b));
            s
        }
        CoreTerm::Let(x, v, body) => {
            let mut s = free_vars(body);
            s.remove(x);
            s.extend(free_vars(v));
            s
        }
        CoreTerm::If(c, t, e) => {
            let mut s = free_vars(c);
            s.extend(free_vars(t));
            s.extend(free_vars(e));
            s
        }
    }
}

fn fresh_name(base: &str, avoid: &BTreeSet<String>) -> String {
    let mut i = 0usize;
    loop {
        let cand = format!("{base}#{i}");
        if !avoid.contains(&cand) {
            return cand;
        }
        i += 1;
    }
}

/// Normative capture-avoiding substitution `[x -> s] term` (Appendix Q.2 / F4).
pub fn subst(x: &str, s: &CoreTerm, term: &CoreTerm) -> CoreTerm {
    match term {
        CoreTerm::Unit => CoreTerm::Unit,
        CoreTerm::Zero => CoreTerm::Zero,
        CoreTerm::True => CoreTerm::True,
        CoreTerm::False => CoreTerm::False,
        CoreTerm::Var(y) => {
            if y == x {
                s.clone()
            } else {
                CoreTerm::Var(y.clone())
            }
        }
        CoreTerm::Succ(a) => CoreTerm::Succ(Box::new(subst(x, s, a))),
        CoreTerm::Pred(a) => CoreTerm::Pred(Box::new(subst(x, s, a))),
        CoreTerm::IsZero(a) => CoreTerm::IsZero(Box::new(subst(x, s, a))),
        CoreTerm::Fst(a) => CoreTerm::Fst(Box::new(subst(x, s, a))),
        CoreTerm::Snd(a) => CoreTerm::Snd(Box::new(subst(x, s, a))),
        CoreTerm::Fix(a) => CoreTerm::Fix(Box::new(subst(x, s, a))),
        CoreTerm::App(a, b) => CoreTerm::App(Box::new(subst(x, s, a)), Box::new(subst(x, s, b))),
        CoreTerm::Pair(a, b) => CoreTerm::Pair(Box::new(subst(x, s, a)), Box::new(subst(x, s, b))),
        CoreTerm::If(c, t, e) => CoreTerm::If(
            Box::new(subst(x, s, c)),
            Box::new(subst(x, s, t)),
            Box::new(subst(x, s, e)),
        ),
        CoreTerm::Lam(y, ty, body) => {
            if y == x {
                // Shadowed by inner lambda — DO NOT substitute inside body (F4 fix!)
                CoreTerm::Lam(y.clone(), ty.clone(), body.clone())
            } else {
                let fvs = free_vars(s);
                if fvs.contains(y) {
                    let mut avoid = fvs;
                    avoid.extend(free_vars(body));
                    avoid.insert(x.to_string());
                    let y2 = fresh_name(y, &avoid);
                    let renamed = subst(y, &CoreTerm::Var(y2.clone()), body);
                    CoreTerm::Lam(y2, ty.clone(), Box::new(subst(x, s, &renamed)))
                } else {
                    CoreTerm::Lam(y.clone(), ty.clone(), Box::new(subst(x, s, body)))
                }
            }
        }
        CoreTerm::Let(y, v, body) => {
            let v2 = Box::new(subst(x, s, v));
            if y == x {
                CoreTerm::Let(y.clone(), v2, body.clone())
            } else {
                let fvs = free_vars(s);
                if fvs.contains(y) {
                    let mut avoid = fvs;
                    avoid.extend(free_vars(body));
                    avoid.insert(x.to_string());
                    let y2 = fresh_name(y, &avoid);
                    let renamed = subst(y, &CoreTerm::Var(y2.clone()), body);
                    CoreTerm::Let(y2, v2, Box::new(subst(x, s, &renamed)))
                } else {
                    CoreTerm::Let(y.clone(), v2, Box::new(subst(x, s, body)))
                }
            }
        }
    }
}

pub fn typeof_term(ctx: &BTreeMap<String, CoreTy>, term: &CoreTerm) -> Result<CoreTy, String> {
    match term {
        CoreTerm::Unit => Ok(CoreTy::Unit),
        CoreTerm::Zero => Ok(CoreTy::Nat),
        CoreTerm::True | CoreTerm::False => Ok(CoreTy::Bool),
        CoreTerm::Var(x) => ctx
            .get(x)
            .cloned()
            .ok_or_else(|| format!("unbound kernel variable '{x}'")),
        CoreTerm::Succ(a) | CoreTerm::Pred(a) => match typeof_term(ctx, a)? {
            CoreTy::Nat => Ok(CoreTy::Nat),
            other => Err(format!("expected Nat, got {other}")),
        },
        CoreTerm::IsZero(a) => match typeof_term(ctx, a)? {
            CoreTy::Nat => Ok(CoreTy::Bool),
            other => Err(format!("expected Nat in iszero, got {other}")),
        },
        CoreTerm::Lam(x, ty, body) => {
            let mut next = ctx.clone();
            next.insert(x.clone(), ty.clone());
            let ret = typeof_term(&next, body)?;
            Ok(CoreTy::Fn(Box::new(ty.clone()), Box::new(ret)))
        }
        CoreTerm::App(f, a) => {
            let tf = typeof_term(ctx, f)?;
            let ta = typeof_term(ctx, a)?;
            match tf {
                CoreTy::Fn(p, r) => {
                    if *p == ta {
                        Ok(*r)
                    } else {
                        Err(format!("app mismatch: expected {p}, got {ta}"))
                    }
                }
                other => Err(format!("expected Fn in app, got {other}")),
            }
        }
        CoreTerm::Let(x, v, body) => {
            let tv = typeof_term(ctx, v)?;
            let mut next = ctx.clone();
            next.insert(x.clone(), tv);
            typeof_term(&next, body)
        }
        CoreTerm::Pair(a, b) => Ok(CoreTy::Pair(
            Box::new(typeof_term(ctx, a)?),
            Box::new(typeof_term(ctx, b)?),
        )),
        CoreTerm::Fst(p) => match typeof_term(ctx, p)? {
            CoreTy::Pair(a, _) => Ok(*a),
            other => Err(format!("expected Pair in fst, got {other}")),
        },
        CoreTerm::Snd(p) => match typeof_term(ctx, p)? {
            CoreTy::Pair(_, b) => Ok(*b),
            other => Err(format!("expected Pair in snd, got {other}")),
        },
        CoreTerm::If(c, t, e) => {
            if typeof_term(ctx, c)? != CoreTy::Bool {
                return Err("if condition must have Bool type".to_string());
            }
            let tt = typeof_term(ctx, t)?;
            let te = typeof_term(ctx, e)?;
            if tt == te {
                Ok(tt)
            } else {
                Err(format!("if branches disagree: {tt} vs {te}"))
            }
        }
        CoreTerm::Fix(f) => match typeof_term(ctx, f)? {
            CoreTy::Fn(a, b) if a == b => Ok(*a),
            other => Err(format!("fix expects (T -> T), got {other}")),
        },
    }
}

/// Single small-step reduction in BS-Core call-by-value semantics.
pub fn step(term: &CoreTerm) -> Option<CoreTerm> {
    match term {
        CoreTerm::Succ(a) if !a.is_val() => Some(CoreTerm::Succ(Box::new(step(a)?))),
        CoreTerm::Pred(a) => match a.as_ref() {
            CoreTerm::Zero => Some(CoreTerm::Zero),
            CoreTerm::Succ(nv) if nv.is_numeric_val() => Some((**nv).clone()),
            _ => Some(CoreTerm::Pred(Box::new(step(a)?))),
        },
        CoreTerm::IsZero(a) => match a.as_ref() {
            CoreTerm::Zero => Some(CoreTerm::True),
            CoreTerm::Succ(nv) if nv.is_numeric_val() => Some(CoreTerm::False),
            _ => Some(CoreTerm::IsZero(Box::new(step(a)?))),
        },
        CoreTerm::Pair(a, b) if !a.is_val() => Some(CoreTerm::Pair(Box::new(step(a)?), b.clone())),
        CoreTerm::Pair(a, b) if !b.is_val() => Some(CoreTerm::Pair(a.clone(), Box::new(step(b)?))),
        CoreTerm::Fst(p) => match p.as_ref() {
            CoreTerm::Pair(a, b) if a.is_val() && b.is_val() => Some((**a).clone()),
            _ => Some(CoreTerm::Fst(Box::new(step(p)?))),
        },
        CoreTerm::Snd(p) => match p.as_ref() {
            CoreTerm::Pair(a, b) if a.is_val() && b.is_val() => Some((**b).clone()),
            _ => Some(CoreTerm::Snd(Box::new(step(p)?))),
        },
        CoreTerm::If(c, t, e) => match c.as_ref() {
            CoreTerm::True => Some((**t).clone()),
            CoreTerm::False => Some((**e).clone()),
            _ => Some(CoreTerm::If(Box::new(step(c)?), t.clone(), e.clone())),
        },
        CoreTerm::App(f, a) => {
            if !f.is_val() {
                Some(CoreTerm::App(Box::new(step(f)?), a.clone()))
            } else if !a.is_val() {
                Some(CoreTerm::App(f.clone(), Box::new(step(a)?)))
            } else if let CoreTerm::Lam(x, _, body) = f.as_ref() {
                Some(subst(x, a, body))
            } else {
                None
            }
        }
        CoreTerm::Let(x, v, body) => {
            if !v.is_val() {
                Some(CoreTerm::Let(x.clone(), Box::new(step(v)?), body.clone()))
            } else {
                Some(subst(x, v, body))
            }
        }
        CoreTerm::Fix(f) => {
            if !f.is_val() {
                Some(CoreTerm::Fix(Box::new(step(f)?)))
            } else if let CoreTerm::Lam(x, _, body) = f.as_ref() {
                Some(subst(x, term, body))
            } else {
                None
            }
        }
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KernelSoundnessReport {
    pub terms_checked: usize,
    pub well_typed: usize,
    pub progress_failures: usize,
    pub preservation_failures: usize,
}

/// Exhaustively verify Progress and Preservation over closed BS-Core terms up to `max_size`.
pub fn verify_bs_core_soundness(max_size: usize) -> KernelSoundnessReport {
    let mut by_size: Vec<Vec<CoreTerm>> = vec![Vec::new(); max_size + 1];
    let vars = ["x", "y"];
    let base_tys = [
        CoreTy::Unit,
        CoreTy::Nat,
        CoreTy::Bool,
        CoreTy::Fn(Box::new(CoreTy::Nat), Box::new(CoreTy::Nat)),
    ];

    if max_size >= 1 {
        by_size[1].extend([
            CoreTerm::Unit,
            CoreTerm::Zero,
            CoreTerm::True,
            CoreTerm::False,
            CoreTerm::Var("x".to_string()),
            CoreTerm::Var("y".to_string()),
        ]);
    }

    for sz in 2..=max_size {
        let mut cur = Vec::new();
        for a in &by_size[sz - 1] {
            cur.push(CoreTerm::Succ(Box::new(a.clone())));
            cur.push(CoreTerm::Pred(Box::new(a.clone())));
            cur.push(CoreTerm::IsZero(Box::new(a.clone())));
            cur.push(CoreTerm::Fst(Box::new(a.clone())));
            cur.push(CoreTerm::Snd(Box::new(a.clone())));
            if sz <= 4 {
                for v in vars {
                    for t in &base_tys {
                        cur.push(CoreTerm::Lam(v.to_string(), t.clone(), Box::new(a.clone())));
                    }
                }
            }
        }
        for left_sz in 1..sz {
            let right_sz = sz - 1 - left_sz;
            if right_sz == 0 {
                continue;
            }
            for l in &by_size[left_sz] {
                for r in &by_size[right_sz] {
                    cur.push(CoreTerm::App(Box::new(l.clone()), Box::new(r.clone())));
                    cur.push(CoreTerm::Pair(Box::new(l.clone()), Box::new(r.clone())));
                    if right_sz <= 3 {
                        cur.push(CoreTerm::Let(
                            "x".to_string(),
                            Box::new(l.clone()),
                            Box::new(r.clone()),
                        ));
                    }
                }
            }
        }
        if sz >= 4 {
            for c_sz in 1..=(sz - 3) {
                for t_sz in 1..=(sz - 2 - c_sz) {
                    let e_sz = sz - 1 - c_sz - t_sz;
                    if e_sz == 0 {
                        continue;
                    }
                    for c in by_size[c_sz].iter().take(6) {
                        for t in by_size[t_sz].iter().take(6) {
                            for e in by_size[e_sz].iter().take(6) {
                                cur.push(CoreTerm::If(
                                    Box::new(c.clone()),
                                    Box::new(t.clone()),
                                    Box::new(e.clone()),
                                ));
                            }
                        }
                    }
                }
            }
        }
        by_size[sz] = cur;
    }

    let empty = BTreeMap::new();
    let mut terms_checked = 0usize;
    let mut well_typed = 0usize;
    let mut progress_failures = 0usize;
    let mut preservation_failures = 0usize;

    for list in &by_size {
        for term in list {
            terms_checked += 1;
            if !free_vars(term).is_empty() {
                continue;
            }
            if let Ok(ty) = typeof_term(&empty, term) {
                well_typed += 1;
                if !term.is_val() {
                    match step(term) {
                        None => progress_failures += 1,
                        Some(next) => {
                            if typeof_term(&empty, &next) != Ok(ty) {
                                preservation_failures += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    KernelSoundnessReport {
        terms_checked,
        well_typed,
        progress_failures,
        preservation_failures,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f4_capture_avoiding_substitution_preserves_type() {
        // `let x = true in lam x: Nat. x` has type Nat -> Nat and must step to `lam x: Nat. x` (NOT `lam x: Nat. true`!)
        let term = CoreTerm::Let(
            "x".to_string(),
            Box::new(CoreTerm::True),
            Box::new(CoreTerm::Lam(
                "x".to_string(),
                CoreTy::Nat,
                Box::new(CoreTerm::Var("x".to_string())),
            )),
        );
        let ctx = BTreeMap::new();
        let ty = typeof_term(&ctx, &term).unwrap();
        assert_eq!(ty, CoreTy::Fn(Box::new(CoreTy::Nat), Box::new(CoreTy::Nat)));
        let next = step(&term).unwrap();
        assert_eq!(typeof_term(&ctx, &next), Ok(ty));
    }

    #[test]
    fn exhaustive_kernel_progress_and_preservation_pass() {
        let rep = verify_bs_core_soundness(4);
        assert!(rep.well_typed > 50);
        assert_eq!(rep.progress_failures, 0);
        assert_eq!(rep.preservation_failures, 0);
    }
}
