use crate::ast::*;
use crate::datalog::DatalogEngine;
use crate::diagnostic::{BsError, BsResult, Span};
use crate::parser::Parser;
use crate::stdlib::{install_prelude, load_std_module};
use crate::units::{parse_unit_with_registry, Unit, UnitRegistry};
use crate::value::{AuditRecord, DerivedNode, EffectNode, Env, RevocationSet, StoreData, Value};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

#[derive(Debug)]
enum Control {
    Val(Value),
    Return(Value),
    Break(Option<String>),
    Continue,
    TryFail(Value),
}

#[derive(Debug, Clone)]
pub struct TestReport {
    pub name: String,
    pub passed: bool,
    pub error: Option<String>,
}

fn exported_module_names(prog: &Program) -> HashSet<String> {
    let mut names = HashSet::new();
    for item in &prog.items {
        if !item.exported {
            continue;
        }
        let name = match &item.kind {
            ItemKind::Fn(f) => Some(f.name.as_str()),
            ItemKind::Struct { name, .. }
            | ItemKind::Enum { name, .. }
            | ItemKind::Trait { name, .. }
            | ItemKind::UnitDecl { name, .. }
            | ItemKind::TypeAlias { name, .. }
            | ItemKind::Impl { target: name, .. } => Some(name.as_str()),
            ItemKind::Const { name, .. }
            | ItemKind::Let { name, .. }
            | ItemKind::State { name, .. }
            | ItemKind::Store { name, .. }
            | ItemKind::Derived { name, .. }
            | ItemKind::Lens { name, .. } => Some(name.as_str()),
            ItemKind::Validator { fn_name, .. } => Some(fn_name.as_str()),
            ItemKind::RelDecl(r) => Some(r.name.as_str()),
            ItemKind::SessionDecl(r) => Some(r.name.as_str()),
            ItemKind::ServiceDecl(r) => Some(r.name.as_str()),
            ItemKind::ProductDecl(r) => Some(r.name.as_str()),
            ItemKind::CatalogueDecl(r) => Some(r.name.as_str()),
            ItemKind::CapabilityDecl(r) => Some(r.name.as_str()),
            ItemKind::Component(r) => Some(r.name.as_str()),
            ItemKind::Behavior(r) => Some(r.name.as_str()),
            ItemKind::Mixin(r) => Some(r.name.as_str()),
            ItemKind::ViewDecl(r) => Some(r.name.as_str()),
            ItemKind::TokensDecl(r) => Some(r.name.as_str()),
            ItemKind::Stmt(Stmt::Let { name, .. } | Stmt::State { name, .. }) => {
                Some(name.as_str())
            }
            ItemKind::Stmt(_) => None,
            ItemKind::MigrateDecl(_) | ItemKind::Test { .. } | ItemKind::Property { .. } => None,
            ItemKind::Effect { .. } => None,
        };
        if let Some(name) = name {
            names.insert(name.to_string());
        }
    }
    names
}

pub struct Runtime {
    pub global: Rc<RefCell<Env>>,
    pub units: UnitRegistry,
    pub structs: HashMap<String, Vec<FieldDecl>>,
    /// Declared typestate names per struct, from `@state(Draft, Review, Published)`.
    pub struct_states: HashMap<String, Vec<String>>,
    pub enums: HashMap<String, Vec<VariantDecl>>,
    pub methods: HashMap<(String, String), Value>,
    pub refinements: HashMap<String, Expr>,
    pub deriveds: HashMap<String, DerivedNode>,
    pub effects: Vec<EffectNode>,
    pub datalog: DatalogEngine,
    pub cap_stack: Vec<HashSet<String>>,
    pub handlers: HashMap<String, Vec<Value>>,
    pub revocations: RevocationSet,
    pub cap_parents: HashMap<u64, u64>,
    pub next_id: u64,
    pub audit_log: Vec<AuditRecord>,
    pub tx_depth: usize,
    pub dirty_states: HashSet<String>,
    pub read_tracker: Option<HashSet<String>>,
    pub active_deriveds: HashSet<String>,
    pub script_dir: PathBuf,
    pub script_args: Vec<String>,
    pub loaded_modules: HashMap<PathBuf, Value>,
    pub loading_modules: HashSet<PathBuf>,
    pub tests: Vec<(String, Block, Rc<RefCell<Env>>)>,
    pub capture_output: Option<String>,
}

impl Runtime {
    pub fn new(script_dir: PathBuf) -> Self {
        let global = Rc::new(RefCell::new(Env::new()));
        install_prelude(&global);
        let mut default_caps = HashSet::new();
        for c in [
            "Console", "Fs", "Files", "Env", "Process", "Clock", "Random", "Net", "Storage",
            "Identity", "Audit", "Gpu", "Npu", "Deploy",
        ] {
            default_caps.insert(c.to_string());
        }
        Self {
            global,
            units: UnitRegistry::default(),
            structs: HashMap::new(),
            struct_states: HashMap::new(),
            enums: HashMap::new(),
            methods: HashMap::new(),
            refinements: HashMap::new(),
            deriveds: HashMap::new(),
            effects: Vec::new(),
            datalog: DatalogEngine::default(),
            cap_stack: vec![default_caps],
            handlers: HashMap::new(),
            revocations: RevocationSet::default(),
            cap_parents: HashMap::new(),
            next_id: 1,
            audit_log: Vec::new(),
            tx_depth: 0,
            dirty_states: HashSet::new(),
            read_tracker: None,
            active_deriveds: HashSet::new(),
            script_dir,
            script_args: Vec::new(),
            loaded_modules: HashMap::new(),
            loading_modules: HashSet::new(),
            tests: Vec::new(),
            capture_output: None,
        }
    }

    pub fn next_cap_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn is_cap_revoked(&self, id: u64) -> bool {
        let mut cur = Some(id);
        while let Some(cid) = cur {
            if self.revocations.revoked_ids.contains(&cid) {
                return true;
            }
            cur = self.cap_parents.get(&cid).copied();
        }
        false
    }

    pub fn set_sandbox_caps(&mut self, caps: HashSet<String>) {
        self.cap_stack.clear();
        self.cap_stack.push(caps);
    }

    pub fn emit_stdout(&mut self, s: &str, newline: bool) {
        if let Some(buf) = &mut self.capture_output {
            buf.push_str(s);
            if newline {
                buf.push('\n');
            }
        } else if newline {
            println!("{}", s);
        } else {
            use std::io::Write;
            print!("{}", s);
            let _ = std::io::stdout().flush();
        }
    }

    fn current_caps(&self) -> &HashSet<String> {
        self.cap_stack.last().expect("cap_stack non-empty")
    }

    fn require_cap(&self, cap: &str, span: Option<Span>) -> BsResult<()> {
        if self.handlers.get(cap).is_some_and(|v| !v.is_empty()) {
            return Ok(());
        }
        if self.current_caps().contains(cap) {
            return Ok(());
        }
        let mut err = BsError::new(
            "E-401",
            format!(
                "capability '{}' is required here but not granted in 'uses {{ ... }}'",
                cap
            ),
        );
        if let Some(s) = span {
            err = err.with_span(s);
        }
        Err(err)
    }

    pub fn eval_program(&mut self, prog: &Program, run_main: bool) -> BsResult<Value> {
        let env = self.global.clone();
        self.eval_program_in(prog, &env, run_main)
    }

