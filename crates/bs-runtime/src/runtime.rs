//! BetterScript VM Host Runtime: state management, reactive graph, ACID transactions,
//! Store operations & cascading deletes, capability sandbox, module loading, and method dispatch.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;

use bs_diagnostics::{BsError, BsResult, Span};
use bs_ir::bytecode::{BinOpCode, BytecodeCompiler, BytecodeModule, ModuleDecl, StoreDesc};
use bs_ir::value::{
    format_float, AuditRecord, Binding, CapToken, DerivedNode, EffectNode, Env, FieldInfo,
    NativeCallback, RevocationSet, RuntimeHost, StoreData, TaskState, Value, VariantInfo,
};
use bs_pkg::{ModuleResolver, ResolvedModule};
use bs_stdlib::{install_prelude, load_std_module};
use bs_syntax::ast::{BinOp, Expr, ImportKind, ItemKind, Pattern, Program, RelKind, TypeExpr};
use bs_syntax::parser::Parser;
use bs_units::{parse_unit_with_registry, Rational, UnitRegistry};

use crate::autodiff;
use crate::datalog::DatalogEngine;
use crate::validator;
use crate::vm;

#[derive(Debug, Clone)]
pub struct TestReport {
    pub name: String,
    pub passed: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct StructMeta {
    pub name: String,
    pub fields: Vec<FieldInfo>,
    pub is_linear: bool,
    pub invariants: Vec<Expr>,
    pub invariant_chunks: Vec<usize>,
    pub state_transitions: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct EnumMeta {
    pub name: String,
    pub variants: Vec<VariantInfo>,
    pub is_linear: bool,
}

#[derive(Debug, Clone)]
pub struct TxJournal {
    pub env_before: Vec<(usize, Rc<RefCell<Env>>, String, Value)>,
    pub slot_before: Vec<(usize, Rc<RefCell<Binding>>, Value)>,
    pub store_before: Vec<(usize, Rc<RefCell<StoreData>>, StoreData)>,
}

impl TxJournal {
    pub fn new() -> Self {
        Self {
            env_before: Vec::new(),
            slot_before: Vec::new(),
            store_before: Vec::new(),
        }
    }
}

impl Default for TxJournal {
    fn default() -> Self {
        Self::new()
    }
}

pub type ServiceProxyFn = Rc<RefCell<dyn FnMut(&str, &str, Vec<Value>) -> BsResult<Value>>>;

pub struct Runtime {
    pub global: Rc<RefCell<Env>>,
    pub script_dir: PathBuf,
    pub script_args: Vec<String>,
    pub capture_output: Option<String>,
    pub sandbox_caps: Option<HashSet<String>>,
    pub revocations: RevocationSet,
    pub cap_counter: u64,
    pub audit_log: Vec<AuditRecord>,
    pub deriveds: BTreeMap<String, DerivedNode>,
    pub effects: Vec<EffectNode>,
    pub struct_defs: BTreeMap<String, StructMeta>,
    pub enum_defs: BTreeMap<String, EnumMeta>,
    pub impl_methods: BTreeMap<(String, String), Value>,
    pub on_hooks: Vec<(String, Value)>,
    pub validators: BTreeMap<String, Value>,
    pub cap_handlers: Vec<(String, Value)>,
    pub resolver: Option<ModuleResolver>,
    pub module_cache: HashMap<PathBuf, Rc<HashMap<String, Value>>>,
    pub loading_modules: HashSet<PathBuf>,
    pub datalog: DatalogEngine,
    pub units: UnitRegistry,
    pub active_derived_deps: Option<BTreeSet<String>>,
    pub view_read_tracker: Option<BTreeSet<String>>,
    pub dirty_reactive_names: BTreeSet<String>,
    pub service_proxy: Option<ServiceProxyFn>,
    pub remote_services: BTreeSet<String>,
    pub expect_validation_depth: usize,
    pub task_counter: u64,
    pub chunks: Vec<(Rc<BytecodeModule>, usize)>,
    pub unit_chunks: Vec<(std::sync::Arc<bs_ir::executable::ExecutableUnit>, usize)>,
    pub fuel_limit: Option<u64>,
    pub instructions_executed: u64,
    pub heap_object_limit: Option<usize>,
    pub allocated_objects: usize,
    pub tx_stack: Vec<TxJournal>,
    pub pending_effects: bool,
    pub rel_field_names: BTreeMap<String, Vec<String>>,
    pub refinements: BTreeMap<String, (TypeExpr, Option<usize>)>,
}

impl Runtime {
    pub fn new(script_dir: PathBuf) -> Self {
        let global = Rc::new(RefCell::new(Env::new(None)));
        install_prelude(&global);
        Self {
            global,
            script_dir,
            script_args: Vec::new(),
            capture_output: None,
            sandbox_caps: None,
            revocations: RevocationSet::default(),
            cap_counter: 1,
            audit_log: Vec::new(),
            deriveds: BTreeMap::new(),
            effects: Vec::new(),
            struct_defs: BTreeMap::new(),
            enum_defs: BTreeMap::new(),
            impl_methods: BTreeMap::new(),
            on_hooks: Vec::new(),
            validators: BTreeMap::new(),
            cap_handlers: Vec::new(),
            resolver: None,
            module_cache: HashMap::new(),
            loading_modules: HashSet::new(),
            datalog: DatalogEngine::new(),
            units: UnitRegistry::new(),
            active_derived_deps: None,
            view_read_tracker: None,
            dirty_reactive_names: BTreeSet::new(),
            service_proxy: None,
            remote_services: BTreeSet::new(),
            expect_validation_depth: 0,
            task_counter: 1,
            chunks: Vec::new(),
            unit_chunks: Vec::new(),
            fuel_limit: None,
            instructions_executed: 0,
            heap_object_limit: None,
            allocated_objects: 0,
            tx_stack: Vec::new(),
            pending_effects: false,
            rel_field_names: BTreeMap::new(),
            refinements: BTreeMap::new(),
        }
    }

    pub fn with_resolver(mut self, resolver: ModuleResolver) -> Self {
        self.resolver = Some(resolver);
        self
    }

    pub fn set_sandbox_caps(&mut self, caps: HashSet<String>) {
        self.sandbox_caps = Some(caps);
    }

    pub fn set_fuel_limit(&mut self, limit: Option<u64>) {
        self.fuel_limit = limit;
    }

    pub fn set_heap_limit(&mut self, limit: Option<usize>) {
        self.heap_object_limit = limit;
    }

    pub fn tick_fuel(&mut self, span: Span) -> BsResult<()> {
        self.instructions_executed += 1;
        if let Some(limit) = self.fuel_limit {
            if self.instructions_executed > limit {
                return Err(BsError::new(
                    "BSC-FUEL-001",
                    format!("instruction fuel budget exceeded ({limit} instructions)"),
                )
                .with_span(span));
            }
        }
        Ok(())
    }

    pub fn record_alloc(&mut self, span: Span) -> BsResult<()> {
        self.allocated_objects += 1;
        if let Some(limit) = self.heap_object_limit {
            if self.allocated_objects > limit {
                return Err(BsError::new(
                    "BSC-MEM-001",
                    format!("heap object allocation quota exceeded ({limit} objects)"),
                )
                .with_span(span));
            }
        }
        Ok(())
    }

    pub fn eval_unit(
        &mut self,
        unit: std::sync::Arc<bs_ir::executable::ExecutableUnit>,
        run_main: bool,
    ) -> BsResult<Value> {
        crate::bsc_vm::eval_unit(self, unit, run_main)
    }

    pub fn run_unit_tests(
        &mut self,
        unit: std::sync::Arc<bs_ir::executable::ExecutableUnit>,
    ) -> BsResult<Vec<TestReport>> {
        crate::bsc_vm::run_unit_tests(self, unit)
    }

    pub(crate) fn exec_unit_decl(&mut self, name: &str, expr: &str, span: Span) -> BsResult<()> {
        let u = parse_unit_with_registry(expr, &self.units, span)?;
        self.units.register(name.to_string(), u);
        Ok(())
    }

    pub(crate) fn exec_import_decl(
        &mut self,
        decl: &bs_syntax::ast::ImportDecl,
        env: &Rc<RefCell<Env>>,
        span: Span,
    ) -> BsResult<()> {
        self.exec_import(decl, env, span)
    }

    pub fn register_bytecode(&mut self, module: BytecodeModule) -> (Rc<BytecodeModule>, usize) {
        let base = self.chunks.len();
        let mod_rc = Rc::new(module);
        for idx in 0..mod_rc.chunks.len() {
            self.chunks.push((Rc::clone(&mod_rc), idx));
        }
        (mod_rc, base)
    }

    pub fn eval_program(&mut self, prog: &Program, run_main: bool) -> BsResult<Value> {
        let env = Rc::clone(&self.global);
        self.eval_program_in(prog, &env, run_main)
    }

    pub fn eval_program_in(
        &mut self,
        prog: &Program,
        env: &Rc<RefCell<Env>>,
        run_main: bool,
    ) -> BsResult<Value> {
        let bc = BytecodeCompiler::compile_program_optimized(prog)?;
        let (mod_rc, base) = self.register_bytecode(bc);
        let entry_gid = base + mod_rc.entry_chunk;
        let last = vm::run_chunk(self, entry_gid, Rc::clone(env), Vec::new(), Vec::new())?;
        if run_main {
            let main_opt = env.borrow().get_val("main");
            if let Some(main_fn) = main_opt {
                return self.call_value(main_fn, Vec::new(), Span::new(1, 1));
            }
        }
        Ok(last)
    }

    pub fn eval_expr_val(&mut self, expr: &Expr, env: &Rc<RefCell<Env>>) -> BsResult<Value> {
        let bc = BytecodeCompiler::compile_expr_standalone(expr)?;
        let (mod_rc, base) = self.register_bytecode(bc);
        let entry_gid = base + mod_rc.entry_chunk;
        vm::run_chunk(self, entry_gid, Rc::clone(env), Vec::new(), Vec::new())
    }

    pub fn run_tests(&mut self, prog: &Program) -> BsResult<Vec<TestReport>> {
        let bc = BytecodeCompiler::compile_program_optimized(prog)?;
        let (mod_rc, base) = self.register_bytecode(bc);
        let env = Rc::clone(&self.global);
        let entry_gid = base + mod_rc.entry_chunk;
        vm::run_chunk(self, entry_gid, Rc::clone(&env), Vec::new(), Vec::new())?;

        let mut reports = Vec::with_capacity(mod_rc.tests.len());
        for t in &mod_rc.tests {
            let gid = base + t.chunk_id;
            let isolated = Env::child(Rc::clone(&self.global));
            let res = vm::run_chunk(self, gid, isolated, Vec::new(), Vec::new());
            match res {
                Ok(Value::Bool(false)) if t.is_property => reports.push(TestReport {
                    name: t.name.clone(),
                    passed: false,
                    error: Some("TEST-FAIL: property returned false".to_string()),
                }),
                Ok(_) => reports.push(TestReport {
                    name: t.name.clone(),
                    passed: true,
                    error: None,
                }),
                Err(e) => reports.push(TestReport {
                    name: t.name.clone(),
                    passed: false,
                    error: Some(format!("{}: {}", e.code, e.message)),
                }),
            }
        }
        Ok(reports)
    }

    pub fn emit_stdout(&mut self, s: &str, newline: bool) {
        if let Some(buf) = &mut self.capture_output {
            buf.push_str(s);
            if newline {
                buf.push('\n');
            }
        } else if newline {
            println!("{s}");
        } else {
            use std::io::Write;
            print!("{s}");
            let _ = std::io::stdout().flush();
        }
    }

    pub fn next_cap_id(&mut self) -> u64 {
        let id = self.cap_counter;
        self.cap_counter += 1;
        id
    }

    // --- Transaction Journal (ACID rollback) ---

    pub fn begin_transaction(&mut self) {
        self.tx_stack.push(TxJournal::new());
    }

    pub fn commit_transaction(&mut self, span: Span) -> BsResult<()> {
        let Some(top) = self.tx_stack.pop() else {
            return Ok(());
        };
        if let Some(parent) = self.tx_stack.last_mut() {
            for (ptr, env, name, val) in top.env_before {
                if !parent
                    .env_before
                    .iter()
                    .any(|(p, _, n, _)| *p == ptr && n == &name)
                {
                    parent.env_before.push((ptr, env, name, val));
                }
            }
            for (ptr, slot, val) in top.slot_before {
                if !parent.slot_before.iter().any(|(p, _, _)| *p == ptr) {
                    parent.slot_before.push((ptr, slot, val));
                }
            }
            for (ptr, store, data) in top.store_before {
                if !parent.store_before.iter().any(|(p, _, _)| *p == ptr) {
                    parent.store_before.push((ptr, store, data));
                }
            }
        } else if self.pending_effects {
            self.pending_effects = false;
            self.flush_effects(span)?;
        }
        Ok(())
    }

    pub fn rollback_transaction(&mut self) {
        let Some(top) = self.tx_stack.pop() else {
            return;
        };
        for (_, env, name, old_val) in top.env_before.into_iter().rev() {
            if let Some(b) = env.borrow_mut().bindings.get_mut(&name) {
                b.val = old_val;
            }
        }
        for (_, slot, old_val) in top.slot_before.into_iter().rev() {
            slot.borrow_mut().val = old_val;
        }
        for (_, store, old_data) in top.store_before.into_iter().rev() {
            *store.borrow_mut() = old_data;
        }
        for d in self.deriveds.values_mut() {
            d.cached = None;
        }
        if self.tx_stack.is_empty() {
            self.pending_effects = false;
        }
    }

    pub fn record_env_before(&mut self, env: &Rc<RefCell<Env>>, name: &str) {
        if self.tx_stack.is_empty() {
            return;
        }
        if let Some((owner, old_val)) = find_env_owner(env, name) {
            let ptr = Rc::as_ptr(&owner) as usize;
            let top = self.tx_stack.last_mut().unwrap();
            if !top
                .env_before
                .iter()
                .any(|(p, _, n, _)| *p == ptr && n == name)
            {
                top.env_before.push((ptr, owner, name.to_string(), old_val));
            }
        }
    }

    pub fn record_slot_before(&mut self, binding: &Rc<RefCell<Binding>>) {
        if self.tx_stack.is_empty() {
            return;
        }
        let ptr = Rc::as_ptr(binding) as usize;
        let top = self.tx_stack.last_mut().unwrap();
        if !top.slot_before.iter().any(|(p, _, _)| *p == ptr) {
            top.slot_before
                .push((ptr, Rc::clone(binding), binding.borrow().val.clone()));
        }
    }

    pub fn record_store_before(&mut self, store: &Rc<RefCell<StoreData>>) {
        if self.tx_stack.is_empty() {
            return;
        }
        let ptr = Rc::as_ptr(store) as usize;
        let top = self.tx_stack.last_mut().unwrap();
        if !top.store_before.iter().any(|(p, _, _)| *p == ptr) {
            top.store_before
                .push((ptr, Rc::clone(store), store.borrow().clone()));
        }
    }

    // --- Reactivity ---

    pub fn take_dirty_reactive_names(&mut self) -> BTreeSet<String> {
        std::mem::take(&mut self.dirty_reactive_names)
    }

    pub fn set_service_proxy(&mut self, remote_services: BTreeSet<String>, proxy: ServiceProxyFn) {
        self.remote_services = remote_services;
        self.service_proxy = Some(proxy);
    }

    pub fn call_service_method(
        &mut self,
        service: &str,
        method: &str,
        args: Vec<Value>,
        span: Span,
    ) -> BsResult<Value> {
        let Some(Value::Module(map)) = self.global.borrow().get_val(service) else {
            return Err(
                BsError::new("N-101", format!("service '{service}' not found")).with_span(span),
            );
        };
        let fn_val = map.get(method).cloned().ok_or_else(|| {
            BsError::new(
                "N-202",
                format!("service '{service}' has no method '{method}'"),
            )
            .with_span(span)
        })?;
        self.call_value(fn_val, args, span)
    }

    pub fn invalidate_derived(&mut self, changed_name: &str) {
        let mut dirty: BTreeSet<String> = BTreeSet::new();
        dirty.insert(changed_name.to_string());
        self.dirty_reactive_names.insert(changed_name.to_string());
        if changed_name == "*" {
            for (name, d) in &mut self.deriveds {
                if d.deps.is_empty() {
                    d.cached = None;
                    dirty.insert(name.clone());
                    self.dirty_reactive_names.insert(name.clone());
                }
            }
        }
        loop {
            let mut added = false;
            for (name, d) in &mut self.deriveds {
                if !dirty.contains(name)
                    && (d.deps.is_empty() || d.deps.iter().any(|dep| dirty.contains(dep)))
                {
                    d.cached = None;
                    dirty.insert(name.clone());
                    self.dirty_reactive_names.insert(name.clone());
                    added = true;
                }
            }
            if !added {
                break;
            }
        }
    }

    pub fn notify_state_write(&mut self, name: &str, span: Span) -> BsResult<()> {
        self.dirty_reactive_names.insert(name.to_string());
        self.invalidate_derived(name);
        if self.tx_stack.is_empty() {
            self.flush_effects(span)?;
        } else {
            self.pending_effects = true;
        }
        Ok(())
    }

    pub fn read_derived(&mut self, name: &str, _span: Span) -> Option<BsResult<Value>> {
        let node = self.deriveds.get(name)?.clone();
        if let Some(deps) = &mut self.active_derived_deps {
            deps.insert(name.to_string());
            deps.extend(node.deps.iter().cloned());
        }
        if let Some(vdeps) = &mut self.view_read_tracker {
            vdeps.insert(name.to_string());
            vdeps.extend(node.deps.iter().cloned());
        }
        if let Some(cached) = node.cached.clone() {
            return Some(Ok(cached));
        }

        let prev_deps = self.active_derived_deps.replace(BTreeSet::new());
        let chunk_id = node.chunk_id;
        let upvalues = node.upvalues.clone();
        let body = node.body.clone();
        let env = Rc::clone(&node.env);
        let val_res = if let Some(cid) = chunk_id {
            vm::run_chunk(self, cid, Rc::clone(&env), Vec::new(), upvalues)
        } else {
            self.eval_expr_val(&body, &env)
        };
        let collected = self.active_derived_deps.take().unwrap_or_default();
        if let Some(mut parent) = prev_deps {
            for dep in &collected {
                parent.insert(dep.clone());
            }
            self.active_derived_deps = Some(parent);
        }
        if let Some(vdeps) = &mut self.view_read_tracker {
            for dep in &collected {
                vdeps.insert(dep.clone());
            }
        }
        match val_res {
            Ok(v) => {
                if let Some(slot) = self.deriveds.get_mut(name) {
                    slot.cached = Some(v.clone());
                    if !collected.is_empty() {
                        slot.deps = collected;
                    }
                }
                let _ = env.borrow_mut().assign(name, v.clone());
                Some(Ok(v))
            }
            Err(e) => Some(Err(e)),
        }
    }

    pub fn flush_effects(&mut self, span: Span) -> BsResult<()> {
        let _ = span;
        let count = self.effects.len();
        for i in 0..count {
            let eff = self.effects[i].clone();
            let should_run = if let Some(wc) = eff.when_chunk {
                let v = vm::run_chunk(
                    self,
                    wc,
                    Rc::clone(&eff.env),
                    Vec::new(),
                    eff.when_upvalues.clone(),
                )?;
                matches!(v, Value::Bool(true))
            } else if let Some(wexpr) = &eff.when_cond {
                let v = self.eval_expr_val(wexpr, &eff.env)?;
                matches!(v, Value::Bool(true))
            } else {
                true
            };
            if should_run {
                if let Some(bc) = eff.body_chunk {
                    let _ = vm::run_chunk(
                        self,
                        bc,
                        Rc::clone(&eff.env),
                        Vec::new(),
                        eff.body_upvalues.clone(),
                    )?;
                }
            }
        }
        Ok(())
    }

    // --- Capability & Sandbox Checking ---

    pub fn check_capability(&self, cap: &str, span: Span) -> BsResult<()> {
        if let Some(allowed) = &self.sandbox_caps {
            if !allowed.contains(cap) {
                return Err(
                    BsError::new("E-401", format!("capability '{cap}' denied by sandbox"))
                        .with_span(span),
                );
            }
        }
        Ok(())
    }

    pub fn find_cap_handler(&self, cap: &str) -> Option<Value> {
        self.find_cap_handler_idx(cap)
            .map(|i| self.cap_handlers[i].1.clone())
    }

    fn find_cap_handler_idx(&self, cap: &str) -> Option<usize> {
        for (i, (hcap, _)) in self.cap_handlers.iter().enumerate().rev() {
            if hcap == cap || hcap == "*" {
                return Some(i);
            }
        }
        None
    }

    // --- Function & Method Dispatch ---

    pub fn call_value(&mut self, func: Value, args: Vec<Value>, span: Span) -> BsResult<Value> {
        let arg_names = vec![None; args.len()];
        self.call_value_with_names(func, args, &arg_names, span)
    }

    pub fn call_value_with_names(
        &mut self,
        func: Value,
        args: Vec<Value>,
        arg_names: &[Option<String>],
        span: Span,
    ) -> BsResult<Value> {
        match func {
            Value::NativeFn {
                name,
                required_caps,
                func: cb,
            } => {
                // Check capability handlers before sandbox (skip combinators where required_caps is empty).
                if !required_caps.is_empty() {
                    if let Some((mod_or_cap, method)) = name.split_once('.') {
                        if let Some(idx) = self.find_cap_handler_idx(mod_or_cap).or_else(|| {
                            required_caps
                                .iter()
                                .find_map(|c| self.find_cap_handler_idx(c))
                        }) {
                            let entry = self.cap_handlers.remove(idx);
                            let res = self.invoke_cap_handler(entry.1.clone(), method, args, span);
                            let restore_at = idx.min(self.cap_handlers.len());
                            self.cap_handlers.insert(restore_at, entry);
                            return res;
                        }
                    } else {
                        for c in &required_caps {
                            if let Some(idx) = self.find_cap_handler_idx(c) {
                                let entry = self.cap_handlers.remove(idx);
                                let res =
                                    self.invoke_cap_handler(entry.1.clone(), &name, args, span);
                                let restore_at = idx.min(self.cap_handlers.len());
                                self.cap_handlers.insert(restore_at, entry);
                                return res;
                            }
                        }
                    }
                }
                for cap in &required_caps {
                    self.check_capability(cap, span)?;
                    if !self.revocations.revoked_targets.is_empty()
                        && self.revocations.revoked_targets.contains(cap)
                    {
                        return Err(BsError::new(
                            "E-403",
                            format!("capability '{cap}' has been revoked"),
                        )
                        .with_span(span));
                    }
                }
                for a in &args {
                    if let Value::Cap(tok) = a {
                        if self.revocations.is_revoked(tok) {
                            return Err(BsError::new(
                                "E-403",
                                format!("capability token #{} ({}) revoked", tok.id, tok.cap_name),
                            )
                            .with_span(span));
                        }
                    }
                }
                if !required_caps.is_empty() {
                    self.audit_log.push(AuditRecord {
                        kind: "capability_call".to_string(),
                        detail: name.clone(),
                    });
                }
                cb(args, self)
            }
            Value::Closure {
                params,
                body,
                chunk_id,
                upvalues,
                env,
                is_async,
                uses,
                requires_state: _,
                transitions_to: _,
            } => {
                if let Some(caps) = &uses {
                    for c in caps {
                        if self.find_cap_handler(c).is_none() {
                            self.check_capability(c, span)?;
                        }
                    }
                }
                let final_args =
                    self.bind_call_args(&params, chunk_id, &env, args, arg_names, span)?;
                if is_async {
                    let id = self.task_counter;
                    self.task_counter += 1;
                    let state = if let Some(cid) = chunk_id {
                        // Start suspended or run eagerly on await? Run immediately when awaited!
                        // Note: storing Prepared pending closure via wrapper TaskHandle or running directly
                        let val = vm::run_chunk(self, cid, env, final_args, upvalues)?;
                        return Ok(Value::TaskHandle(
                            id,
                            Rc::new(RefCell::new(TaskState::Completed(val))),
                        ));
                    } else {
                        let res = self.eval_closure_ast(&params, &body, &env, final_args)?;
                        TaskState::Completed(res)
                    };
                    return Ok(Value::TaskHandle(id, Rc::new(RefCell::new(state))));
                }
                if let Some(cid) = chunk_id {
                    vm::run_chunk(self, cid, env, final_args, upvalues)
                } else {
                    self.eval_closure_ast(&params, &body, &env, final_args)
                }
            }
            other => Err(BsError::new(
                "T-214",
                format!("cannot call value of type {}", other.type_name()),
            )
            .with_span(span)),
        }
    }

    fn bind_call_args(
        &mut self,
        params: &[bs_syntax::ast::Param],
        chunk_id: Option<usize>,
        env: &Rc<RefCell<Env>>,
        mut args: Vec<Value>,
        arg_names: &[Option<String>],
        span: Span,
    ) -> BsResult<Vec<Value>> {
        // Consume/transfer linear arguments when parameter is not borrowed
        let n_params = params.len();
        let mut slots: Vec<Option<Value>> = vec![None; n_params];
        let mut pos_idx = 0usize;

        for (i, val) in args.drain(..).enumerate() {
            let val = transfer_linear_for_param(val, params.get(pos_idx), span)?;
            if let Some(Some(name)) = arg_names.get(i) {
                if let Some(pidx) = params.iter().position(|p| p.name == *name) {
                    slots[pidx] = Some(val);
                } else {
                    return Err(
                        BsError::new("T-214", format!("unknown named argument '{name}'"))
                            .with_span(span),
                    );
                }
            } else {
                while pos_idx < n_params && slots[pos_idx].is_some() {
                    pos_idx += 1;
                }
                if pos_idx >= n_params {
                    if n_params == 0 {
                        // Tolerate variadic-style closures or check exact arity?
                        return Err(BsError::new(
                            "T-214",
                            format!("expected {n_params} arguments, got more"),
                        )
                        .with_span(span));
                    }
                    return Err(BsError::new(
                        "T-214",
                        format!("too many arguments: expected at most {n_params}"),
                    )
                    .with_span(span));
                }
                slots[pos_idx] = Some(val);
                pos_idx += 1;
            }
        }

        let default_chunks = chunk_id.and_then(|gid| {
            if gid >= crate::bsc_vm::UNIT_CHUNK_BASE {
                let u_idx = gid - crate::bsc_vm::UNIT_CHUNK_BASE;
                let (u, lcid) = self.unit_chunks.get(u_idx)?;
                let base = gid - *lcid;
                u.bundle.fn_extras.get(*lcid).map(|ex| {
                    ex.default_fns
                        .iter()
                        .map(|opt| opt.map(|c| base + c))
                        .collect()
                })
            } else {
                let (m, lid) = self.chunks.get(gid)?;
                let base = gid - *lid;
                Some(
                    m.chunks[*lid]
                        .default_chunks
                        .iter()
                        .map(|opt| opt.map(|c| base + c))
                        .collect::<Vec<_>>(),
                )
            }
        });

        let mut out = Vec::with_capacity(n_params);
        for (i, p) in params.iter().enumerate() {
            if let Some(v) = slots[i].take() {
                out.push(v);
            } else if let Some(Some(dc)) = default_chunks.as_ref().and_then(|v| v.get(i)) {
                let v = vm::run_chunk(self, *dc, Rc::clone(env), Vec::new(), Vec::new())?;
                out.push(v);
            } else if let Some(def_expr) = &p.default {
                let v = self.eval_expr_val(def_expr, env)?;
                out.push(v);
            } else {
                return Err(BsError::new(
                    "T-214",
                    format!("missing required argument '{}'", p.name),
                )
                .with_span(span));
            }
        }
        Ok(out)
    }

    fn eval_closure_ast(
        &mut self,
        params: &[bs_syntax::ast::Param],
        body: &Expr,
        env: &Rc<RefCell<Env>>,
        args: Vec<Value>,
    ) -> BsResult<Value> {
        let child = Env::child(Rc::clone(env));
        for (p, a) in params.iter().zip(args) {
            child.borrow_mut().define(p.name.clone(), a, false, false);
        }
        self.eval_expr_val(body, &child)
    }

    fn invoke_cap_handler(
        &mut self,
        handler: Value,
        method: &str,
        args: Vec<Value>,
        span: Span,
    ) -> BsResult<Value> {
        match handler {
            Value::Map(m) => {
                let found = {
                    let b = m.borrow();
                    b.iter()
                        .find(|(k, _)| matches!(k, Value::Str(s) if s == method))
                        .map(|(_, v)| v.clone())
                };
                if let Some(f) = found {
                    return self.call_value(f, args, span);
                }
                Err(BsError::new(
                    "R-101",
                    format!("capability handler has no method '{method}'"),
                )
                .with_span(span))
            }
            Value::Struct { fields, .. } => {
                let found = fields.borrow().get(method).cloned();
                if let Some(f) = found {
                    return self.call_value(f, args, span);
                }
                Err(BsError::new(
                    "R-101",
                    format!("capability handler struct has no field '{method}'"),
                )
                .with_span(span))
            }
            Value::Module(m) => {
                if let Some(f) = m.get(method) {
                    return self.call_value(f.clone(), args, span);
                }
                Err(BsError::new(
                    "R-101",
                    format!("capability handler module has no method '{method}'"),
                )
                .with_span(span))
            }
            Value::Closure { .. } | Value::NativeFn { .. } => self.call_value(handler, args, span),
            other => Ok(other),
        }
    }

    pub fn construct_struct(
        &mut self,
        name: &str,
        supplied: Vec<(String, Value)>,
        span: Span,
    ) -> BsResult<Value> {
        // Check if this is Enum.Variant? No, StructLit.
        let meta = self.struct_defs.get(name).cloned();
        let mut fields_map = BTreeMap::new();
        for (k, v) in supplied {
            fields_map.insert(k, v);
        }

        let mut is_linear = false;
        let mut init_state = None;
        let mut invariants = Vec::new();
        let inv_chunks = meta
            .as_ref()
            .map(|m| m.invariant_chunks.clone())
            .unwrap_or_default();
        if let Some(meta) = meta {
            is_linear = meta.is_linear;
            invariants = meta.invariants;
            if let Some(first_state) = meta.state_transitions.first() {
                init_state = Some(first_state.clone());
            }
            for fi in meta.fields {
                if let std::collections::btree_map::Entry::Vacant(e) = fields_map.entry(fi.name) {
                    if let Some(dc) = fi.default_chunk {
                        let env = Rc::clone(&self.global);
                        let v = vm::run_chunk(self, dc, env, Vec::new(), Vec::new())?;
                        e.insert(v);
                    } else if let Some(expr) = &fi.default {
                        let env = Rc::clone(&self.global);
                        let v = self.eval_expr_val(expr, &env)?;
                        e.insert(v);
                    }
                }
            }
        }

        let sv = Value::Struct {
            name: name.to_string(),
            fields: Rc::new(RefCell::new(fields_map.clone())),
            state: Rc::new(RefCell::new(init_state)),
        };

        for inv_cid in inv_chunks {
            let inv_env = Env::child(Rc::clone(&self.global));
            for (fk, fv) in &fields_map {
                inv_env
                    .borrow_mut()
                    .define(fk.clone(), fv.clone(), false, false);
            }
            inv_env
                .borrow_mut()
                .define("self".to_string(), sv.clone(), false, false);
            let res = vm::run_chunk(self, inv_cid, inv_env, Vec::new(), Vec::new())?;
            if !matches!(res, Value::Bool(true)) {
                return Err(
                    BsError::new("V-301", format!("struct '{name}' invariant violated"))
                        .with_span(span),
                );
            }
        }
        for inv in &invariants {
            let inv_env = Env::child(Rc::clone(&self.global));
            for (fk, fv) in &fields_map {
                inv_env
                    .borrow_mut()
                    .define(fk.clone(), fv.clone(), false, false);
            }
            inv_env
                .borrow_mut()
                .define("self".to_string(), sv.clone(), false, false);
            let res = self.eval_expr_val(inv, &inv_env)?;
            if !matches!(res, Value::Bool(true)) {
                return Err(
                    BsError::new("V-301", format!("struct '{name}' invariant violated"))
                        .with_span(span),
                );
            }
        }

        if is_linear {
            Ok(Value::Linear(Box::new(sv), Rc::new(RefCell::new(false))))
        } else {
            Ok(sv)
        }
    }

    pub fn exec_decl(
        &mut self,
        decl: &ModuleDecl,
        env: &Rc<RefCell<Env>>,
        span: Span,
    ) -> BsResult<()> {
        match decl {
            ModuleDecl::Import { decl, span } => self.exec_import(decl, env, *span),
            ModuleDecl::UnitDecl { name, expr, span } => {
                let u = parse_unit_with_registry(expr, &self.units, *span)?;
                self.units.register(name.clone(), u);
                Ok(())
            }
            ModuleDecl::Struct {
                name,
                fields,
                is_linear,
                invariants,
                invariant_chunks,
                state_transitions,
            } => {
                let base_offset = self
                    .chunks
                    .iter()
                    .position(|(m, _)| {
                        m.decls
                            .iter()
                            .any(|d| matches!(d, ModuleDecl::Struct { name: n, .. } if n == name))
                    })
                    .unwrap_or(0);
                // Find global chunk ids carefully via current active chunk base if available;
                // callers in VM resolve chunk_id using frame.chunk_base!
                let _ = base_offset;
                let fis = fields
                    .iter()
                    .map(|(fnm, cid, expr)| FieldInfo {
                        name: fnm.clone(),
                        default: expr.clone(),
                        default_chunk: *cid,
                    })
                    .collect();
                self.struct_defs.insert(
                    name.clone(),
                    StructMeta {
                        name: name.clone(),
                        fields: fis,
                        is_linear: *is_linear,
                        invariants: invariants.clone(),
                        invariant_chunks: invariant_chunks.clone(),
                        state_transitions: state_transitions.clone(),
                    },
                );
                // Register constructor helper / marker if accessed as type
                Ok(())
            }
            ModuleDecl::Enum {
                name,
                variants,
                is_linear,
            } => {
                let vis: Vec<VariantInfo> = variants
                    .iter()
                    .map(|(vn, ar)| VariantInfo {
                        name: vn.clone(),
                        arity: *ar,
                    })
                    .collect();
                let mut mod_map = HashMap::new();
                for v in &vis {
                    let enum_name = name.clone();
                    let var_name = v.name.clone();
                    let arity = v.arity;
                    let lin = *is_linear;
                    let ctor_val = if arity == 0 {
                        let ev = Value::Enum {
                            name: enum_name.clone(),
                            variant: var_name.clone(),
                            fields: Vec::new(),
                        };
                        if lin {
                            Value::Linear(Box::new(ev), Rc::new(RefCell::new(false)))
                        } else {
                            ev
                        }
                    } else {
                        let en = enum_name.clone();
                        let vn = var_name.clone();
                        let cb: NativeCallback = Rc::new(move |args, _| {
                            let ev = Value::Enum {
                                name: en.clone(),
                                variant: vn.clone(),
                                fields: args,
                            };
                            if lin {
                                Ok(Value::Linear(Box::new(ev), Rc::new(RefCell::new(false))))
                            } else {
                                Ok(ev)
                            }
                        });
                        Value::NativeFn {
                            name: format!("{enum_name}.{var_name}"),
                            required_caps: Vec::new(),
                            func: cb,
                        }
                    };
                    mod_map.insert(var_name.clone(), ctor_val.clone());
                    env.borrow_mut().define(var_name, ctor_val, false, false);
                }
                env.borrow_mut().define(
                    name.clone(),
                    Value::Module(Rc::new(mod_map)),
                    false,
                    false,
                );
                self.enum_defs.insert(
                    name.clone(),
                    EnumMeta {
                        name: name.clone(),
                        variants: vis,
                        is_linear: *is_linear,
                    },
                );
                Ok(())
            }
            ModuleDecl::Validator {
                type_name,
                fn_name,
                body_chunk,
                cost_bound_chunk,
            } => {
                let _ = (type_name, cost_bound_chunk);
                // Registered via vm using frame.chunk_base
                let _ = (fn_name, body_chunk);
                Ok(())
            }
            ModuleDecl::Impl { .. } => Ok(()),
            ModuleDecl::Rel(rel) => {
                let field_names: Vec<String> = rel.params.iter().map(|(n, _)| n.clone()).collect();
                self.rel_field_names.insert(rel.name.clone(), field_names);
                self.datalog.register_rel(rel.clone());
                if let RelKind::Extensional(expr) = &rel.kind {
                    let val = self.eval_expr_val(expr, env)?;
                    if let Value::List(rows) = val {
                        for row in rows.borrow().iter() {
                            let tuple = value_to_fact_row(row);
                            self.datalog.add_fact(&rel.name, tuple);
                        }
                    }
                }
                env.borrow_mut().define(
                    rel.name.clone(),
                    Value::Struct {
                        name: "__Rel".to_string(),
                        fields: Rc::new(RefCell::new(BTreeMap::from([(
                            "name".to_string(),
                            Value::Str(rel.name.clone()),
                        )]))),
                        state: Rc::new(RefCell::new(None)),
                    },
                    false,
                    false,
                );
                let _ = span;
                Ok(())
            }
            ModuleDecl::Session(sess) => {
                env.borrow_mut().define(
                    sess.name.clone(),
                    Value::Str(format!("Session<{}>", sess.name)),
                    false,
                    false,
                );
                Ok(())
            }
            ModuleDecl::Capability(cap) => {
                env.borrow_mut().define(
                    cap.name.clone(),
                    Value::Cap(CapToken {
                        id: self.next_cap_id(),
                        cap_name: cap.name.clone(),
                        scope: cap.scope.clone(),
                        quota_bytes: None,
                        ttl_s: None,
                        delegate_to: None,
                        parent_id: None,
                        ancestors: Vec::new(),
                    }),
                    false,
                    false,
                );
                Ok(())
            }
            ModuleDecl::Migrate { step_chunk, .. } => {
                let _ = vm::run_chunk(self, *step_chunk, Rc::clone(env), Vec::new(), Vec::new())?;
                Ok(())
            }
            // Variants that need `chunk_base` resolution are handled directly in `vm.rs`.
            _ => Ok(()),
        }
    }

    pub fn init_store(
        &mut self,
        desc: &StoreDesc,
        init_val: Value,
        chunk_base: usize,
        env: &Rc<RefCell<Env>>,
    ) -> BsResult<()> {
        let mut store_data = StoreData::new(desc.max_history);
        store_data.name = desc.name.clone();
        store_data.key_field = desc.key_field.clone();
        store_data.invariant = desc.invariant.clone();
        store_data.invariant_chunk = desc.invariant_chunk.map(|c| chunk_base + c);
        store_data.cascade = desc.cascade.clone();

        if let Value::List(items) = init_val {
            for row in items.borrow().iter() {
                let key = extract_row_key(row, &store_data.key_field)
                    .unwrap_or_else(|| Value::Int(store_data.rows.len() as i64));
                self.check_store_invariant(&store_data, row, env, Span::new(1, 1))?;
                store_data.rows.push((key, row.clone()));
            }
        }
        env.borrow_mut().define(
            desc.name.clone(),
            Value::Store(Rc::new(RefCell::new(store_data))),
            true,
            true,
        );
        Ok(())
    }

    pub fn check_store_invariant(
        &mut self,
        store: &StoreData,
        row: &Value,
        env: &Rc<RefCell<Env>>,
        span: Span,
    ) -> BsResult<()> {
        let inv_env = Env::child(Rc::clone(env));
        if let Value::Struct { fields, .. } = row {
            for (fk, fv) in fields.borrow().iter() {
                inv_env
                    .borrow_mut()
                    .define(fk.clone(), fv.clone(), false, false);
            }
        }
        inv_env
            .borrow_mut()
            .define("self".to_string(), row.clone(), false, false);
        inv_env
            .borrow_mut()
            .define("row".to_string(), row.clone(), false, false);

        if let Some(cid) = store.invariant_chunk {
            let res = vm::run_chunk(self, cid, inv_env, vec![row.clone()], Vec::new())?;
            if !matches!(res, Value::Bool(true)) {
                return Err(BsError::new("V-301", "store invariant violated").with_span(span));
            }
        } else if let Some(expr) = &store.invariant {
            let res = self.eval_expr_val(expr, &inv_env)?;
            if !matches!(res, Value::Bool(true)) {
                return Err(BsError::new("V-301", "store invariant violated").with_span(span));
            }
        }
        Ok(())
    }

    pub fn exec_import(
        &mut self,
        decl: &bs_syntax::ast::ImportDecl,
        env: &Rc<RefCell<Env>>,
        span: Span,
    ) -> BsResult<()> {
        let mod_val = self.load_import_module(&decl.from, span)?;
        match &decl.kind {
            ImportKind::Default(alias) | ImportKind::Namespace(alias) => {
                env.borrow_mut()
                    .define(alias.clone(), mod_val, false, false);
            }
            ImportKind::Named(items) => {
                let Value::Module(map) = &mod_val else {
                    return Err(BsError::new(
                        "N-201",
                        format!("cannot import named items from non-module '{}'", decl.from),
                    )
                    .with_span(span));
                };
                for item in items {
                    if item.is_type {
                        continue;
                    }
                    let local_name = item.alias.as_ref().unwrap_or(&item.name).clone();
                    if let Some(val) = map.get(&item.name) {
                        env.borrow_mut()
                            .define(local_name, val.clone(), false, false);
                    } else {
                        return Err(BsError::new(
                            "N-202",
                            format!(
                                "module '{}' has no exported member '{}'",
                                decl.from, item.name
                            ),
                        )
                        .with_span(span));
                    }
                }
            }
        }
        Ok(())
    }

    fn load_import_module(&mut self, spec: &str, span: Span) -> BsResult<Value> {
        if let Some(std_mod) = load_std_module(spec) {
            return Ok(std_mod);
        }
        if spec.starts_with("std/") {
            return Err(
                BsError::new("N-201", format!("unknown standard library module '{spec}'"))
                    .with_span(span),
            );
        }

        let resolved_path = if let Some(resolver) = &self.resolver {
            match resolver.resolve(spec, None)? {
                ResolvedModule::Std(s) => {
                    return load_std_module(&s).ok_or_else(|| {
                        BsError::new("N-201", format!("unknown std module '{s}'")).with_span(span)
                    });
                }
                ResolvedModule::File(p) => p,
            }
        } else {
            resolve_relative_path(&self.script_dir, spec).ok_or_else(|| {
                BsError::new("N-201", format!("cannot resolve module '{spec}'")).with_span(span)
            })?
        };

        let canon = std::fs::canonicalize(&resolved_path).unwrap_or_else(|_| resolved_path.clone());
        if let Some(cached) = self.module_cache.get(&canon) {
            return Ok(Value::Module(Rc::clone(cached)));
        }
        if self.loading_modules.contains(&canon) {
            return Err(BsError::new(
                "N-203",
                format!("circular module import detected for '{}'", canon.display()),
            )
            .with_span(span));
        }

        let source = std::fs::read_to_string(&canon).map_err(|e| {
            BsError::new(
                "N-201",
                format!("failed to read module '{}': {e}", canon.display()),
            )
            .with_span(span)
        })?;
        let prog = Parser::parse_source(&source)?;

        let prev_dir = self.script_dir.clone();
        if let Some(parent) = canon.parent() {
            self.script_dir = parent.to_path_buf();
        }
        self.loading_modules.insert(canon.clone());

        let mod_env = Env::child(Rc::clone(&self.global));
        let eval_res = self.eval_program_in(&prog, &mod_env, false);

        self.loading_modules.remove(&canon);
        self.script_dir = prev_dir;
        eval_res?;

        let exports = Rc::new(extract_module_exports(&prog, &mod_env));
        self.module_cache.insert(canon, Rc::clone(&exports));
        Ok(Value::Module(exports))
    }

    // --- Method & Field & Index Dispatch ---

    pub fn eval_field(&mut self, obj: Value, field: &str, span: Span) -> BsResult<Value> {
        let obj = match obj {
            Value::Linear(inner, consumed) => {
                if *consumed.borrow() {
                    return Err(
                        BsError::new("O-301", "linear value already consumed").with_span(span)
                    );
                }
                *inner
            }
            other => other,
        };
        match obj {
            Value::Struct { fields, state, .. } => {
                if field == "_state" || field == "state" {
                    if let Some(v) = fields.borrow().get(field) {
                        return Ok(v.clone());
                    }
                    return Ok(match &*state.borrow() {
                        Some(s) => Value::Str(s.clone()),
                        None => Value::Option(None),
                    });
                }
                fields.borrow().get(field).cloned().ok_or_else(|| {
                    BsError::new("T-214", format!("struct has no field '{field}'")).with_span(span)
                })
            }
            Value::Module(map) => {
                if let Some(Value::Str(svc_name)) = map.get("__service_name") {
                    if self.remote_services.contains(svc_name) && field != "__service_name" {
                        if let Some(proxy) = self.service_proxy.clone() {
                            let svc = svc_name.clone();
                            let meth = field.to_string();
                            return Ok(Value::NativeFn {
                                name: format!("{svc}.{meth}"),
                                required_caps: Vec::new(),
                                func: Rc::new(move |args, _host| {
                                    (proxy.borrow_mut())(&svc, &meth, args)
                                }),
                            });
                        }
                    }
                }
                map.get(field).cloned().ok_or_else(|| {
                    BsError::new("N-202", format!("module has no export '{field}'")).with_span(span)
                })
            }
            Value::Map(m) => m
                .borrow()
                .iter()
                .find(|(k, _)| matches!(k, Value::Str(s) if s == field))
                .map(|(_, v)| v.clone())
                .ok_or_else(|| {
                    BsError::new("R-102", format!("map has no key '{field}'")).with_span(span)
                }),
            Value::Tuple(elems) => {
                let idx: usize = field.parse().map_err(|_| {
                    BsError::new("T-214", format!("invalid tuple field '{field}'")).with_span(span)
                })?;
                elems.get(idx).cloned().ok_or_else(|| {
                    BsError::new("R-103", format!("tuple index {idx} out of bounds"))
                        .with_span(span)
                })
            }
            Value::Vec(xs) => {
                match field {
                    "x" | "r" => Ok(xs.first().cloned().unwrap_or(Value::Float(0.0))),
                    "y" | "g" => Ok(xs.get(1).cloned().unwrap_or(Value::Float(0.0))),
                    "z" | "b" => Ok(xs.get(2).cloned().unwrap_or(Value::Float(0.0))),
                    "w" | "a" => Ok(xs.get(3).cloned().unwrap_or(Value::Float(0.0))),
                    "len" => Ok(Value::Int(xs.len() as i64)),
                    _ => Err(BsError::new("T-214", format!("Vec has no field '{field}'"))
                        .with_span(span)),
                }
            }
            Value::Quantity { val, unit } => match field {
                "value" | "val" => Ok(Value::Float(val)),
                "unit" => Ok(Value::Str(unit.display.unwrap_or_default())),
                _ => Err(
                    BsError::new("T-214", format!("Quantity has no field '{field}'"))
                        .with_span(span),
                ),
            },
            Value::Uid { tag, id } => {
                match field {
                    "tag" => Ok(Value::Str(tag)),
                    "id" => Ok(Value::Str(id)),
                    _ => Err(BsError::new("T-214", format!("Uid has no field '{field}'"))
                        .with_span(span)),
                }
            }
            Value::Cap(tok) => {
                match field {
                    "id" => Ok(Value::Int(tok.id as i64)),
                    "cap" | "name" => Ok(Value::Str(tok.cap_name)),
                    "scope" => Ok(Value::Option(tok.scope.map(|s| Box::new(Value::Str(s))))),
                    "quota_bytes" => Ok(Value::Option(
                        tok.quota_bytes.map(|q| Box::new(Value::Float(q))),
                    )),
                    "ttl_s" => Ok(Value::Option(tok.ttl_s.map(|t| Box::new(Value::Float(t))))),
                    _ => Err(BsError::new("T-214", format!("Cap has no field '{field}'"))
                        .with_span(span)),
                }
            }
            Value::Str(s) if field == "len" => Ok(Value::Int(s.chars().count() as i64)),
            Value::Bytes(bs) if field == "len" => Ok(Value::Int(bs.len() as i64)),
            Value::List(xs) if field == "len" => Ok(Value::Int(xs.borrow().len() as i64)),
            Value::Set(s) if field == "len" => Ok(Value::Int(s.borrow().len() as i64)),
            Value::Store(st) if field == "len" => Ok(Value::Int(st.borrow().rows.len() as i64)),
            other => Err(BsError::new(
                "T-214",
                format!("cannot access field '{field}' on {}", other.type_name()),
            )
            .with_span(span)),
        }
    }

    pub fn eval_set_field(
        &mut self,
        obj: Value,
        field: &str,
        val: Value,
        span: Span,
    ) -> BsResult<()> {
        let obj = match obj {
            Value::Linear(inner, consumed) => {
                if *consumed.borrow() {
                    return Err(
                        BsError::new("O-301", "linear value already consumed").with_span(span)
                    );
                }
                *inner
            }
            other => other,
        };
        match obj {
            Value::Struct { name, fields, .. } => {
                fields.borrow_mut().insert(field.to_string(), val);
                if let Some(meta) = self.struct_defs.get(&name).cloned() {
                    let snapshot = fields.borrow().clone();
                    for inv_cid in &meta.invariant_chunks {
                        let inv_env = Env::child(Rc::clone(&self.global));
                        for (fk, fv) in &snapshot {
                            inv_env
                                .borrow_mut()
                                .define(fk.clone(), fv.clone(), false, false);
                        }
                        let res = vm::run_chunk(self, *inv_cid, inv_env, Vec::new(), Vec::new())?;
                        if !matches!(res, Value::Bool(true)) {
                            return Err(BsError::new(
                                "V-301",
                                format!("struct '{name}' invariant violated after field mutation"),
                            )
                            .with_span(span));
                        }
                    }
                    for inv in &meta.invariants {
                        let inv_env = Env::child(Rc::clone(&self.global));
                        for (fk, fv) in &snapshot {
                            inv_env
                                .borrow_mut()
                                .define(fk.clone(), fv.clone(), false, false);
                        }
                        let res = self.eval_expr_val(inv, &inv_env)?;
                        if !matches!(res, Value::Bool(true)) {
                            return Err(BsError::new(
                                "V-301",
                                format!("struct '{name}' invariant violated after field mutation"),
                            )
                            .with_span(span));
                        }
                    }
                }
                Ok(())
            }
            Value::Map(m) => {
                let mut b = m.borrow_mut();
                if let Some((_, slot)) = b
                    .iter_mut()
                    .find(|(k, _)| matches!(k, Value::Str(s) if s == field))
                {
                    *slot = val;
                } else {
                    b.push((Value::Str(field.to_string()), val));
                }
                Ok(())
            }
            other => Err(BsError::new(
                "T-214",
                format!("cannot set field '{field}' on {}", other.type_name()),
            )
            .with_span(span)),
        }
    }

    pub fn eval_index(&mut self, target: Value, index: Value, span: Span) -> BsResult<Value> {
        match (target, index) {
            (Value::List(xs), Value::Int(i)) => {
                let b = xs.borrow();
                let idx = if i < 0 { b.len() as i64 + i } else { i };
                if idx < 0 || (idx as usize) >= b.len() {
                    return Err(
                        BsError::new("R-103", format!("list index {i} out of bounds"))
                            .with_span(span),
                    );
                }
                Ok(b[idx as usize].clone())
            }
            (Value::Tuple(xs), Value::Int(i)) => {
                let idx = if i < 0 { xs.len() as i64 + i } else { i };
                if idx < 0 || (idx as usize) >= xs.len() {
                    return Err(
                        BsError::new("R-103", format!("tuple index {i} out of bounds"))
                            .with_span(span),
                    );
                }
                Ok(xs[idx as usize].clone())
            }
            (Value::Vec(xs), Value::Int(i)) => {
                let idx = if i < 0 { xs.len() as i64 + i } else { i };
                if idx < 0 || (idx as usize) >= xs.len() {
                    return Err(
                        BsError::new("R-103", format!("Vec index {i} out of bounds"))
                            .with_span(span),
                    );
                }
                Ok(xs[idx as usize].clone())
            }
            (Value::Map(m), k) => m
                .borrow()
                .iter()
                .find(|(mk, _)| *mk == k)
                .map(|(_, v)| v.clone())
                .ok_or_else(|| {
                    BsError::new("R-103", format!("map key {} not found", k.display_repr()))
                        .with_span(span)
                }),
            (Value::Str(s), Value::Int(i)) => {
                let chars: Vec<char> = s.chars().collect();
                let idx = if i < 0 { chars.len() as i64 + i } else { i };
                if idx < 0 || (idx as usize) >= chars.len() {
                    return Err(
                        BsError::new("R-103", format!("string index {i} out of bounds"))
                            .with_span(span),
                    );
                }
                Ok(Value::Char(chars[idx as usize]))
            }
            (Value::Bytes(bs), Value::Int(i)) => {
                let idx = if i < 0 { bs.len() as i64 + i } else { i };
                if idx < 0 || (idx as usize) >= bs.len() {
                    return Err(
                        BsError::new("R-103", format!("bytes index {i} out of bounds"))
                            .with_span(span),
                    );
                }
                Ok(Value::Int(bs[idx as usize] as i64))
            }
            (t, i) => Err(BsError::new(
                "T-214",
                format!("cannot index {} by {}", t.type_name(), i.type_name()),
            )
            .with_span(span)),
        }
    }

    pub fn eval_set_index(
        &mut self,
        target: Value,
        index: Value,
        val: Value,
        span: Span,
    ) -> BsResult<()> {
        match (target, index) {
            (Value::List(xs), Value::Int(i)) => {
                let mut b = xs.borrow_mut();
                let len = b.len() as i64;
                let idx = if i < 0 { len + i } else { i };
                if idx < 0 || idx >= len {
                    return Err(
                        BsError::new("R-103", format!("list index {i} out of bounds"))
                            .with_span(span),
                    );
                }
                b[idx as usize] = val;
                Ok(())
            }
            (Value::Map(m), k) => {
                let mut b = m.borrow_mut();
                if let Some((_, slot)) = b.iter_mut().find(|(mk, _)| *mk == k) {
                    *slot = val;
                } else {
                    b.push((k, val));
                }
                Ok(())
            }
            (t, i) => Err(BsError::new(
                "T-214",
                format!(
                    "cannot index-assign {} with {}",
                    t.type_name(),
                    i.type_name()
                ),
            )
            .with_span(span)),
        }
    }

    pub fn check_value_refinement(
        &mut self,
        val: &Value,
        ty: &TypeExpr,
        env: &Rc<RefCell<Env>>,
        span: Span,
    ) -> BsResult<()> {
        if let Some(max) = ty.declared_max_size() {
            let len = match val {
                Value::Str(s) => s.len() as u64,
                Value::Bytes(b) => b.len() as u64,
                Value::List(xs) => xs.borrow().len() as u64,
                Value::Store(st) => st.borrow().rows.len() as u64,
                _ => 0,
            };
            if len > max {
                return Err(validator::refinement_failed_error(
                    &format!("size<={max}>"),
                    val,
                    span,
                ));
            }
        }
        if let TypeExpr::Named(name, _) = ty {
            if let Some((_, Some(cid))) = self.refinements.get(name).cloned() {
                let ref_env = Env::child(Rc::clone(env));
                ref_env
                    .borrow_mut()
                    .define("self".to_string(), val.clone(), false, false);
                let ok = vm::run_chunk(self, cid, ref_env, vec![val.clone()], Vec::new())?;
                if !matches!(ok, Value::Bool(true)) {
                    return Err(validator::refinement_failed_error(name, val, span));
                }
            }
        }
        Ok(())
    }

    pub fn eval_method_with_names(
        &mut self,
        recv: Value,
        method: &str,
        args: Vec<Value>,
        arg_names: &[Option<String>],
        span: Span,
    ) -> BsResult<Value> {
        let recv = match recv {
            Value::Linear(inner, consumed) => {
                if method == "is_consumed" {
                    return Ok(Value::Bool(*consumed.borrow()));
                }
                if *consumed.borrow() {
                    return Err(
                        BsError::new("O-301", "linear value already consumed").with_span(span)
                    );
                }
                if method == "consume" {
                    *consumed.borrow_mut() = true;
                    return Ok(*inner);
                }
                *inner
            }
            other => other,
        };

        if let Value::Module(map) = &recv {
            if let Some(Value::Str(svc_name)) = map.get("__service_name") {
                if self.remote_services.contains(svc_name) && method != "__service_name" {
                    if let Some(proxy) = self.service_proxy.clone() {
                        return (proxy.borrow_mut())(svc_name, method, args);
                    }
                }
            }
            let fn_val = map.get(method).cloned().ok_or_else(|| {
                BsError::new("N-202", format!("module has no function '{method}'")).with_span(span)
            })?;
            return self.call_value_with_names(fn_val, args, arg_names, span);
        }

        // Check Validator / impl_methods for Struct/Enum
        if let Value::Struct {
            name,
            fields,
            state,
        } = &recv
        {
            if name == "__Rel" {
                let rel_name = fields
                    .borrow()
                    .get("name")
                    .map(|v| v.display_str())
                    .unwrap_or_default();
                match method {
                    "query" => return self.eval_datalog_query(&rel_name, args, span),
                    // `rel.assert(fact...)` inserts a fact tuple into a relation.
                    "assert" => {
                        let row = if args.len() == 1 {
                            value_to_fact_row(&args[0])
                        } else {
                            args.clone()
                        };
                        self.datalog.add_fact(&rel_name, row);
                        return Ok(Value::UnitLit);
                    }
                    _ => {}
                }
            }
            if let Some(mval) = self
                .impl_methods
                .get(&(name.clone(), method.to_string()))
                .cloned()
            {
                if let Value::Closure {
                    requires_state,
                    transitions_to,
                    ..
                } = &mval
                {
                    if let Some(req) = requires_state {
                        let cur = state.borrow().clone();
                        if cur.as_deref() != Some(req.as_str()) {
                            return Err(BsError::new(
                                "T-472",
                                format!("{name}.{method} requires state @{req}, found {:?}", cur),
                            )
                            .with_span(span));
                        }
                    }
                    let next_state = transitions_to.clone();
                    let mut full_args = Vec::with_capacity(args.len() + 1);
                    full_args.push(recv.clone());
                    full_args.extend(args);
                    let mut full_names = Vec::with_capacity(arg_names.len() + 1);
                    full_names.push(None);
                    full_names.extend_from_slice(arg_names);
                    let out = self.call_value_with_names(mval, full_args, &full_names, span)?;
                    if let Some(next) = next_state {
                        *state.borrow_mut() = Some(next);
                    }
                    return Ok(out);
                }
                let mut full_args = Vec::with_capacity(args.len() + 1);
                full_args.push(recv.clone());
                full_args.extend(args);
                return self.call_value(mval, full_args, span);
            }
        }
        if let Value::Enum { name, .. } = &recv {
            if let Some(mval) = self
                .impl_methods
                .get(&(name.clone(), method.to_string()))
                .cloned()
            {
                let mut full_args = Vec::with_capacity(args.len() + 1);
                full_args.push(recv.clone());
                full_args.extend(args);
                let mut full_names = Vec::with_capacity(arg_names.len() + 1);
                full_names.push(None);
                full_names.extend_from_slice(arg_names);
                return self.call_value_with_names(mval, full_args, &full_names, span);
            }
        }

        match recv {
            Value::Str(s) => self.eval_str_method(&s, method, args, span),
            Value::List(xs) => self.eval_list_method(xs, method, args, span),
            Value::Map(m) => self.eval_map_method(m, method, args, span),
            Value::Set(s) => self.eval_set_method(s, method, args, span),
            Value::Option(opt) => self.eval_option_method(opt, method, args, span),
            Value::Result(res) => self.eval_result_method(res, method, args, span),
            Value::Vec(xs) => self.eval_vec_method(&xs, method, args, span),
            Value::Quantity { val, unit } => match method {
                "to" | "in" => {
                    let target = args.first().map(|v| v.display_str()).ok_or_else(|| {
                        BsError::new("R-101", "quantity.to(unit) expects unit string")
                    })?;
                    let target_unit = parse_unit_with_registry(&target, &self.units, span)?;
                    if !unit.same_dimension(&target_unit) {
                        return Err(BsError::new(
                            "U-201",
                            format!("incompatible conversion to unit '{target}'"),
                        )
                        .with_span(span));
                    }
                    let converted = val * unit.scale / target_unit.scale;
                    Ok(Value::Quantity {
                        val: converted,
                        unit: target_unit,
                    })
                }
                "abs" => Ok(Value::Quantity {
                    val: val.abs(),
                    unit,
                }),
                "value" | "val" => Ok(Value::Float(val)),
                _ => Err(
                    BsError::new("T-214", format!("Quantity has no method '{method}'"))
                        .with_span(span),
                ),
            },
            Value::Store(store) => self.eval_store_method(store, method, args, span),
            Value::TaskHandle(id, state) => match method {
                "cancel" => {
                    *state.borrow_mut() = TaskState::Cancelled;
                    Ok(Value::Bool(true))
                }
                "is_cancelled" => Ok(Value::Bool(matches!(*state.borrow(), TaskState::Cancelled))),
                "is_done" => Ok(Value::Bool(matches!(
                    *state.borrow(),
                    TaskState::Completed(_) | TaskState::Failed(_) | TaskState::Cancelled
                ))),
                "await" => self.await_task_handle(id, state, span),
                _ => Err(
                    BsError::new("T-214", format!("Task has no method '{method}'")).with_span(span),
                ),
            },
            Value::Tuple(xs) => match method {
                "len" => Ok(Value::Int(xs.len() as i64)),
                "get" => {
                    let i = match args.first() {
                        Some(Value::Int(n)) => *n as usize,
                        _ => return Err(BsError::new("T-214", "tuple.get expects Int")),
                    };
                    Ok(Value::Option(xs.get(i).cloned().map(Box::new)))
                }
                _ => Err(
                    BsError::new("T-214", format!("Tuple has no method '{method}'"))
                        .with_span(span),
                ),
            },
            Value::Int(n) => match method {
                "abs" => Ok(Value::Int(n.abs())),
                "to_float" => Ok(Value::Float(n as f64)),
                "to_str" | "to_string" => Ok(Value::Str(n.to_string())),
                _ => Err(
                    BsError::new("T-214", format!("Int has no method '{method}'")).with_span(span),
                ),
            },
            Value::Float(f) => match method {
                "abs" => Ok(Value::Float(f.abs())),
                "sqrt" => Ok(Value::Float(f.sqrt())),
                "floor" => Ok(Value::Float(f.floor())),
                "ceil" => Ok(Value::Float(f.ceil())),
                "round" => Ok(Value::Float(f.round())),
                "to_int" => Ok(Value::Int(f as i64)),
                "to_str" | "to_string" => Ok(Value::Str(format_float(f))),
                _ => Err(
                    BsError::new("T-214", format!("Float has no method '{method}'"))
                        .with_span(span),
                ),
            },
            Value::Cap(tok) => match method {
                "attenuate" => {
                    if self.revocations.is_revoked(&tok) {
                        return Err(BsError::new("E-403", "cannot attenuate revoked capability")
                            .with_span(span));
                    }
                    let mut child = tok.clone();
                    child.ancestors.push(tok.id);
                    child.parent_id = Some(tok.id);
                    child.id = self.next_cap_id();
                    if let Some(arg) = args.first() {
                        match arg {
                            Value::Quantity { val, unit } if unit.is_time() => {
                                child.ttl_s = Some(*val * unit.scale);
                            }
                            Value::Str(s) => {
                                child.scope = Some(s.clone());
                            }
                            other => {
                                child.scope = Some(other.display_str());
                            }
                        }
                    }
                    Ok(Value::Cap(child))
                }
                "delegate" => {
                    if self.revocations.is_revoked(&tok) {
                        return Err(BsError::new("E-403", "cannot delegate revoked capability")
                            .with_span(span));
                    }
                    let mut child = tok.clone();
                    let mut ancestors = tok.ancestors.clone();
                    ancestors.push(tok.id);
                    child.ancestors = ancestors;
                    child.parent_id = Some(tok.id);
                    child.id = self.next_cap_id();
                    if let Some(arg) = args.first() {
                        child.delegate_to = Some(arg.display_str());
                        child.scope = Some(arg.display_str());
                    }
                    Ok(Value::Cap(child))
                }
                "revoke" => {
                    if let Some(Value::Cap(target)) = args.first() {
                        self.revocations.revoke_id(target.id);
                    } else {
                        self.revocations.revoke_id(tok.id);
                    }
                    Ok(Value::UnitLit)
                }
                "use_scoped" => {
                    if self.revocations.is_revoked(&tok) {
                        return Err(BsError::new(
                            "E-403",
                            format!(
                                "capability token #{} ({}) has been revoked",
                                tok.id, tok.cap_name
                            ),
                        )
                        .with_span(span));
                    }
                    self.check_capability(&tok.cap_name, span)?;
                    self.audit_log.push(AuditRecord {
                        kind: "cap_use_scoped".to_string(),
                        detail: format!("{}#{}", tok.cap_name, tok.id),
                    });
                    let scope = tok.scope.unwrap_or_else(|| "*".to_string());
                    Ok(Value::Result(Ok(Box::new(Value::Str(scope)))))
                }
                _ => Err(
                    BsError::new("T-214", format!("Cap has no method '{method}'")).with_span(span),
                ),
            },
            other => Err(BsError::new(
                "T-214",
                format!("{} has no method '{method}'", other.type_name()),
            )
            .with_span(span)),
        }
    }

    fn eval_str_method(
        &self,
        s: &str,
        method: &str,
        args: Vec<Value>,
        span: Span,
    ) -> BsResult<Value> {
        match method {
            "len" => Ok(Value::Int(s.chars().count() as i64)),
            "is_empty" => Ok(Value::Bool(s.is_empty())),
            "trim" => Ok(Value::Str(s.trim().to_string())),
            "trim_start" => Ok(Value::Str(s.trim_start().to_string())),
            "trim_end" => Ok(Value::Str(s.trim_end().to_string())),
            "upper" | "to_upper" => Ok(Value::Str(s.to_uppercase())),
            "lower" | "to_lower" => Ok(Value::Str(s.to_lowercase())),
            "contains" => {
                let needle = args.first().map(|v| v.display_str()).unwrap_or_default();
                Ok(Value::Bool(s.contains(&needle)))
            }
            "starts_with" => {
                let p = args.first().map(|v| v.display_str()).unwrap_or_default();
                Ok(Value::Bool(s.starts_with(&p)))
            }
            "ends_with" => {
                let p = args.first().map(|v| v.display_str()).unwrap_or_default();
                Ok(Value::Bool(s.ends_with(&p)))
            }
            "split" => {
                let sep = args.first().map(|v| v.display_str()).unwrap_or_default();
                let parts = s.split(&sep).map(|p| Value::Str(p.to_string())).collect();
                Ok(Value::List(Rc::new(RefCell::new(parts))))
            }
            "replace" => {
                let from = args.first().map(|v| v.display_str()).unwrap_or_default();
                let to = args.get(1).map(|v| v.display_str()).unwrap_or_default();
                Ok(Value::Str(s.replace(&from, &to)))
            }
            "chars" => Ok(Value::List(Rc::new(RefCell::new(
                s.chars().map(Value::Char).collect(),
            )))),
            "lines" => Ok(Value::List(Rc::new(RefCell::new(
                s.lines().map(|l| Value::Str(l.to_string())).collect(),
            )))),
            "repeat" => {
                let n = match args.first() {
                    Some(Value::Int(k)) => (*k).max(0) as usize,
                    _ => 0,
                };
                Ok(Value::Str(s.repeat(n)))
            }
            "slice" => {
                let chars: Vec<char> = s.chars().collect();
                let start = match args.first() {
                    Some(Value::Int(k)) => (*k).max(0) as usize,
                    _ => 0,
                };
                let end = match args.get(1) {
                    Some(Value::Int(k)) => (*k).max(0) as usize,
                    _ => chars.len(),
                }
                .min(chars.len())
                .max(start);
                Ok(Value::Str(chars[start..end].iter().collect()))
            }
            "parse_int" => match s.trim().parse::<i64>() {
                Ok(n) => Ok(Value::Result(Ok(Box::new(Value::Int(n))))),
                Err(e) => Ok(Value::Result(Err(Box::new(Value::Str(e.to_string()))))),
            },
            "parse_float" => match s.trim().parse::<f64>() {
                Ok(f) => Ok(Value::Result(Ok(Box::new(Value::Float(f))))),
                Err(e) => Ok(Value::Result(Err(Box::new(Value::Str(e.to_string()))))),
            },
            "bytes" => Ok(Value::Bytes(s.as_bytes().to_vec())),
            _ => {
                Err(BsError::new("T-214", format!("Str has no method '{method}'")).with_span(span))
            }
        }
    }

    fn eval_list_method(
        &mut self,
        xs: Rc<RefCell<Vec<Value>>>,
        method: &str,
        args: Vec<Value>,
        span: Span,
    ) -> BsResult<Value> {
        match method {
            "len" => Ok(Value::Int(xs.borrow().len() as i64)),
            "is_empty" => Ok(Value::Bool(xs.borrow().is_empty())),
            "push" => {
                let item = args
                    .into_iter()
                    .next()
                    .ok_or_else(|| BsError::new("R-101", "List.push expects 1 argument"))?;
                xs.borrow_mut().push(item);
                Ok(Value::UnitLit)
            }
            "pop" => Ok(Value::Option(xs.borrow_mut().pop().map(Box::new))),
            "get" => {
                let idx = match args.first() {
                    Some(Value::Int(i)) if *i >= 0 => *i as usize,
                    _ => return Ok(Value::Option(None)),
                };
                Ok(Value::Option(xs.borrow().get(idx).cloned().map(Box::new)))
            }
            "first" => Ok(Value::Option(xs.borrow().first().cloned().map(Box::new))),
            "last" => Ok(Value::Option(xs.borrow().last().cloned().map(Box::new))),
            "contains" => {
                let needle = args.first();
                let found = needle.is_some_and(|n| xs.borrow().iter().any(|x| x == n));
                Ok(Value::Bool(found))
            }
            "clear" => {
                xs.borrow_mut().clear();
                Ok(Value::UnitLit)
            }
            "join" => {
                let sep = args.first().map(|v| v.display_str()).unwrap_or_default();
                let s: Vec<String> = xs.borrow().iter().map(|v| v.display_str()).collect();
                Ok(Value::Str(s.join(&sep)))
            }
            "reverse" => {
                xs.borrow_mut().reverse();
                Ok(Value::UnitLit)
            }
            "reversed" => {
                let mut cloned = xs.borrow().clone();
                cloned.reverse();
                Ok(Value::List(Rc::new(RefCell::new(cloned))))
            }
            "sort" => {
                xs.borrow_mut()
                    .sort_by(|a, b| compare_vals(a, b, span).unwrap_or(std::cmp::Ordering::Equal));
                Ok(Value::UnitLit)
            }
            "sorted" => {
                let mut cloned = xs.borrow().clone();
                cloned
                    .sort_by(|a, b| compare_vals(a, b, span).unwrap_or(std::cmp::Ordering::Equal));
                Ok(Value::List(Rc::new(RefCell::new(cloned))))
            }
            "map" => {
                let f = args
                    .into_iter()
                    .next()
                    .ok_or_else(|| BsError::new("R-101", "List.map expects a function"))?;
                let items = xs.borrow().clone();
                let mut out = Vec::with_capacity(items.len());
                for item in items {
                    out.push(self.call_value(f.clone(), vec![item], span)?);
                }
                Ok(Value::List(Rc::new(RefCell::new(out))))
            }
            "filter" => {
                let f = args
                    .into_iter()
                    .next()
                    .ok_or_else(|| BsError::new("R-101", "List.filter expects a predicate"))?;
                let items = xs.borrow().clone();
                let mut out = Vec::new();
                for item in items {
                    let res = self.call_value(f.clone(), vec![item.clone()], span)?;
                    if matches!(res, Value::Bool(true)) {
                        out.push(item);
                    }
                }
                Ok(Value::List(Rc::new(RefCell::new(out))))
            }
            "find" => {
                let f = args
                    .into_iter()
                    .next()
                    .ok_or_else(|| BsError::new("R-101", "List.find expects a predicate"))?;
                let items = xs.borrow().clone();
                for item in items {
                    let res = self.call_value(f.clone(), vec![item.clone()], span)?;
                    if matches!(res, Value::Bool(true)) {
                        return Ok(Value::Option(Some(Box::new(item))));
                    }
                }
                Ok(Value::Option(None))
            }
            "any" => {
                let f = args
                    .into_iter()
                    .next()
                    .ok_or_else(|| BsError::new("R-101", "List.any expects a predicate"))?;
                let items = xs.borrow().clone();
                for item in items {
                    let res = self.call_value(f.clone(), vec![item], span)?;
                    if matches!(res, Value::Bool(true)) {
                        return Ok(Value::Bool(true));
                    }
                }
                Ok(Value::Bool(false))
            }
            "all" => {
                let f = args
                    .into_iter()
                    .next()
                    .ok_or_else(|| BsError::new("R-101", "List.all expects a predicate"))?;
                let items = xs.borrow().clone();
                for item in items {
                    let res = self.call_value(f.clone(), vec![item], span)?;
                    if !matches!(res, Value::Bool(true)) {
                        return Ok(Value::Bool(false));
                    }
                }
                Ok(Value::Bool(true))
            }
            "reduce" | "fold" => {
                if args.len() < 2 {
                    return Err(
                        BsError::new("R-101", "List.reduce expects (init, fn)").with_span(span)
                    );
                }
                let mut acc = args[0].clone();
                let f = args[1].clone();
                let items = xs.borrow().clone();
                for item in items {
                    acc = self.call_value(f.clone(), vec![acc, item], span)?;
                }
                Ok(acc)
            }
            "flat_map" => {
                let f = args
                    .into_iter()
                    .next()
                    .ok_or_else(|| BsError::new("R-101", "List.flat_map expects a function"))?;
                let items = xs.borrow().clone();
                let mut out = Vec::new();
                for item in items {
                    let res = self.call_value(f.clone(), vec![item], span)?;
                    match res {
                        Value::List(sub) => out.extend(sub.borrow().iter().cloned()),
                        other => out.push(other),
                    }
                }
                Ok(Value::List(Rc::new(RefCell::new(out))))
            }
            "enumerate" => {
                let out: Vec<Value> = xs
                    .borrow()
                    .iter()
                    .enumerate()
                    .map(|(i, v)| Value::Tuple(vec![Value::Int(i as i64), v.clone()]))
                    .collect();
                Ok(Value::List(Rc::new(RefCell::new(out))))
            }
            "slice" => {
                let items = xs.borrow();
                let start = match args.first() {
                    Some(Value::Int(i)) => (*i).max(0) as usize,
                    _ => 0,
                };
                let end = match args.get(1) {
                    Some(Value::Int(i)) => (*i).max(0) as usize,
                    _ => items.len(),
                }
                .min(items.len())
                .max(start);
                Ok(Value::List(Rc::new(RefCell::new(
                    items[start..end].to_vec(),
                ))))
            }
            "take" => {
                let n = match args.first() {
                    Some(Value::Int(i)) => (*i).max(0) as usize,
                    _ => 0,
                };
                let items = xs.borrow();
                let n = n.min(items.len());
                Ok(Value::List(Rc::new(RefCell::new(items[..n].to_vec()))))
            }
            "skip" => {
                let n = match args.first() {
                    Some(Value::Int(i)) => (*i).max(0) as usize,
                    _ => 0,
                };
                let items = xs.borrow();
                let n = n.min(items.len());
                Ok(Value::List(Rc::new(RefCell::new(items[n..].to_vec()))))
            }
            "concat" => {
                let mut out = xs.borrow().clone();
                if let Some(Value::List(other)) = args.first() {
                    out.extend(other.borrow().iter().cloned());
                }
                Ok(Value::List(Rc::new(RefCell::new(out))))
            }
            _ => {
                Err(BsError::new("T-214", format!("List has no method '{method}'")).with_span(span))
            }
        }
    }

    fn eval_map_method(
        &self,
        m: Rc<RefCell<Vec<(Value, Value)>>>,
        method: &str,
        args: Vec<Value>,
        span: Span,
    ) -> BsResult<Value> {
        match method {
            "len" => Ok(Value::Int(m.borrow().len() as i64)),
            "is_empty" => Ok(Value::Bool(m.borrow().is_empty())),
            "get" => {
                let key = args.first();
                let res = key.and_then(|k| {
                    m.borrow()
                        .iter()
                        .find(|(mk, _)| mk == k)
                        .map(|(_, v)| v.clone())
                });
                Ok(Value::Option(res.map(Box::new)))
            }
            "get_or" => {
                let key = args.first();
                let def = args.get(1).cloned().unwrap_or(Value::UnitLit);
                let found = key.and_then(|k| {
                    m.borrow()
                        .iter()
                        .find(|(mk, _)| mk == k)
                        .map(|(_, v)| v.clone())
                });
                Ok(found.unwrap_or(def))
            }
            "set" | "insert" => {
                if args.len() < 2 {
                    return Err(BsError::new("R-101", "Map.set expects (key, val)"));
                }
                let k = args[0].clone();
                let v = args[1].clone();
                let mut b = m.borrow_mut();
                if let Some((_, slot)) = b.iter_mut().find(|(mk, _)| *mk == k) {
                    *slot = v;
                } else {
                    b.push((k, v));
                }
                Ok(Value::UnitLit)
            }
            "remove" => {
                let Some(k) = args.first() else {
                    return Ok(Value::Option(None));
                };
                let mut b = m.borrow_mut();
                if let Some(pos) = b.iter().position(|(mk, _)| mk == k) {
                    let (_, val) = b.remove(pos);
                    Ok(Value::Option(Some(Box::new(val))))
                } else {
                    Ok(Value::Option(None))
                }
            }
            "contains_key" | "has" => {
                let has = args
                    .first()
                    .is_some_and(|k| m.borrow().iter().any(|(mk, _)| mk == k));
                Ok(Value::Bool(has))
            }
            "keys" => Ok(Value::List(Rc::new(RefCell::new(
                m.borrow().iter().map(|(k, _)| k.clone()).collect(),
            )))),
            "values" => Ok(Value::List(Rc::new(RefCell::new(
                m.borrow().iter().map(|(_, v)| v.clone()).collect(),
            )))),
            "entries" => Ok(Value::List(Rc::new(RefCell::new(
                m.borrow()
                    .iter()
                    .map(|(k, v)| Value::Tuple(vec![k.clone(), v.clone()]))
                    .collect(),
            )))),
            "clear" => {
                m.borrow_mut().clear();
                Ok(Value::UnitLit)
            }
            _ => {
                Err(BsError::new("T-214", format!("Map has no method '{method}'")).with_span(span))
            }
        }
    }

    fn eval_set_method(
        &self,
        s: Rc<RefCell<Vec<Value>>>,
        method: &str,
        args: Vec<Value>,
        span: Span,
    ) -> BsResult<Value> {
        match method {
            "len" => Ok(Value::Int(s.borrow().len() as i64)),
            "is_empty" => Ok(Value::Bool(s.borrow().is_empty())),
            "add" | "insert" => {
                if let Some(v) = args.into_iter().next() {
                    let mut b = s.borrow_mut();
                    if !b.contains(&v) {
                        b.push(v);
                        return Ok(Value::Bool(true));
                    }
                }
                Ok(Value::Bool(false))
            }
            "remove" => {
                if let Some(v) = args.first() {
                    let mut b = s.borrow_mut();
                    if let Some(pos) = b.iter().position(|x| x == v) {
                        b.remove(pos);
                        return Ok(Value::Bool(true));
                    }
                }
                Ok(Value::Bool(false))
            }
            "contains" | "has" => {
                let has = args
                    .first()
                    .is_some_and(|v| s.borrow().iter().any(|x| x == v));
                Ok(Value::Bool(has))
            }
            "to_list" => Ok(Value::List(Rc::new(RefCell::new(s.borrow().clone())))),
            "union" => {
                let mut out = s.borrow().clone();
                if let Some(Value::Set(other)) = args.first() {
                    for x in other.borrow().iter() {
                        if !out.iter().any(|y| y == x) {
                            out.push(x.clone());
                        }
                    }
                }
                Ok(Value::Set(Rc::new(RefCell::new(out))))
            }
            "intersect" | "intersection" => {
                let mut out = Vec::new();
                if let Some(Value::Set(other)) = args.first() {
                    let ob = other.borrow();
                    for x in s.borrow().iter() {
                        if ob.iter().any(|y| y == x) {
                            out.push(x.clone());
                        }
                    }
                }
                Ok(Value::Set(Rc::new(RefCell::new(out))))
            }
            "diff" | "difference" => {
                let mut out = Vec::new();
                if let Some(Value::Set(other)) = args.first() {
                    let ob = other.borrow();
                    for x in s.borrow().iter() {
                        if !ob.iter().any(|y| y == x) {
                            out.push(x.clone());
                        }
                    }
                }
                Ok(Value::Set(Rc::new(RefCell::new(out))))
            }
            "clear" => {
                s.borrow_mut().clear();
                Ok(Value::UnitLit)
            }
            _ => {
                Err(BsError::new("T-214", format!("Set has no method '{method}'")).with_span(span))
            }
        }
    }

    fn eval_option_method(
        &mut self,
        opt: Option<Box<Value>>,
        method: &str,
        args: Vec<Value>,
        span: Span,
    ) -> BsResult<Value> {
        match method {
            "is_some" => Ok(Value::Bool(opt.is_some())),
            "is_none" => Ok(Value::Bool(opt.is_none())),
            "unwrap" => opt.map(|b| *b).ok_or_else(|| {
                BsError::new("R-101", "called Option.unwrap() on None").with_span(span)
            }),
            "unwrap_or" => Ok(opt
                .map(|b| *b)
                .unwrap_or_else(|| args.into_iter().next().unwrap_or(Value::UnitLit))),
            "unwrap_or_else" => match opt {
                Some(v) => Ok(*v),
                None => {
                    let f = args
                        .into_iter()
                        .next()
                        .ok_or_else(|| BsError::new("R-101", "unwrap_or_else expects closure"))?;
                    self.call_value(f, Vec::new(), span)
                }
            },
            "map" => match opt {
                Some(v) => {
                    let f = args
                        .into_iter()
                        .next()
                        .ok_or_else(|| BsError::new("R-101", "Option.map expects function"))?;
                    let res = self.call_value(f, vec![*v], span)?;
                    Ok(Value::Option(Some(Box::new(res))))
                }
                None => Ok(Value::Option(None)),
            },
            "and_then" => match opt {
                Some(v) => {
                    let f = args
                        .into_iter()
                        .next()
                        .ok_or_else(|| BsError::new("R-101", "Option.and_then expects function"))?;
                    self.call_value(f, vec![*v], span)
                }
                None => Ok(Value::Option(None)),
            },
            "ok_or" => match opt {
                Some(v) => Ok(Value::Result(Ok(v))),
                None => Ok(Value::Result(Err(Box::new(
                    args.into_iter().next().unwrap_or(Value::UnitLit),
                )))),
            },
            _ => Err(
                BsError::new("T-214", format!("Option has no method '{method}'")).with_span(span),
            ),
        }
    }

    fn eval_result_method(
        &mut self,
        res: Result<Box<Value>, Box<Value>>,
        method: &str,
        args: Vec<Value>,
        span: Span,
    ) -> BsResult<Value> {
        match method {
            "is_ok" => Ok(Value::Bool(res.is_ok())),
            "is_err" => Ok(Value::Bool(res.is_err())),
            "unwrap" => match res {
                Ok(v) => Ok(*v),
                Err(e) => Err(BsError::new(
                    "R-101",
                    format!("called Result.unwrap() on Err({})", e.display_repr()),
                )
                .with_span(span)),
            },
            "unwrap_err" => match res {
                Err(e) => Ok(*e),
                Ok(v) => Err(BsError::new(
                    "R-101",
                    format!("called Result.unwrap_err() on Ok({})", v.display_repr()),
                )
                .with_span(span)),
            },
            "unwrap_or" => Ok(match res {
                Ok(v) => *v,
                Err(_) => args.into_iter().next().unwrap_or(Value::UnitLit),
            }),
            "map" => match res {
                Ok(v) => {
                    let f = args
                        .into_iter()
                        .next()
                        .ok_or_else(|| BsError::new("R-101", "Result.map expects function"))?;
                    let mapped = self.call_value(f, vec![*v], span)?;
                    Ok(Value::Result(Ok(Box::new(mapped))))
                }
                Err(e) => Ok(Value::Result(Err(e))),
            },
            "map_err" => match res {
                Ok(v) => Ok(Value::Result(Ok(v))),
                Err(e) => {
                    let f = args
                        .into_iter()
                        .next()
                        .ok_or_else(|| BsError::new("R-101", "Result.map_err expects function"))?;
                    let mapped = self.call_value(f, vec![*e], span)?;
                    Ok(Value::Result(Err(Box::new(mapped))))
                }
            },
            "and_then" => match res {
                Ok(v) => {
                    let f = args
                        .into_iter()
                        .next()
                        .ok_or_else(|| BsError::new("R-101", "Result.and_then expects function"))?;
                    self.call_value(f, vec![*v], span)
                }
                Err(e) => Ok(Value::Result(Err(e))),
            },
            "ok" => Ok(Value::Option(res.ok())),
            "err" => Ok(Value::Option(res.err())),
            _ => Err(
                BsError::new("T-214", format!("Result has no method '{method}'")).with_span(span),
            ),
        }
    }

    fn eval_vec_method(
        &self,
        xs: &[Value],
        method: &str,
        args: Vec<Value>,
        span: Span,
    ) -> BsResult<Value> {
        let to_floats = |vals: &[Value]| -> BsResult<Vec<f64>> {
            vals.iter()
                .map(|v| match v {
                    Value::Float(f) => Ok(*f),
                    Value::Int(i) => Ok(*i as f64),
                    other => Err(BsError::new(
                        "T-214",
                        format!("expected numeric Vec element, found {}", other.type_name()),
                    )
                    .with_span(span)),
                })
                .collect()
        };
        match method {
            "len" => Ok(Value::Int(xs.len() as i64)),
            "norm" | "length" | "magnitude" => {
                let fs = to_floats(xs)?;
                let s: f64 = fs.iter().map(|x| x * x).sum();
                Ok(Value::Float(s.sqrt()))
            }
            "normalized" | "normalize" => {
                let fs = to_floats(xs)?;
                let len = fs.iter().map(|x| x * x).sum::<f64>().sqrt();
                if len == 0.0 {
                    Ok(Value::Vec(xs.to_vec()))
                } else {
                    Ok(Value::Vec(
                        fs.into_iter().map(|x| Value::Float(x / len)).collect(),
                    ))
                }
            }
            "dot" => {
                let Some(Value::Vec(other)) = args.first() else {
                    return Err(BsError::new("T-214", "Vec.dot expects Vec").with_span(span));
                };
                let a = to_floats(xs)?;
                let b = to_floats(other)?;
                if a.len() != b.len() {
                    return Err(BsError::new("T-214", "Vec length mismatch in dot").with_span(span));
                }
                Ok(Value::Float(
                    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum(),
                ))
            }
            "cross" => {
                let Some(Value::Vec(other)) = args.first() else {
                    return Err(BsError::new("T-214", "Vec.cross expects Vec3").with_span(span));
                };
                let a = to_floats(xs)?;
                let b = to_floats(other)?;
                if a.len() != 3 || b.len() != 3 {
                    return Err(BsError::new("T-214", "Vec.cross requires Vec3").with_span(span));
                }
                Ok(Value::Vec(vec![
                    Value::Float(a[1] * b[2] - a[2] * b[1]),
                    Value::Float(a[2] * b[0] - a[0] * b[2]),
                    Value::Float(a[0] * b[1] - a[1] * b[0]),
                ]))
            }
            "lerp" => {
                let Some(Value::Vec(other)) = args.first() else {
                    return Err(
                        BsError::new("T-214", "Vec.lerp expects (Vec, Float)").with_span(span)
                    );
                };
                let a = to_floats(xs)?;
                let b = to_floats(other)?;
                let t = match args.get(1) {
                    Some(Value::Float(f)) => *f,
                    Some(Value::Int(i)) => *i as f64,
                    _ => 0.0,
                };
                Ok(Value::Vec(
                    a.iter()
                        .zip(b.iter())
                        .map(|(x, y)| Value::Float(x + (y - x) * t))
                        .collect(),
                ))
            }
            "to_list" => Ok(Value::List(Rc::new(RefCell::new(xs.to_vec())))),
            _ => {
                Err(BsError::new("T-214", format!("Vec has no method '{method}'")).with_span(span))
            }
        }
    }

    fn eval_store_method(
        &mut self,
        store: Rc<RefCell<StoreData>>,
        method: &str,
        args: Vec<Value>,
        span: Span,
    ) -> BsResult<Value> {
        let env = Rc::clone(&self.global);
        match method {
            "len" | "count" => Ok(Value::Int(store.borrow().rows.len() as i64)),
            "all" | "rows" => Ok(Value::List(Rc::new(RefCell::new(
                store.borrow().rows.iter().map(|(_, r)| r.clone()).collect(),
            )))),
            "get" => {
                let key = args
                    .first()
                    .ok_or_else(|| BsError::new("R-101", "store.get expects a key"))?;
                let found = store
                    .borrow()
                    .rows
                    .iter()
                    .find(|(k, _)| k == key)
                    .map(|(_, v)| v.clone());
                Ok(Value::Option(found.map(Box::new)))
            }
            "insert" | "push" => {
                let row = args
                    .into_iter()
                    .next()
                    .ok_or_else(|| BsError::new("R-101", "store.insert expects a row"))?;
                self.record_store_before(&store);
                let data_clone = store.borrow().clone();
                self.check_store_invariant(&data_clone, &row, &env, span)?;
                let mut sb = store.borrow_mut();
                sb.snapshot();
                let key = extract_row_key(&row, &sb.key_field)
                    .unwrap_or_else(|| Value::Int(sb.rows.len() as i64));
                sb.rows.push((key, row));
                let sname = sb.name.clone();
                drop(sb);
                if !sname.is_empty() {
                    self.notify_state_write(&sname, span)?;
                }
                Ok(Value::UnitLit)
            }
            "upsert" => {
                let row = args
                    .into_iter()
                    .next()
                    .ok_or_else(|| BsError::new("R-101", "store.upsert expects a row"))?;
                self.record_store_before(&store);
                let data_clone = store.borrow().clone();
                self.check_store_invariant(&data_clone, &row, &env, span)?;
                let mut sb = store.borrow_mut();
                sb.snapshot();
                let key = extract_row_key(&row, &sb.key_field)
                    .unwrap_or_else(|| Value::Int(sb.rows.len() as i64));
                if let Some((_, existing)) = sb.rows.iter_mut().find(|(k, _)| *k == key) {
                    *existing = row;
                } else {
                    sb.rows.push((key, row));
                }
                let sname = sb.name.clone();
                drop(sb);
                if !sname.is_empty() {
                    self.notify_state_write(&sname, span)?;
                }
                Ok(Value::UnitLit)
            }
            "update" => {
                if args.len() < 2 {
                    return Err(BsError::new(
                        "R-101",
                        "store.update expects (key, row_or_fn)",
                    ));
                }
                let key = args[0].clone();
                let updater = args[1].clone();
                self.record_store_before(&store);
                let data_clone = store.borrow().clone();
                let pos = store
                    .borrow()
                    .rows
                    .iter()
                    .position(|(k, _)| *k == key)
                    .ok_or_else(|| BsError::new("R-103", "store key not found").with_span(span))?;
                let old_row = store.borrow().rows[pos].1.clone();
                let new_row = match updater {
                    Value::Closure { .. } | Value::NativeFn { .. } => {
                        self.call_value(updater, vec![old_row], span)?
                    }
                    other => other,
                };
                self.check_store_invariant(&data_clone, &new_row, &env, span)?;
                let mut sb = store.borrow_mut();
                sb.snapshot();
                sb.rows[pos].1 = new_row;
                let sname = sb.name.clone();
                drop(sb);
                if !sname.is_empty() {
                    self.notify_state_write(&sname, span)?;
                }
                Ok(Value::UnitLit)
            }
            "remove" | "delete" => {
                let key = args
                    .into_iter()
                    .next()
                    .ok_or_else(|| BsError::new("R-101", "store.remove expects a key"))?;
                self.record_store_before(&store);
                let (removed, cascade, sname) = {
                    let mut sb = store.borrow_mut();
                    let removed = if let Some(pos) = sb.rows.iter().position(|(k, _)| *k == key) {
                        sb.snapshot();
                        Some(sb.rows.remove(pos).1)
                    } else {
                        None
                    };
                    (removed, sb.cascade.clone(), sb.name.clone())
                };
                if removed.is_some() {
                    if let Some((other_store_name, foreign_field)) = cascade {
                        let found = self.global.borrow().get_val(&other_store_name);
                        if let Some(Value::Store(other_st)) = found {
                            self.cascade_remove(other_st, &foreign_field, &key);
                        }
                    }
                    if !sname.is_empty() {
                        self.notify_state_write(&sname, span)?;
                    }
                }
                Ok(Value::Option(removed.map(Box::new)))
            }
            "undo" => {
                self.record_store_before(&store);
                let changed = store.borrow_mut().undo();
                if changed {
                    let sname = store.borrow().name.clone();
                    if !sname.is_empty() {
                        self.notify_state_write(&sname, span)?;
                    }
                }
                Ok(Value::Bool(changed))
            }
            "redo" => {
                self.record_store_before(&store);
                let changed = store.borrow_mut().redo_step();
                if changed {
                    let sname = store.borrow().name.clone();
                    if !sname.is_empty() {
                        self.notify_state_write(&sname, span)?;
                    }
                }
                Ok(Value::Bool(changed))
            }
            "clear" => {
                self.record_store_before(&store);
                let mut sb = store.borrow_mut();
                sb.snapshot();
                sb.rows.clear();
                let sname = sb.name.clone();
                drop(sb);
                if !sname.is_empty() {
                    self.notify_state_write(&sname, span)?;
                }
                Ok(Value::UnitLit)
            }
            "filter" | "where" => {
                let pred = args
                    .into_iter()
                    .next()
                    .ok_or_else(|| BsError::new("R-101", "store.filter expects predicate"))?;
                let rows: Vec<Value> = store.borrow().rows.iter().map(|(_, r)| r.clone()).collect();
                let mut out = Vec::new();
                for r in rows {
                    let ok = self.call_value(pred.clone(), vec![r.clone()], span)?;
                    if matches!(ok, Value::Bool(true)) {
                        out.push(r);
                    }
                }
                Ok(Value::List(Rc::new(RefCell::new(out))))
            }
            "find" => {
                let pred = args
                    .into_iter()
                    .next()
                    .ok_or_else(|| BsError::new("R-101", "store.find expects predicate"))?;
                let rows: Vec<Value> = store.borrow().rows.iter().map(|(_, r)| r.clone()).collect();
                for r in rows {
                    let ok = self.call_value(pred.clone(), vec![r.clone()], span)?;
                    if matches!(ok, Value::Bool(true)) {
                        return Ok(Value::Option(Some(Box::new(r))));
                    }
                }
                Ok(Value::Option(None))
            }
            _ => Err(
                BsError::new("T-214", format!("Store has no method '{method}'")).with_span(span),
            ),
        }
    }

    fn cascade_remove(
        &mut self,
        other_st: Rc<RefCell<StoreData>>,
        foreign_field: &str,
        key: &Value,
    ) {
        self.record_store_before(&other_st);
        let mut removed_keys = Vec::new();
        let next_cascade = {
            let mut sb = other_st.borrow_mut();
            let has_matches = sb
                .rows
                .iter()
                .any(|(_, row)| extract_row_key(row, foreign_field).as_ref() == Some(key));
            if has_matches {
                sb.snapshot();
                let mut kept = Vec::with_capacity(sb.rows.len());
                for (rk, rv) in sb.rows.drain(..) {
                    if extract_row_key(&rv, foreign_field).as_ref() == Some(key) {
                        removed_keys.push(rk);
                    } else {
                        kept.push((rk, rv));
                    }
                }
                sb.rows = kept;
            }
            sb.cascade.clone()
        };
        if let Some((next_name, next_field)) = next_cascade {
            let next_opt = self.global.borrow().get_val(&next_name);
            if let Some(Value::Store(next_st)) = next_opt {
                for rk in &removed_keys {
                    self.cascade_remove(Rc::clone(&next_st), &next_field, rk);
                }
            }
        }
    }

    pub fn eval_datalog_query(
        &mut self,
        rel_name: &str,
        args: Vec<Value>,
        _span: Span,
    ) -> BsResult<Value> {
        let raw_args = if args.len() == 1 {
            match args.into_iter().next().unwrap() {
                Value::List(xs) => xs.borrow().clone(),
                other => vec![other],
            }
        } else {
            args
        };
        let bound: Vec<Option<Value>> = raw_args
            .into_iter()
            .map(|v| match v {
                Value::Option(opt) => opt.map(|b| *b),
                Value::UnitLit => None,
                Value::Str(ref s) if s == "_" => None,
                other => Some(other),
            })
            .collect();
        let rows = self.datalog.query(rel_name, &bound)?;
        Ok(Value::List(Rc::new(RefCell::new(rows))))
    }

    pub fn await_task_handle(
        &mut self,
        _id: u64,
        state: Rc<RefCell<TaskState>>,
        span: Span,
    ) -> BsResult<Value> {
        let cur = state.borrow().clone();
        match cur {
            TaskState::Completed(v) => Ok(v),
            TaskState::Failed(e) => Err(e),
            TaskState::Cancelled => {
                Err(BsError::new("R-604", "awaited task was cancelled").with_span(span))
            }
            TaskState::Pending {
                chunk_id,
                env,
                upvalues,
            } => {
                let res = vm::run_chunk(self, chunk_id, env, Vec::new(), upvalues);
                match &res {
                    Ok(v) => *state.borrow_mut() = TaskState::Completed(v.clone()),
                    Err(e) => *state.borrow_mut() = TaskState::Failed(e.clone()),
                }
                res
            }
        }
    }

    pub fn compute_grad(&mut self, func: Value, at: Option<Value>, span: Span) -> BsResult<Value> {
        let Value::Closure {
            params,
            body,
            chunk_id,
            ..
        } = func
        else {
            return Err(BsError::new("T-214", "grad() requires a function").with_span(span));
        };
        let pnames: Vec<String> = params.iter().map(|p| p.name.clone()).collect();
        let body_clone = body.clone();
        let eval_cb: NativeCallback = if let Some(cid) = chunk_id {
            if cid >= crate::bsc_vm::UNIT_CHUNK_BASE {
                Rc::new(move |call_args, host| host.eval_unit_grad(cid, &pnames, &call_args))
            } else {
                Rc::new(move |call_args, host| {
                    host.compute_gradient(&pnames, &body_clone, &call_args)
                })
            }
        } else {
            Rc::new(move |call_args, host| host.compute_gradient(&pnames, &body_clone, &call_args))
        };
        let grad_fn = Value::NativeFn {
            name: "grad_fn".to_string(),
            required_caps: Vec::new(),
            func: eval_cb,
        };
        if let Some(pt) = at {
            let call_args = match pt {
                Value::Tuple(xs) | Value::Vec(xs) => xs,
                other => vec![other],
            };
            self.call_value(grad_fn, call_args, span)
        } else {
            Ok(grad_fn)
        }
    }

    // --- Binary Operations & Comparisons ---

    pub fn eval_binary_code(op: BinOpCode, a: Value, b: Value, span: Span) -> BsResult<Value> {
        match op {
            BinOpCode::Add => eval_add(a, b, span),
            BinOpCode::Sub => eval_sub(a, b, span),
            BinOpCode::Mul => eval_mul(a, b, span),
            BinOpCode::Div => eval_div(a, b, span),
            BinOpCode::Mod => eval_mod(a, b, span),
            BinOpCode::Pow => eval_pow(a, b, span),
            BinOpCode::Eq => Ok(Value::Bool(a == b)),
            BinOpCode::Ne => Ok(Value::Bool(a != b)),
            BinOpCode::Lt => Ok(Value::Bool(
                compare_vals(&a, &b, span)? == std::cmp::Ordering::Less,
            )),
            BinOpCode::Le => Ok(Value::Bool(
                compare_vals(&a, &b, span)? != std::cmp::Ordering::Greater,
            )),
            BinOpCode::Gt => Ok(Value::Bool(
                compare_vals(&a, &b, span)? == std::cmp::Ordering::Greater,
            )),
            BinOpCode::Ge => Ok(Value::Bool(
                compare_vals(&a, &b, span)? != std::cmp::Ordering::Less,
            )),
            BinOpCode::BitAnd => match (a, b) {
                (Value::Int(x), Value::Int(y)) => Ok(Value::Int(x & y)),
                (x, y) => Err(BsError::new(
                    "T-214",
                    format!(
                        "bitwise & requires Int, found {} & {}",
                        x.type_name(),
                        y.type_name()
                    ),
                )
                .with_span(span)),
            },
            BinOpCode::BitOr => match (a, b) {
                (Value::Int(x), Value::Int(y)) => Ok(Value::Int(x | y)),
                (x, y) => Err(BsError::new(
                    "T-214",
                    format!(
                        "bitwise | requires Int, found {} | {}",
                        x.type_name(),
                        y.type_name()
                    ),
                )
                .with_span(span)),
            },
            BinOpCode::BitXor => match (a, b) {
                (Value::Int(x), Value::Int(y)) => Ok(Value::Int(x ^ y)),
                (x, y) => Err(BsError::new(
                    "T-214",
                    format!(
                        "bitwise ^ requires Int, found {} ^ {}",
                        x.type_name(),
                        y.type_name()
                    ),
                )
                .with_span(span)),
            },
        }
    }

    pub fn eval_binary(op: BinOp, a: Value, b: Value, span: Span) -> BsResult<Value> {
        let code = match op {
            BinOp::Add => BinOpCode::Add,
            BinOp::Sub => BinOpCode::Sub,
            BinOp::Mul => BinOpCode::Mul,
            BinOp::Div => BinOpCode::Div,
            BinOp::Mod => BinOpCode::Mod,
            BinOp::Pow => BinOpCode::Pow,
            BinOp::Eq => BinOpCode::Eq,
            BinOp::NotEq => BinOpCode::Ne,
            BinOp::Lt => BinOpCode::Lt,
            BinOp::LtEq => BinOpCode::Le,
            BinOp::Gt => BinOpCode::Gt,
            BinOp::GtEq => BinOpCode::Ge,
            BinOp::BitAnd => BinOpCode::BitAnd,
            BinOp::BitOr => BinOpCode::BitOr,
            BinOp::BitXor => BinOpCode::BitXor,
            BinOp::And => return Ok(Value::Bool(is_truthy(&a) && is_truthy(&b))),
            BinOp::Or => return Ok(Value::Bool(is_truthy(&a) || is_truthy(&b))),
            BinOp::Coalesce => {
                return Ok(match a {
                    Value::Option(Some(v)) => *v,
                    Value::Option(None) | Value::UnitLit => b,
                    other => other,
                });
            }
        };
        Self::eval_binary_code(code, a, b, span)
    }

    pub fn check_runtime_narrowing(val: &Value, ty: &TypeExpr) -> bool {
        match ty {
            TypeExpr::Unit => matches!(val, Value::UnitLit),
            TypeExpr::Tuple(ts) => match val {
                Value::Tuple(vs) => {
                    vs.len() == ts.len()
                        && vs
                            .iter()
                            .zip(ts.iter())
                            .all(|(v, t)| Self::check_runtime_narrowing(v, t))
                }
                _ => false,
            },
            TypeExpr::List(_) => matches!(val, Value::List(_)),
            TypeExpr::Map(_, _) => matches!(val, Value::Map(_)),
            TypeExpr::Optional(_) => matches!(val, Value::Option(_)),
            TypeExpr::Named(name, _) => match name.as_str() {
                "Int" | "int" => matches!(val, Value::Int(_)),
                "Float" | "float" => matches!(val, Value::Float(_)),
                "Decimal" => matches!(val, Value::Decimal(_)),
                "Bool" | "bool" => matches!(val, Value::Bool(_)),
                "Char" | "char" => matches!(val, Value::Char(_)),
                "Str" | "str" | "String" => matches!(val, Value::Str(_)),
                "Bytes" | "bytes" => matches!(val, Value::Bytes(_)),
                "List" => matches!(val, Value::List(_)),
                "Map" => matches!(val, Value::Map(_)),
                "Set" => matches!(val, Value::Set(_)),
                "Color" => matches!(val, Value::Color(_)),
                _ => match val {
                    Value::Struct { name: sn, .. } | Value::Enum { name: sn, .. } => sn == name,
                    Value::Linear(inner, _) => Self::check_runtime_narrowing(inner, ty),
                    _ => false,
                },
            },
            _ => true,
        }
    }

    pub fn bind_pattern(
        &mut self,
        pat: &Pattern,
        val: &Value,
        env: &Rc<RefCell<Env>>,
    ) -> BsResult<bool> {
        let val = match val {
            Value::Linear(inner, consumed) => {
                if *consumed.borrow() {
                    return Err(BsError::new("O-301", "linear value already consumed"));
                }
                inner.as_ref()
            }
            other => other,
        };
        match pat {
            Pattern::Wildcard => Ok(true),
            Pattern::Ident(name) => {
                if name == "None" {
                    return Ok(matches!(val, Value::Option(None)));
                }
                env.borrow_mut()
                    .define(name.clone(), val.clone(), false, false);
                Ok(true)
            }
            Pattern::Literal(e) => {
                let lv = self.eval_expr_val(e, env)?;
                Ok(*val == lv)
            }
            Pattern::Range {
                start,
                end,
                inclusive,
            } => {
                let sv = self.eval_expr_val(start, env)?;
                let ev = self.eval_expr_val(end, env)?;
                let lo = compare_vals(val, &sv, Span::new(1, 1))? != std::cmp::Ordering::Less;
                let hi_ord = compare_vals(val, &ev, Span::new(1, 1))?;
                let hi = if *inclusive {
                    hi_ord != std::cmp::Ordering::Greater
                } else {
                    hi_ord == std::cmp::Ordering::Less
                };
                Ok(lo && hi)
            }
            Pattern::Tuple(ps) => {
                let Value::Tuple(vs) = val else {
                    return Ok(false);
                };
                if ps.len() != vs.len() {
                    return Ok(false);
                }
                for (p, v) in ps.iter().zip(vs.iter()) {
                    if !self.bind_pattern(p, v, env)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            Pattern::List(ps) => {
                let Value::List(vs) = val else {
                    return Ok(false);
                };
                let b = vs.borrow();
                if ps.len() != b.len() {
                    return Ok(false);
                }
                for (p, v) in ps.iter().zip(b.iter()) {
                    if !self.bind_pattern(p, v, env)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            Pattern::Variant {
                enum_name,
                variant,
                fields,
            } => match (variant.as_str(), val) {
                ("Some", Value::Option(Some(inner))) if fields.len() == 1 => {
                    self.bind_pattern(&fields[0], inner, env)
                }
                ("None", Value::Option(None)) if fields.is_empty() => Ok(true),
                ("Ok", Value::Result(Ok(inner))) if fields.len() == 1 => {
                    self.bind_pattern(&fields[0], inner, env)
                }
                ("Err", Value::Result(Err(inner))) if fields.len() == 1 => {
                    self.bind_pattern(&fields[0], inner, env)
                }
                (
                    _,
                    Value::Enum {
                        name: en,
                        variant: ev,
                        fields: efields,
                    },
                ) => {
                    if let Some(req) = enum_name {
                        if req != en {
                            return Ok(false);
                        }
                    }
                    if ev != variant || efields.len() != fields.len() {
                        return Ok(false);
                    }
                    for (p, v) in fields.iter().zip(efields.iter()) {
                        if !self.bind_pattern(p, v, env)? {
                            return Ok(false);
                        }
                    }
                    Ok(true)
                }
                _ => Ok(false),
            },
            Pattern::Struct { name, fields, .. } => {
                let Value::Struct {
                    name: sn,
                    fields: sf,
                    ..
                } = val
                else {
                    return Ok(false);
                };
                if sn != name {
                    return Ok(false);
                }
                let sfb = sf.borrow();
                for (fnm, fp) in fields {
                    let Some(fv) = sfb.get(fnm) else {
                        return Ok(false);
                    };
                    if !self.bind_pattern(fp, fv, env)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            Pattern::BindAt(name, inner) => {
                if self.bind_pattern(inner, val, env)? {
                    env.borrow_mut()
                        .define(name.clone(), val.clone(), false, false);
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
            Pattern::TypeTest { name, ty } => {
                if Self::check_runtime_narrowing(val, ty) {
                    env.borrow_mut()
                        .define(name.clone(), val.clone(), false, false);
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
            Pattern::Alt(alts) => {
                for a in alts {
                    if self.bind_pattern(a, val, env)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
        }
    }
}

impl RuntimeHost for Runtime {
    fn emit_stdout(&mut self, s: &str, newline: bool) {
        self.emit_stdout(s, newline);
    }

    fn next_cap_id(&mut self) -> u64 {
        self.next_cap_id()
    }

    fn push_audit(&mut self, kind: String, detail: String) {
        self.audit_log.push(AuditRecord { kind, detail });
    }

    fn audit_records(&self) -> Vec<AuditRecord> {
        self.audit_log.clone()
    }

    fn script_args(&self) -> &[String] {
        &self.script_args
    }

    fn call_value(&mut self, func: Value, args: Vec<Value>, span: Span) -> BsResult<Value> {
        self.call_value(func, args, span)
    }

    fn compute_gradient(
        &mut self,
        params: &[String],
        body: &Expr,
        args: &[Value],
    ) -> BsResult<Value> {
        autodiff::compute_gradient(params, body, args)
    }

    fn eval_unit_grad(&mut self, gid: usize, params: &[String], args: &[Value]) -> BsResult<Value> {
        crate::bsc_vm::eval_dual_unit_fn(self, gid, params, args)
    }
}

// --- Pure helper functions ---

pub fn is_truthy(v: &Value) -> bool {
    match v {
        Value::Bool(b) => *b,
        Value::Option(Some(_)) => true,
        Value::Option(None) | Value::UnitLit => false,
        Value::Int(i) => *i != 0,
        _ => true,
    }
}

fn find_env_owner(env: &Rc<RefCell<Env>>, name: &str) -> Option<(Rc<RefCell<Env>>, Value)> {
    let mut cur = Some(Rc::clone(env));
    while let Some(e) = cur {
        let found = e.borrow().bindings.get(name).map(|b| b.val.clone());
        if let Some(val) = found {
            return Some((e, val));
        }
        let next = e.borrow().parent.as_ref().map(Rc::clone);
        cur = next;
    }
    None
}

fn transfer_linear_for_param(
    val: Value,
    param: Option<&bs_syntax::ast::Param>,
    span: Span,
) -> BsResult<Value> {
    let is_borrowed = param
        .and_then(|p| p.ty.as_ref())
        .is_some_and(|t| matches!(t, TypeExpr::Borrow { .. }));
    match val {
        Value::Linear(inner, consumed) => {
            if *consumed.borrow() {
                return Err(BsError::new("O-301", "linear value already consumed").with_span(span));
            }
            if is_borrowed {
                Ok(Value::Linear(inner, consumed))
            } else {
                *consumed.borrow_mut() = true;
                Ok(Value::Linear(inner, Rc::new(RefCell::new(false))))
            }
        }
        other => Ok(other),
    }
}

fn eval_add(a: Value, b: Value, span: Span) -> BsResult<Value> {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => Ok(Value::Int(x.wrapping_add(y))),
        (Value::Float(x), Value::Float(y)) => Ok(Value::Float(x + y)),
        (Value::Int(x), Value::Float(y)) => Ok(Value::Float(x as f64 + y)),
        (Value::Float(x), Value::Int(y)) => Ok(Value::Float(x + y as f64)),
        (Value::Decimal(x), Value::Decimal(y)) => x.add(y).map(Value::Decimal),
        (Value::Str(x), Value::Str(y)) => Ok(Value::Str(format!("{x}{y}"))),
        (Value::List(x), Value::List(y)) => {
            let mut out = x.borrow().clone();
            out.extend(y.borrow().iter().cloned());
            Ok(Value::List(Rc::new(RefCell::new(out))))
        }
        (Value::Vec(x), Value::Vec(y)) if x.len() == y.len() => {
            let mut out = Vec::with_capacity(x.len());
            for (a_el, b_el) in x.into_iter().zip(y) {
                out.push(eval_add(a_el, b_el, span)?);
            }
            Ok(Value::Vec(out))
        }
        (Value::Quantity { val: v1, unit: u1 }, Value::Quantity { val: v2, unit: u2 }) => {
            if !u1.same_dimension(&u2) {
                return Err(BsError::new(
                    "U-201",
                    "cannot add quantities of incompatible dimensions",
                )
                .with_span(span));
            }
            let rhs_scaled = v2 * u2.scale / u1.scale;
            Ok(Value::Quantity {
                val: v1 + rhs_scaled,
                unit: u1,
            })
        }
        (x, y) => Err(BsError::new(
            "T-214",
            format!("cannot add {} and {}", x.type_name(), y.type_name()),
        )
        .with_span(span)),
    }
}

fn eval_sub(a: Value, b: Value, span: Span) -> BsResult<Value> {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => Ok(Value::Int(x.wrapping_sub(y))),
        (Value::Float(x), Value::Float(y)) => Ok(Value::Float(x - y)),
        (Value::Int(x), Value::Float(y)) => Ok(Value::Float(x as f64 - y)),
        (Value::Float(x), Value::Int(y)) => Ok(Value::Float(x - y as f64)),
        (Value::Decimal(x), Value::Decimal(y)) => x.sub(y).map(Value::Decimal),
        (Value::Vec(x), Value::Vec(y)) if x.len() == y.len() => {
            let mut out = Vec::with_capacity(x.len());
            for (a_el, b_el) in x.into_iter().zip(y) {
                out.push(eval_sub(a_el, b_el, span)?);
            }
            Ok(Value::Vec(out))
        }
        (Value::Quantity { val: v1, unit: u1 }, Value::Quantity { val: v2, unit: u2 }) => {
            if !u1.same_dimension(&u2) {
                return Err(BsError::new(
                    "U-201",
                    "cannot subtract quantities of incompatible dimensions",
                )
                .with_span(span));
            }
            let rhs_scaled = v2 * u2.scale / u1.scale;
            Ok(Value::Quantity {
                val: v1 - rhs_scaled,
                unit: u1,
            })
        }
        (x, y) => Err(BsError::new(
            "T-214",
            format!("cannot subtract {} from {}", y.type_name(), x.type_name()),
        )
        .with_span(span)),
    }
}

fn eval_mul(a: Value, b: Value, span: Span) -> BsResult<Value> {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => Ok(Value::Int(x.wrapping_mul(y))),
        (Value::Float(x), Value::Float(y)) => Ok(Value::Float(x * y)),
        (Value::Int(x), Value::Float(y)) => Ok(Value::Float(x as f64 * y)),
        (Value::Float(x), Value::Int(y)) => Ok(Value::Float(x * y as f64)),
        (Value::Decimal(x), Value::Decimal(y)) => x.mul(y).map(Value::Decimal),
        (Value::Vec(x), s @ (Value::Float(_) | Value::Int(_))) => {
            let mut out = Vec::with_capacity(x.len());
            for v in x {
                out.push(eval_mul(v, s.clone(), span)?);
            }
            Ok(Value::Vec(out))
        }
        (s @ (Value::Float(_) | Value::Int(_)), Value::Vec(x)) => {
            let mut out = Vec::with_capacity(x.len());
            for v in x {
                out.push(eval_mul(s.clone(), v, span)?);
            }
            Ok(Value::Vec(out))
        }
        (Value::Quantity { val: v1, unit: u1 }, Value::Quantity { val: v2, unit: u2 }) => {
            let unit = u1.mul(&u2)?;
            if unit.is_dimensionless() {
                Ok(Value::Float((v1 * u1.scale) * (v2 * u2.scale)))
            } else {
                Ok(Value::Quantity { val: v1 * v2, unit })
            }
        }
        (Value::Quantity { val, unit }, Value::Float(s))
        | (Value::Float(s), Value::Quantity { val, unit }) => {
            Ok(Value::Quantity { val: val * s, unit })
        }
        (Value::Quantity { val, unit }, Value::Int(s))
        | (Value::Int(s), Value::Quantity { val, unit }) => Ok(Value::Quantity {
            val: val * (s as f64),
            unit,
        }),
        (Value::Str(s), Value::Int(n)) => Ok(Value::Str(s.repeat(n.max(0) as usize))),
        (x, y) => Err(BsError::new(
            "T-214",
            format!("cannot multiply {} and {}", x.type_name(), y.type_name()),
        )
        .with_span(span)),
    }
}

fn eval_div(a: Value, b: Value, span: Span) -> BsResult<Value> {
    match (a, b) {
        (Value::Int(_), Value::Int(0)) => {
            Err(BsError::new("R-101", "division by zero").with_span(span))
        }
        (Value::Int(x), Value::Int(y)) => Ok(Value::Int(x.wrapping_div(y))),
        (Value::Float(x), Value::Float(y)) => Ok(Value::Float(x / y)),
        (Value::Int(x), Value::Float(y)) => Ok(Value::Float(x as f64 / y)),
        (Value::Float(x), Value::Int(y)) => Ok(Value::Float(x / y as f64)),
        (Value::Decimal(x), Value::Decimal(y)) => x.div(y, 18).map(Value::Decimal),
        (Value::Vec(x), s @ (Value::Float(_) | Value::Int(_))) => {
            let mut out = Vec::with_capacity(x.len());
            for v in x {
                out.push(eval_div(v, s.clone(), span)?);
            }
            Ok(Value::Vec(out))
        }
        (Value::Quantity { val: v1, unit: u1 }, Value::Quantity { val: v2, unit: u2 }) => {
            if v2 == 0.0 {
                return Err(BsError::new("R-101", "division by zero").with_span(span));
            }
            let unit = u1.div(&u2)?;
            if unit.is_dimensionless() {
                Ok(Value::Float((v1 * u1.scale) / (v2 * u2.scale)))
            } else {
                Ok(Value::Quantity { val: v1 / v2, unit })
            }
        }
        (Value::Quantity { val, unit }, Value::Float(s)) => {
            if s == 0.0 {
                return Err(BsError::new("R-101", "division by zero").with_span(span));
            }
            Ok(Value::Quantity { val: val / s, unit })
        }
        (Value::Quantity { val, unit }, Value::Int(s)) => {
            if s == 0 {
                return Err(BsError::new("R-101", "division by zero").with_span(span));
            }
            Ok(Value::Quantity {
                val: val / (s as f64),
                unit,
            })
        }
        (Value::Float(s), Value::Quantity { val, unit }) => {
            if val == 0.0 {
                return Err(BsError::new("R-101", "division by zero").with_span(span));
            }
            let inv_unit = bs_units::Unit::dimensionless().div(&unit)?;
            Ok(Value::Quantity {
                val: s / val,
                unit: inv_unit,
            })
        }
        (Value::Int(s), Value::Quantity { val, unit }) => {
            if val == 0.0 {
                return Err(BsError::new("R-101", "division by zero").with_span(span));
            }
            let inv_unit = bs_units::Unit::dimensionless().div(&unit)?;
            Ok(Value::Quantity {
                val: (s as f64) / val,
                unit: inv_unit,
            })
        }
        (x, y) => Err(BsError::new(
            "T-214",
            format!("cannot divide {} by {}", x.type_name(), y.type_name()),
        )
        .with_span(span)),
    }
}

fn eval_mod(a: Value, b: Value, span: Span) -> BsResult<Value> {
    match (a, b) {
        (Value::Int(_), Value::Int(0)) => {
            Err(BsError::new("R-101", "modulo by zero").with_span(span))
        }
        (Value::Int(x), Value::Int(y)) => Ok(Value::Int(x % y)),
        (Value::Float(x), Value::Float(y)) => Ok(Value::Float(x % y)),
        (Value::Int(x), Value::Float(y)) => Ok(Value::Float(x as f64 % y)),
        (Value::Float(x), Value::Int(y)) => Ok(Value::Float(x % y as f64)),
        (x, y) => Err(BsError::new(
            "T-214",
            format!("cannot modulo {} by {}", x.type_name(), y.type_name()),
        )
        .with_span(span)),
    }
}

fn eval_pow(a: Value, b: Value, span: Span) -> BsResult<Value> {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) if y >= 0 => Ok(Value::Int(x.saturating_pow(y as u32))),
        (Value::Int(x), Value::Int(y)) => Ok(Value::Float((x as f64).powi(y as i32))),
        (Value::Float(x), Value::Float(y)) => Ok(Value::Float(x.powf(y))),
        (Value::Int(x), Value::Float(y)) => Ok(Value::Float((x as f64).powf(y))),
        (Value::Float(x), Value::Int(y)) => Ok(Value::Float(x.powi(y as i32))),
        (Value::Quantity { val, unit }, Value::Int(exp)) => {
            let new_unit = unit.pow_rational(Rational::from_int(exp as i32));
            Ok(Value::Quantity {
                val: val.powi(exp as i32),
                unit: new_unit,
            })
        }
        (Value::Quantity { val, unit }, Value::Float(exp)) => {
            let Some(rat) = Rational::from_f64(exp) else {
                return Err(BsError::new(
                    "U-201",
                    format!("quantity exponent must be a small rational, got {exp}"),
                )
                .with_span(span));
            };
            let new_unit = unit.pow_rational(rat);
            Ok(Value::Quantity {
                val: val.powf(exp),
                unit: new_unit,
            })
        }
        (x, y) => Err(BsError::new(
            "T-214",
            format!("cannot raise {} to {}", x.type_name(), y.type_name()),
        )
        .with_span(span)),
    }
}

pub fn compare_vals(a: &Value, b: &Value, span: Span) -> BsResult<std::cmp::Ordering> {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => Ok(x.cmp(y)),
        (Value::Float(x), Value::Float(y)) => x
            .partial_cmp(y)
            .ok_or_else(|| BsError::new("R-101", "NaN in comparison").with_span(span)),
        (Value::Int(x), Value::Float(y)) => (*x as f64)
            .partial_cmp(y)
            .ok_or_else(|| BsError::new("R-101", "NaN in comparison").with_span(span)),
        (Value::Float(x), Value::Int(y)) => x
            .partial_cmp(&(*y as f64))
            .ok_or_else(|| BsError::new("R-101", "NaN in comparison").with_span(span)),
        (Value::Decimal(x), Value::Decimal(y)) => Ok(x.mantissa.cmp(&y.mantissa)),
        (Value::Char(x), Value::Char(y)) => Ok(x.cmp(y)),
        (Value::Str(x), Value::Str(y)) => Ok(x.cmp(y)),
        (Value::Quantity { val: v1, unit: u1 }, Value::Quantity { val: v2, unit: u2 }) => {
            if !u1.same_dimension(u2) {
                return Err(BsError::new(
                    "U-201",
                    "cannot compare quantities of incompatible dimensions",
                )
                .with_span(span));
            }
            let s1 = v1 * u1.scale;
            let s2 = v2 * u2.scale;
            s1.partial_cmp(&s2)
                .ok_or_else(|| BsError::new("R-101", "NaN in comparison").with_span(span))
        }
        (x, y) => Err(BsError::new(
            "T-214",
            format!("cannot compare {} and {}", x.type_name(), y.type_name()),
        )
        .with_span(span)),
    }
}

fn extract_row_key(row: &Value, key_field: &str) -> Option<Value> {
    match row {
        Value::Struct { fields, .. } => fields.borrow().get(key_field).cloned(),
        Value::Map(m) => m
            .borrow()
            .iter()
            .find(|(k, _)| matches!(k, Value::Str(s) if s == key_field))
            .map(|(_, v)| v.clone()),
        _ => None,
    }
}

fn value_to_fact_row(row: &Value) -> Vec<Value> {
    match row {
        Value::Tuple(xs) => xs.clone(),
        Value::List(xs) => xs.borrow().clone(),
        Value::Struct { fields, .. } => fields.borrow().values().cloned().collect(),
        other => vec![other.clone()],
    }
}

fn resolve_relative_path(base: &std::path::Path, spec: &str) -> Option<PathBuf> {
    let mut cand = base.join(spec);
    if cand.is_file() {
        return Some(cand);
    }
    if cand.extension().is_none() {
        cand.set_extension("bs");
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn extract_module_exports(prog: &Program, env: &Rc<RefCell<Env>>) -> HashMap<String, Value> {
    let mut exports = HashMap::new();
    let mut explicit_exports = Vec::new();
    for item in &prog.items {
        if item.exported {
            match &item.kind {
                ItemKind::Fn(f) => explicit_exports.push(f.name.clone()),
                ItemKind::Const { name, .. }
                | ItemKind::Let { name, .. }
                | ItemKind::State { name, .. }
                | ItemKind::Derived { name, .. }
                | ItemKind::Lens { name, .. }
                | ItemKind::Store { name, .. } => explicit_exports.push(name.clone()),
                ItemKind::Struct { name, .. } | ItemKind::Enum { name, .. } => {
                    explicit_exports.push(name.clone())
                }
                ItemKind::ServiceDecl(s) => explicit_exports.push(s.name.clone()),
                ItemKind::ProductDecl(p) => explicit_exports.push(p.name.clone()),
                ItemKind::TokensDecl(t) => explicit_exports.push(t.name.clone()),
                ItemKind::CatalogueDecl(c) => explicit_exports.push(c.name.clone()),
                _ => {}
            }
        }
    }

    let b = env.borrow();
    if explicit_exports.is_empty() {
        for (k, binding) in &b.bindings {
            exports.insert(k.clone(), binding.val.clone());
        }
    } else {
        for name in explicit_exports {
            if let Some(binding) = b.bindings.get(&name) {
                exports.insert(name, binding.val.clone());
            }
        }
    }
    exports
}