    pub fn eval_program_in(
        &mut self,
        prog: &Program,
        env: &Rc<RefCell<Env>>,
        run_main: bool,
    ) -> BsResult<Value> {
        for imp in &prog.imports {
            self.load_import(imp, env)?;
        }

        let mut last = Value::UnitLit;
        for item in &prog.items {
            match &item.kind {
                ItemKind::UnitDecl {
                    name,
                    factor,
                    base_unit,
                    ..
                } => {
                    let base = base_unit.as_deref().unwrap_or("m");
                    if let Ok(mut u) = parse_unit_with_registry(base, Some(&self.units)) {
                        if let Some(fexpr) = factor {
                            if let Ok(fv) = self.eval_expr_val(fexpr, env) {
                                if let Ok(s) = fv.as_f64() {
                                    u.scale *= s;
                                }
                            }
                        }
                        u.label = name.clone();
                        self.units.register(name.clone(), u)?;
                    }
                }
                ItemKind::Const { name, value, .. } => {
                    self.cap_stack.push(HashSet::new());
                    let res = self.eval_expr(value, env);
                    self.cap_stack.pop();
                    let val = match res? {
                        Control::Val(v) => v,
                        Control::TryFail(_) => {
                            return Err(BsError::new(
                                "R-602",
                                "error propagation '?' is forbidden in 'const' initializers",
                            )
                            .with_span(item.span))
                        }
                        _ => Value::UnitLit,
                    };
                    env.borrow_mut().define(name.clone(), val, false, false);
                }
                ItemKind::Let {
                    mutable,
                    name,
                    value,
                    ..
                } => {
                    let val = self.eval_expr_val(value, env)?;
                    env.borrow_mut().define(name.clone(), val, *mutable, false);
                }
                ItemKind::State { name, value, .. } => {
                    let val = self.eval_expr_val(value, env)?;
                    env.borrow_mut().define(name.clone(), val, true, true);
                }
                ItemKind::Store {
                    name,
                    value,
                    invariant,
                    cascade,
                    ..
                } => {
                    let mut hist_limit = 500usize;
                    for a in &item.attrs {
                        if a.name == "history" {
                            for arg in &a.args {
                                if arg.key.as_deref() == Some("limit") {
                                    if let Ok(Value::Int(n)) = self.eval_expr_val(&arg.value, env) {
                                        hist_limit = n.max(0) as usize;
                                    }
                                }
                            }
                        }
                    }
                    let mut store = StoreData::new(hist_limit);
                    store.invariant = invariant.clone();
                    store.cascade = cascade.clone();
                    let init = self.eval_expr_val(value, env)?;
                    if let Value::List(l) = init {
                        for (idx, row) in l.borrow().iter().enumerate() {
                            let key = if let Value::Struct { fields, .. } = row {
                                fields
                                    .borrow()
                                    .get("id")
                                    .cloned()
                                    .unwrap_or(Value::Int(idx as i64))
                            } else {
                                Value::Int(idx as i64)
                            };
                            store.rows.push((key, row.clone()));
                        }
                    }
                    env.borrow_mut().define(
                        name.clone(),
                        Value::Store(Rc::new(RefCell::new(store))),
                        true,
                        true,
                    );
                }
                ItemKind::Derived { name, body, .. } => {
                    self.register_derived(name.clone(), body.clone(), env.clone())?;
                }
                ItemKind::Lens { name, body, .. } => {
                    let val = self.eval_expr_val(body, env)?;
                    env.borrow_mut().define(name.clone(), val, true, false);
                }
                ItemKind::Effect {
                    deps,
                    when_cond,
                    body,
                } => {
                    self.effects.push(EffectNode {
                        deps: deps.clone(),
                        when_cond: when_cond.clone(),
                        body: body.clone(),
                        env: env.clone(),
                    });
                }
                ItemKind::TypeAlias {
                    name,
                    where_pred: Some(pred),
                    ..
                } => {
                    self.refinements.insert(name.clone(), pred.clone());
                    let pred_c = pred.clone();
                    let tname = name.clone();
                    let mut tmod = HashMap::new();
                    tmod.insert(
                        "validate".into(),
                        Value::NativeFn {
                            name: format!("{}.validate", tname),
                            required_caps: Vec::new(),
                            func: Rc::new(move |args, rt| {
                                let cand = args.into_iter().next().unwrap_or(Value::UnitLit);
                                let child = Env::child(rt.global.clone());
                                child.borrow_mut().define(
                                    "self".into(),
                                    cand.clone(),
                                    false,
                                    false,
                                );
                                let ok = rt.eval_expr_val(&pred_c, &child)?.is_truthy()?;
                                if ok {
                                    Ok(Value::Result(Ok(Box::new(cand))))
                                } else {
                                    Ok(Value::Result(Err(Box::new(Value::Str(format!(
                                        "ValidationError: value {} failed refinement '{}'",
                                        cand.display_repr(),
                                        tname
                                    ))))))
                                }
                            }),
                        },
                    );
                    env.borrow_mut().define(
                        name.clone(),
                        Value::Module(Rc::new(tmod)),
                        false,
                        false,
                    );
                }
                ItemKind::TypeAlias { .. } | ItemKind::Trait { .. } | ItemKind::MigrateDecl(_) => {}
                ItemKind::Validator {
                    type_name,
                    fn_name,
                    params,
                    cost_bound,
                    body,
                } => {
                    let ps = params.clone();
                    let b = body.clone();
                    let cost_bound = cost_bound.clone();
                    let key = format!("{}.{}", type_name, fn_name);
                    let vfn = Value::NativeFn {
                        name: key.clone(),
                        required_caps: Vec::new(),
                        func: Rc::new(move |args, rt| {
                            let cenv = Env::child(rt.global.clone());
                            for (p, a) in ps.iter().zip(args.iter()) {
                                cenv.borrow_mut()
                                    .define(p.name.clone(), a.clone(), false, false);
                            }
                            if let Some(cost_expr) = &cost_bound {
                                let allowed = rt.eval_expr_val(cost_expr, &cenv)?
                                    .as_f64()
                                    .map_err(|_| BsError::new(
                                        "K-503",
                                        "BudgetExceeded: validator cost bound did not evaluate to a number",
                                    ))?;
                                if !allowed.is_finite() || allowed < 0.0 {
                                    return Err(BsError::new(
                                        "K-503",
                                        "BudgetExceeded: validator cost bound must be a finite, non-negative number",
                                    ));
                                }
                                let input_cost: f64 = args
                                    .iter()
                                    .map(|arg| match arg {
                                        Value::Str(s) => s.len() as f64,
                                        Value::List(l) => l.borrow().len() as f64,
                                        Value::Map(m) => m.borrow().len() as f64,
                                        _ => 1.0,
                                    })
                                    .sum();
                                if input_cost > allowed {
                                    return Err(BsError::new(
                                        "K-503",
                                        format!("BudgetExceeded: validator input cost {} exceeded cost bound {}", input_cost as usize, allowed as usize),
                                    ));
                                }
                            }
                            match rt.eval_block(&b, &cenv)? {
                                Control::Val(v) | Control::Return(v) => Ok(v),
                                _ => Ok(Value::Bool(false)),
                            }
                        }),
                    };
                    self.methods
                        .insert((type_name.clone(), fn_name.clone()), vfn);
                }
                ItemKind::Struct { name, fields, state_transitions, .. } => {
                    self.structs.insert(name.clone(), fields.clone());
                    self.struct_states.insert(name.clone(), state_transitions.clone());
                }
                ItemKind::Enum { name, variants, .. } => {
                    self.enums.insert(name.clone(), variants.clone());
                    let mut mod_map = HashMap::new();
                    for v in variants {
                        let enum_name = name.clone();
                        let var_name = v.name.clone();
                        if v.fields.is_empty() {
                            mod_map.insert(
                                var_name.clone(),
                                Value::Enum {
                                    enum_name: Some(enum_name),
                                    variant: var_name,
                                    fields: Vec::new(),
                                },
                            );
                        } else {
                            mod_map.insert(
                                var_name.clone(),
                                Value::NativeFn {
                                    name: format!("{}.{}", enum_name, var_name),
                                    required_caps: Vec::new(),
                                    func: Rc::new(move |args, _| {
                                        Ok(Value::Enum {
                                            enum_name: Some(enum_name.clone()),
                                            variant: var_name.clone(),
                                            fields: args,
                                        })
                                    }),
                                },
                            );
                        }
                    }
                    env.borrow_mut().define(
                        name.clone(),
                        Value::Module(Rc::new(mod_map)),
                        false,
                        false,
                    );
                }
                ItemKind::Impl {
                    target, methods, ..
                } => {
                    for m in methods {
                        let is_diff = m.attrs.iter().any(|a| a.name == "diff");
                        let val = Value::Closure {
                            params: m.params.clone(),
                            body: m.body.clone(),
                            uses: m.uses.clone(),
                            is_diff,
                            env: env.clone(),
                        };
                        self.methods.insert((target.clone(), m.name.clone()), val);
                    }
                }
                ItemKind::Fn(f) => {
                    let is_diff = f.attrs.iter().any(|a| a.name == "diff");
                    let val = Value::Closure {
                        params: f.params.clone(),
                        body: f.body.clone(),
                        uses: f.uses.clone(),
                        is_diff,
                        env: env.clone(),
                    };
                    env.borrow_mut().define(f.name.clone(), val, false, false);
                }
                ItemKind::RelDecl(r) => {
                    let rname = r.name.clone();
                    self.datalog.add_rule(r.clone());
                    let fact_fn = Value::NativeFn {
                        name: format!("{}.assert", rname),
                        required_caps: Vec::new(),
                        func: Rc::new(move |args, rt| {
                            rt.datalog.add_fact(rname.clone(), args);
                            Ok(Value::UnitLit)
                        }),
                    };
                    let mut m = HashMap::new();
                    m.insert("assert".into(), fact_fn);
                    let rname2 = r.name.clone();
                    m.insert(
                        "query".into(),
                        Value::NativeFn {
                            name: format!("{}.query", rname2),
                            required_caps: Vec::new(),
                            func: Rc::new(move |args, rt| {
                                let rows = rt.datalog.query_predicate(&rname2, args.first())?;
                                Ok(Value::List(Rc::new(RefCell::new(rows))))
                            }),
                        },
                    );
                    env.borrow_mut().define(
                        r.name.clone(),
                        Value::Module(Rc::new(m)),
                        false,
                        false,
                    );
                }
                ItemKind::CatalogueDecl(cat) => {
                    let mut cmod = HashMap::new();
                    for msg in &cat.messages {
                        let m = msg.clone();
                        let cenv = env.clone();
                        cmod.insert(
                            msg.name.clone(),
                            Value::NativeFn {
                                name: format!("{}.{}", cat.name, msg.name),
                                required_caps: Vec::new(),
                                func: Rc::new(move |args, rt| {
                                    let count = args.first().and_then(|v| match v {
                                        Value::Int(i) => Some(*i),
                                        _ => None,
                                    });
                                    let cat_key = match count {
                                        Some(0) => "zero",
                                        Some(1) => "one",
                                        Some(2) => "two",
                                        _ => "other",
                                    };
                                    let arm = m
                                        .arms
                                        .iter()
                                        .find(|(k, _)| k == cat_key)
                                        .or_else(|| m.arms.iter().find(|(k, _)| k == "other"));
                                    let Some((_, expr)) = arm else {
                                        return Err(BsError::new(
                                            "G-210",
                                            format!("missing plural arm '{}'", cat_key),
                                        ));
                                    };
                                    let local = Env::child(cenv.clone());
                                    for (p, a) in m.params.iter().zip(args.into_iter()) {
                                        local.borrow_mut().define(p.name.clone(), a, false, false);
                                    }
                                    rt.eval_expr_val(expr, &local)
                                }),
                            },
                        );
                    }
                    env.borrow_mut().define(
                        cat.name.clone(),
                        Value::Module(Rc::new(cmod)),
                        false,
                        false,
                    );
                }
                ItemKind::SessionDecl(sess) => {
                    let mut smod = HashMap::new();
                    let roles: Vec<Value> = sess
                        .participants
                        .iter()
                        .map(|(r, _)| Value::Str(r.clone()))
                        .collect();
                    smod.insert("roles".into(), Value::List(Rc::new(RefCell::new(roles))));
                    env.borrow_mut().define(
                        sess.name.clone(),
                        Value::Module(Rc::new(smod)),
                        false,
                        false,
                    );
                }
                ItemKind::TokensDecl(toks) => {
                    let mut tmod = HashMap::new();
                    for (gname, entries) in &toks.groups {
                        let mut gmap = HashMap::new();
                        for (k, e) in entries {
                            if let Ok(v) = self.eval_expr_val(e, env) {
                                gmap.insert(k.clone(), v);
                            }
                        }
                        tmod.insert(gname.clone(), Value::Module(Rc::new(gmap)));
                    }
                    env.borrow_mut().define(
                        toks.name.clone(),
                        Value::Module(Rc::new(tmod)),
                        false,
                        false,
                    );
                }
                ItemKind::Component(_)
                | ItemKind::Behavior(_)
                | ItemKind::Mixin(_)
                | ItemKind::ViewDecl(_)
                | ItemKind::ServiceDecl(_)
                | ItemKind::ProductDecl(_)
                | ItemKind::CapabilityDecl(_) => {}
                ItemKind::Test { name, body } | ItemKind::Property { name, body } => {
                    self.tests.push((name.clone(), body.clone(), env.clone()));
                }
                ItemKind::Stmt(stmt) => match self.eval_stmt(stmt, env)? {
                    Control::Val(v) => last = v,
                    Control::Return(v) | Control::TryFail(v) => return Ok(v),
                    Control::Break(_) | Control::Continue => {
                        return Err(BsError::new("R-103", "'break' or 'continue' outside loop")
                            .with_span(item.span))
                    }
                },
            }
        }

        if run_main {
            let main_fn = env.borrow().get("main").map(|b| b.value);
            if let Some(f @ Value::Closure { .. }) = main_fn {
                last = self.call_value(f, Vec::new(), Span::new(1, 1))?;
            }
        }

        Ok(last)
    }

    pub fn run_tests(&mut self, prog: &Program) -> BsResult<Vec<TestReport>> {
        let env = self.global.clone();
        self.eval_program_in(prog, &env, false)?;
        let tests = std::mem::take(&mut self.tests);
        let mut reports = Vec::new();
        for (name, body, tenv) in tests {
            let child = Env::child(tenv);
            let res = self.eval_block(&body, &child);
            match res {
                Ok(_) => reports.push(TestReport {
                    name,
                    passed: true,
                    error: None,
                }),
                Err(e) => reports.push(TestReport {
                    name,
                    passed: false,
                    error: Some(e.message),
                }),
            }
        }
        Ok(reports)
    }

    fn load_import(&mut self, imp: &ImportDecl, env: &Rc<RefCell<Env>>) -> BsResult<()> {
        let module_val = if imp.from.starts_with("std/") {
            load_std_module(&imp.from).ok_or_else(|| {
                BsError::new(
                    "N-201",
                    format!("unknown standard library module '{}'", imp.from),
                )
                .with_span(imp.span)
            })?
        } else {
            let rel = if imp.from.ends_with(".bs") || imp.from.ends_with(".bst") {
                imp.from.clone()
            } else {
                format!("{}.bs", imp.from)
            };
            let full = self.script_dir.join(&rel);
            let canon = std::fs::canonicalize(&full).map_err(|e| {
                BsError::new(
                    "N-201",
                    format!("cannot resolve module '{}': {}", imp.from, e),
                )
                .with_span(imp.span)
            })?;
            if let Some(cached) = self.loaded_modules.get(&canon) {
                cached.clone()
            } else if self.loading_modules.contains(&canon) {
                return Err(BsError::new(
                    "N-202",
                    format!("circular module import detected for '{}'", imp.from),
                )
                .with_span(imp.span));
            } else {
                let src = std::fs::read_to_string(&canon).map_err(|e| {
                    BsError::new("N-201", format!("cannot read '{}': {}", canon.display(), e))
                        .with_span(imp.span)
                })?;
                let sub_prog = Parser::parse_source(&src)
                    .map_err(|e| e.with_file(canon.display().to_string()))?;
                let exported_names = exported_module_names(&sub_prog);
                let prev_dir = std::mem::replace(
                    &mut self.script_dir,
                    canon.parent().unwrap_or(Path::new(".")).to_path_buf(),
                );
                self.loading_modules.insert(canon.clone());
                let mod_env = Env::child(self.global.clone());
                let res = self.eval_program_in(&sub_prog, &mod_env, false);
                self.script_dir = prev_dir;
                self.loading_modules.remove(&canon);
                res?;
                let exports: HashMap<String, Value> = mod_env
                    .borrow()
                    .vars
                    .iter()
                    .filter(|(name, _)| exported_names.contains(*name))
                    .map(|(k, b)| (k.clone(), b.value.clone()))
                    .collect();
                let m = Value::Module(Rc::new(exports));
                self.loaded_modules.insert(canon, m.clone());
                m
            }
        };

        let Value::Module(map) = &module_val else {
            unreachable!();
        };

        match &imp.kind {
            ImportKind::Named(items) => {
                for it in items {
                    if it.is_type {
                        continue;
                    }
                    let val = map.get(&it.name).cloned().ok_or_else(|| {
                        BsError::new(
                            "N-201",
                            format!("module '{}' has no export '{}'", imp.from, it.name),
                        )
                        .with_span(imp.span)
                    })?;
                    let bind_name = it.alias.clone().unwrap_or_else(|| it.name.clone());
                    env.borrow_mut().define(bind_name, val, false, false);
                }
            }
            ImportKind::Default(name) | ImportKind::Namespace(name) => {
                env.borrow_mut()
                    .define(name.clone(), module_val.clone(), false, false);
            }
        }
        Ok(())
    }

    fn register_derived(
        &mut self,
        name: String,
        body: Expr,
        env: Rc<RefCell<Env>>,
    ) -> BsResult<()> {
        let mut node = DerivedNode {
            name: name.clone(),
            body,
            env,
            cached: None,
            deps: Vec::new(),
            dirty: true,
        };
        let val = self.compute_derived_node(&mut node)?;
        node.cached = Some(val);
        node.dirty = false;
        self.deriveds.insert(name, node);
        Ok(())
    }

    fn compute_derived_node(&mut self, node: &mut DerivedNode) -> BsResult<Value> {
        if self.active_deriveds.contains(&node.name) {
            return Err(BsError::new(
                "R-601",
                format!("cyclic dependency detected in derived '{}'", node.name),
            ));
        }
        self.active_deriveds.insert(node.name.clone());
        let prev_tracker = self.read_tracker.replace(HashSet::new());
        self.cap_stack.push(HashSet::new());
        let res = self.eval_expr(&node.body, &node.env);
        self.cap_stack.pop();
        let tracked = self.read_tracker.take().unwrap_or_default();
        self.read_tracker = prev_tracker;
        if let Some(outer) = &mut self.read_tracker {
            outer.extend(tracked.iter().cloned());
        }
        self.active_deriveds.remove(&node.name);
        node.deps = tracked.into_iter().collect();
        match res? {
            Control::Val(v) => Ok(v),
            Control::TryFail(_) => Err(BsError::new(
                "R-602",
                "error propagation '?' is forbidden inside 'derived' expressions",
            )),
            _ => Ok(Value::UnitLit),
        }
    }

    fn get_or_update_derived(&mut self, name: &str) -> BsResult<Option<Value>> {
        let Some(mut node) = self.deriveds.get(name).cloned() else {
            return Ok(None);
        };
        if node.dirty || node.cached.is_none() {
            let v = self.compute_derived_node(&mut node)?;
            node.cached = Some(v.clone());
            node.dirty = false;
            self.deriveds.insert(name.to_string(), node);
            Ok(Some(v))
        } else {
            Ok(node.cached)
        }
    }

    fn commit_reactive(&mut self, changed_states: HashSet<String>) -> BsResult<()> {
        if changed_states.is_empty() {
            return Ok(());
        }
        let mut dirty_names = changed_states.clone();
        loop {
            let mut added = false;
            for (dname, dnode) in &mut self.deriveds {
                if !dnode.dirty && dnode.deps.iter().any(|dep| dirty_names.contains(dep)) {
                    dnode.dirty = true;
                    dirty_names.insert(dname.clone());
                    added = true;
                }
            }
            if !added {
                break;
            }
        }

        let dnames: Vec<String> = self.deriveds.keys().cloned().collect();
        for d in dnames {
            if self.deriveds.get(&d).is_some_and(|n| n.dirty) {
                let _ = self.get_or_update_derived(&d)?;
            }
        }

        let effects = self.effects.clone();
        for eff in effects {
            let matches_dep =
                eff.deps.is_empty() || eff.deps.iter().any(|d| dirty_names.contains(d));
            if !matches_dep {
                continue;
            }
            let eff_env = Env::child(eff.env.clone());
            if let Some(cond) = &eff.when_cond {
                if !self.eval_expr_val(cond, &eff_env)?.is_truthy()? {
                    continue;
                }
            }
            let _ = self.eval_block(&eff.body, &eff_env)?;
        }
        Ok(())
    }

    fn eval_block(&mut self, block: &Block, env: &Rc<RefCell<Env>>) -> BsResult<Control> {
        let scope = Env::child(env.clone());
        for stmt in &block.stmts {
            match self.eval_stmt(stmt, &scope)? {
                Control::Val(_) => {}
                other => return Ok(other),
            }
        }
        if let Some(tail) = &block.tail {
            self.eval_expr(tail, &scope)
        } else {
            Ok(Control::Val(Value::UnitLit))
        }
    }

    fn eval_stmt(&mut self, stmt: &Stmt, env: &Rc<RefCell<Env>>) -> BsResult<Control> {
        match stmt {
            Stmt::Let {
                mutable,
                name,
                value,
                ..
            } => match self.eval_expr(value, env)? {
                Control::Val(v) => {
                    env.borrow_mut().define(name.clone(), v, *mutable, false);
                    Ok(Control::Val(Value::UnitLit))
                }
                other => Ok(other),
            },
            Stmt::State { name, value, .. } => {
                let val = self.eval_expr_val(value, env)?;
                env.borrow_mut().define(name.clone(), val, true, true);
                Ok(Control::Val(Value::UnitLit))
            }
            Stmt::Derived { name, body, .. } => {
                self.register_derived(name.clone(), body.clone(), env.clone())?;
                Ok(Control::Val(Value::UnitLit))
            }
            Stmt::Effect {
                deps,
                when_cond,
                body,
                ..
            } => {
                self.effects.push(EffectNode {
                    deps: deps.clone(),
                    when_cond: when_cond.clone(),
                    body: body.clone(),
                    env: env.clone(),
                });
                Ok(Control::Val(Value::UnitLit))
            }
            Stmt::Attest {
                expr,
                as_label,
                span,
                ..
            } => {
                self.require_cap("Audit", Some(*span))?;
                let v = self.eval_expr_val(expr, env)?;
                self.audit_log.push(AuditRecord {
                    kind: "attest".into(),
                    detail: format!("as: {} value: {}", as_label, v.display_repr()),
                });
                Ok(Control::Val(v))
            }
            Stmt::ExpectValidationError { body, span } => {
                let res = self.eval_block(body, env);
                match res {
                    Ok(Control::Val(Value::Result(Err(_)))) | Err(_) => {
                        Ok(Control::Val(Value::UnitLit))
                    }
                    _ => Err(BsError::new(
                        "TEST-FAIL",
                        "expected validation error inside expect_validation_error block",
                    )
                    .with_span(*span)),
                }
            }
            Stmt::OnHandler { .. } | Stmt::HandleComponent { .. } => {
                Ok(Control::Val(Value::UnitLit))
            }
            Stmt::Return(opt, _) => {
                let v = match opt {
                    Some(e) => match self.eval_expr(e, env)? {
                        Control::Val(val) => val,
                        other => return Ok(other),
                    },
                    None => Value::UnitLit,
                };
                Ok(Control::Return(v))
            }
            Stmt::Break(label, _) => Ok(Control::Break(label.clone())),
            Stmt::Continue(_) => Ok(Control::Continue),
            Stmt::Transaction { body, .. } => {
                self.tx_depth += 1;
                let res = self.eval_block(body, env);
                self.tx_depth -= 1;
                if self.tx_depth == 0 {
                    let dirty = std::mem::take(&mut self.dirty_states);
                    self.commit_reactive(dirty)?;
                }
                res
            }
            Stmt::Handle {
                cap, handler, body, ..
            } => {
                let hval = self.eval_expr_val(handler, env)?;
                self.handlers.entry(cap.clone()).or_default().push(hval);
                let res = self.eval_block(body, env);
                if let Some(stack) = self.handlers.get_mut(cap) {
                    stack.pop();
                }
                res
            }
            Stmt::For {
                pattern,
                iter,
                body,
                span,
                ..
            } => {
                let iter_val = match self.eval_expr(iter, env)? {
                    Control::Val(v) => v,
                    other => return Ok(other),
                };
                let items: Vec<Value> = match iter_val {
                    Value::List(l) => l.borrow().clone(),
                    Value::Stream(s) => s,
                    Value::Set(s) => s.borrow().clone(),
                    Value::Store(st) => st.borrow().rows.iter().map(|(_, v)| v.clone()).collect(),
                    Value::Map(m) => m
                        .borrow()
                        .iter()
                        .map(|(k, v)| Value::Tuple(vec![k.clone(), v.clone()]))
                        .collect(),
                    Value::Str(s) => s.chars().map(Value::Char).collect(),
                    other => {
                        return Err(BsError::new(
                            "T-214",
                            format!("cannot iterate over {}", other.type_name()),
                        )
                        .with_span(*span))
                    }
                };
                for item in items {
                    let loop_env = Env::child(env.clone());
                    if !self.bind_pattern(pattern, &item, &loop_env)? {
                        continue;
                    }
                    match self.eval_block(body, &loop_env)? {
                        Control::Val(_) | Control::Continue => {}
                        Control::Break(None) => break,
                        other @ (Control::Break(Some(_))
                        | Control::Return(_)
                        | Control::TryFail(_)) => return Ok(other),
                    }
                }
                Ok(Control::Val(Value::UnitLit))
            }
            Stmt::While {
                pattern,
                cond,
                body,
                ..
            } => {
                loop {
                    let loop_env = Env::child(env.clone());
                    let val = match self.eval_expr(cond, &loop_env)? {
                        Control::Val(v) => v,
                        other => return Ok(other),
                    };
                    if let Some(pat) = pattern {
                        if !self.bind_pattern(pat, &val, &loop_env)? {
                            break;
                        }
                    } else if !val.is_truthy()? {
                        break;
                    }
                    match self.eval_block(body, &loop_env)? {
                        Control::Val(_) | Control::Continue => {}
                        Control::Break(None) => break,
                        other @ (Control::Break(Some(_))
                        | Control::Return(_)
                        | Control::TryFail(_)) => return Ok(other),
                    }
                }
                Ok(Control::Val(Value::UnitLit))
            }
            Stmt::Loop { label, body, .. } => {
                loop {
                    match self.eval_block(body, env)? {
                        Control::Val(_) | Control::Continue => {}
                        Control::Break(None) => break,
                        Control::Break(Some(ref l)) if label.as_deref() == Some(l.as_str()) => {
                            break
                        }
                        other @ (Control::Break(Some(_))
                        | Control::Return(_)
                        | Control::TryFail(_)) => return Ok(other),
                    }
                }
                Ok(Control::Val(Value::UnitLit))
            }
            Stmt::Expr(e) => self.eval_expr(e, env),
        }
    }

    fn eval_expr_val(&mut self, expr: &Expr, env: &Rc<RefCell<Env>>) -> BsResult<Value> {
        match self.eval_expr(expr, env)? {
            Control::Val(v) | Control::Return(v) | Control::TryFail(v) => Ok(v),
            Control::Break(_) | Control::Continue => Err(BsError::new(
                "R-103",
                "'break'/'continue' cannot be used as an expression value",
            )
            .with_span(expr.span)),
        }
    }

    fn eval_expr(&mut self, expr: &Expr, env: &Rc<RefCell<Env>>) -> BsResult<Control> {
        let span = expr.span;
        match &expr.kind {
            ExprKind::Int(i, None) => Ok(Control::Val(Value::Int(*i))),
            ExprKind::Int(i, Some(u)) => {
                let unit = parse_unit_with_registry(u, Some(&self.units))
                    .map_err(|e| e.with_span(span))?;
                Ok(Control::Val(Value::Quantity {
                    val: *i as f64,
                    unit,
                }))
            }
            ExprKind::Float(f, None) => Ok(Control::Val(Value::Float(*f))),
            ExprKind::Float(f, Some(u)) => {
                let unit = parse_unit_with_registry(u, Some(&self.units))
                    .map_err(|e| e.with_span(span))?;
                Ok(Control::Val(Value::Quantity { val: *f, unit }))
            }
            ExprKind::Bool(b) => Ok(Control::Val(Value::Bool(*b))),
            ExprKind::Char(c) => Ok(Control::Val(Value::Char(*c))),
            ExprKind::RawStr(s) => Ok(Control::Val(Value::Str(s.clone()))),
            ExprKind::Bytes(b) => Ok(Control::Val(Value::Bytes(b.clone()))),
            ExprKind::UnitLit => Ok(Control::Val(Value::UnitLit)),
            ExprKind::TokenRef { group, name } => {
                Ok(Control::Val(Value::Str(format!("${}.{}", group, name))))
            }
            ExprKind::Start(inner) => {
                let v = self.eval_expr_val(inner, env)?;
                Ok(Control::Val(Value::Task(Box::new(v))))
            }
            ExprKind::Await(inner) => {
                let v = self.eval_expr_val(inner, env)?;
                Ok(Control::Val(match v {
                    Value::Task(inner_v) => *inner_v,
                    other => other,
                }))
            }
            ExprKind::Declassify {
                tier,
                expr: inner,
                why,
            } => {
                self.require_cap("Audit", Some(span))?;
                let v = self.eval_expr_val(inner, env)?;
                self.audit_log.push(AuditRecord {
                    kind: "declassify".into(),
                    detail: format!(
                        "tier={} why={}",
                        tier.as_deref().unwrap_or("origin"),
                        why.as_deref().unwrap_or("")
                    ),
                });
                let unwrapped = match v {
                    Value::Secret(b) => *b,
                    other => other,
                };
                Ok(Control::Val(unwrapped))
            }
            ExprKind::Str(parts) => {
                let mut out = String::new();
                for p in parts {
                    match p {
                        StrInterpPart::Literal(l) => out.push_str(l),
                        StrInterpPart::Expr(e) => match self.eval_expr(e, env)? {
                            Control::Val(v) => {
                                if v.contains_secret() {
                                    return Err(BsError::new(
                                        "F-501",
                                        "Secret<T> cannot be interpolated into a public string",
                                    )
                                    .with_span(span));
                                }
                                out.push_str(&v.display_str());
                            }
                            other => return Ok(other),
                        },
                    }
                }
                Ok(Control::Val(Value::Str(out)))
            }
            ExprKind::Ident(name) => {
                if let Some(tracker) = &mut self.read_tracker {
                    tracker.insert(name.clone());
                }
                if let Some(b) = env.borrow().get(name) {
                    return Ok(Control::Val(b.value));
                }
                if let Some(dval) = self.get_or_update_derived(name)? {
                    return Ok(Control::Val(dval));
                }
                Err(
                    BsError::new("N-201", format!("undefined identifier '{}'", name))
                        .with_span(span),
                )
            }
            ExprKind::List(elems) => {
                let mut out = Vec::with_capacity(elems.len());
                for e in elems {
                    match self.eval_expr(e, env)? {
                        Control::Val(v) => out.push(v),
                        other => return Ok(other),
                    }
                }
                Ok(Control::Val(Value::List(Rc::new(RefCell::new(out)))))
            }
            ExprKind::Map(entries) => {
                let mut out = Vec::with_capacity(entries.len());
                for (k, v) in entries {
                    let kv = match self.eval_expr(k, env)? {
                        Control::Val(val) => val,
                        other => return Ok(other),
                    };
                    let vv = match self.eval_expr(v, env)? {
                        Control::Val(val) => val,
                        other => return Ok(other),
                    };
                    out.push((kv, vv));
                }
                Ok(Control::Val(Value::Map(Rc::new(RefCell::new(out)))))
            }
            ExprKind::Tuple(elems) => {
                let mut out = Vec::with_capacity(elems.len());
                for e in elems {
                    match self.eval_expr(e, env)? {
                        Control::Val(v) => out.push(v),
                        other => return Ok(other),
                    }
                }
                Ok(Control::Val(Value::Tuple(out)))
            }
            ExprKind::StructLit { name, fields } => {
                let mut map = HashMap::new();
                if let Some(decl_fields) = self.structs.get(name).cloned() {
                    for f in decl_fields {
                        if let Some(def) = &f.default {
                            let v = self.eval_expr_val(def, env)?;
                            map.insert(f.name, v);
                        }
                    }
                }
                for (k, vexpr) in fields {
                    match self.eval_expr(vexpr, env)? {
                        Control::Val(v) => {
                            map.insert(k.clone(), v);
                        }
                        other => return Ok(other),
                    }
                }
                let initial_state = self
                    .struct_states
                    .get(&name)
                    .and_then(|states| states.first().cloned());
                Ok(Control::Val(Value::Struct {
                    name: name.clone(),
                    fields: Rc::new(RefCell::new(map)),
                    state: initial_state,
                }))
            }
            ExprKind::Unary { op, expr } => {
                let val = match self.eval_expr(expr, env)? {
                    Control::Val(v) => v,
                    other => return Ok(other),
                };
                let res = match op {
                    UnaryOp::Neg => match val {
                        Value::Int(i) => Value::Int(-i),
                        Value::Float(f) => Value::Float(-f),
                        Value::Quantity { val, unit } => Value::Quantity { val: -val, unit },
                        other => {
                            return Err(BsError::new(
                                "T-214",
                                format!("cannot negate {}", other.type_name()),
                            )
                            .with_span(span))
                        }
                    },
                    UnaryOp::Not => Value::Bool(!val.is_truthy().map_err(|e| e.with_span(span))?),
                    UnaryOp::Bnot => match val {
                        Value::Int(i) => Value::Int(!i),
                        other => {
                            return Err(BsError::new(
                                "T-214",
                                format!("bnot requires int, found {}", other.type_name()),
                            )
                            .with_span(span))
                        }
                    },
                    UnaryOp::Borrow | UnaryOp::BorrowMut => val,
                };
                Ok(Control::Val(res))
            }
            ExprKind::Binary { op, left, right } => {
                match op {
                    BinOp::And => {
                        let lv = match self.eval_expr(left, env)? {
                            Control::Val(v) => v,
                            other => return Ok(other),
                        };
                        if !lv.is_truthy().map_err(|e| e.with_span(span))? {
                            return Ok(Control::Val(Value::Bool(false)));
                        }
                        let rv = match self.eval_expr(right, env)? {
                            Control::Val(v) => v,
                            other => return Ok(other),
                        };
                        return Ok(Control::Val(Value::Bool(
                            rv.is_truthy().map_err(|e| e.with_span(span))?,
                        )));
                    }
                    BinOp::Or => {
                        let lv = match self.eval_expr(left, env)? {
                            Control::Val(v) => v,
                            other => return Ok(other),
                        };
                        if lv.is_truthy().map_err(|e| e.with_span(span))? {
                            return Ok(Control::Val(Value::Bool(true)));
                        }
                        let rv = match self.eval_expr(right, env)? {
                            Control::Val(v) => v,
                            other => return Ok(other),
                        };
                        return Ok(Control::Val(Value::Bool(
                            rv.is_truthy().map_err(|e| e.with_span(span))?,
                        )));
                    }
                    BinOp::Coalesce => {
                        let lv = match self.eval_expr(left, env)? {
                            Control::Val(v) => v,
                            other => return Ok(other),
                        };
                        return match lv {
                            Value::Option(Some(inner)) => Ok(Control::Val(*inner)),
                            Value::Option(None) => self.eval_expr(right, env),
                            other => Ok(Control::Val(other)),
                        };
                    }
                    _ => {}
                }

                let lv = match self.eval_expr(left, env)? {
                    Control::Val(v) => v,
                    other => return Ok(other),
                };
                let rv = match self.eval_expr(right, env)? {
                    Control::Val(v) => v,
                    other => return Ok(other),
                };
                let res = eval_binary(*op, lv, rv).map_err(|e| e.with_span(span))?;
                Ok(Control::Val(res))
            }
            ExprKind::Assign { target, op, value } => {
                let rhs = match self.eval_expr(value, env)? {
                    Control::Val(v) => v,
                    other => return Ok(other),
                };
                self.perform_assign(target, *op, rhs, env, span)?;
                Ok(Control::Val(Value::UnitLit))
            }
            ExprKind::Range {
                start,
                end,
                inclusive,
            } => {
                let sv = match self.eval_expr(start, env)? {
                    Control::Val(v) => v,
                    other => return Ok(other),
                };
                let ev = match self.eval_expr(end, env)? {
                    Control::Val(v) => v,
                    other => return Ok(other),
                };
                let (Value::Int(a), Value::Int(b)) = (sv, ev) else {
                    return Err(
                        BsError::new("T-214", "range bounds must be integers").with_span(span)
                    );
                };
                let items: Vec<Value> = if *inclusive {
                    (a..=b).map(Value::Int).collect()
                } else {
                    (a..b).map(Value::Int).collect()
                };
                Ok(Control::Val(Value::List(Rc::new(RefCell::new(items)))))
            }
            ExprKind::Field { expr, name } => {
                let recv = match self.eval_expr(expr, env)? {
                    Control::Val(v) => v,
                    other => return Ok(other),
                };
                let v = self
                    .eval_field(&recv, name)
                    .map_err(|e| e.with_span(span))?;
                Ok(Control::Val(v))
            }
            ExprKind::Index { expr, index } => {
                let recv = match self.eval_expr(expr, env)? {
                    Control::Val(v) => v,
                    other => return Ok(other),
                };
                let idx = match self.eval_expr(index, env)? {
                    Control::Val(v) => v,
                    other => return Ok(other),
                };
                let v = eval_index(&recv, &idx).map_err(|e| e.with_span(span))?;
                Ok(Control::Val(v))
            }
            ExprKind::MethodCall { expr, method, args } => {
                let cap_override = if let ExprKind::Ident(cap_name) = &expr.kind {
                    self.handlers
                        .get(cap_name)
                        .and_then(|stack| stack.last())
                        .cloned()
                } else {
                    None
                };

                let mut evaled_args = Vec::with_capacity(args.len());
                for a in args {
                    match self.eval_expr(&a.value, env)? {
                        Control::Val(v) => evaled_args.push(v),
                        other => return Ok(other),
                    }
                }

                if let Some(handler_val) = cap_override {
                    if let Ok(handler_fn) = self.eval_field(&handler_val, method) {
                        let out = self.call_value(handler_fn, evaled_args, span)?;
                        return Ok(Control::Val(out));
                    }
                }

                let recv = match self.eval_expr(expr, env)? {
                    Control::Val(v) => v,
                    other => return Ok(other),
                };
                let out = self.eval_method(recv, method, evaled_args, span)?;
                Ok(Control::Val(out))
            }
            ExprKind::Call { callee, args } => {
                // Support `query(|id| rel_name(arg1, arg2))` directly on DatalogEngine!
                if let ExprKind::Ident(fname) = &callee.kind {
                    if fname == "query" && args.len() == 1 {
                        if let ExprKind::Closure { body, .. } = &args[0].value.kind {
                            if let ExprKind::Call {
                                callee: rel_c,
                                args: rel_args,
                            } = &body.kind
                            {
                                if let ExprKind::Ident(rname) = &rel_c.kind {
                                    let bound = if let Some(first_a) = rel_args.first() {
                                        self.eval_expr_val(&first_a.value, env).ok()
                                    } else {
                                        None
                                    };
                                    let rows =
                                        self.datalog.query_predicate(rname, bound.as_ref())?;
                                    return Ok(Control::Val(Value::List(Rc::new(RefCell::new(
                                        rows,
                                    )))));
                                }
                            }
                        }
                    }
                }
                let func = match self.eval_expr(callee, env)? {
                    Control::Val(v) => v,
                    other => return Ok(other),
                };
                let mut evaled_args = Vec::with_capacity(args.len());
                for a in args {
                    match self.eval_expr(&a.value, env)? {
                        Control::Val(v) => evaled_args.push(v),
                        other => return Ok(other),
                    }
                }
                let out = self.call_value(func, evaled_args, span)?;
                Ok(Control::Val(out))
            }
            ExprKind::Try(inner) => {
                let v = match self.eval_expr(inner, env)? {
                    Control::Val(val) => val,
                    other => return Ok(other),
                };
                match v {
                    Value::Result(Ok(inner_v)) => Ok(Control::Val(*inner_v)),
                    Value::Result(Err(err_v)) => Ok(Control::TryFail(Value::Result(Err(err_v)))),
                    Value::Option(Some(inner_v)) => Ok(Control::Val(*inner_v)),
                    Value::Option(None) => Ok(Control::TryFail(Value::Option(None))),
                    other => Err(BsError::new(
                        "T-214",
                        format!("'?' requires Result or Option, found {}", other.type_name()),
                    )
                    .with_span(span)),
                }
            }
            ExprKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                let cv = match self.eval_expr(cond, env)? {
                    Control::Val(v) => v,
                    other => return Ok(other),
                };
                if cv.is_truthy().map_err(|e| e.with_span(span))? {
                    self.eval_expr(then_branch, env)
                } else if let Some(eb) = else_branch {
                    self.eval_expr(eb, env)
                } else {
                    Ok(Control::Val(Value::UnitLit))
                }
            }
            ExprKind::IfLet {
                pattern,
                expr,
                then_block,
                else_branch,
            } => {
                let val = match self.eval_expr(expr, env)? {
                    Control::Val(v) => v,
                    other => return Ok(other),
                };
                let child = Env::child(env.clone());
                if self.bind_pattern(pattern, &val, &child)? {
                    self.eval_block(then_block, &child)
                } else if let Some(eb) = else_branch {
                    self.eval_expr(eb, env)
                } else {
                    Ok(Control::Val(Value::UnitLit))
                }
            }
            ExprKind::Match { expr, arms } => {
                let val = match self.eval_expr(expr, env)? {
                    Control::Val(v) => v,
                    other => return Ok(other),
                };
                for arm in arms {
                    let child = Env::child(env.clone());
                    let matched = match &arm.pattern {
                        Some(pat) => self.bind_pattern(pat, &val, &child)?,
                        None => true,
                    };
                    if !matched {
                        continue;
                    }
                    if let Some(guard) = &arm.guard {
                        let gv = match self.eval_expr(guard, &child)? {
                            Control::Val(v) => v,
                            other => return Ok(other),
                        };
                        if !gv.is_truthy().map_err(|e| e.with_span(arm.span))? {
                            continue;
                        }
                    }
                    return self.eval_expr(&arm.body, &child);
                }
                Err(BsError::new(
                    "T-260",
                    format!("non-exhaustive match on value {}", val.display_repr()),
                )
                .with_span(span))
            }
            ExprKind::Closure { params, body, .. } => Ok(Control::Val(Value::Closure {
                params: params.clone(),
                body: (**body).clone(),
                uses: None,
                is_diff: false,
                env: env.clone(),
            })),
            ExprKind::Block(b) => self.eval_block(b, env),
            ExprKind::Transaction(b) => {
                self.tx_depth += 1;
                let res = self.eval_block(b, env);
                self.tx_depth -= 1;
                if self.tx_depth == 0 {
                    let dirty = std::mem::take(&mut self.dirty_states);
                    self.commit_reactive(dirty)?;
                }
                res
            }
            ExprKind::Handle { cap, handler, body } => {
                let hval = self.eval_expr_val(handler, env)?;
                self.handlers.entry(cap.clone()).or_default().push(hval);
                let res = self.eval_block(body, env);
                if let Some(stack) = self.handlers.get_mut(cap) {
                    stack.pop();
                }
                res
            }
            ExprKind::Panic(msg) => {
                let mv = self.eval_expr_val(msg, env)?;
                Err(BsError::new("PANIC", mv.display_str()).with_span(span))
            }
        }
    }

    fn perform_assign(
        &mut self,
        target: &Expr,
        op: AssignOp,
        rhs: Value,
        env: &Rc<RefCell<Env>>,
        span: Span,
    ) -> BsResult<()> {
        match &target.kind {
            ExprKind::Ident(name) => {
                let new_val = if op == AssignOp::Assign {
                    rhs
                } else {
                    let cur = env
                        .borrow()
                        .get(name)
                        .ok_or_else(|| {
                            BsError::new("N-201", format!("undefined variable '{}'", name))
                                .with_span(span)
                        })?
                        .value;
                    apply_compound_op(op, cur, rhs).map_err(|e| e.with_span(span))?
                };
                let is_state = env
                    .borrow_mut()
                    .assign(name, new_val)
                    .map_err(|e| e.with_span(span))?;
                if is_state {
                    if self.tx_depth > 0 {
                        self.dirty_states.insert(name.clone());
                    } else {
                        let mut one = HashSet::new();
                        one.insert(name.clone());
                        self.commit_reactive(one)?;
                    }
                }
                Ok(())
            }
            ExprKind::Field { expr, name } => {
                let recv = self.eval_expr_val(expr, env)?;
                match recv {
                    Value::Struct { fields, .. } => {
                        let mut f = fields.borrow_mut();
                        let new_val = if op == AssignOp::Assign {
                            rhs
                        } else {
                            let cur = f.get(name).cloned().ok_or_else(|| {
                                BsError::new("R-105", format!("no field '{}'", name))
                                    .with_span(span)
                            })?;
                            apply_compound_op(op, cur, rhs).map_err(|e| e.with_span(span))?
                        };
                        f.insert(name.clone(), new_val);
                        Ok(())
                    }
                    other => Err(BsError::new(
                        "T-214",
                        format!("cannot assign field '{}' on {}", name, other.type_name()),
                    )
                    .with_span(span)),
                }
            }
            ExprKind::Index { expr, index } => {
                let recv = self.eval_expr_val(expr, env)?;
                let idx = self.eval_expr_val(index, env)?;
                match recv {
                    Value::List(l) => {
                        let Value::Int(i) = idx else {
                            return Err(
                                BsError::new("T-214", "list index must be int").with_span(span)
                            );
                        };
                        let mut vec = l.borrow_mut();
                        let ui = if i < 0 {
                            (vec.len() as i64 + i) as usize
                        } else {
                            i as usize
                        };
                        if ui >= vec.len() {
                            return Err(
                                BsError::new("R-106", "list index out of bounds").with_span(span)
                            );
                        }
                        let new_val = if op == AssignOp::Assign {
                            rhs
                        } else {
                            apply_compound_op(op, vec[ui].clone(), rhs)
                                .map_err(|e| e.with_span(span))?
                        };
                        vec[ui] = new_val;
                        Ok(())
                    }
                    Value::Map(m) => {
                        let mut map = m.borrow_mut();
                        if let Some(pos) = map.iter().position(|(k, _)| k == &idx) {
                            let new_val = if op == AssignOp::Assign {
                                rhs
                            } else {
                                apply_compound_op(op, map[pos].1.clone(), rhs)
                                    .map_err(|e| e.with_span(span))?
                            };
                            map[pos].1 = new_val;
                        } else {
                            map.push((idx, rhs));
                        }
                        Ok(())
                    }
                    other => Err(BsError::new(
                        "T-214",
                        format!("cannot index-assign {}", other.type_name()),
                    )
                    .with_span(span)),
                }
            }
            _ => Err(BsError::new("P-103", "invalid assignment target").with_span(span)),
        }
    }

    pub fn call_value(&mut self, func: Value, args: Vec<Value>, span: Span) -> BsResult<Value> {
        match func {
            Value::NativeFn {
                required_caps,
                func,
                ..
            } => {
                for c in &required_caps {
                    self.require_cap(c, Some(span))?;
                }
                func(args, self)
            }
            Value::Closure {
                params,
                body,
                uses,
                env,
                ..
            } => {
                let child = Env::child(env);
                for (i, p) in params.iter().enumerate() {
                    let val = if let Some(a) = args.get(i) {
                        a.clone()
                    } else if let Some(def) = &p.default {
                        self.eval_expr_val(def, &child)?
                    } else {
                        return Err(BsError::new(
                            "R-101",
                            format!("missing argument '{}' in function call", p.name),
                        )
                        .with_span(span));
                    };
                    child.borrow_mut().define(p.name.clone(), val, true, false);
                }

                let pushed_caps = if let Some(declared_caps) = uses {
                    for c in &declared_caps {
                        self.require_cap(c, Some(span))?;
                    }
                    let set: HashSet<String> = declared_caps.into_iter().collect();
                    self.cap_stack.push(set);
                    true
                } else {
                    false
                };

                let res = self.eval_expr(&body, &child);
                if pushed_caps {
                    self.cap_stack.pop();
                }

                match res? {
                    Control::Val(v) | Control::Return(v) | Control::TryFail(v) => Ok(v),
                    Control::Break(_) | Control::Continue => Err(BsError::new(
                        "R-103",
                        "uncaught break/continue in function body",
                    )
                    .with_span(span)),
                }
            }
            other => Err(BsError::new(
                "T-214",
                format!("value of type '{}' is not callable", other.type_name()),
            )
            .with_span(span)),
        }
    }

    fn eval_field(&self, recv: &Value, name: &str) -> BsResult<Value> {
        match (recv, name) {
            (Value::Module(m), _) => m
                .get(name)
                .cloned()
                .ok_or_else(|| BsError::new("R-105", format!("module has no member '{}'", name))),
            (Value::Struct { fields, .. }, _) => fields
                .borrow()
                .get(name)
                .cloned()
                .ok_or_else(|| BsError::new("R-105", format!("struct has no field '{}'", name))),
            (Value::Map(m), _) => {
                if let Some((_, v)) = m
                    .borrow()
                    .iter()
                    .find(|(k, _)| matches!(k, Value::Str(s) if s == name))
                {
                    return Ok(v.clone());
                }
                if name == "len" {
                    return Ok(Value::Int(m.borrow().len() as i64));
                }
                if name == "is_empty" {
                    return Ok(Value::Bool(m.borrow().is_empty()));
                }
                Err(BsError::new("R-105", format!("map has no key '{}'", name)))
            }
            (Value::Tuple(t), _) => {
                let idx = name
                    .parse::<usize>()
                    .map_err(|_| BsError::new("R-105", format!("tuple has no field '{}'", name)))?;
                t.get(idx).cloned().ok_or_else(|| {
                    BsError::new("R-106", format!("tuple index {} out of bounds", idx))
                })
            }
            (Value::List(l), "len") => Ok(Value::Int(l.borrow().len() as i64)),
            (Value::List(l), "is_empty") => Ok(Value::Bool(l.borrow().is_empty())),
            (Value::Set(s), "len") => Ok(Value::Int(s.borrow().len() as i64)),
            (Value::Store(st), "len") => Ok(Value::Int(st.borrow().rows.len() as i64)),
            (Value::Str(s), "len") => Ok(Value::Int(s.chars().count() as i64)),
            (Value::Str(s), "is_empty") => Ok(Value::Bool(s.is_empty())),
            (Value::Bytes(b), "len") => Ok(Value::Int(b.len() as i64)),
            (Value::Quantity { val, unit: _ }, "value") => Ok(Value::Float(*val)),
            (Value::Quantity { unit, .. }, "unit") => Ok(Value::Str(format!("{}", unit))),
            (other, _) => Err(BsError::new(
                "R-105",
                format!("no field '{}' on {}", name, other.type_name()),
            )),
        }
    }

    fn eval_method(
        &mut self,
        recv: Value,
        method: &str,
        args: Vec<Value>,
        span: Span,
    ) -> BsResult<Value> {
        let tname = recv.type_name();
        if let Some(mfn) = self.methods.get(&(tname, method.to_string())).cloned() {
            let mut full_args = vec![recv];
            full_args.extend(args);
            return self.call_value(mfn, full_args, span);
        }

        match recv {
            Value::Module(m) => {
                let member = m.get(method).cloned().ok_or_else(|| {
                    BsError::new("R-105", format!("module has no method '{}'", method))
                        .with_span(span)
                })?;
                self.call_value(member, args, span)
            }
            Value::Linear(inner, consumed) => match method {
                "consume" | "into_inner" => {
                    if *consumed.borrow() {
                        return Err(BsError::new("O-301", "linear resource already consumed")
                            .with_span(span));
                    }
                    *consumed.borrow_mut() = true;
                    Ok(*inner)
                }
                _ => Err(BsError::new(
                    "R-105",
                    format!("Linear has no method '{}'", method),
                )),
            },
            Value::Cap(cap) => {
                if self.is_cap_revoked(cap.id) {
                    return Err(BsError::new(
                        "E-403",
                        format!(
                            "CapabilityRevoked: capability {} (id {}) was revoked",
                            cap.cap_name, cap.id
                        ),
                    )
                    .with_span(span));
                }
                match method {
                    "attenuate" => {
                        let new_id = self.next_cap_id();
                        self.cap_parents.insert(new_id, cap.id);
                        let mut child = cap.clone();
                        child.id = new_id;
                        child.parent_id = Some(cap.id);
                        if let Some(v) = args.first() {
                            if let Value::Quantity { val, unit } = v {
                                if unit.is_time() {
                                    let ttl = *val * unit.scale;
                                    if cap.ttl_s.is_some_and(|p| ttl > p) {
                                        return Err(BsError::new(
                                            "E-402",
                                            "attenuate() cannot widen ttl beyond parent",
                                        ));
                                    }
                                    child.ttl_s = Some(ttl);
                                }
                            } else if let Value::Str(s) = v {
                                child.scope = Some(s.clone());
                            }
                        }
                        Ok(Value::Cap(child))
                    }
                    "delegate" => {
                        let new_id = self.next_cap_id();
                        self.cap_parents.insert(new_id, cap.id);
                        let mut child = cap.clone();
                        child.id = new_id;
                        child.parent_id = Some(cap.id);
                        child.delegate_to = args.first().map(|v| v.display_str());
                        Ok(Value::Cap(child))
                    }
                    "revoke" => {
                        if let Some(Value::Cap(target)) = args.first() {
                            self.revocations.revoked_ids.insert(target.id);
                        } else {
                            self.revocations.revoked_ids.insert(cap.id);
                        }
                        Ok(Value::UnitLit)
                    }
                    "use_scoped" => Ok(Value::Result(Ok(Box::new(Value::Str(
                        cap.scope.unwrap_or_else(|| "default".into()),
                    ))))),
                    _ => Err(BsError::new(
                        "R-105",
                        format!("Cap has no method '{}'", method),
                    )),
                }
            }
            Value::Store(st) => {
                match method {
                    "insert" => {
                        let row = args.into_iter().next().ok_or_else(|| {
                            BsError::new("R-101", "store.insert(row) expects 1 arg")
                        })?;
                        let key = if let Value::Struct { fields, .. } = &row {
                            fields
                                .borrow()
                                .get("id")
                                .cloned()
                                .unwrap_or_else(|| Value::Int(st.borrow().rows.len() as i64))
                        } else {
                            Value::Int(st.borrow().rows.len() as i64)
                        };
                        let inv = st.borrow().invariant.clone();
                        st.borrow_mut().snapshot();
                        st.borrow_mut().rows.push((key, row));
                        if let Some(inv_expr) = inv {
                            let ok = self
                                .eval_expr_val(&inv_expr, &self.global.clone())?
                                .is_truthy()?;
                            if !ok {
                                st.borrow_mut().undo();
                                return Err(BsError::new(
                                    "R-601",
                                    "store invariant violated; transaction rolled back",
                                ));
                            }
                        }
                        Ok(Value::UnitLit)
                    }
                    "get" => {
                        let k = args
                            .first()
                            .ok_or_else(|| BsError::new("R-101", "store.get(key)"))?;
                        let found = st
                            .borrow()
                            .rows
                            .iter()
                            .find(|(rk, _)| rk == k)
                            .map(|(_, v)| v.clone());
                        Ok(match found {
                            Some(v) => Value::Option(Some(Box::new(v))),
                            None => Value::Option(None),
                        })
                    }
                    "remove" => {
                        let k = args
                            .first()
                            .ok_or_else(|| BsError::new("R-101", "store.remove(key)"))?;
                        st.borrow_mut().snapshot();
                        let mut b = st.borrow_mut();
                        if let Some(pos) = b.rows.iter().position(|(rk, _)| rk == k) {
                            let (_, v) = b.rows.remove(pos);
                            Ok(Value::Option(Some(Box::new(v))))
                        } else {
                            Ok(Value::Option(None))
                        }
                    }
                    "values" => {
                        let vals = st.borrow().rows.iter().map(|(_, v)| v.clone()).collect();
                        Ok(Value::List(Rc::new(RefCell::new(vals))))
                    }
                    "ordered_by" => {
                        let key_fn = args.into_iter().next().ok_or_else(|| {
                            BsError::new("R-101", "ordered_by(fn) expects closure")
                        })?;
                        let vals: Vec<Value> =
                            st.borrow().rows.iter().map(|(_, v)| v.clone()).collect();
                        let mut keyed = Vec::with_capacity(vals.len());
                        for v in vals {
                            let k = self.call_value(key_fn.clone(), vec![v.clone()], span)?;
                            keyed.push((k.display_str(), v));
                        }
                        keyed.sort_by(|a, b| a.0.cmp(&b.0));
                        Ok(Value::List(Rc::new(RefCell::new(
                            keyed.into_iter().map(|(_, v)| v).collect(),
                        ))))
                    }
                    "undo" => Ok(Value::Bool(st.borrow_mut().undo())),
                    "redo" => Ok(Value::Bool(st.borrow_mut().redo())),
                    "len" => Ok(Value::Int(st.borrow().rows.len() as i64)),
                    _ => Err(BsError::new(
                        "R-105",
                        format!("table has no method '{}'", method),
                    )),
                }
            }
            Value::Set(s) => match method {
                "insert" => {
                    let v = args
                        .into_iter()
                        .next()
                        .ok_or_else(|| BsError::new("R-101", "Set.insert"))?;
                    let mut b = s.borrow_mut();
                    if !b.contains(&v) {
                        b.push(v);
                        Ok(Value::Bool(true))
                    } else {
                        Ok(Value::Bool(false))
                    }
                }
                "contains" => {
                    let v = args
                        .first()
                        .ok_or_else(|| BsError::new("R-101", "Set.contains"))?;
                    Ok(Value::Bool(s.borrow().contains(v)))
                }
                "len" => Ok(Value::Int(s.borrow().len() as i64)),
                "to_list" => Ok(Value::List(Rc::new(RefCell::new(s.borrow().clone())))),
                _ => Err(BsError::new(
                    "R-105",
                    format!("Set has no method '{}'", method),
                )),
            },
            Value::Stream(items) => match method {
                "take" => {
                    let n = args
                        .first()
                        .and_then(|v| match v {
                            Value::Int(i) => Some((*i).max(0) as usize),
                            _ => None,
                        })
                        .unwrap_or(items.len());
                    Ok(Value::Stream(items.into_iter().take(n).collect()))
                }
                "map" => {
                    let func = args
                        .into_iter()
                        .next()
                        .ok_or_else(|| BsError::new("R-101", "Stream.map"))?;
                    let mut out = Vec::with_capacity(items.len());
                    for it in items {
                        out.push(self.call_value(func.clone(), vec![it], span)?);
                    }
                    Ok(Value::Stream(out))
                }
                "filter" => {
                    let func = args
                        .into_iter()
                        .next()
                        .ok_or_else(|| BsError::new("R-101", "Stream.filter"))?;
                    let mut out = Vec::new();
                    for it in items {
                        if self
                            .call_value(func.clone(), vec![it.clone()], span)?
                            .is_truthy()?
                        {
                            out.push(it);
                        }
                    }
                    Ok(Value::Stream(out))
                }
                "collect" => Ok(Value::List(Rc::new(RefCell::new(items)))),
                _ => Err(BsError::new(
                    "R-105",
                    format!("Stream has no method '{}'", method),
                )),
            },
            Value::Quantity { val, unit } => match method {
                "to" => {
                    let target_str = match args.first() {
                        Some(Value::Str(s)) => s.as_str(),
                        _ => {
                            return Err(BsError::new("R-101", ".to(\"unit\") expects unit string")
                                .with_span(span))
                        }
                    };
                    let target = parse_unit_with_registry(target_str, Some(&self.units))
                        .map_err(|e| e.with_span(span))?;
                    if !unit.compatible_with(&target) {
                        return Err(BsError::new(
                            "T-214",
                            format!(
                                "cannot convert '{}' to '{}': incompatible dimensions",
                                unit, target
                            ),
                        )
                        .with_span(span));
                    }
                    Ok(Value::Quantity {
                        val: val * (unit.scale / target.scale),
                        unit: target,
                    })
                }
                "abs" => Ok(Value::Quantity {
                    val: val.abs(),
                    unit,
                }),
                "round" => Ok(Value::Quantity {
                    val: val.round(),
                    unit,
                }),
                _ => Err(
                    BsError::new("R-105", format!("quantity has no method '{}'", method))
                        .with_span(span),
                ),
            },
            Value::Int(i) => match method {
                "abs" => Ok(Value::Int(i.abs())),
                "to_float" | "to_f64" => Ok(Value::Float(i as f64)),
                "to_str" => Ok(Value::Str(i.to_string())),
                _ => Err(
                    BsError::new("R-105", format!("i64 has no method '{}'", method))
                        .with_span(span),
                ),
            },
            Value::Float(f) => match method {
                "abs" => Ok(Value::Float(f.abs())),
                "round" => Ok(Value::Float(f.round())),
                "floor" => Ok(Value::Float(f.floor())),
                "ceil" => Ok(Value::Float(f.ceil())),
                "sqrt" => Ok(Value::Float(f.sqrt())),
                "to_int" => Ok(Value::Int(f as i64)),
                "to_str" => Ok(Value::Str(crate::value::format_float(f))),
                _ => Err(
                    BsError::new("R-105", format!("f64 has no method '{}'", method))
                        .with_span(span),
                ),
            },
            Value::Str(s) => match method {
                "len" => Ok(Value::Int(s.chars().count() as i64)),
                "trim" => Ok(Value::Str(s.trim().to_string())),
                "to_upper" | "upper" => Ok(Value::Str(s.to_uppercase())),
                "to_lower" | "lower" => Ok(Value::Str(s.to_lowercase())),
                "contains" => {
                    let sub = args.first().map(|v| v.display_str()).unwrap_or_default();
                    Ok(Value::Bool(s.contains(&sub)))
                }
                "starts_with" => {
                    let sub = args.first().map(|v| v.display_str()).unwrap_or_default();
                    Ok(Value::Bool(s.starts_with(&sub)))
                }
                "ends_with" => {
                    let sub = args.first().map(|v| v.display_str()).unwrap_or_default();
                    Ok(Value::Bool(s.ends_with(&sub)))
                }
                "split" => {
                    let sep = args.first().map(|v| v.display_str()).unwrap_or_default();
                    let parts: Vec<Value> = if sep.is_empty() {
                        s.chars().map(|c| Value::Str(c.to_string())).collect()
                    } else {
                        s.split(&sep).map(|p| Value::Str(p.to_string())).collect()
                    };
                    Ok(Value::List(Rc::new(RefCell::new(parts))))
                }
                "lines" => {
                    let parts: Vec<Value> = s.lines().map(|l| Value::Str(l.to_string())).collect();
                    Ok(Value::List(Rc::new(RefCell::new(parts))))
                }
                "replace" => {
                    let from = args.first().map(|v| v.display_str()).unwrap_or_default();
                    let to = args.get(1).map(|v| v.display_str()).unwrap_or_default();
                    Ok(Value::Str(s.replace(&from, &to)))
                }
                "to_bytes" | "bytes" => Ok(Value::Bytes(s.into_bytes())),
                "parse_int" => match s.trim().parse::<i64>() {
                    Ok(n) => Ok(Value::Result(Ok(Box::new(Value::Int(n))))),
                    Err(e) => Ok(Value::Result(Err(Box::new(Value::Str(e.to_string()))))),
                },
                "parse_float" => match s.trim().parse::<f64>() {
                    Ok(n) => Ok(Value::Result(Ok(Box::new(Value::Float(n))))),
                    Err(e) => Ok(Value::Result(Err(Box::new(Value::Str(e.to_string()))))),
                },
                _ => Err(
                    BsError::new("R-105", format!("str has no method '{}'", method))
                        .with_span(span),
                ),
            },
            Value::Bytes(b) => match method {
                "len" => Ok(Value::Int(b.len() as i64)),
                "decode_utf8" | "decode" => match String::from_utf8(b) {
                    Ok(s) => Ok(Value::Result(Ok(Box::new(Value::Str(s))))),
                    Err(e) => Ok(Value::Result(Err(Box::new(Value::Str(e.to_string()))))),
                },
                _ => Err(
                    BsError::new("R-105", format!("bytes has no method '{}'", method))
                        .with_span(span),
                ),
            },
            Value::List(l) => match method {
                "len" => Ok(Value::Int(l.borrow().len() as i64)),
                "is_empty" => Ok(Value::Bool(l.borrow().is_empty())),
                "push" => {
                    let v = args.into_iter().next().ok_or_else(|| {
                        BsError::new("R-101", "List.push() expects 1 argument").with_span(span)
                    })?;
                    l.borrow_mut().push(v);
                    Ok(Value::UnitLit)
                }
                "pop" => Ok(match l.borrow_mut().pop() {
                    Some(v) => Value::Option(Some(Box::new(v))),
                    None => Value::Option(None),
                }),
                "first" => Ok(match l.borrow().first().cloned() {
                    Some(v) => Value::Option(Some(Box::new(v))),
                    None => Value::Option(None),
                }),
                "last" => Ok(match l.borrow().last().cloned() {
                    Some(v) => Value::Option(Some(Box::new(v))),
                    None => Value::Option(None),
                }),
                "contains" => {
                    let target = args.first().ok_or_else(|| {
                        BsError::new("R-101", "List.contains() expects 1 argument").with_span(span)
                    })?;
                    Ok(Value::Bool(l.borrow().contains(target)))
                }
                "join" => {
                    let sep = args.first().map(|v| v.display_str()).unwrap_or_default();
                    let parts: Vec<String> = l.borrow().iter().map(|v| v.display_str()).collect();
                    Ok(Value::Str(parts.join(&sep)))
                }
                "reverse" => {
                    let mut items = l.borrow().clone();
                    items.reverse();
                    Ok(Value::List(Rc::new(RefCell::new(items))))
                }
                "sort" => {
                    let mut items = l.borrow().clone();
                    items.sort_by(|a, b| match (a, b) {
                        (Value::Int(x), Value::Int(y)) => x.cmp(y),
                        (Value::Float(x), Value::Float(y)) => {
                            x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal)
                        }
                        _ => a.display_str().cmp(&b.display_str()),
                    });
                    Ok(Value::List(Rc::new(RefCell::new(items))))
                }
                "map" => {
                    let func = args.into_iter().next().ok_or_else(|| {
                        BsError::new("R-101", "List.map() expects closure").with_span(span)
                    })?;
                    let items = l.borrow().clone();
                    let mut out = Vec::with_capacity(items.len());
                    for item in items {
                        out.push(self.call_value(func.clone(), vec![item], span)?);
                    }
                    Ok(Value::List(Rc::new(RefCell::new(out))))
                }
                "filter" => {
                    let func = args.into_iter().next().ok_or_else(|| {
                        BsError::new("R-101", "List.filter() expects closure").with_span(span)
                    })?;
                    let items = l.borrow().clone();
                    let mut out = Vec::new();
                    for item in items {
                        let keep = self
                            .call_value(func.clone(), vec![item.clone()], span)?
                            .is_truthy()
                            .map_err(|e| e.with_span(span))?;
                        if keep {
                            out.push(item);
                        }
                    }
                    Ok(Value::List(Rc::new(RefCell::new(out))))
                }
                "reduce" | "fold" => {
                    if args.len() < 2 {
                        return Err(BsError::new(
                            "R-101",
                            "List.reduce(init, fn) expects 2 arguments",
                        )
                        .with_span(span));
                    }
                    let mut acc = args[0].clone();
                    let func = args[1].clone();
                    let items = l.borrow().clone();
                    for item in items {
                        acc = self.call_value(func.clone(), vec![acc, item], span)?;
                    }
                    Ok(acc)
                }
                "any" => {
                    let func = args.into_iter().next().ok_or_else(|| {
                        BsError::new("R-101", "List.any() expects closure").with_span(span)
                    })?;
                    for item in l.borrow().clone() {
                        if self
                            .call_value(func.clone(), vec![item], span)?
                            .is_truthy()
                            .map_err(|e| e.with_span(span))?
                        {
                            return Ok(Value::Bool(true));
                        }
                    }
                    Ok(Value::Bool(false))
                }
                "all" => {
                    let func = args.into_iter().next().ok_or_else(|| {
                        BsError::new("R-101", "List.all() expects closure").with_span(span)
                    })?;
                    for item in l.borrow().clone() {
                        if !self
                            .call_value(func.clone(), vec![item], span)?
                            .is_truthy()
                            .map_err(|e| e.with_span(span))?
                        {
                            return Ok(Value::Bool(false));
                        }
                    }
                    Ok(Value::Bool(true))
                }
                _ => Err(
                    BsError::new("R-105", format!("List has no method '{}'", method))
                        .with_span(span),
                ),
            },
            Value::Map(m) => match method {
                "len" => Ok(Value::Int(m.borrow().len() as i64)),
                "get" => {
                    let key = args.first().ok_or_else(|| {
                        BsError::new("R-101", "Map.get(key) expects 1 argument").with_span(span)
                    })?;
                    Ok(
                        match m
                            .borrow()
                            .iter()
                            .find(|(k, _)| k == key)
                            .map(|(_, v)| v.clone())
                        {
                            Some(v) => Value::Option(Some(Box::new(v))),
                            None => Value::Option(None),
                        },
                    )
                }
                "insert" | "set" => {
                    if args.len() < 2 {
                        return Err(BsError::new("R-101", "Map.insert(k, v) expects 2 args")
                            .with_span(span));
                    }
                    let mut map = m.borrow_mut();
                    if let Some(pos) = map.iter().position(|(k, _)| k == &args[0]) {
                        map[pos].1 = args[1].clone();
                    } else {
                        map.push((args[0].clone(), args[1].clone()));
                    }
                    Ok(Value::UnitLit)
                }
                "remove" => {
                    let key = args.first().ok_or_else(|| {
                        BsError::new("R-101", "Map.remove(key) expects 1 arg").with_span(span)
                    })?;
                    let mut map = m.borrow_mut();
                    if let Some(pos) = map.iter().position(|(k, _)| k == key) {
                        let (_, v) = map.remove(pos);
                        Ok(Value::Option(Some(Box::new(v))))
                    } else {
                        Ok(Value::Option(None))
                    }
                }
                "keys" => {
                    let ks = m.borrow().iter().map(|(k, _)| k.clone()).collect();
                    Ok(Value::List(Rc::new(RefCell::new(ks))))
                }
                "values" => {
                    let vs = m.borrow().iter().map(|(_, v)| v.clone()).collect();
                    Ok(Value::List(Rc::new(RefCell::new(vs))))
                }
                "contains_key" => {
                    let key = args.first().ok_or_else(|| {
                        BsError::new("R-101", "Map.contains_key(key) expects 1 arg").with_span(span)
                    })?;
                    Ok(Value::Bool(m.borrow().iter().any(|(k, _)| k == key)))
                }
                _ => Err(
                    BsError::new("R-105", format!("Map has no method '{}'", method))
                        .with_span(span),
                ),
            },
            Value::Option(opt) => match method {
                "is_some" => Ok(Value::Bool(opt.is_some())),
                "is_none" => Ok(Value::Bool(opt.is_none())),
                "unwrap" => match opt {
                    Some(v) => Ok(*v),
                    None => Err(BsError::new("PANIC", "called unwrap() on None").with_span(span)),
                },
                "unwrap_or" => match opt {
                    Some(v) => Ok(*v),
                    None => Ok(args.into_iter().next().unwrap_or(Value::UnitLit)),
                },
                "map" => match opt {
                    Some(v) => {
                        let func = args.into_iter().next().ok_or_else(|| {
                            BsError::new("R-101", "Option.map() expects closure").with_span(span)
                        })?;
                        let res = self.call_value(func, vec![*v], span)?;
                        Ok(Value::Option(Some(Box::new(res))))
                    }
                    None => Ok(Value::Option(None)),
                },
                "and_then" => match opt {
                    Some(v) => {
                        let func = args.into_iter().next().ok_or_else(|| {
                            BsError::new("R-101", "Option.and_then() expects closure")
                                .with_span(span)
                        })?;
                        self.call_value(func, vec![*v], span)
                    }
                    None => Ok(Value::Option(None)),
                },
                _ => Err(
                    BsError::new("R-105", format!("Option has no method '{}'", method))
                        .with_span(span),
                ),
            },
            Value::Result(res) => match method {
                "is_ok" => Ok(Value::Bool(res.is_ok())),
                "is_err" => Ok(Value::Bool(res.is_err())),
                "ok" => match res {
                    Ok(v) => Ok(Value::Option(Some(v))),
                    Err(_) => Ok(Value::Option(None)),
                },
                "unwrap" => match res {
                    Ok(v) => Ok(*v),
                    Err(e) => Err(BsError::new(
                        "PANIC",
                        format!("unwrap() on Err({})", e.display_repr()),
                    )
                    .with_span(span)),
                },
                "unwrap_or" => match res {
                    Ok(v) => Ok(*v),
                    Err(_) => Ok(args.into_iter().next().unwrap_or(Value::UnitLit)),
                },
                "map" => match res {
                    Ok(v) => {
                        let func = args.into_iter().next().ok_or_else(|| {
                            BsError::new("R-101", "Result.map() expects closure").with_span(span)
                        })?;
                        let out = self.call_value(func, vec![*v], span)?;
                        Ok(Value::Result(Ok(Box::new(out))))
                    }
                    Err(e) => Ok(Value::Result(Err(e))),
                },
                _ => Err(
                    BsError::new("R-105", format!("Result has no method '{}'", method))
                        .with_span(span),
                ),
            },
            other => Err(BsError::new(
                "R-105",
                format!("type '{}' has no method '{}'", other.type_name(), method),
            )
            .with_span(span)),
        }
    }

    fn bind_pattern(
        &mut self,
        pat: &Pattern,
        val: &Value,
        env: &Rc<RefCell<Env>>,
    ) -> BsResult<bool> {
        match pat {
            Pattern::Wildcard => Ok(true),
            Pattern::Ident(name) => {
                env.borrow_mut()
                    .define(name.clone(), val.clone(), false, false);
                Ok(true)
            }
            Pattern::BindAt(name, sub) => {
                if self.bind_pattern(sub, val, env)? {
                    env.borrow_mut()
                        .define(name.clone(), val.clone(), false, false);
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
            Pattern::TypeTest { name, .. } => {
                env.borrow_mut()
                    .define(name.clone(), val.clone(), false, false);
                Ok(true)
            }
            Pattern::Literal(lit_expr) => {
                let lv = self.eval_expr_val(lit_expr, env)?;
                Ok(&lv == val)
            }
            Pattern::Tuple(pats) => {
                let Value::Tuple(elems) = val else {
                    return Ok(false);
                };
                if pats.len() != elems.len() {
                    return Ok(false);
                }
                for (p, e) in pats.iter().zip(elems.iter()) {
                    if !self.bind_pattern(p, e, env)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            Pattern::List(pats) => {
                let Value::List(list) = val else {
                    return Ok(false);
                };
                let elems = list.borrow();
                if pats.len() != elems.len() {
                    return Ok(false);
                }
                for (p, e) in pats.iter().zip(elems.iter()) {
                    if !self.bind_pattern(p, e, env)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            Pattern::Variant {
                enum_name,
                variant,
                fields,
            } => {
                if enum_name.is_none() || enum_name.as_deref() == Some("Option") {
                    if variant == "None" && fields.is_empty() {
                        return Ok(matches!(val, Value::Option(None)));
                    }
                    if variant == "Some" && fields.len() == 1 {
                        if let Value::Option(Some(inner)) = val {
                            return self.bind_pattern(&fields[0], inner, env);
                        }
                        return Ok(false);
                    }
                }
                if enum_name.is_none() || enum_name.as_deref() == Some("Result") {
                    if variant == "Ok" && fields.len() == 1 {
                        if let Value::Result(Ok(inner)) = val {
                            return self.bind_pattern(&fields[0], inner, env);
                        }
                        return Ok(false);
                    }
                    if variant == "Err" && fields.len() == 1 {
                        if let Value::Result(Err(inner)) = val {
                            return self.bind_pattern(&fields[0], inner, env);
                        }
                        return Ok(false);
                    }
                }
                if let Value::Enum {
                    enum_name: ve,
                    variant: vv,
                    fields: vf,
                } = val
                {
                    if enum_name.is_some() && ve.is_some() && enum_name != ve {
                        return Ok(false);
                    }
                    if vv != variant || vf.len() != fields.len() {
                        return Ok(false);
                    }
                    for (p, v) in fields.iter().zip(vf.iter()) {
                        if !self.bind_pattern(p, v, env)? {
                            return Ok(false);
                        }
                    }
                    return Ok(true);
                }
                Ok(false)
            }
            Pattern::Struct { name, fields, .. } => {
                let Value::Struct {
                    name: sname,
                    fields: sfields,
                } = val
                else {
                    return Ok(false);
                };
                if sname != name {
                    return Ok(false);
                }
                let borrow = sfields.borrow();
                for (fname, fpat) in fields {
                    let Some(fv) = borrow.get(fname) else {
                        return Ok(false);
                    };
                    if !self.bind_pattern(fpat, fv, env)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            Pattern::Range {
                start,
                end,
                inclusive,
            } => {
                let sv = self.eval_expr_val(start, env)?;
                let ev = self.eval_expr_val(end, env)?;
                match (val, sv, ev) {
                    (Value::Int(x), Value::Int(a), Value::Int(b)) => Ok(if *inclusive {
                        *x >= a && *x <= b
                    } else {
                        *x >= a && *x < b
                    }),
                    (
                        Value::Quantity { val: x, unit: ux },
                        Value::Quantity { val: a, unit: ua },
                        Value::Quantity { val: b, unit: ub },
                    ) if ux.compatible_with(&ua) && ux.compatible_with(&ub) => {
                        let xc = x * ux.scale;
                        let ac = a * ua.scale;
                        let bc = b * ub.scale;
                        Ok(if *inclusive {
                            xc >= ac && xc <= bc
                        } else {
                            xc >= ac && xc < bc
                        })
                    }
                    _ => Ok(false),
                }
            }
            Pattern::Alt(alts) => {
                for a in alts {
                    let snap = Env::child(env.clone());
                    if self.bind_pattern(a, val, &snap)? {
                        for (k, b) in snap.borrow().vars.iter() {
                            env.borrow_mut()
                                .define(k.clone(), b.value.clone(), false, false);
                        }
                        return Ok(true);
                    }
                }
                Ok(false)
            }
        }
    }
}

fn eval_index(recv: &Value, idx: &Value) -> BsResult<Value> {
    match (recv, idx) {
        (Value::List(l), Value::Int(i)) => {
            let vec = l.borrow();
            let ui = if *i < 0 {
                (vec.len() as i64 + *i) as usize
            } else {
                *i as usize
            };
            vec.get(ui)
                .cloned()
                .ok_or_else(|| BsError::new("R-106", format!("index {} out of bounds", i)))
        }
        (Value::Map(m), key) => m
            .borrow()
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
            .ok_or_else(|| {
                BsError::new(
                    "R-106",
                    format!("key {} not found in map", key.display_repr()),
                )
            }),
        (Value::Store(st), key) => Ok(match st.borrow().rows.iter().find(|(k, _)| k == key) {
            Some((_, v)) => Value::Option(Some(Box::new(v.clone()))),
            None => Value::Option(None),
        }),
        (Value::Str(s), Value::Int(i)) => {
            let chars: Vec<char> = s.chars().collect();
            let ui = if *i < 0 {
                (chars.len() as i64 + *i) as usize
            } else {
                *i as usize
            };
            chars
                .get(ui)
                .copied()
                .map(Value::Char)
                .ok_or_else(|| BsError::new("R-106", format!("string index {} out of bounds", i)))
        }
        (a, b) => Err(BsError::new(
            "T-214",
            format!("cannot index {} with {}", a.type_name(), b.type_name()),
        )),
    }
}

fn apply_compound_op(op: AssignOp, cur: Value, rhs: Value) -> BsResult<Value> {
    match op {
        AssignOp::Assign => Ok(rhs),
        AssignOp::AddAssign => eval_binary(BinOp::Add, cur, rhs),
        AssignOp::SubAssign => eval_binary(BinOp::Sub, cur, rhs),
        AssignOp::MulAssign => eval_binary(BinOp::Mul, cur, rhs),
        AssignOp::DivAssign => eval_binary(BinOp::Div, cur, rhs),
        AssignOp::CoalesceAssign => match cur {
            Value::Option(None) => Ok(rhs),
            other => Ok(other),
        },
    }
}

fn eval_binary(op: BinOp, left: Value, right: Value) -> BsResult<Value> {
    match op {
        BinOp::Eq => Ok(Value::Bool(left == right)),
        BinOp::NotEq => Ok(Value::Bool(left != right)),
        BinOp::Add => match (left, right) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a.wrapping_add(b))),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a + b)),
            (Value::Int(a), Value::Float(b)) => Ok(Value::Float(a as f64 + b)),
            (Value::Float(a), Value::Int(b)) => Ok(Value::Float(a + b as f64)),
            (Value::Str(a), Value::Str(b)) => Ok(Value::Str(format!("{}{}", a, b))),
            (Value::List(a), Value::List(b)) => {
                let va = a.borrow();
                let vb = b.borrow();
                // Elementwise vector addition when both are numeric/quantity lists of same len
                if va.len() == vb.len()
                    && !va.is_empty()
                    && va.iter().all(|x| {
                        matches!(x, Value::Quantity { .. } | Value::Float(_) | Value::Int(_))
                    })
                    && vb.iter().all(|x| {
                        matches!(x, Value::Quantity { .. } | Value::Float(_) | Value::Int(_))
                    })
                {
                    let mut res = Vec::with_capacity(va.len());
                    for (x, y) in va.iter().zip(vb.iter()) {
                        res.push(eval_binary(BinOp::Add, x.clone(), y.clone())?);
                    }
                    return Ok(Value::List(Rc::new(RefCell::new(res))));
                }
                let mut out = va.clone();
                out.extend(vb.iter().cloned());
                Ok(Value::List(Rc::new(RefCell::new(out))))
            }
            (Value::Quantity { val: v1, unit: u1 }, Value::Quantity { val: v2, unit: u2 }) => {
                if !u1.compatible_with(&u2) {
                    return Err(BsError::new(
                        "T-214",
                        format!("dimension mismatch: cannot add '{}' and '{}'", u1, u2),
                    ));
                }
                let converted = v2 * (u2.scale / u1.scale);
                Ok(Value::Quantity {
                    val: v1 + converted,
                    unit: u1,
                })
            }
            (a, b) => Err(BsError::new(
                "T-214",
                format!("cannot add {} and {}", a.type_name(), b.type_name()),
            )),
        },
        BinOp::Sub => match (left, right) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a.wrapping_sub(b))),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a - b)),
            (Value::Int(a), Value::Float(b)) => Ok(Value::Float(a as f64 - b)),
            (Value::Float(a), Value::Int(b)) => Ok(Value::Float(a - b as f64)),
            (Value::List(a), Value::List(b)) => {
                let va = a.borrow();
                let vb = b.borrow();
                if va.len() != vb.len() {
                    return Err(BsError::new(
                        "T-214",
                        "vector length mismatch in subtraction",
                    ));
                }
                let mut res = Vec::with_capacity(va.len());
                for (x, y) in va.iter().zip(vb.iter()) {
                    res.push(eval_binary(BinOp::Sub, x.clone(), y.clone())?);
                }
                Ok(Value::List(Rc::new(RefCell::new(res))))
            }
            (Value::Quantity { val: v1, unit: u1 }, Value::Quantity { val: v2, unit: u2 }) => {
                if !u1.compatible_with(&u2) {
                    return Err(BsError::new(
                        "T-214",
                        format!("dimension mismatch: cannot subtract '{}' and '{}'", u1, u2),
                    ));
                }
                let converted = v2 * (u2.scale / u1.scale);
                Ok(Value::Quantity {
                    val: v1 - converted,
                    unit: u1,
                })
            }
            (a, b) => Err(BsError::new(
                "T-214",
                format!("cannot subtract {} and {}", a.type_name(), b.type_name()),
            )),
        },
        BinOp::Mul => match (left, right) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a.wrapping_mul(b))),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a * b)),
            (Value::Int(a), Value::Float(b)) => Ok(Value::Float(a as f64 * b)),
            (Value::Float(a), Value::Int(b)) => Ok(Value::Float(a * b as f64)),
            (Value::List(a), s @ (Value::Int(_) | Value::Float(_) | Value::Quantity { .. }))
            | (s @ (Value::Int(_) | Value::Float(_) | Value::Quantity { .. }), Value::List(a)) => {
                let mut res = Vec::with_capacity(a.borrow().len());
                for x in a.borrow().iter() {
                    res.push(eval_binary(BinOp::Mul, x.clone(), s.clone())?);
                }
                Ok(Value::List(Rc::new(RefCell::new(res))))
            }
            (Value::Quantity { val, unit }, Value::Int(k))
            | (Value::Int(k), Value::Quantity { val, unit }) => Ok(Value::Quantity {
                val: val * k as f64,
                unit,
            }),
            (Value::Quantity { val, unit }, Value::Float(k))
            | (Value::Float(k), Value::Quantity { val, unit }) => {
                Ok(Value::Quantity { val: val * k, unit })
            }
            (Value::Quantity { val: v1, unit: u1 }, Value::Quantity { val: v2, unit: u2 }) => {
                let prod_unit = u1.mul(&u2)?;
                let canon_val = (v1 * u1.scale) * (v2 * u2.scale);
                if prod_unit.is_dimensionless() {
                    Ok(Value::Float(canon_val))
                } else {
                    Ok(Value::Quantity {
                        val: canon_val,
                        unit: prod_unit,
                    })
                }
            }
            (Value::Str(s), Value::Int(n)) => Ok(Value::Str(s.repeat(n.max(0) as usize))),
            (a, b) => Err(BsError::new(
                "T-214",
                format!("cannot multiply {} and {}", a.type_name(), b.type_name()),
            )),
        },
        BinOp::Div => match (left, right) {
            (Value::Int(_), Value::Int(0)) => Err(BsError::new("R-107", "division by zero")),
            (Value::Int(a), Value::Int(b)) => {
                if a % b == 0 {
                    Ok(Value::Int(a / b))
                } else {
                    Ok(Value::Float(a as f64 / b as f64))
                }
            }
            (Value::Float(a), Value::Float(b)) => {
                if b == 0.0 {
                    Err(BsError::new("R-107", "division by zero"))
                } else {
                    Ok(Value::Float(a / b))
                }
            }
            (Value::Int(a), Value::Float(b)) => Ok(Value::Float(a as f64 / b)),
            (Value::Float(a), Value::Int(b)) => Ok(Value::Float(a / b as f64)),
            (Value::Quantity { val, unit }, Value::Int(k)) => {
                if k == 0 {
                    return Err(BsError::new("R-107", "division by zero"));
                }
                Ok(Value::Quantity {
                    val: val / k as f64,
                    unit,
                })
            }
            (Value::Quantity { val, unit }, Value::Float(k)) => {
                if k == 0.0 {
                    return Err(BsError::new("R-107", "division by zero"));
                }
                Ok(Value::Quantity { val: val / k, unit })
            }
            (Value::Int(k), Value::Quantity { val, unit }) => {
                let q_unit = Unit::dimensionless().div(&unit)?;
                Ok(Value::Quantity {
                    val: (k as f64) / (val * unit.scale),
                    unit: q_unit,
                })
            }
            (Value::Float(k), Value::Quantity { val, unit }) => {
                let q_unit = Unit::dimensionless().div(&unit)?;
                Ok(Value::Quantity {
                    val: k / (val * unit.scale),
                    unit: q_unit,
                })
            }
            (Value::Quantity { val: v1, unit: u1 }, Value::Quantity { val: v2, unit: u2 }) => {
                if v2 == 0.0 {
                    return Err(BsError::new("R-107", "division by zero"));
                }
                let q_unit = u1.div(&u2)?;
                let canon_val = (v1 * u1.scale) / (v2 * u2.scale);
                if q_unit.is_dimensionless() {
                    Ok(Value::Float(canon_val))
                } else {
                    Ok(Value::Quantity {
                        val: canon_val,
                        unit: q_unit,
                    })
                }
            }
            (a, b) => Err(BsError::new(
                "T-214",
                format!("cannot divide {} and {}", a.type_name(), b.type_name()),
            )),
        },
        BinOp::Mod => match (left, right) {
            (Value::Int(a), Value::Int(b)) => {
                if b == 0 {
                    Err(BsError::new("R-107", "modulo by zero"))
                } else {
                    Ok(Value::Int(a % b))
                }
            }
            (a, b) => Ok(Value::Float(a.as_f64()? % b.as_f64()?)),
        },
        BinOp::Pow => match (left, right) {
            (Value::Int(a), Value::Int(b)) if b >= 0 => Ok(Value::Int(a.pow(b as u32))),
            (Value::Quantity { val, unit }, Value::Int(exp)) => {
                let u = unit.pow(exp as i8);
                let v = (val * unit.scale).powi(exp as i32);
                if u.is_dimensionless() {
                    Ok(Value::Float(v))
                } else {
                    Ok(Value::Quantity { val: v, unit: u })
                }
            }
            (a, b) => Ok(Value::Float(a.as_f64()?.powf(b.as_f64()?))),
        },
        BinOp::Lt | BinOp::LtEq | BinOp::Gt | BinOp::GtEq => {
            let ord = compare_vals(&left, &right)?;
            Ok(Value::Bool(match op {
                BinOp::Lt => ord == std::cmp::Ordering::Less,
                BinOp::LtEq => ord != std::cmp::Ordering::Greater,
                BinOp::Gt => ord == std::cmp::Ordering::Greater,
                BinOp::GtEq => ord != std::cmp::Ordering::Less,
                _ => unreachable!(),
            }))
        }
        BinOp::Band => match (left, right) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a & b)),
            (a, b) => Err(BsError::new(
                "T-214",
                format!(
                    "band requires ints, found {} and {}",
                    a.type_name(),
                    b.type_name()
                ),
            )),
        },
        BinOp::Bor => match (left, right) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a | b)),
            (a, b) => Err(BsError::new(
                "T-214",
                format!(
                    "bor requires ints, found {} and {}",
                    a.type_name(),
                    b.type_name()
                ),
            )),
        },
        BinOp::Bxor => match (left, right) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a ^ b)),
            (a, b) => Err(BsError::new(
                "T-214",
                format!(
                    "bxor requires ints, found {} and {}",
                    a.type_name(),
                    b.type_name()
                ),
            )),
        },
        BinOp::And | BinOp::Or | BinOp::Coalesce => unreachable!(),
    }
}

fn compare_vals(left: &Value, right: &Value) -> BsResult<std::cmp::Ordering> {
    match (left, right) {
        (Value::Int(a), Value::Int(b)) => Ok(a.cmp(b)),
        (Value::Float(a), Value::Float(b)) => a
            .partial_cmp(b)
            .ok_or_else(|| BsError::new("R-108", "NaN comparison")),
        (Value::Int(a), Value::Float(b)) => (*a as f64)
            .partial_cmp(b)
            .ok_or_else(|| BsError::new("R-108", "NaN comparison")),
        (Value::Float(a), Value::Int(b)) => a
            .partial_cmp(&(*b as f64))
            .ok_or_else(|| BsError::new("R-108", "NaN comparison")),
        (Value::Str(a), Value::Str(b)) => Ok(a.cmp(b)),
        (Value::Char(a), Value::Char(b)) => Ok(a.cmp(b)),
        (Value::Quantity { val: v1, unit: u1 }, Value::Quantity { val: v2, unit: u2 }) => {
            if !u1.compatible_with(u2) {
                return Err(BsError::new(
                    "T-214",
                    format!("dimension mismatch: cannot compare '{}' and '{}'", u1, u2),
                ));
            }
            let c1 = v1 * u1.scale;
            let c2 = v2 * u2.scale;
            c1.partial_cmp(&c2)
                .ok_or_else(|| BsError::new("R-108", "NaN comparison"))
        }
        (a, b) => Err(BsError::new(
            "T-214",
            format!("cannot compare {} and {}", a.type_name(), b.type_name()),
        )),
    }
}
