//! Unified `.bsc` v4 Execution Engine, Fuel/Memory Budgeter, Bytecode Autodiff,
//! and Live Reactive UI Component Evaluator/Patcher.
//!
//! Executes self-describing `ExecutableUnit`s directly against BetterScript's
//! shared `Runtime` (stdlib, `ℚ¹²` units, Datalog, capabilities, ACID reactive graph)
//! with zero `.bs` source dependency.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;
use std::sync::Arc;

use bs_diagnostics::{BsError, BsResult, Span};
use bs_ir::bytecode::{
    CompiledStyleItemDesc, CompiledStyleRuleDesc, CompiledViewNodeDesc, StoreDesc,
};
use bs_ir::executable::{CompiledDecl, ExecutableUnit, Opcode};
use bs_ir::value::{
    AuditRecord, Binding, CapToken, DerivedNode, EffectNode, Env, TaskState, Value,
};
use bs_syntax::ast::{Expr, ExprKind, RelKind};
use bs_units::{parse_unit_with_registry, Decimal, Rational, Unit};

use crate::autodiff::Dual;
use crate::runtime::{is_truthy, EnumMeta, Runtime, StructMeta, TestReport};
use crate::scene::{
    EventBinding, EventHandler, NodePath, RenderPatch, Scene, SceneNode, SceneProps, SceneStyle,
};

fn display_ui(v: &Value) -> String {
    v.display_str()
}
use crate::vm::{
    apply_bind_targets, check_read_linear, match_compiled_pat, negate_val, pop, pop_n,
    promote_slot, read_global, read_slot, read_upvalue, unwind_on_error, unwind_on_normal_return,
    write_slot, write_upvalue, ActiveGuard, LocalSlot,
};

/// Virtual chunk-id base distinguishing `.bsc` unit functions from in-memory `BytecodeModule` chunks.
pub const UNIT_CHUNK_BASE: usize = 0x4000_0000;

/// Register all functions of an `ExecutableUnit` into `rt` and return its global chunk base.
pub fn register_unit(rt: &mut Runtime, unit: &Arc<ExecutableUnit>) -> usize {
    let base = UNIT_CHUNK_BASE + rt.unit_chunks.len();
    for fn_idx in 0..unit.functions.len() {
        rt.unit_chunks.push((Arc::clone(unit), fn_idx));
    }
    base
}

/// Evaluate a standalone `.bsc` executable unit to completion on `rt`.
pub fn eval_unit(rt: &mut Runtime, unit: Arc<ExecutableUnit>, run_main: bool) -> BsResult<Value> {
    let base = register_unit(rt, &unit);
    let entry_local = unit
        .header
        .entry_point
        .map(|e| e as usize)
        .or_else(|| unit.functions.iter().position(|f| f.meta.is_entry))
        .ok_or_else(|| BsError::new("BSC-VM-001", "executable unit has no entry function"))?;
    let env = Rc::clone(&rt.global);
    let last = run_unit_chunk(
        rt,
        base + entry_local,
        Rc::clone(&env),
        Vec::new(),
        Vec::new(),
    )?;
    if run_main {
        if let Some(main_fn) = env.borrow().get_val("main") {
            if matches!(main_fn, Value::Closure { .. } | Value::NativeFn { .. }) {
                return rt.call_value(main_fn, Vec::new(), Span::new(1, 1));
            }
        }
    }
    Ok(last)
}

/// Execute all compiled `test` and `property` blocks embedded inside a `.bsc` unit.
pub fn run_unit_tests(rt: &mut Runtime, unit: Arc<ExecutableUnit>) -> BsResult<Vec<TestReport>> {
    let base = register_unit(rt, &unit);
    let entry_local = unit
        .header
        .entry_point
        .map(|e| e as usize)
        .or_else(|| unit.functions.iter().position(|f| f.meta.is_entry))
        .ok_or_else(|| BsError::new("BSC-VM-001", "executable unit has no entry function"))?;
    let env = Rc::clone(&rt.global);
    run_unit_chunk(
        rt,
        base + entry_local,
        Rc::clone(&env),
        Vec::new(),
        Vec::new(),
    )?;

    let mut reports = Vec::with_capacity(unit.bundle.tests.len());
    for t in &unit.bundle.tests {
        let gid = base + t.chunk_id;
        let isolated = Env::child(Rc::clone(&rt.global));
        match run_unit_chunk(rt, gid, isolated, Vec::new(), Vec::new()) {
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

enum Step {
    Next,
    Jump(usize),
    ReturnVal(Value),
    EarlyReturn(Value),
}

/// Execute a single `.bsc` unit function by global virtual chunk id (`>= UNIT_CHUNK_BASE`).
pub fn run_unit_chunk(
    rt: &mut Runtime,
    global_chunk_id: usize,
    mut env: Rc<RefCell<Env>>,
    args: Vec<Value>,
    upvalues: Vec<Rc<RefCell<Binding>>>,
) -> BsResult<Value> {
    let idx = global_chunk_id
        .checked_sub(UNIT_CHUNK_BASE)
        .ok_or_else(|| BsError::new("BSC-VM-002", "invalid unit chunk id"))?;
    let (unit, fn_idx) = rt
        .unit_chunks
        .get(idx)
        .map(|(u, f)| (Arc::clone(u), *f))
        .ok_or_else(|| {
            BsError::new(
                "BSC-VM-002",
                format!("unit chunk #{global_chunk_id} not registered"),
            )
        })?;
    let chunk_base = global_chunk_id - fn_idx;
    let func = unit.functions.get(fn_idx).ok_or_else(|| {
        BsError::new(
            "BSC-VM-003",
            format!("unit function index #{fn_idx} out of bounds"),
        )
    })?;

    let mut slots = vec![LocalSlot::default(); (func.meta.local_count as usize).max(args.len())];
    for (i, arg) in args.into_iter().enumerate() {
        if i < slots.len() {
            slots[i] = LocalSlot::Plain {
                val: arg,
                mutable: false,
                is_state: false,
            };
        }
    }

    let code = &func.code;
    let mut stack: Vec<Value> = Vec::with_capacity(64);
    let mut iters: Vec<Vec<Value>> = Vec::new();
    let mut guards: Vec<ActiveGuard> = Vec::new();
    let mut ip: usize = 0;
    let span = Span::new(1, 1);

    while ip < code.len() {
        rt.tick_fuel(span)?;
        let instr_start = ip;
        let op_byte = code[ip];
        ip += 1;
        let op = Opcode::from_byte(op_byte)?;
        match step_op(
            rt,
            &unit,
            chunk_base,
            op,
            code,
            &mut ip,
            &mut env,
            &mut slots,
            &upvalues,
            &mut stack,
            &mut iters,
            &mut guards,
            span,
        ) {
            Ok(Step::Next) => {}
            Ok(Step::Jump(target)) => {
                if target > code.len() {
                    return Err(BsError::new(
                        "BSC-VM-004",
                        format!("jump target {target} out of bounds (len={})", code.len()),
                    ));
                }
                ip = target;
            }
            Ok(Step::ReturnVal(v)) => {
                unwind_on_normal_return(rt, &mut guards, &mut env, span)?;
                return Ok(v);
            }
            Ok(Step::EarlyReturn(v)) => {
                unwind_on_error(rt, &mut guards, &mut env);
                return Ok(v);
            }
            Err(err) => {
                if let Some(after_leave) = try_catch_validation_error_bytes(
                    rt,
                    &mut guards,
                    &mut env,
                    &mut stack,
                    instr_start,
                    code,
                ) {
                    let _ = err;
                    ip = after_leave;
                    continue;
                }
                unwind_on_error(rt, &mut guards, &mut env);
                return Err(err);
            }
        }
    }

    unwind_on_normal_return(rt, &mut guards, &mut env, span)?;
    Ok(stack.pop().unwrap_or(Value::UnitLit))
}

#[allow(clippy::too_many_arguments)]
fn step_op(
    rt: &mut Runtime,
    unit: &Arc<ExecutableUnit>,
    chunk_base: usize,
    op: Opcode,
    code: &[u8],
    ip: &mut usize,
    env: &mut Rc<RefCell<Env>>,
    slots: &mut [LocalSlot],
    upvalues: &[Rc<RefCell<Binding>>],
    stack: &mut Vec<Value>,
    iters: &mut Vec<Vec<Value>>,
    guards: &mut Vec<ActiveGuard>,
    span: Span,
) -> BsResult<Step> {
    match op {
        Opcode::Nop => {}
        Opcode::Pop => {
            let _ = pop(stack, span)?;
        }
        Opcode::PopN => {
            let n = read_uleb(code, ip)? as usize;
            let _ = pop_n(stack, n, span)?;
        }
        Opcode::Dup => {
            let top = stack
                .last()
                .cloned()
                .ok_or_else(|| BsError::new("R-101", "VM stack underflow").with_span(span))?;
            stack.push(top);
        }
        Opcode::Dup2 => {
            if stack.len() < 2 {
                return Err(BsError::new("R-101", "VM stack underflow").with_span(span));
            }
            let a = stack[stack.len() - 2].clone();
            let b = stack[stack.len() - 1].clone();
            stack.push(a);
            stack.push(b);
        }
        Opcode::ConstUnit => stack.push(Value::UnitLit),
        Opcode::ConstBool => {
            if *ip >= code.len() {
                return Err(BsError::new("BSC-VM-005", "truncated ConstBool"));
            }
            let b = code[*ip] != 0;
            *ip += 1;
            stack.push(Value::Bool(b));
        }
        Opcode::ConstInt => {
            let v = read_sleb(code, ip)?;
            stack.push(Value::Int(v));
        }
        Opcode::ConstFloat => {
            if *ip + 8 > code.len() {
                return Err(BsError::new("BSC-VM-005", "truncated ConstFloat"));
            }
            let v = f64::from_le_bytes(code[*ip..*ip + 8].try_into().unwrap());
            *ip += 8;
            stack.push(Value::Float(v));
        }
        Opcode::ConstDecimal => {
            let mantissa = read_sleb128(code, ip)?;
            let scale = read_uleb(code, ip)? as u32;
            stack.push(Value::Decimal(Decimal { mantissa, scale }));
        }
        Opcode::ConstChar => {
            let len = read_uleb(code, ip)? as usize;
            if *ip + len > code.len() {
                return Err(BsError::new("BSC-VM-005", "truncated ConstChar"));
            }
            let ch = std::str::from_utf8(&code[*ip..*ip + len])
                .ok()
                .and_then(|s| s.chars().next())
                .ok_or_else(|| BsError::new("BSC-VM-005", "invalid UTF-8 ConstChar"))?;
            *ip += len;
            stack.push(Value::Char(ch));
        }
        Opcode::ConstStr => {
            let sidx = read_uleb(code, ip)? as usize;
            let s = str_at(unit, sidx)?;
            stack.push(Value::Str(s.to_string()));
        }
        Opcode::ConstBytes => {
            let len = read_uleb(code, ip)? as usize;
            if *ip + len > code.len() {
                return Err(BsError::new("BSC-VM-005", "truncated ConstBytes"));
            }
            let bs = code[*ip..*ip + len].to_vec();
            *ip += len;
            rt.record_alloc(span)?;
            stack.push(Value::Bytes(bs));
        }
        Opcode::ConstQuantity => {
            if *ip + 8 > code.len() {
                return Err(BsError::new("BSC-VM-005", "truncated ConstQuantity"));
            }
            let val = f64::from_le_bytes(code[*ip..*ip + 8].try_into().unwrap());
            *ip += 8;
            let uidx = read_uleb(code, ip)? as usize;
            let ustr = str_at(unit, uidx)?;
            let u = parse_unit_with_registry(ustr, &rt.units, span)?;
            stack.push(Value::Quantity { val, unit: u });
        }
        Opcode::NullOption => stack.push(Value::Option(None)),
        Opcode::ConstIdx => {
            let cidx = read_uleb(code, ip)? as usize;
            let v = const_at(rt, unit, cidx, span)?;
            stack.push(v);
        }

        // --- Variables ---
        Opcode::LoadLocal => {
            let s = read_uleb(code, ip)? as usize;
            let v = read_slot(rt, slots, s, false, span)?;
            stack.push(v);
        }
        Opcode::LoadLocalBorrow => {
            let s = read_uleb(code, ip)? as usize;
            let v = read_slot(rt, slots, s, true, span)?;
            stack.push(v);
        }
        Opcode::InitLocal => {
            let s = read_uleb(code, ip)? as usize;
            if *ip >= code.len() {
                return Err(BsError::new("BSC-VM-005", "truncated InitLocal flags"));
            }
            let flags = code[*ip];
            *ip += 1;
            let val = pop(stack, span)?;
            slots[s] = LocalSlot::Plain {
                val,
                mutable: (flags & 1) != 0,
                is_state: (flags & 2) != 0,
            };
        }
        Opcode::StoreLocal => {
            let s = read_uleb(code, ip)? as usize;
            let val = pop(stack, span)?;
            write_slot(rt, slots, s, val, span)?;
        }
        Opcode::CloseLocal => {
            let s = read_uleb(code, ip)? as usize;
            if let Some(slot_ref) = slots.get_mut(s) {
                if matches!(slot_ref, LocalSlot::Boxed(_)) {
                    *slot_ref = LocalSlot::default();
                }
            }
        }
        Opcode::LoadUpvalue => {
            let u = read_uleb(code, ip)? as usize;
            let v = read_upvalue(rt, upvalues, u, false, span)?;
            stack.push(v);
        }
        Opcode::LoadUpvalueBorrow => {
            let u = read_uleb(code, ip)? as usize;
            let v = read_upvalue(rt, upvalues, u, true, span)?;
            stack.push(v);
        }
        Opcode::StoreUpvalue => {
            let u = read_uleb(code, ip)? as usize;
            let val = pop(stack, span)?;
            write_upvalue(rt, upvalues, u, val, span)?;
        }
        Opcode::LoadGlobal => {
            let sidx = read_uleb(code, ip)? as usize;
            let name = str_at(unit, sidx)?;
            let v = read_global(rt, env, name, false, span)?;
            stack.push(v);
        }
        Opcode::LoadGlobalBorrow => {
            let sidx = read_uleb(code, ip)? as usize;
            let name = str_at(unit, sidx)?;
            let v = read_global(rt, env, name, true, span)?;
            stack.push(v);
        }
        Opcode::DefineGlobal => {
            let sidx = read_uleb(code, ip)? as usize;
            let name = str_at(unit, sidx)?.to_string();
            let val = pop(stack, span)?;
            env.borrow_mut().define(name, val, true, false);
        }
        Opcode::DefineGlobalEx => {
            let sidx = read_uleb(code, ip)? as usize;
            if *ip >= code.len() {
                return Err(BsError::new("BSC-VM-005", "truncated DefineGlobalEx flags"));
            }
            let flags = code[*ip];
            *ip += 1;
            let name = str_at(unit, sidx)?.to_string();
            let val = pop(stack, span)?;
            env.borrow_mut()
                .define(name, val, (flags & 1) != 0, (flags & 2) != 0);
        }
        Opcode::StoreGlobal => {
            let sidx = read_uleb(code, ip)? as usize;
            let name = str_at(unit, sidx)?.to_string();
            let val = pop(stack, span)?;
            rt.record_env_before(env, &name);
            let is_state = env.borrow_mut().assign(&name, val).map_err(|msg| {
                BsError::new("R-102", format!("cannot assign to '{name}': {msg}")).with_span(span)
            })?;
            if is_state {
                rt.notify_state_write(&name, span)?;
            } else {
                rt.dirty_reactive_names.insert(name);
            }
        }
        Opcode::EnterEnv => {
            guards.push(ActiveGuard::Env(Rc::clone(env)));
            *env = Env::child(Rc::clone(env));
        }
        Opcode::LeaveEnv => {
            while let Some(g) = guards.pop() {
                if let ActiveGuard::Env(prev) = g {
                    *env = prev;
                    break;
                }
            }
        }
        Opcode::TokenRef => {
            let gidx = read_uleb(code, ip)? as usize;
            let nidx = read_uleb(code, ip)? as usize;
            let gname = str_at(unit, gidx)?;
            let tname = str_at(unit, nidx)?;
            let tok = lookup_token(env, gname, tname)
                .unwrap_or_else(|| Value::Str(format!("${gname}.{tname}")));
            stack.push(tok);
        }

        // --- Constructors ---
        Opcode::MakeList => {
            let n = read_uleb(code, ip)? as usize;
            let items = pop_n(stack, n, span)?;
            rt.record_alloc(span)?;
            stack.push(Value::List(Rc::new(RefCell::new(items))));
        }
        Opcode::MakeTuple => {
            let n = read_uleb(code, ip)? as usize;
            let items = pop_n(stack, n, span)?;
            rt.record_alloc(span)?;
            stack.push(Value::Tuple(items));
        }
        Opcode::MakeMap => {
            let pairs = read_uleb(code, ip)? as usize;
            let raw = pop_n(stack, pairs * 2, span)?;
            let mut entries = Vec::with_capacity(pairs);
            for chunk in raw.as_chunks::<2>().0 {
                entries.push((chunk[0].clone(), chunk[1].clone()));
            }
            rt.record_alloc(span)?;
            stack.push(Value::Map(Rc::new(RefCell::new(entries))));
        }
        Opcode::MakeRange => {
            if *ip >= code.len() {
                return Err(BsError::new("BSC-VM-005", "truncated MakeRange flag"));
            }
            let inclusive = code[*ip] != 0;
            *ip += 1;
            let end = pop(stack, span)?;
            let start = pop(stack, span)?;
            let (Value::Int(s), Value::Int(e)) = (start, end) else {
                return Err(BsError::new("T-214", "range bounds must be Int").with_span(span));
            };
            let mut items = Vec::new();
            let mut cur = s;
            while if inclusive { cur <= e } else { cur < e } {
                items.push(Value::Int(cur));
                cur += 1;
            }
            rt.record_alloc(span)?;
            stack.push(Value::List(Rc::new(RefCell::new(items))));
        }
        Opcode::FormatString => {
            let n = read_uleb(code, ip)? as usize;
            let parts = pop_n(stack, n, span)?;
            let mut out = String::new();
            for p in parts {
                if p.contains_secret() {
                    return Err(
                        BsError::new("F-501", "cannot interpolate Secret<T> into string")
                            .with_span(span),
                    );
                }
                out.push_str(&p.display_str());
            }
            rt.record_alloc(span)?;
            stack.push(Value::Str(out));
        }
        Opcode::MakeClosure => {
            let local_cid = read_uleb(code, ip)? as usize;
            let gid = chunk_base + local_cid;
            let extra = unit
                .bundle
                .fn_extras
                .get(local_cid)
                .cloned()
                .unwrap_or_default();
            let cap_upvalues = capture_unit_upvalues(&extra.upvalues, slots, upvalues, span)?;
            rt.record_alloc(span)?;
            stack.push(Value::Closure {
                params: extra.params,
                body: Box::new(Expr::new(ExprKind::UnitLit, span)),
                chunk_id: Some(gid),
                upvalues: cap_upvalues,
                env: Rc::clone(env),
                is_async: extra.is_async,
                uses: fn_uses(unit, local_cid),
                requires_state: extra.requires_state,
                transitions_to: extra.transitions_to,
            });
        }
        Opcode::MakeStruct => {
            // v3 legacy struct constructor: count of (key, val) pairs
            let n = read_uleb(code, ip)? as usize;
            let mut fields = BTreeMap::new();
            let vals = pop_n(stack, n * 2, span)?;
            for pair in vals.as_chunks::<2>().0 {
                fields.insert(pair[0].display_str(), pair[1].clone());
            }
            rt.record_alloc(span)?;
            stack.push(Value::Struct {
                name: "AnonStruct".to_string(),
                fields: Rc::new(RefCell::new(fields)),
                state: Rc::new(RefCell::new(None)),
            });
        }
        Opcode::MakeStructDesc => {
            let sidx = read_uleb(code, ip)? as usize;
            let desc = unit.bundle.struct_lits.get(sidx).ok_or_else(|| {
                BsError::new("BSC-VM-005", format!("invalid struct_lit index #{sidx}"))
            })?;
            let vals = pop_n(stack, desc.field_names.len(), span)?;
            let supplied: Vec<(String, Value)> =
                desc.field_names.iter().cloned().zip(vals).collect();
            rt.record_alloc(span)?;
            let v = rt.construct_struct(&desc.name, supplied, span)?;
            stack.push(v);
        }

        // --- Fields, Indexing & Calls ---
        Opcode::GetField => {
            let sidx = read_uleb(code, ip)? as usize;
            let fname = str_at(unit, sidx)?;
            let obj = pop(stack, span)?;
            let v = rt.eval_field(obj, fname, span)?;
            stack.push(v);
        }
        Opcode::SetField => {
            let sidx = read_uleb(code, ip)? as usize;
            let fname = str_at(unit, sidx)?;
            let val = pop(stack, span)?;
            let obj = pop(stack, span)?;
            rt.eval_set_field(obj, fname, val, span)?;
        }
        Opcode::GetIndex => {
            let idx_val = pop(stack, span)?;
            let obj = pop(stack, span)?;
            let v = rt.eval_index(obj, idx_val, span)?;
            stack.push(v);
        }
        Opcode::SetIndex => {
            let val = pop(stack, span)?;
            let idx_val = pop(stack, span)?;
            let obj = pop(stack, span)?;
            rt.eval_set_index(obj, idx_val, val, span)?;
        }
        Opcode::Call => {
            let argc = read_uleb(code, ip)? as usize;
            let args = pop_n(stack, argc, span)?;
            let callee = pop(stack, span)?;
            let v = rt.call_value(callee, args, span)?;
            stack.push(v);
        }
        Opcode::FunctionRef => {
            let sidx = read_uleb(code, ip)? as usize;
            let fname = str_at(unit, sidx)?;
            if let Some(val) = env.borrow().get_val(fname) {
                stack.push(val);
            } else if let Some((lcid, _)) = unit
                .functions
                .iter()
                .enumerate()
                .find(|(_, f)| str_at(unit, f.meta.name as usize).ok() == Some(fname))
            {
                let extra = unit.bundle.fn_extras.get(lcid).cloned().unwrap_or_default();
                stack.push(Value::Closure {
                    params: extra.params,
                    body: Box::new(Expr::new(ExprKind::UnitLit, span)),
                    chunk_id: Some(chunk_base + lcid),
                    upvalues: Vec::new(),
                    env: Rc::clone(env),
                    is_async: extra.is_async,
                    uses: fn_uses(unit, lcid),
                    requires_state: extra.requires_state,
                    transitions_to: extra.transitions_to,
                });
            } else {
                return Err(BsError::new(
                    "N-101",
                    format!("undefined function '{fname}'"),
                ));
            }
        }
        Opcode::FunctionIdx => {
            let lcid = read_uleb(code, ip)? as usize;
            let extra = unit.bundle.fn_extras.get(lcid).cloned().unwrap_or_default();
            stack.push(Value::Closure {
                params: extra.params,
                body: Box::new(Expr::new(ExprKind::UnitLit, span)),
                chunk_id: Some(chunk_base + lcid),
                upvalues: Vec::new(),
                env: Rc::clone(env),
                is_async: extra.is_async,
                uses: fn_uses(unit, lcid),
                requires_state: extra.requires_state,
                transitions_to: extra.transitions_to,
            });
        }
        Opcode::CallNamed => {
            let didx = read_uleb(code, ip)? as usize;
            let desc = &unit.bundle.call_sites[didx];
            let args = pop_n(stack, desc.arg_names.len(), span)?;
            let callee = pop(stack, span)?;
            let v = rt.call_value_with_names(callee, args, &desc.arg_names, span)?;
            stack.push(v);
        }
        Opcode::CallMethod => {
            let midx = read_uleb(code, ip)? as usize;
            let argc = read_uleb(code, ip)? as usize;
            let mname = str_at(unit, midx)?;
            let args = pop_n(stack, argc, span)?;
            let recv = pop(stack, span)?;
            let arg_names = vec![None; args.len()];
            let v = rt.eval_method_with_names(recv, mname, args, &arg_names, span)?;
            stack.push(v);
        }
        Opcode::CallMethodNamed => {
            let didx = read_uleb(code, ip)? as usize;
            let desc = &unit.bundle.call_sites[didx];
            let args = pop_n(stack, desc.arg_names.len(), span)?;
            let recv = pop(stack, span)?;
            let mname = desc.method_name.as_deref().unwrap_or("");
            let v = rt.eval_method_with_names(recv, mname, args, &desc.arg_names, span)?;
            stack.push(v);
        }
        Opcode::Return => {
            let val = stack.pop().unwrap_or(Value::UnitLit);
            return Ok(Step::ReturnVal(val));
        }
        Opcode::Halt => {
            let val = stack.pop().unwrap_or(Value::UnitLit);
            return Ok(Step::ReturnVal(val));
        }

        // --- Control Flow & Iterators ---
        Opcode::Jump => {
            let target = read_uleb(code, ip)? as usize;
            return Ok(Step::Jump(target));
        }
        Opcode::JumpIfFalse => {
            let target = read_uleb(code, ip)? as usize;
            let v = pop(stack, span)?;
            if !is_truthy(&v) {
                return Ok(Step::Jump(target));
            }
        }
        Opcode::JumpIfTrue => {
            let target = read_uleb(code, ip)? as usize;
            let v = pop(stack, span)?;
            if is_truthy(&v) {
                return Ok(Step::Jump(target));
            }
        }
        Opcode::JumpIfFalsePeek => {
            let target = read_uleb(code, ip)? as usize;
            let top = stack
                .last()
                .ok_or_else(|| BsError::new("R-101", "VM stack underflow").with_span(span))?;
            if !is_truthy(top) {
                return Ok(Step::Jump(target));
            }
        }
        Opcode::JumpIfTruePeek => {
            let target = read_uleb(code, ip)? as usize;
            let top = stack
                .last()
                .ok_or_else(|| BsError::new("R-101", "VM stack underflow").with_span(span))?;
            if is_truthy(top) {
                return Ok(Step::Jump(target));
            }
        }
        Opcode::JumpIfNullish => {
            let target = read_uleb(code, ip)? as usize;
            let top = stack
                .last()
                .ok_or_else(|| BsError::new("R-101", "VM stack underflow").with_span(span))?;
            if matches!(top, Value::UnitLit | Value::Option(None)) {
                return Ok(Step::Jump(target));
            }
        }
        Opcode::JumpIfSomeUnwrap => {
            let target = read_uleb(code, ip)? as usize;
            let is_none = matches!(stack.last(), Some(Value::Option(None) | Value::UnitLit));
            if is_none {
                stack.pop();
            } else {
                return Ok(Step::Jump(target));
            }
        }
        Opcode::JumpIfNullishPop => {
            let target = read_uleb(code, ip)? as usize;
            let top = pop(stack, span)?;
            match top {
                Value::Option(None) | Value::UnitLit => {
                    return Ok(Step::Jump(target));
                }
                Value::Option(Some(inner)) => stack.push(*inner),
                other => stack.push(other),
            }
        }
        Opcode::IterInit => {
            let iterable = pop(stack, span)?;
            let mut vec_items = match iterable {
                Value::List(xs) | Value::Set(xs) => xs.borrow().clone(),
                Value::Tuple(xs) | Value::Stream(xs) => xs,
                Value::Str(s) => s.chars().map(Value::Char).collect(),
                Value::Map(m) => m
                    .borrow()
                    .iter()
                    .map(|(k, v)| Value::Tuple(vec![k.clone(), v.clone()]))
                    .collect(),
                Value::Store(st) => st.borrow().rows.iter().map(|(_, r)| r.clone()).collect(),
                other => {
                    return Err(BsError::new(
                        "T-214",
                        format!("cannot iterate over {}", other.type_name()),
                    )
                    .with_span(span));
                }
            };
            vec_items.reverse();
            iters.push(vec_items);
        }
        Opcode::IterNext => {
            let done_ip = read_uleb(code, ip)? as usize;
            let next_opt = iters.last_mut().and_then(|v| v.pop());
            if let Some(item) = next_opt {
                stack.push(item);
            } else {
                iters.pop();
                return Ok(Step::Jump(done_ip));
            }
        }
        Opcode::IterPop => {
            iters.pop();
        }
        Opcode::MatchOrFail => {
            let site = read_uleb(code, ip)? as usize;
            let fail_ip = read_uleb(code, ip)? as usize;
            let val = pop(stack, span)?;
            let msite = &unit.bundle.match_sites[site];
            let mut bound: Vec<Option<Value>> = vec![None; msite.targets.len()];
            if !match_compiled_pat(rt, chunk_base, &msite.pattern, &val, env, &mut bound, span)? {
                return Ok(Step::Jump(fail_ip));
            }
            apply_bind_targets(&msite.targets, &bound, slots, env);
        }
        Opcode::Destructure => {
            let site = read_uleb(code, ip)? as usize;
            let val = pop(stack, span)?;
            let msite = &unit.bundle.match_sites[site];
            let mut bound: Vec<Option<Value>> = vec![None; msite.targets.len()];
            let ok =
                match_compiled_pat(rt, chunk_base, &msite.pattern, &val, env, &mut bound, span)?;
            if !ok {
                return Err(BsError::new(
                    "R-105",
                    "irrefutable destructure pattern mismatch",
                ));
            }
            apply_bind_targets(&msite.targets, &bound, slots, env);
        }
        Opcode::NonExhaustiveMatch => {
            return Err(BsError::new("R-105", "non-exhaustive match at runtime").with_span(span));
        }

        // --- Operators ---
        Opcode::Neg => {
            let v = pop(stack, span)?;
            stack.push(negate_val(v, span)?);
        }
        Opcode::Not => {
            let v = pop(stack, span)?;
            stack.push(Value::Bool(!is_truthy(&v)));
        }
        Opcode::BitNot => {
            let v = pop(stack, span)?;
            match v {
                Value::Int(i) => stack.push(Value::Int(!i)),
                other => {
                    return Err(BsError::new(
                        "T-214",
                        format!("bitwise NOT not valid on {}", other.type_name()),
                    )
                    .with_span(span))
                }
            }
        }
        Opcode::Borrow => {
            let v = pop(stack, span)?;
            stack.push(check_read_linear(v, true, span)?);
        }
        Opcode::Add
        | Opcode::Sub
        | Opcode::Mul
        | Opcode::Div
        | Opcode::Eq
        | Opcode::Ne
        | Opcode::Lt
        | Opcode::Gt
        | Opcode::Mod
        | Opcode::Pow
        | Opcode::Le
        | Opcode::Ge
        | Opcode::BitAnd
        | Opcode::BitOr
        | Opcode::BitXor => {
            let b = pop(stack, span)?;
            let a = pop(stack, span)?;
            let bin = opcode_to_binop(op)?;
            let res = Runtime::eval_binary_code(bin, a, b, span)?;
            stack.push(res);
        }

        // --- Reactive, Transactions, Capabilities, Security ---
        Opcode::TryUnwrap => {
            let val = pop(stack, span)?;
            match val {
                Value::Result(Ok(v)) | Value::Option(Some(v)) => stack.push(*v),
                Value::Result(Err(e)) => {
                    return Ok(Step::EarlyReturn(Value::Result(Err(e))));
                }
                Value::Option(None) => return Ok(Step::EarlyReturn(Value::Option(None))),
                other => {
                    return Err(BsError::new(
                        "T-214",
                        format!("'?' requires Result or Option, found {}", other.type_name()),
                    )
                    .with_span(span));
                }
            }
        }
        Opcode::CheckTypeRefinement => {
            let tidx = read_uleb(code, ip)? as usize;
            let val = stack
                .last()
                .cloned()
                .ok_or_else(|| BsError::new("R-101", "VM stack underflow").with_span(span))?;
            if let Some(ty) = unit.bundle.types.get(tidx).cloned() {
                rt.check_value_refinement(&val, &ty, env, span)?;
            }
        }
        Opcode::Declassify => {
            let didx = read_uleb(code, ip)? as usize;
            let v = pop(stack, span)?;
            let desc = &unit.bundle.declassify_descs[didx];
            let why = desc.why.as_deref().unwrap_or("explicit declassify");
            rt.audit_log.push(AuditRecord {
                kind: "declassify".to_string(),
                detail: why.to_string(),
            });
            match v {
                Value::Secret(inner) => stack.push(*inner),
                other => stack.push(other),
            }
        }
        Opcode::Attest => {
            let aidx = read_uleb(code, ip)? as usize;
            let desc = &unit.bundle.attest_descs[aidx];
            if desc.has_audit {
                let _ = pop(stack, span)?;
            }
            if desc.has_evidence {
                let _ = pop(stack, span)?;
            }
            let val = pop(stack, span)?;
            rt.audit_log.push(AuditRecord {
                kind: "attest".to_string(),
                detail: desc.as_label.clone(),
            });
            match val {
                Value::Tainted(inner) => stack.push(*inner),
                other => stack.push(other),
            }
        }
        Opcode::ReadState => {
            let sidx = read_uleb(code, ip)? as usize;
            let name = str_at(unit, sidx)?;
            let v = read_global(rt, env, name, false, span)?;
            stack.push(v);
        }
        Opcode::WriteState => {
            let sidx = read_uleb(code, ip)? as usize;
            let name = str_at(unit, sidx)?.to_string();
            let val = pop(stack, span)?;
            rt.record_env_before(env, &name);
            let is_state = env.borrow_mut().assign(&name, val).map_err(|msg| {
                BsError::new("R-102", format!("cannot assign to '{name}': {msg}")).with_span(span)
            })?;
            if is_state {
                rt.notify_state_write(&name, span)?;
            } else {
                rt.dirty_reactive_names.insert(name);
            }
        }
        Opcode::ReadDerived => {
            let sidx = read_uleb(code, ip)? as usize;
            let name = str_at(unit, sidx)?;
            let v = read_global(rt, env, name, false, span)?;
            stack.push(v);
        }
        Opcode::DefineDerived => {
            let sidx = read_uleb(code, ip)? as usize;
            let cid = read_uleb(code, ip)? as usize;
            let dname = str_at(unit, sidx)?.to_string();
            let gid = chunk_base + cid;
            let extra = unit.bundle.fn_extras.get(cid).cloned().unwrap_or_default();
            let cap_upvalues = capture_unit_upvalues(&extra.upvalues, slots, upvalues, span)?;
            rt.deriveds.insert(
                dname.clone(),
                DerivedNode {
                    name: dname.clone(),
                    body: Expr::new(ExprKind::UnitLit, span),
                    chunk_id: Some(gid),
                    upvalues: cap_upvalues,
                    cached: None,
                    deps: std::collections::BTreeSet::new(),
                    env: Rc::clone(env),
                },
            );
            env.borrow_mut()
                .define(dname.clone(), Value::UnitLit, true, false);
            if let Some(res) = rt.read_derived(&dname, span) {
                let _ = res?;
            }
        }
        Opcode::DefineEffect => {
            let deps_idx = read_uleb(code, ip)? as usize;
            let when_raw = read_uleb(code, ip)? as usize;
            let body_cid = read_uleb(code, ip)? as usize;
            let dep_list = unit
                .bundle
                .effect_deps
                .get(deps_idx)
                .cloned()
                .unwrap_or_default();
            let (wg, when_upvalues) = if when_raw == 0 {
                (None, Vec::new())
            } else {
                let wc = when_raw - 1;
                let extra = unit.bundle.fn_extras.get(wc).cloned().unwrap_or_default();
                let cap = capture_unit_upvalues(&extra.upvalues, slots, upvalues, span)?;
                (Some(chunk_base + wc), cap)
            };
            let bg = chunk_base + body_cid;
            let body_extra = unit
                .bundle
                .fn_extras
                .get(body_cid)
                .cloned()
                .unwrap_or_default();
            let body_upvalues = capture_unit_upvalues(&body_extra.upvalues, slots, upvalues, span)?;
            rt.effects.push(EffectNode {
                deps: dep_list,
                when_cond: None,
                when_chunk: wg,
                when_upvalues,
                body: bs_syntax::ast::Block {
                    stmts: Vec::new(),
                    tail: None,
                    span,
                },
                body_chunk: Some(bg),
                body_upvalues,
                env: Rc::clone(env),
            });
        }
        Opcode::InitStore => {
            let sidx = read_uleb(code, ip)? as usize;
            let init_val = pop(stack, span)?;
            let s = &unit.bundle.stores[sidx];
            let desc = StoreDesc {
                name: s.name.clone(),
                key_field: s.key_field.clone(),
                max_history: s.max_history,
                invariant: None,
                invariant_chunk: s.invariant_fn,
                cascade: s.cascade.clone(),
            };
            rt.init_store(&desc, init_val, chunk_base, env)?;
        }
        Opcode::CheckCapability => {
            let sidx = read_uleb(code, ip)? as usize;
            let cap = str_at(unit, sidx)?;
            rt.check_capability(cap, span)?;
        }
        Opcode::PushHandle => {
            let sidx = read_uleb(code, ip)? as usize;
            let cap = str_at(unit, sidx)?.to_string();
            let handler = pop(stack, span)?;
            rt.cap_handlers.push((cap, handler));
            guards.push(ActiveGuard::Handle);
        }
        Opcode::PopHandle => {
            rt.cap_handlers.pop();
            if let Some(pos) = guards
                .iter()
                .rposition(|g| matches!(g, ActiveGuard::Handle))
            {
                guards.remove(pos);
            }
        }
        Opcode::HandleComponent => {
            let count = read_uleb(code, ip)? as usize;
            let _ = pop_n(stack, count, span)?;
            let target = pop(stack, span)?;
            stack.push(target);
        }
        Opcode::BeginTransaction => {
            rt.begin_transaction();
            guards.push(ActiveGuard::Transaction);
        }
        Opcode::CommitTransaction => {
            if let Some(pos) = guards
                .iter()
                .rposition(|g| matches!(g, ActiveGuard::Transaction))
            {
                guards.remove(pos);
            }
            rt.commit_transaction(span)?;
        }
        Opcode::RollbackTransaction => rt.rollback_transaction(),
        Opcode::FlushEffects => rt.flush_effects(span)?,

        // --- Async, Autodiff, Datalog, Decl, UI & Testing ---
        Opcode::StartTask => {
            let local_cid = read_uleb(code, ip)? as usize;
            let gid = chunk_base + local_cid;
            let extra = unit
                .bundle
                .fn_extras
                .get(local_cid)
                .cloned()
                .unwrap_or_default();
            let cap_upvalues = capture_unit_upvalues(&extra.upvalues, slots, upvalues, span)?;
            let id = rt.task_counter;
            rt.task_counter += 1;
            let handle = Value::TaskHandle(
                id,
                Rc::new(RefCell::new(TaskState::Pending {
                    chunk_id: gid,
                    env: Rc::clone(env),
                    upvalues: cap_upvalues,
                })),
            );
            stack.push(handle);
        }
        Opcode::AwaitTask => {
            let val = pop(stack, span)?;
            match val {
                Value::TaskHandle(id, state) => {
                    let res = rt.await_task_handle(id, state, span)?;
                    stack.push(res);
                }
                Value::Task(v) => stack.push(*v),
                other => stack.push(other),
            }
        }
        Opcode::GradExpr => {
            if *ip >= code.len() {
                return Err(BsError::new("BSC-VM-005", "truncated GradExpr flag"));
            }
            let has_at = code[*ip] != 0;
            *ip += 1;
            let at = if has_at {
                Some(pop(stack, span)?)
            } else {
                None
            };
            let func_val = pop(stack, span)?;
            let Value::Closure {
                chunk_id: Some(gid),
                params,
                ..
            } = func_val
            else {
                return Err(BsError::new("T-214", "grad() requires a function").with_span(span));
            };
            let pnames: Vec<String> = params.iter().map(|p| p.name.clone()).collect();
            let eval_fn = Value::NativeFn {
                name: "grad_fn".to_string(),
                required_caps: Vec::new(),
                func: Rc::new(move |call_args, host| host.eval_unit_grad(gid, &pnames, &call_args)),
            };
            if let Some(pt) = at {
                let call_args = match pt {
                    Value::Tuple(xs) | Value::Vec(xs) => xs,
                    other => vec![other],
                };
                let res = rt.call_value(eval_fn, call_args, span)?;
                stack.push(res);
            } else {
                stack.push(eval_fn);
            }
        }
        Opcode::QueryDatalog => {
            let desc = read_uleb(code, ip)? as usize;
            let argc = read_uleb(code, ip)? as usize;
            let args = pop_n(stack, argc, span)?;
            let qd = &unit.bundle.queries[desc];
            let v = rt.eval_datalog_query(&qd.rel, args, span)?;
            stack.push(v);
        }
        Opcode::PanicExpr => {
            let msg = pop(stack, span)?;
            return Err(BsError::new("PANIC", msg.display_str()).with_span(span));
        }
        Opcode::ExecDecl => {
            let didx = read_uleb(code, ip)? as usize;
            exec_compiled_decl(rt, unit, chunk_base, &unit.bundle.decls[didx], env, span)?;
        }
        Opcode::RegisterOnHook => {
            let hidx = read_uleb(code, ip)? as usize;
            let h = &unit.bundle.on_hooks[hidx];
            let gid = chunk_base + h.body_chunk;
            let extra = unit
                .bundle
                .fn_extras
                .get(h.body_chunk)
                .cloned()
                .unwrap_or_default();
            let cap_upvalues = capture_unit_upvalues(&extra.upvalues, slots, upvalues, span)?;
            let closure = Value::Closure {
                params: Vec::new(),
                body: Box::new(Expr::new(ExprKind::UnitLit, span)),
                chunk_id: Some(gid),
                upvalues: cap_upvalues,
                env: Rc::clone(env),
                is_async: false,
                uses: None,
                requires_state: None,
                transitions_to: None,
            };
            rt.on_hooks.push((h.hook.clone(), closure));
        }
        Opcode::EnterExpectValidationError => {
            rt.expect_validation_depth += 1;
            guards.push(ActiveGuard::ExpectValidation {
                stack_depth: stack.len(),
            });
        }
        Opcode::LeaveExpectValidationError => {
            rt.expect_validation_depth = rt.expect_validation_depth.saturating_sub(1);
            if let Some(pos) = guards
                .iter()
                .rposition(|g| matches!(g, ActiveGuard::ExpectValidation { .. }))
            {
                guards.remove(pos);
            }
        }
        Opcode::RenderComponent | Opcode::UpdateStyle | Opcode::EmitEvent => {
            // Host-side declarative markers; handled by platform/LiveComponent mounting.
            let _ = read_uleb(code, ip);
        }
    }
    Ok(Step::Next)
}

fn capture_unit_upvalues(
    descs: &[bs_ir::bytecode::UpvalueDesc],
    slots: &mut [LocalSlot],
    upvalues: &[Rc<RefCell<Binding>>],
    span: Span,
) -> BsResult<Vec<Rc<RefCell<Binding>>>> {
    let mut cap = Vec::with_capacity(descs.len());
    for desc in descs {
        if desc.is_local {
            cap.push(promote_slot(slots, desc.index as usize, span)?);
        } else {
            let cell = upvalues.get(desc.index as usize).ok_or_else(|| {
                BsError::new("R-101", "upvalue slot out of bounds").with_span(span)
            })?;
            cap.push(Rc::clone(cell));
        }
    }
    Ok(cap)
}

fn str_at(unit: &ExecutableUnit, idx: usize) -> BsResult<&str> {
    unit.strings
        .get(idx)
        .map(String::as_str)
        .ok_or_else(|| BsError::new("BSC-VM-006", format!("invalid string index #{idx}")))
}

fn const_at(rt: &mut Runtime, unit: &ExecutableUnit, idx: usize, span: Span) -> BsResult<Value> {
    let c = unit
        .constants
        .get(idx)
        .ok_or_else(|| BsError::new("BSC-VM-006", format!("invalid constant index #{idx}")))?;
    Ok(match c {
        bs_ir::executable::Constant::Unit => Value::UnitLit,
        bs_ir::executable::Constant::Bool(b) => Value::Bool(*b),
        bs_ir::executable::Constant::Int(i) => Value::Int(*i),
        bs_ir::executable::Constant::Float(f) => Value::Float(*f),
        bs_ir::executable::Constant::Decimal { mantissa, scale } => Value::Decimal(Decimal {
            mantissa: *mantissa,
            scale: *scale,
        }),
        bs_ir::executable::Constant::Char(ch) => Value::Char(*ch),
        bs_ir::executable::Constant::Str(i) => Value::Str(str_at(unit, *i as usize)?.to_string()),
        bs_ir::executable::Constant::Bytes(i) => {
            if let Some(b) = unit.bundle.bytes_pool.get(*i as usize) {
                Value::Bytes(b.clone())
            } else {
                Value::Bytes(str_at(unit, *i as usize)?.as_bytes().to_vec())
            }
        }
        bs_ir::executable::Constant::Quantity { val, unit: ui } => Value::Quantity {
            val: *val,
            unit: parse_unit_with_registry(str_at(unit, *ui as usize)?, &rt.units, span)?,
        },
    })
}

fn fn_uses(unit: &ExecutableUnit, lcid: usize) -> Option<Vec<String>> {
    let f = unit.functions.get(lcid)?;
    if f.meta.uses_capabilities.is_empty() {
        None
    } else {
        Some(
            f.meta
                .uses_capabilities
                .iter()
                .filter_map(|&idx| unit.strings.get(idx as usize).cloned())
                .collect(),
        )
    }
}

fn lookup_token(env: &Rc<RefCell<Env>>, gname: &str, tname: &str) -> Option<Value> {
    env.borrow().get_val(gname).and_then(|v| match v {
        Value::Module(m) => m.get(tname).cloned(),
        Value::Map(m) => m
            .borrow()
            .iter()
            .find(|(k, _)| matches!(k, Value::Str(s) if s == tname))
            .map(|(_, val)| val.clone()),
        _ => None,
    })
}

fn exec_compiled_decl(
    rt: &mut Runtime,
    unit: &Arc<ExecutableUnit>,
    chunk_base: usize,
    decl: &CompiledDecl,
    env: &Rc<RefCell<Env>>,
    span: Span,
) -> BsResult<()> {
    match decl {
        CompiledDecl::Import(imp) => rt.exec_import_decl(imp, env, span),
        CompiledDecl::UnitDecl { name, expr } => rt.exec_unit_decl(name, expr, span),
        CompiledDecl::Struct {
            name,
            fields,
            is_linear,
            invariant_fns,
            state_transitions,
        } => {
            let mut field_infos = Vec::with_capacity(fields.len());
            for (fname, dc) in fields {
                field_infos.push(bs_ir::value::FieldInfo {
                    name: fname.clone(),
                    default: None,
                    default_chunk: dc.map(|c| chunk_base + c),
                });
            }
            let inv_gids: Vec<usize> = invariant_fns.iter().map(|c| chunk_base + c).collect();
            rt.struct_defs.insert(
                name.clone(),
                StructMeta {
                    name: name.clone(),
                    fields: field_infos,
                    is_linear: *is_linear,
                    invariants: Vec::new(),
                    invariant_chunks: inv_gids,
                    state_transitions: state_transitions.clone(),
                },
            );
            Ok(())
        }
        CompiledDecl::Enum {
            name,
            variants,
            is_linear,
        } => {
            let vis: Vec<bs_ir::value::VariantInfo> = variants
                .iter()
                .map(|(vname, arity)| bs_ir::value::VariantInfo {
                    name: vname.clone(),
                    arity: *arity,
                })
                .collect();
            rt.enum_defs.insert(
                name.clone(),
                EnumMeta {
                    name: name.clone(),
                    variants: vis.clone(),
                    is_linear: *is_linear,
                },
            );
            let mut ns = HashMap::new();
            for v in vis {
                let ename = name.clone();
                let vname = v.name.clone();
                if v.arity == 0 {
                    ns.insert(
                        v.name,
                        Value::Enum {
                            name: ename,
                            variant: vname,
                            fields: Vec::new(),
                        },
                    );
                } else {
                    ns.insert(
                        v.name,
                        Value::NativeFn {
                            name: format!("{ename}.{vname}"),
                            required_caps: Vec::new(),
                            func: Rc::new(move |args, _| {
                                Ok(Value::Enum {
                                    name: ename.clone(),
                                    variant: vname.clone(),
                                    fields: args,
                                })
                            }),
                        },
                    );
                }
            }
            env.borrow_mut()
                .define(name.clone(), Value::Module(Rc::new(ns)), false, false);
            Ok(())
        }
        CompiledDecl::Validator {
            type_name,
            fn_name,
            body_fn,
            cost_bound_fn: _,
        } => {
            let gid = chunk_base + *body_fn;
            let extra = unit
                .bundle
                .fn_extras
                .get(*body_fn)
                .cloned()
                .unwrap_or_default();
            let closure = Value::Closure {
                params: extra.params,
                body: Box::new(Expr::new(ExprKind::UnitLit, span)),
                chunk_id: Some(gid),
                upvalues: Vec::new(),
                env: Rc::clone(env),
                is_async: false,
                uses: None,
                requires_state: None,
                transitions_to: None,
            };
            rt.validators
                .insert(format!("{type_name}.{fn_name}"), closure.clone());
            rt.impl_methods
                .insert((type_name.clone(), fn_name.clone()), closure);
            Ok(())
        }
        CompiledDecl::Impl {
            target,
            trait_name: _,
            methods,
        } => {
            for (mname, lcid) in methods {
                let gid = chunk_base + *lcid;
                let extra = unit
                    .bundle
                    .fn_extras
                    .get(*lcid)
                    .cloned()
                    .unwrap_or_default();
                let closure = Value::Closure {
                    params: extra.params,
                    body: Box::new(Expr::new(ExprKind::UnitLit, span)),
                    chunk_id: Some(gid),
                    upvalues: Vec::new(),
                    env: Rc::clone(env),
                    is_async: extra.is_async,
                    uses: fn_uses(unit, *lcid),
                    requires_state: extra.requires_state,
                    transitions_to: extra.transitions_to,
                };
                rt.impl_methods
                    .insert((target.clone(), mname.clone()), closure);
            }
            Ok(())
        }
        CompiledDecl::Rel(rel) => {
            let field_names: Vec<String> = rel.params.iter().map(|(n, _)| n.clone()).collect();
            rt.rel_field_names.insert(rel.name.clone(), field_names);
            rt.datalog.register_rel((**rel).clone());
            if let RelKind::Extensional(expr) = &rel.kind {
                let val = rt.eval_expr_val(expr, env)?;
                if let Value::List(rows) = val {
                    for row in rows.borrow().iter() {
                        rt.datalog.add_fact(&rel.name, value_to_fact_row_bsc(row));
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
            Ok(())
        }
        CompiledDecl::Catalogue {
            name,
            locales,
            messages,
        } => {
            let mut mod_map = HashMap::new();
            let default_locale = locales.first().cloned().unwrap_or_else(|| "en".to_string());
            let mut msgs_owned: HashMap<String, Vec<(String, usize, usize)>> = HashMap::new();
            for (mn, arms) in messages {
                let list: Vec<(String, usize, usize)> = arms
                    .iter()
                    .map(|(loc, cid)| (loc.clone(), chunk_base + *cid, *cid))
                    .collect();
                msgs_owned.insert(mn.clone(), list.clone());
                let def_loc = default_locale.clone();
                let u = Arc::clone(unit);
                let cat_env = Rc::clone(env);
                let msg_fn = Value::NativeFn {
                    name: format!("{name}.{mn}"),
                    required_caps: Vec::new(),
                    func: Rc::new(move |args, host| {
                        let (loc, call_args) = if let Some(Value::Str(s)) = args.first() {
                            if list.iter().any(|(l, _, _)| l == s) {
                                (s.clone(), args[1..].to_vec())
                            } else {
                                (def_loc.clone(), args)
                            }
                        } else {
                            (def_loc.clone(), args)
                        };
                        let (_, gid, lcid) = list
                            .iter()
                            .find(|(l, _, _)| *l == loc)
                            .or_else(|| list.first())
                            .cloned()
                            .ok_or_else(|| BsError::new("I18N-001", "empty catalogue message"))?;
                        let extra = u.bundle.fn_extras.get(lcid).cloned().unwrap_or_default();
                        let cl = Value::Closure {
                            params: extra.params,
                            body: Box::new(Expr::new(ExprKind::UnitLit, Span::new(1, 1))),
                            chunk_id: Some(gid),
                            upvalues: Vec::new(),
                            env: Rc::clone(&cat_env),
                            is_async: false,
                            uses: None,
                            requires_state: None,
                            transitions_to: None,
                        };
                        host.call_value(cl, call_args, Span::new(1, 1))
                    }),
                };
                mod_map.insert(mn.clone(), msg_fn);
            }
            env.borrow_mut()
                .define(name.clone(), Value::Module(Rc::new(mod_map)), false, false);
            Ok(())
        }
        CompiledDecl::Session { name } => {
            env.borrow_mut().define(
                name.clone(),
                Value::Str(format!("Session<{name}>")),
                false,
                false,
            );
            Ok(())
        }
        CompiledDecl::Service { name, methods, .. } => {
            let mut map = HashMap::new();
            for (mname, lcid) in methods {
                let gid = chunk_base + *lcid;
                let extra = unit
                    .bundle
                    .fn_extras
                    .get(*lcid)
                    .cloned()
                    .unwrap_or_default();
                let cl = Value::Closure {
                    params: extra.params,
                    body: Box::new(Expr::new(ExprKind::UnitLit, span)),
                    chunk_id: Some(gid),
                    upvalues: Vec::new(),
                    env: Rc::clone(env),
                    is_async: extra.is_async,
                    uses: fn_uses(unit, *lcid),
                    requires_state: None,
                    transitions_to: None,
                };
                map.insert(mname.clone(), cl);
            }
            map.insert("__service_name".to_string(), Value::Str(name.clone()));
            env.borrow_mut()
                .define(name.clone(), Value::Module(Rc::new(map)), false, false);
            Ok(())
        }
        CompiledDecl::Product { name, sections } => {
            let mut mod_map = HashMap::new();
            for (sname, kvs) in sections {
                let mut entries = Vec::new();
                for (k, lcid) in kvs {
                    let v = match run_unit_chunk(
                        rt,
                        chunk_base + *lcid,
                        Rc::clone(env),
                        Vec::new(),
                        Vec::new(),
                    ) {
                        Ok(val) => val,
                        Err(e) if e.code == "N-101" => {
                            if let Some(sym) = extract_single_load_global_name(unit, *lcid) {
                                Value::Str(sym)
                            } else {
                                return Err(e);
                            }
                        }
                        Err(e) => return Err(e),
                    };
                    entries.push((Value::Str(k.clone()), v));
                }
                mod_map.insert(sname.clone(), Value::Map(Rc::new(RefCell::new(entries))));
            }
            env.borrow_mut()
                .define(name.clone(), Value::Module(Rc::new(mod_map)), false, false);
            Ok(())
        }
        CompiledDecl::Tokens { name, groups } => {
            let mut mod_map = HashMap::new();
            for (gname, entries) in groups {
                let mut map_entries = Vec::new();
                for (ename, lcid) in entries {
                    let v = run_unit_chunk(
                        rt,
                        chunk_base + *lcid,
                        Rc::clone(env),
                        Vec::new(),
                        Vec::new(),
                    )?;
                    map_entries.push((Value::Str(ename.clone()), v));
                }
                let gval = Value::Map(Rc::new(RefCell::new(map_entries)));
                mod_map.insert(gname.clone(), gval.clone());
                env.borrow_mut().define(gname.clone(), gval, false, false);
            }
            env.borrow_mut()
                .define(name.clone(), Value::Module(Rc::new(mod_map)), false, false);
            Ok(())
        }
        CompiledDecl::Component { name, .. } => {
            env.borrow_mut().define(
                name.clone(),
                Value::Struct {
                    name: name.clone(),
                    fields: Rc::new(RefCell::new(BTreeMap::new())),
                    state: Rc::new(RefCell::new(None)),
                },
                false,
                false,
            );
            Ok(())
        }
        CompiledDecl::Behavior { name, init_fn } => {
            if let Some(cid) = init_fn {
                let b_env = Env::child(Rc::clone(env));
                let _ = run_unit_chunk(rt, chunk_base + *cid, b_env, Vec::new(), Vec::new())?;
            }
            let _ = name;
            Ok(())
        }
        CompiledDecl::ViewDecl { .. } => Ok(()),
        CompiledDecl::Capability { name, scope } => {
            env.borrow_mut().define(
                name.clone(),
                Value::Cap(CapToken {
                    id: rt.next_cap_id(),
                    cap_name: name.clone(),
                    scope: scope.clone(),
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
        CompiledDecl::Migrate { target: _, step_fn } => {
            let _ = run_unit_chunk(
                rt,
                chunk_base + *step_fn,
                Rc::clone(env),
                Vec::new(),
                Vec::new(),
            )?;
            Ok(())
        }
        CompiledDecl::RefinementAlias { name, ty, pred_fn } => {
            rt.refinements
                .insert(name.clone(), (ty.clone(), pred_fn.map(|c| chunk_base + c)));
            Ok(())
        }
    }
}

fn value_to_fact_row_bsc(v: &Value) -> Vec<Value> {
    match v {
        Value::Tuple(xs) => xs.clone(),
        Value::List(xs) => xs.borrow().clone(),
        other => vec![other.clone()],
    }
}

fn extract_single_load_global_name(unit: &ExecutableUnit, lcid: usize) -> Option<String> {
    let f = unit.functions.get(lcid)?;
    if f.code.is_empty() {
        return None;
    }
    let op = Opcode::from_byte(f.code[0]).ok()?;
    if matches!(op, Opcode::LoadGlobal | Opcode::LoadGlobalBorrow) {
        let mut p = 1usize;
        let idx = read_uleb(&f.code, &mut p).ok()? as usize;
        return unit.strings.get(idx).cloned();
    }
    None
}

// =========================================================================
// Bytecode-native Forward-mode Automatic Differentiation (`@diff` + `grad`)
// =========================================================================

pub fn eval_dual_unit_fn(
    rt: &mut Runtime,
    gid: usize,
    params: &[String],
    args: &[Value],
) -> BsResult<Value> {
    if params.is_empty() || args.is_empty() {
        return Err(BsError::new(
            "R-106",
            "grad(fn) requires a function taking at least 1 parameter",
        ));
    }
    let idx = gid
        .checked_sub(UNIT_CHUNK_BASE)
        .ok_or_else(|| BsError::new("R-106", "invalid unit chunk for grad"))?;
    let (unit, fn_idx) = rt
        .unit_chunks
        .get(idx)
        .map(|(u, f)| (Arc::clone(u), *f))
        .ok_or_else(|| BsError::new("R-106", "missing unit function for grad"))?;
    let func = &unit.functions[fn_idx];

    let (d0, in_unit) = match &args[0] {
        Value::Quantity { val, unit: u } => (
            Dual {
                val: *val,
                deriv: 1.0,
                unit: u.clone(),
                deriv_unit: Unit::dimensionless().div(u)?,
            },
            u.clone(),
        ),
        Value::Float(v) => (
            Dual {
                val: *v,
                deriv: 1.0,
                unit: Unit::dimensionless(),
                deriv_unit: Unit::dimensionless(),
            },
            Unit::dimensionless(),
        ),
        Value::Int(i) => (
            Dual {
                val: *i as f64,
                deriv: 1.0,
                unit: Unit::dimensionless(),
                deriv_unit: Unit::dimensionless(),
            },
            Unit::dimensionless(),
        ),
        other => {
            return Err(BsError::new(
                "T-214",
                format!(
                    "grad requires scalar or quantity input, found {}",
                    other.type_name()
                ),
            ))
        }
    };

    let mut locals = vec![
        Dual {
            val: 0.0,
            deriv: 0.0,
            unit: Unit::dimensionless(),
            deriv_unit: Unit::dimensionless(),
        };
        (func.meta.local_count as usize).max(args.len())
    ];
    locals[0] = d0;
    for (i, a) in args.iter().enumerate().skip(1) {
        if i < locals.len() {
            locals[i] = value_to_dual_const(a)?;
        }
    }

    let code = &func.code;
    let mut stack: Vec<Dual> = Vec::with_capacity(32);
    let mut ip = 0usize;
    let span = Span::new(1, 1);

    let mut result = None;
    while ip < code.len() {
        let op = Opcode::from_byte(code[ip])?;
        ip += 1;
        match op {
            Opcode::Nop => {}
            Opcode::Pop => {
                stack.pop();
            }
            Opcode::Dup => {
                if let Some(t) = stack.last().cloned() {
                    stack.push(t);
                }
            }
            Opcode::ConstInt => {
                let v = read_sleb(code, &mut ip)?;
                stack.push(scalar_dual(v as f64, Unit::dimensionless()));
            }
            Opcode::ConstFloat => {
                let v = f64::from_le_bytes(code[ip..ip + 8].try_into().unwrap());
                ip += 8;
                stack.push(scalar_dual(v, Unit::dimensionless()));
            }
            Opcode::ConstQuantity => {
                let v = f64::from_le_bytes(code[ip..ip + 8].try_into().unwrap());
                ip += 8;
                let uidx = read_uleb(code, &mut ip)? as usize;
                let u = parse_unit_with_registry(str_at(&unit, uidx)?, &rt.units, span)?;
                stack.push(scalar_dual(v, u));
            }
            Opcode::LoadLocal | Opcode::LoadLocalBorrow => {
                let s = read_uleb(code, &mut ip)? as usize;
                stack.push(locals[s].clone());
            }
            Opcode::InitLocal => {
                let s = read_uleb(code, &mut ip)? as usize;
                ip += 1;
                if let Some(d) = stack.pop() {
                    locals[s] = d;
                }
            }
            Opcode::StoreLocal => {
                let s = read_uleb(code, &mut ip)? as usize;
                if let Some(d) = stack.pop() {
                    locals[s] = d;
                }
            }
            Opcode::LoadGlobal | Opcode::LoadGlobalBorrow => {
                let sidx = read_uleb(code, &mut ip)? as usize;
                let name = str_at(&unit, sidx)?;
                if let Some(v) = rt.global.borrow().get_val(name) {
                    if matches!(v, Value::Module(_)) {
                        // e.g. `Math` before `CallMethod("sin")`
                        stack.push(Dual {
                            val: f64::NAN,
                            deriv: 0.0,
                            unit: Unit::dimensionless(),
                            deriv_unit: Unit::dimensionless(),
                        });
                    } else {
                        stack.push(value_to_dual_const(&v)?);
                    }
                } else {
                    return Err(BsError::new(
                        "N-201",
                        format!("unbound variable '{name}' in grad bytecode"),
                    ));
                }
            }
            Opcode::CheckTypeRefinement => {
                let _ = read_uleb(code, &mut ip)?;
            }
            Opcode::Neg => {
                let d = stack
                    .pop()
                    .ok_or_else(|| BsError::new("R-106", "grad stack underflow"))?;
                stack.push(Dual {
                    val: -d.val,
                    deriv: -d.deriv,
                    unit: d.unit,
                    deriv_unit: d.deriv_unit,
                });
            }
            Opcode::Add | Opcode::Sub => {
                let b = stack
                    .pop()
                    .ok_or_else(|| BsError::new("R-106", "grad stack underflow"))?;
                let a = stack
                    .pop()
                    .ok_or_else(|| BsError::new("R-106", "grad stack underflow"))?;
                let ratio = if a.unit.same_dimension(&b.unit) {
                    b.unit.scale / a.unit.scale
                } else {
                    1.0
                };
                let (val, deriv) = if op == Opcode::Add {
                    (a.val + b.val * ratio, a.deriv + b.deriv * ratio)
                } else {
                    (a.val - b.val * ratio, a.deriv - b.deriv * ratio)
                };
                stack.push(Dual {
                    val,
                    deriv,
                    unit: a.unit,
                    deriv_unit: a.deriv_unit,
                });
            }
            Opcode::Mul => {
                let b = stack
                    .pop()
                    .ok_or_else(|| BsError::new("R-106", "grad stack underflow"))?;
                let a = stack
                    .pop()
                    .ok_or_else(|| BsError::new("R-106", "grad stack underflow"))?;
                stack.push(Dual {
                    val: a.val * b.val,
                    deriv: a.deriv * b.val + a.val * b.deriv,
                    unit: a.unit.mul(&b.unit)?,
                    deriv_unit: Unit::dimensionless(),
                });
            }
            Opcode::Div => {
                let b = stack
                    .pop()
                    .ok_or_else(|| BsError::new("R-106", "grad stack underflow"))?;
                let a = stack
                    .pop()
                    .ok_or_else(|| BsError::new("R-106", "grad stack underflow"))?;
                stack.push(Dual {
                    val: a.val / b.val,
                    deriv: (a.deriv * b.val - a.val * b.deriv) / (b.val * b.val),
                    unit: a.unit.div(&b.unit)?,
                    deriv_unit: Unit::dimensionless(),
                });
            }
            Opcode::Pow => {
                let b = stack
                    .pop()
                    .ok_or_else(|| BsError::new("R-106", "grad stack underflow"))?;
                let a = stack
                    .pop()
                    .ok_or_else(|| BsError::new("R-106", "grad stack underflow"))?;
                let exp = b.val;
                let u = Rational::from_f64(exp)
                    .map(|r| a.unit.pow_rational(r))
                    .unwrap_or_else(|| a.unit.pow_int(exp.round() as i32));
                stack.push(Dual {
                    val: a.val.powf(exp),
                    deriv: exp * a.val.powf(exp - 1.0) * a.deriv,
                    unit: u,
                    deriv_unit: Unit::dimensionless(),
                });
            }
            Opcode::CallMethod => {
                let midx = read_uleb(code, &mut ip)? as usize;
                let argc = read_uleb(code, &mut ip)? as usize;
                let mname = str_at(&unit, midx)?;
                if argc == 1 {
                    let x = stack
                        .pop()
                        .ok_or_else(|| BsError::new("R-106", "grad stack underflow"))?;
                    let _recv = stack.pop();
                    let d = match mname {
                        "sin" => Dual {
                            val: x.val.sin(),
                            deriv: x.val.cos() * x.deriv,
                            unit: Unit::dimensionless(),
                            deriv_unit: Unit::dimensionless(),
                        },
                        "cos" => Dual {
                            val: x.val.cos(),
                            deriv: -x.val.sin() * x.deriv,
                            unit: Unit::dimensionless(),
                            deriv_unit: Unit::dimensionless(),
                        },
                        "sqrt" => Dual {
                            val: x.val.sqrt(),
                            deriv: 0.5 / x.val.sqrt() * x.deriv,
                            unit: x.unit.sqrt(),
                            deriv_unit: Unit::dimensionless(),
                        },
                        "ln" => Dual {
                            val: x.val.ln(),
                            deriv: x.deriv / x.val,
                            unit: Unit::dimensionless(),
                            deriv_unit: Unit::dimensionless(),
                        },
                        "exp" => {
                            let ev = x.val.exp();
                            Dual {
                                val: ev,
                                deriv: ev * x.deriv,
                                unit: Unit::dimensionless(),
                                deriv_unit: Unit::dimensionless(),
                            }
                        }
                        _ => {
                            return Err(BsError::new(
                                "R-106",
                                format!("unsupported Math.{mname} in grad"),
                            ))
                        }
                    };
                    stack.push(d);
                } else {
                    return Err(BsError::new("R-106", "unsupported method arity in grad"));
                }
            }
            Opcode::Return | Opcode::Halt => {
                result = stack.pop();
                break;
            }
            _ => {
                return Err(BsError::new(
                    "R-106",
                    format!("unsupported opcode {op:?} inside grad"),
                ))
            }
        }
    }

    let res = result.unwrap_or_else(|| scalar_dual(0.0, Unit::dimensionless()));
    let out_unit = res.unit.div(&in_unit)?;
    if out_unit.is_dimensionless() {
        Ok(Value::Float(res.deriv * out_unit.scale))
    } else {
        Ok(Value::Quantity {
            val: res.deriv,
            unit: out_unit,
        })
    }
}

fn scalar_dual(val: f64, unit: Unit) -> Dual {
    Dual {
        val,
        deriv: 0.0,
        unit,
        deriv_unit: Unit::dimensionless(),
    }
}

fn value_to_dual_const(v: &Value) -> BsResult<Dual> {
    match v {
        Value::Int(i) => Ok(scalar_dual(*i as f64, Unit::dimensionless())),
        Value::Float(f) => Ok(scalar_dual(*f, Unit::dimensionless())),
        Value::Quantity { val, unit } => Ok(scalar_dual(*val, unit.clone())),
        other => Err(BsError::new(
            "R-106",
            format!("non-numeric constant '{}' in grad", other.type_name()),
        )),
    }
}

// =========================================================================
// Live Reactive Component Mounting, Theme Resolution & Diff/Patch Engine
// =========================================================================

#[derive(Debug, Clone)]
struct LiveEventEntry {
    path: NodePath,
    hook: String,
    handler_chunk: usize,
    env: Rc<RefCell<Env>>,
}

#[derive(Debug, Clone)]
struct LiveBindEntry {
    path: NodePath,
    prop_name: String,
    setter_chunk: usize,
    env: Rc<RefCell<Env>>,
}

#[derive(Debug, Clone)]
enum SignalSlotKind {
    TextNode,
    ElementProp { key: String, is_style: bool },
    ElementBindProp { prop_name: String },
}

#[derive(Debug, Clone)]
struct SignalSlot {
    deps: BTreeSet<String>,
    path: NodePath,
    chunk_id: usize,
    env: Rc<RefCell<Env>>,
    kind: SignalSlotKind,
}

/// Telemetry from the most recent `LiveComponent` refresh/patch pass.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RefreshStats {
    pub evaluated_slots: usize,
    pub total_slots: usize,
    pub used_surgical_path: bool,
}

#[derive(Default)]
struct ViewEvalCtx {
    events: Vec<LiveEventEntry>,
    bindings: Vec<LiveBindEntry>,
    slots: Vec<SignalSlot>,
    structural_deps: BTreeSet<String>,
    total_slots: usize,
    has_child_use: bool,
}

fn run_tracked_view_chunk(
    rt: &mut Runtime,
    gid: usize,
    env: Rc<RefCell<Env>>,
) -> BsResult<(Value, BTreeSet<String>)> {
    let prev = rt.view_read_tracker.replace(BTreeSet::new());
    let res = run_unit_chunk(rt, gid, env, Vec::new(), Vec::new());
    let collected = rt.view_read_tracker.take().unwrap_or_default();
    if let Some(mut p) = prev {
        p.extend(collected.iter().cloned());
        rt.view_read_tracker = Some(p);
    }
    Ok((res?, collected))
}

fn scene_node_at_mut<'a>(scene: &'a mut Scene, path: &[usize]) -> Option<&'a mut SceneNode> {
    let (&first, rest) = path.split_first()?;
    let mut cur = scene.roots.get_mut(first)?;
    for &idx in rest {
        cur = match cur {
            SceneNode::Element { children, .. } | SceneNode::Group { children } => {
                children.get_mut(idx)?
            }
            SceneNode::Text(_) => return None,
        };
    }
    Some(cur)
}

/// Live mounted interactive component executing inside a `.bsc` unit.
pub struct LiveComponent {
    pub unit: Arc<ExecutableUnit>,
    pub chunk_base: usize,
    pub component_idx: usize,
    pub env: Rc<RefCell<Env>>,
    pub env_flags: Vec<String>,
    pub active_pseudo: BTreeMap<NodePath, String>,
    pub scene: Scene,
    pub last_refresh_stats: RefreshStats,
    events: Vec<LiveEventEntry>,
    bindings: Vec<LiveBindEntry>,
    slots: Vec<SignalSlot>,
    structural_deps: BTreeSet<String>,
    total_expr_slots: usize,
    has_child_use: bool,
}

impl LiveComponent {
    /// Mount component `component_name` (or first component if `None`) from `unit`.
    pub fn mount(
        rt: &mut Runtime,
        unit: Arc<ExecutableUnit>,
        component_name: Option<&str>,
        props: BTreeMap<String, Value>,
    ) -> BsResult<Self> {
        Self::mount_with_restored_state(rt, unit, component_name, props, None, None)
    }

    /// Mount component directly from a saved/server-provided state snapshot without
    /// running redundant intermediate view refreshes (zero-hydration activation).
    pub fn mount_with_restored_state(
        rt: &mut Runtime,
        unit: Arc<ExecutableUnit>,
        component_name: Option<&str>,
        props: BTreeMap<String, Value>,
        global_state: Option<&BTreeMap<String, Value>>,
        component_state: Option<&BTreeMap<String, Value>>,
    ) -> BsResult<Self> {
        let base = register_unit(rt, &unit);
        let entry_local = unit
            .header
            .entry_point
            .map(|e| e as usize)
            .or_else(|| unit.functions.iter().position(|f| f.meta.is_entry))
            .unwrap_or(0);
        let root_env = Rc::clone(&rt.global);
        run_unit_chunk(
            rt,
            base + entry_local,
            Rc::clone(&root_env),
            Vec::new(),
            Vec::new(),
        )?;

        if let Some(gs) = global_state {
            for (name, val) in gs {
                if rt.global.borrow_mut().assign(name, val.clone()).is_ok() {
                    rt.notify_state_write(name, Span::new(1, 1))?;
                }
            }
        }

        let comp_idx = if let Some(cname) = component_name {
            unit.bundle
                .components
                .iter()
                .position(|c| c.name == cname)
                .ok_or_else(|| BsError::new("UI-001", format!("component '{cname}' not found")))?
        } else if !unit.bundle.components.is_empty() {
            0
        } else {
            return Err(BsError::new(
                "UI-001",
                "executable unit has no compiled components",
            ));
        };

        let comp = &unit.bundle.components[comp_idx];
        let comp_env = Env::child(root_env);

        for (pname, default_opt) in &comp.params {
            let val = if let Some(v) = props.get(pname) {
                v.clone()
            } else if let Some(dc) = default_opt {
                run_unit_chunk(rt, base + *dc, Rc::clone(&comp_env), Vec::new(), Vec::new())?
            } else {
                Value::UnitLit
            };
            comp_env
                .borrow_mut()
                .define(pname.clone(), val, false, false);
        }

        run_unit_chunk(
            rt,
            base + comp.init_chunk,
            Rc::clone(&comp_env),
            Vec::new(),
            Vec::new(),
        )?;

        if let Some(cs) = component_state {
            for (name, val) in cs {
                if comp_env.borrow_mut().assign(name, val.clone()).is_ok() {
                    rt.notify_state_write(name, Span::new(1, 1))?;
                }
            }
        }

        let mut mounted = Self {
            unit,
            chunk_base: base,
            component_idx: comp_idx,
            env: comp_env,
            env_flags: Vec::new(),
            active_pseudo: BTreeMap::new(),
            scene: Scene::default(),
            last_refresh_stats: RefreshStats::default(),
            events: Vec::new(),
            bindings: Vec::new(),
            slots: Vec::new(),
            structural_deps: BTreeSet::new(),
            total_expr_slots: 0,
            has_child_use: false,
        };
        let _ = mounted.refresh(rt)?;
        Ok(mounted)
    }

    /// Set responsive `@env` flags (e.g. `compact`, `wide`, `dark`).
    pub fn set_env_flags(&mut self, flags: Vec<String>) {
        self.env_flags = flags;
    }

    /// Surgical O(changed) update when only signal-bound text/props changed; falls back
    /// automatically to full [`Self::refresh`] if structural/style dependencies changed.
    pub fn refresh_for_changes(
        &mut self,
        rt: &mut Runtime,
        changed: &BTreeSet<String>,
    ) -> BsResult<Vec<RenderPatch>> {
        if self.scene.revision == 0
            || self.has_child_use
            || changed.iter().any(|c| self.structural_deps.contains(c))
        {
            return self.refresh(rt);
        }
        if changed.is_empty() {
            self.last_refresh_stats = RefreshStats {
                evaluated_slots: 0,
                total_slots: self.total_expr_slots,
                used_surgical_path: true,
            };
            return Ok(Vec::new());
        }

        let mut patches = Vec::new();
        let mut style_dirty_paths: BTreeSet<NodePath> = BTreeSet::new();
        let mut props_dirty_paths: BTreeSet<NodePath> = BTreeSet::new();
        let mut evaluated = 0usize;

        for slot in &self.slots {
            if !slot.deps.iter().any(|d| changed.contains(d)) {
                continue;
            }
            evaluated += 1;
            let val = run_unit_chunk(
                rt,
                self.chunk_base + slot.chunk_id,
                Rc::clone(&slot.env),
                Vec::new(),
                Vec::new(),
            )?;
            let rendered = display_ui(&val);
            let Some(target) = scene_node_at_mut(&mut self.scene, &slot.path) else {
                return self.refresh(rt);
            };
            match &slot.kind {
                SignalSlotKind::TextNode => {
                    let SceneNode::Text(existing) = target else {
                        return self.refresh(rt);
                    };
                    if *existing != rendered {
                        *existing = rendered.clone();
                        patches.push(RenderPatch::SetText {
                            path: slot.path.clone(),
                            text: rendered,
                        });
                    }
                }
                SignalSlotKind::ElementProp { key, is_style } => {
                    let SceneNode::Element {
                        id, props, style, ..
                    } = target
                    else {
                        return self.refresh(rt);
                    };
                    if key == "id" {
                        if id.as_deref() != Some(rendered.as_str()) {
                            return self.refresh(rt);
                        }
                    } else if *is_style {
                        if style.get(key) != Some(&rendered) {
                            style.insert(key.clone(), rendered);
                            style_dirty_paths.insert(slot.path.clone());
                        }
                    } else if props.get(key) != Some(&rendered) {
                        props.insert(key.clone(), rendered);
                        props_dirty_paths.insert(slot.path.clone());
                    }
                }
                SignalSlotKind::ElementBindProp { prop_name } => {
                    let SceneNode::Element { props, .. } = target else {
                        return self.refresh(rt);
                    };
                    if props.get(prop_name) != Some(&rendered) {
                        props.insert(prop_name.clone(), rendered);
                        props_dirty_paths.insert(slot.path.clone());
                    }
                }
            }
        }

        for path in style_dirty_paths {
            if let Some(SceneNode::Element { style, .. }) = self.scene.node_at(&path) {
                patches.push(RenderPatch::SetStyle {
                    path,
                    style: style.clone(),
                });
            }
        }
        for path in props_dirty_paths {
            if let Some(SceneNode::Element { props, .. }) = self.scene.node_at(&path) {
                patches.push(RenderPatch::SetProps {
                    path,
                    props: props.clone(),
                });
            }
        }

        if !patches.is_empty() {
            self.scene.revision = self.scene.revision.saturating_add(1);
        }
        self.last_refresh_stats = RefreshStats {
            evaluated_slots: evaluated,
            total_slots: self.total_expr_slots,
            used_surgical_path: true,
        };
        Ok(patches)
    }

    /// Re-evaluate dynamic view + styles and return `(new_revision, minimal_patches)`.
    pub fn refresh(&mut self, rt: &mut Runtime) -> BsResult<Vec<RenderPatch>> {
        let comp = self.unit.bundle.components[self.component_idx].clone();
        let mut ctx = ViewEvalCtx::default();
        let mut roots = Vec::new();

        // Track any reactive reads inside component-level styles as structural dependencies.
        let prev_tracker = rt.view_read_tracker.replace(BTreeSet::new());
        let style_res = self.eval_component_styles(rt, &comp.styles);
        let style_deps = rt.view_read_tracker.take().unwrap_or_default();
        rt.view_read_tracker = prev_tracker;
        let (root_style, rules) = style_res?;
        ctx.structural_deps.extend(style_deps);

        let mut wrap_children = Vec::new();
        let base_path = vec![0usize];
        self.eval_view_list(
            rt,
            &comp.view,
            &self.env.clone(),
            &rules,
            &base_path,
            &mut wrap_children,
            &mut ctx,
        )?;

        let mut root_props = SceneProps::new();
        if let Some(theme) = &comp.style_theme {
            root_props.insert("theme".to_string(), theme.clone());
        }
        let comp_node = SceneNode::Element {
            tag: "component".to_string(),
            id: None,
            classes: vec![comp.name.clone()],
            props: root_props,
            style: root_style,
            events: Vec::new(),
            children: wrap_children,
        };
        roots.push(comp_node);

        let next_scene = Scene {
            roots,
            revision: self.scene.revision + 1,
        };
        let patches = diff_scenes(&self.scene, &next_scene);
        if !patches.is_empty() || self.scene.revision == 0 {
            self.scene = next_scene;
        }
        self.events = ctx.events;
        self.bindings = ctx.bindings;
        self.slots = ctx.slots;
        self.structural_deps = ctx.structural_deps;
        self.total_expr_slots = ctx.total_slots;
        self.has_child_use = ctx.has_child_use;
        self.last_refresh_stats = RefreshStats {
            evaluated_slots: self.total_expr_slots,
            total_slots: self.total_expr_slots,
            used_surgical_path: false,
        };
        Ok(patches)
    }

    /// Set active pseudo-state (`hover`, `active`, `focus`) on a node path and return incremental patches.
    pub fn set_pseudo_state(
        &mut self,
        rt: &mut Runtime,
        path: NodePath,
        state: Option<String>,
    ) -> BsResult<Vec<RenderPatch>> {
        match state {
            Some(s) => {
                self.active_pseudo.insert(path, s);
            }
            None => {
                self.active_pseudo.remove(&path);
            }
        }
        self.refresh(rt)
    }

    /// Return the first registered event binding `(path, hook)` matching `hook`.
    pub fn first_event_path(&self, hook: &str) -> Option<NodePath> {
        self.events
            .iter()
            .find(|e| e.hook == hook)
            .map(|e| e.path.clone())
    }

    /// Dispatch a UI event (`click`, `input`, etc.) targeting `path`, inside an atomic transaction.
    pub fn dispatch_event(
        &mut self,
        rt: &mut Runtime,
        path: &[usize],
        hook: &str,
        payload: Option<Value>,
    ) -> BsResult<(bool, Vec<RenderPatch>)> {
        let _ = rt.take_dirty_reactive_names();
        // Check two-way binding updates (`input`/`change`) if payload provided
        let mut handled = false;
        if let Some(val) = payload.clone() {
            if let Some(bind) = self
                .bindings
                .iter()
                .find(|b| {
                    b.path.as_slice() == path
                        && (hook.is_empty() || hook == "input" || b.prop_name == hook)
                })
                .cloned()
            {
                rt.begin_transaction();
                let res = run_unit_chunk(
                    rt,
                    self.chunk_base + bind.setter_chunk,
                    Rc::clone(&bind.env),
                    vec![val],
                    Vec::new(),
                );
                match res {
                    Ok(_) => rt.commit_transaction(Span::new(1, 1))?,
                    Err(e) => {
                        rt.rollback_transaction();
                        return Err(e);
                    }
                }
                handled = true;
            }
        }

        if let Some(ev) = self
            .events
            .iter()
            .find(|e| e.path.as_slice() == path && e.hook == hook)
            .cloned()
        {
            rt.begin_transaction();
            let exec_res = (|| -> BsResult<()> {
                let val = run_unit_chunk(
                    rt,
                    self.chunk_base + ev.handler_chunk,
                    Rc::clone(&ev.env),
                    Vec::new(),
                    Vec::new(),
                )?;
                if matches!(val, Value::Closure { .. } | Value::NativeFn { .. }) {
                    let args = if let Some(p) = payload {
                        match &val {
                            Value::Closure { params, .. } if !params.is_empty() => vec![p],
                            _ => Vec::new(),
                        }
                    } else {
                        Vec::new()
                    };
                    let _ = rt.call_value(val, args, Span::new(1, 1))?;
                }
                Ok(())
            })();
            match exec_res {
                Ok(()) => rt.commit_transaction(Span::new(1, 1))?,
                Err(e) => {
                    rt.rollback_transaction();
                    return Err(e);
                }
            }
            handled = true;
        }

        let patches = if handled {
            let changed = rt.take_dirty_reactive_names();
            self.refresh_for_changes(rt, &changed)?
        } else {
            Vec::new()
        };
        Ok((handled, patches))
    }

    fn eval_component_styles(
        &self,
        rt: &mut Runtime,
        items: &[CompiledStyleItemDesc],
    ) -> BsResult<(
        SceneStyle,
        Vec<(String, SceneStyle, Vec<(String, SceneStyle)>)>,
    )> {
        let mut root_style = SceneStyle::new();
        let mut rules = Vec::new();
        self.fold_style_items(rt, items, &mut root_style, &mut rules)?;
        Ok((root_style, rules))
    }

    fn fold_style_items(
        &self,
        rt: &mut Runtime,
        items: &[CompiledStyleItemDesc],
        root_style: &mut SceneStyle,
        rules: &mut Vec<(String, SceneStyle, Vec<(String, SceneStyle)>)>,
    ) -> BsResult<()> {
        for item in items {
            match item {
                CompiledStyleItemDesc::Prop { name, value_chunk } => {
                    let v = run_unit_chunk(
                        rt,
                        self.chunk_base + *value_chunk,
                        Rc::clone(&self.env),
                        Vec::new(),
                        Vec::new(),
                    )?;
                    root_style.insert(name.clone(), display_ui(&v));
                }
                CompiledStyleItemDesc::When { cond, props } => {
                    if self.env_flags.iter().any(|f| f == cond) {
                        for (k, cid) in props {
                            let v = run_unit_chunk(
                                rt,
                                self.chunk_base + *cid,
                                Rc::clone(&self.env),
                                Vec::new(),
                                Vec::new(),
                            )?;
                            root_style.insert(k.clone(), display_ui(&v));
                        }
                    }
                }
                CompiledStyleItemDesc::Rule(rule) => {
                    rules.push(self.eval_style_rule(rt, rule)?);
                }
                CompiledStyleItemDesc::Env { conds, rules: sub } => {
                    if conds.iter().all(|c| self.env_flags.iter().any(|f| f == c)) {
                        self.fold_style_items(rt, sub, root_style, rules)?;
                    }
                }
                CompiledStyleItemDesc::Use { name, args } => {
                    self.expand_mixin_into_style(rt, name, args, root_style)?;
                }
            }
        }
        Ok(())
    }

    fn eval_style_rule(
        &self,
        rt: &mut Runtime,
        rule: &CompiledStyleRuleDesc,
    ) -> BsResult<(String, SceneStyle, Vec<(String, SceneStyle)>)> {
        let mut style = SceneStyle::new();
        for (uname, uargs) in &rule.uses {
            self.expand_mixin_into_style(rt, uname, uargs, &mut style)?;
        }
        for (k, cid) in &rule.props {
            let v = run_unit_chunk(
                rt,
                self.chunk_base + *cid,
                Rc::clone(&self.env),
                Vec::new(),
                Vec::new(),
            )?;
            style.insert(k.clone(), display_ui(&v));
        }
        let mut whens = Vec::with_capacity(rule.whens.len());
        for (cond, wprops) in &rule.whens {
            let mut ws = SceneStyle::new();
            for (k, cid) in wprops {
                let v = run_unit_chunk(
                    rt,
                    self.chunk_base + *cid,
                    Rc::clone(&self.env),
                    Vec::new(),
                    Vec::new(),
                )?;
                ws.insert(k.clone(), display_ui(&v));
            }
            whens.push((cond.clone(), ws));
        }
        Ok((rule.selector.clone(), style, whens))
    }

    fn expand_mixin_into_style(
        &self,
        rt: &mut Runtime,
        name: &str,
        args: &[(Option<String>, usize)],
        target: &mut SceneStyle,
    ) -> BsResult<()> {
        let Some(mixin) = self
            .unit
            .bundle
            .mixins
            .iter()
            .find(|m| m.name == name)
            .cloned()
        else {
            return Ok(());
        };
        if let Some(base) = &mixin.base {
            self.expand_mixin_into_style(rt, base, &[], target)?;
        }
        let mixin_env = Env::child(Rc::clone(&self.env));
        let mut bound = BTreeMap::new();
        for (idx, (k_opt, arg_chunk)) in args.iter().enumerate() {
            let v = run_unit_chunk(
                rt,
                self.chunk_base + *arg_chunk,
                Rc::clone(&self.env),
                Vec::new(),
                Vec::new(),
            )?;
            if let Some(k) = k_opt {
                bound.insert(k.clone(), v);
            } else if let Some((pname, _)) = mixin.params.get(idx) {
                bound.insert(pname.clone(), v);
            }
        }
        for (pname, default_opt) in &mixin.params {
            let val = if let Some(v) = bound.remove(pname) {
                v
            } else if let Some(dc) = default_opt {
                run_unit_chunk(
                    rt,
                    self.chunk_base + *dc,
                    Rc::clone(&mixin_env),
                    Vec::new(),
                    Vec::new(),
                )?
            } else {
                Value::UnitLit
            };
            mixin_env
                .borrow_mut()
                .define(pname.clone(), val, false, false);
        }
        for it in &mixin.items {
            match it {
                CompiledStyleItemDesc::Prop { name, value_chunk } => {
                    let v = run_unit_chunk(
                        rt,
                        self.chunk_base + *value_chunk,
                        Rc::clone(&mixin_env),
                        Vec::new(),
                        Vec::new(),
                    )?;
                    target.insert(name.clone(), display_ui(&v));
                }
                CompiledStyleItemDesc::Use {
                    name: u,
                    args: uargs,
                } => {
                    self.expand_mixin_into_style(rt, u, uargs, target)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn eval_view_list(
        &self,
        rt: &mut Runtime,
        nodes: &[CompiledViewNodeDesc],
        cur_env: &Rc<RefCell<Env>>,
        rules: &[(String, SceneStyle, Vec<(String, SceneStyle)>)],
        parent_path: &[usize],
        out: &mut Vec<SceneNode>,
        ctx: &mut ViewEvalCtx,
    ) -> BsResult<()> {
        for node in nodes {
            match node {
                CompiledViewNodeDesc::Let {
                    mutable,
                    name,
                    value_chunk,
                } => {
                    ctx.total_slots += 1;
                    let (v, deps) = run_tracked_view_chunk(
                        rt,
                        self.chunk_base + *value_chunk,
                        Rc::clone(cur_env),
                    )?;
                    ctx.structural_deps.extend(deps);
                    cur_env
                        .borrow_mut()
                        .define(name.clone(), v, *mutable, false);
                }
                CompiledViewNodeDesc::Text { expr_chunk } => {
                    ctx.total_slots += 1;
                    let my_index = out.len();
                    let mut my_path = parent_path.to_vec();
                    my_path.push(my_index);
                    let (v, deps) = run_tracked_view_chunk(
                        rt,
                        self.chunk_base + *expr_chunk,
                        Rc::clone(cur_env),
                    )?;
                    if !deps.is_empty() {
                        ctx.slots.push(SignalSlot {
                            deps,
                            path: my_path,
                            chunk_id: *expr_chunk,
                            env: Rc::clone(cur_env),
                            kind: SignalSlotKind::TextNode,
                        });
                    }
                    out.push(SceneNode::Text(display_ui(&v)));
                }
                CompiledViewNodeDesc::If {
                    cond_chunk,
                    then_nodes,
                    else_nodes,
                } => {
                    ctx.total_slots += 1;
                    let (cond, deps) = run_tracked_view_chunk(
                        rt,
                        self.chunk_base + *cond_chunk,
                        Rc::clone(cur_env),
                    )?;
                    ctx.structural_deps.extend(deps);
                    let branch = if is_truthy(&cond) {
                        then_nodes
                    } else {
                        else_nodes
                    };
                    self.eval_view_list(rt, branch, cur_env, rules, parent_path, out, ctx)?;
                }
                CompiledViewNodeDesc::For {
                    match_site,
                    iter_chunk,
                    body,
                    ..
                } => {
                    ctx.total_slots += 1;
                    let (iter_val, deps) = run_tracked_view_chunk(
                        rt,
                        self.chunk_base + *iter_chunk,
                        Rc::clone(cur_env),
                    )?;
                    ctx.structural_deps.extend(deps);
                    let items = match iter_val {
                        Value::List(xs) | Value::Set(xs) => xs.borrow().clone(),
                        Value::Tuple(xs) | Value::Stream(xs) => xs,
                        Value::Store(st) => {
                            st.borrow().rows.iter().map(|(_, r)| r.clone()).collect()
                        }
                        _ => Vec::new(),
                    };
                    let msite = &self.unit.bundle.match_sites[*match_site];
                    for item in items {
                        let row_env = Env::child(Rc::clone(cur_env));
                        let mut bound = vec![None; msite.targets.len()];
                        if match_compiled_pat(
                            rt,
                            self.chunk_base,
                            &msite.pattern,
                            &item,
                            &row_env,
                            &mut bound,
                            Span::new(1, 1),
                        )? {
                            apply_bind_targets(&msite.targets, &bound, &mut [], &row_env);
                            self.eval_view_list(rt, body, &row_env, rules, parent_path, out, ctx)?;
                        }
                    }
                }
                CompiledViewNodeDesc::Match { expr_chunk, arms } => {
                    ctx.total_slots += 1;
                    let (scrut, deps) = run_tracked_view_chunk(
                        rt,
                        self.chunk_base + *expr_chunk,
                        Rc::clone(cur_env),
                    )?;
                    ctx.structural_deps.extend(deps);
                    for (site_opt, body) in arms {
                        let arm_env = Env::child(Rc::clone(cur_env));
                        if let Some(ms_idx) = site_opt {
                            let msite = &self.unit.bundle.match_sites[*ms_idx];
                            let mut bound = vec![None; msite.targets.len()];
                            if !match_compiled_pat(
                                rt,
                                self.chunk_base,
                                &msite.pattern,
                                &scrut,
                                &arm_env,
                                &mut bound,
                                Span::new(1, 1),
                            )? {
                                continue;
                            }
                            apply_bind_targets(&msite.targets, &bound, &mut [], &arm_env);
                        }
                        self.eval_view_list(rt, body, &arm_env, rules, parent_path, out, ctx)?;
                        break;
                    }
                }
                CompiledViewNodeDesc::Use { name, args, .. } => {
                    // Render child BetterScript component directly into the same retained scene!
                    if let Some(child_idx) = self
                        .unit
                        .bundle
                        .components
                        .iter()
                        .position(|c| c.name == *name)
                    {
                        ctx.has_child_use = true;
                        let mut props_map = BTreeMap::new();
                        for (k_opt, cid) in args {
                            ctx.total_slots += 1;
                            let (v, deps) = run_tracked_view_chunk(
                                rt,
                                self.chunk_base + *cid,
                                Rc::clone(cur_env),
                            )?;
                            ctx.structural_deps.extend(deps);
                            if let Some(k) = k_opt {
                                props_map.insert(k.clone(), v);
                            } else if let Some((pname, _)) =
                                self.unit.bundle.components[child_idx].params.first()
                            {
                                props_map.insert(pname.clone(), v);
                            }
                        }
                        let child_comp = LiveComponent::mount(
                            rt,
                            Arc::clone(&self.unit),
                            Some(name),
                            props_map,
                        )?;
                        out.extend(child_comp.scene.roots);
                    }
                }
                CompiledViewNodeDesc::Slot { fallback, .. } => {
                    self.eval_view_list(rt, fallback, cur_env, rules, parent_path, out, ctx)?;
                }
                CompiledViewNodeDesc::Element {
                    tag,
                    classes,
                    inline_props,
                    text_chunk,
                    dynamic_props,
                    bindings: el_binds,
                    events: el_events,
                    children: el_children,
                    uses,
                } => {
                    let my_index = out.len();
                    let mut my_path = parent_path.to_vec();
                    my_path.push(my_index);

                    let mut id: Option<String> = None;
                    let mut props = SceneProps::new();
                    let mut style = SceneStyle::new();

                    // Match component-scoped rules (direct selector / class match — no cascade)
                    for (sel, rstyle, rwhens) in rules {
                        let matches_sel = sel == tag
                            || classes.iter().any(|c| sel == &format!(".{c}"))
                            || id.as_ref().is_some_and(|i| sel == &format!("#{i}"));
                        if matches_sel {
                            for (k, v) in rstyle {
                                style.insert(k.clone(), v.clone());
                            }
                            if let Some(active) = self.active_pseudo.get(&my_path) {
                                for (cond, ws) in rwhens {
                                    if cond == active {
                                        for (k, v) in ws {
                                            style.insert(k.clone(), v.clone());
                                        }
                                    }
                                }
                            }
                        }
                    }
                    for (uname, uargs) in uses {
                        self.expand_mixin_into_style(rt, uname, uargs, &mut style)?;
                    }

                    for (k, cid) in inline_props {
                        ctx.total_slots += 1;
                        let (v, deps) =
                            run_tracked_view_chunk(rt, self.chunk_base + *cid, Rc::clone(cur_env))?;
                        let s = display_ui(&v);
                        let is_style = is_style_key_name(k);
                        if !deps.is_empty() {
                            ctx.slots.push(SignalSlot {
                                deps,
                                path: my_path.clone(),
                                chunk_id: *cid,
                                env: Rc::clone(cur_env),
                                kind: SignalSlotKind::ElementProp {
                                    key: k.clone(),
                                    is_style,
                                },
                            });
                        }
                        if k == "id" {
                            id = Some(s);
                        } else if is_style {
                            style.insert(k.clone(), s);
                        } else {
                            props.insert(k.clone(), s);
                        }
                    }

                    for (k, cid) in dynamic_props {
                        ctx.total_slots += 1;
                        let (v, deps) =
                            run_tracked_view_chunk(rt, self.chunk_base + *cid, Rc::clone(cur_env))?;
                        let s = display_ui(&v);
                        let is_style = is_style_key_name(k);
                        if !deps.is_empty() {
                            ctx.slots.push(SignalSlot {
                                deps,
                                path: my_path.clone(),
                                chunk_id: *cid,
                                env: Rc::clone(cur_env),
                                kind: SignalSlotKind::ElementProp {
                                    key: k.clone(),
                                    is_style,
                                },
                            });
                        }
                        if k == "id" {
                            id = Some(s);
                        } else if is_style {
                            style.insert(k.clone(), s);
                        } else {
                            props.insert(k.clone(), s);
                        }
                    }

                    for b in el_binds {
                        ctx.total_slots += 1;
                        let (v, deps) = run_tracked_view_chunk(
                            rt,
                            self.chunk_base + b.getter_chunk,
                            Rc::clone(cur_env),
                        )?;
                        if !deps.is_empty() {
                            ctx.slots.push(SignalSlot {
                                deps,
                                path: my_path.clone(),
                                chunk_id: b.getter_chunk,
                                env: Rc::clone(cur_env),
                                kind: SignalSlotKind::ElementBindProp {
                                    prop_name: b.prop_name.clone(),
                                },
                            });
                        }
                        props.insert(b.prop_name.clone(), display_ui(&v));
                        if let Some(sc) = b.setter_chunk {
                            ctx.bindings.push(LiveBindEntry {
                                path: my_path.clone(),
                                prop_name: b.prop_name.clone(),
                                setter_chunk: sc,
                                env: Rc::clone(cur_env),
                            });
                        }
                    }

                    let mut ev_bindings = Vec::with_capacity(el_events.len());
                    for ev in el_events {
                        ev_bindings.push(EventBinding {
                            event: ev.hook.clone(),
                            path: my_path.clone(),
                            handler: EventHandler::Function(ev.handler_chunk as u32),
                            modifiers: ev.modifiers.clone(),
                        });
                        ctx.events.push(LiveEventEntry {
                            path: my_path.clone(),
                            hook: ev.hook.clone(),
                            handler_chunk: ev.handler_chunk,
                            env: Rc::clone(cur_env),
                        });
                    }

                    let mut children = Vec::new();
                    if let Some(tc) = text_chunk {
                        ctx.total_slots += 1;
                        let mut text_path = my_path.clone();
                        text_path.push(children.len());
                        let (tv, deps) =
                            run_tracked_view_chunk(rt, self.chunk_base + *tc, Rc::clone(cur_env))?;
                        if !deps.is_empty() {
                            ctx.slots.push(SignalSlot {
                                deps,
                                path: text_path,
                                chunk_id: *tc,
                                env: Rc::clone(cur_env),
                                kind: SignalSlotKind::TextNode,
                            });
                        }
                        children.push(SceneNode::Text(display_ui(&tv)));
                    }
                    self.eval_view_list(
                        rt,
                        el_children,
                        cur_env,
                        rules,
                        &my_path,
                        &mut children,
                        ctx,
                    )?;

                    out.push(SceneNode::Element {
                        tag: tag.clone(),
                        id,
                        classes: classes.clone(),
                        props,
                        style,
                        events: ev_bindings,
                        children,
                    });
                }
            }
        }
        Ok(())
    }
}

fn is_style_key_name(k: &str) -> bool {
    matches!(
        k,
        "bg" | "background"
            | "color"
            | "padding"
            | "margin"
            | "gap"
            | "width"
            | "height"
            | "radius"
            | "border"
            | "layout"
            | "align"
            | "justify"
            | "font_size"
            | "font-size"
            | "shadow"
            | "grow"
            | "flex"
    )
}

/// Compute minimal retained scene patches transforming `old` into `new`.
pub fn diff_scenes(old: &Scene, new: &Scene) -> Vec<RenderPatch> {
    let mut patches = Vec::new();
    diff_node_lists(&old.roots, &new.roots, &Vec::new(), &mut patches);
    patches
}

fn diff_node_lists(
    old: &[SceneNode],
    new: &[SceneNode],
    parent_path: &NodePath,
    patches: &mut Vec<RenderPatch>,
) {
    let common = old.len().min(new.len());
    for i in 0..common {
        let mut p = parent_path.clone();
        p.push(i);
        diff_node(&old[i], &new[i], &p, patches);
    }
    if new.len() > old.len() {
        for (idx, n) in new.iter().enumerate().skip(common) {
            patches.push(RenderPatch::Insert {
                parent: parent_path.clone(),
                index: idx,
                node: n.clone(),
            });
        }
    } else if old.len() > new.len() {
        for idx in (common..old.len()).rev() {
            let mut p = parent_path.clone();
            p.push(idx);
            patches.push(RenderPatch::Remove { path: p });
        }
    }
}

fn diff_node(old: &SceneNode, new: &SceneNode, path: &NodePath, patches: &mut Vec<RenderPatch>) {
    match (old, new) {
        (SceneNode::Text(a), SceneNode::Text(b)) => {
            if a != b {
                patches.push(RenderPatch::SetText {
                    path: path.clone(),
                    text: b.clone(),
                });
            }
        }
        (
            SceneNode::Element {
                tag: t1,
                id: i1,
                classes: cl1,
                props: p1,
                style: s1,
                children: c1,
                ..
            },
            SceneNode::Element {
                tag: t2,
                id: i2,
                classes: cl2,
                props: p2,
                style: s2,
                children: c2,
                ..
            },
        ) if t1 == t2 && i1 == i2 && cl1 == cl2 => {
            if s1 != s2 {
                patches.push(RenderPatch::SetStyle {
                    path: path.clone(),
                    style: s2.clone(),
                });
            }
            if p1 != p2 {
                patches.push(RenderPatch::SetProps {
                    path: path.clone(),
                    props: p2.clone(),
                });
            }
            diff_node_lists(c1, c2, path, patches);
        }
        (SceneNode::Group { children: c1 }, SceneNode::Group { children: c2 }) => {
            diff_node_lists(c1, c2, path, patches);
        }
        _ => {
            patches.push(RenderPatch::Replace {
                path: path.clone(),
                node: new.clone(),
            });
        }
    }
}

// =========================================================================
// Low-level LEB128 & Expectation Recovery Helpers
// =========================================================================

fn read_uleb(data: &[u8], pos: &mut usize) -> BsResult<u64> {
    let mut result: u64 = 0;
    let mut shift = 0u32;
    loop {
        if *pos >= data.len() {
            return Err(BsError::new("BSC-001", "truncated ULEB128 operand"));
        }
        let b = data[*pos];
        *pos += 1;
        result |= ((b & 0x7f) as u64) << shift;
        if b & 0x80 == 0 {
            return Ok(result);
        }
        shift += 7;
        if shift > 63 {
            return Err(BsError::new("BSC-002", "ULEB128 overflow"));
        }
    }
}

fn read_sleb(data: &[u8], pos: &mut usize) -> BsResult<i64> {
    let mut result: i64 = 0;
    let mut shift = 0u32;
    let mut b;
    loop {
        if *pos >= data.len() {
            return Err(BsError::new("BSC-003", "truncated SLEB128 operand"));
        }
        b = data[*pos];
        *pos += 1;
        result |= ((b & 0x7f) as i64).wrapping_shl(shift);
        shift += 7;
        if b & 0x80 == 0 {
            break;
        }
        if shift >= 64 {
            return Err(BsError::new("BSC-004", "SLEB128 overflow"));
        }
    }
    if shift < 64 && (b & 0x40) != 0 {
        result |= (!0i64).wrapping_shl(shift);
    }
    Ok(result)
}

fn read_sleb128(data: &[u8], pos: &mut usize) -> BsResult<i128> {
    let mut result: i128 = 0;
    let mut shift = 0u32;
    let mut b;
    loop {
        if *pos >= data.len() {
            return Err(BsError::new("BSC-003", "truncated SLEB128_i128 operand"));
        }
        b = data[*pos];
        *pos += 1;
        result |= ((b & 0x7f) as i128).wrapping_shl(shift);
        shift += 7;
        if b & 0x80 == 0 {
            break;
        }
        if shift >= 128 {
            return Err(BsError::new("BSC-004", "SLEB128_i128 overflow"));
        }
    }
    if shift < 128 && (b & 0x40) != 0 {
        result |= (!0i128).wrapping_shl(shift);
    }
    Ok(result)
}

fn opcode_to_binop(op: Opcode) -> BsResult<bs_ir::bytecode::BinOpCode> {
    use bs_ir::bytecode::BinOpCode;
    Ok(match op {
        Opcode::Add => BinOpCode::Add,
        Opcode::Sub => BinOpCode::Sub,
        Opcode::Mul => BinOpCode::Mul,
        Opcode::Div => BinOpCode::Div,
        Opcode::Mod => BinOpCode::Mod,
        Opcode::Pow => BinOpCode::Pow,
        Opcode::Eq => BinOpCode::Eq,
        Opcode::Ne => BinOpCode::Ne,
        Opcode::Lt => BinOpCode::Lt,
        Opcode::Le => BinOpCode::Le,
        Opcode::Gt => BinOpCode::Gt,
        Opcode::Ge => BinOpCode::Ge,
        Opcode::BitAnd => BinOpCode::BitAnd,
        Opcode::BitOr => BinOpCode::BitOr,
        Opcode::BitXor => BinOpCode::BitXor,
        _ => return Err(BsError::new("BSC-VM-007", "non-binary opcode")),
    })
}

fn try_catch_validation_error_bytes(
    rt: &mut Runtime,
    guards: &mut Vec<ActiveGuard>,
    env: &mut Rc<RefCell<Env>>,
    stack: &mut Vec<Value>,
    instr_start: usize,
    code: &[u8],
) -> Option<usize> {
    let target_pos = guards
        .iter()
        .rposition(|g| matches!(g, ActiveGuard::ExpectValidation { .. }))?;
    let mut scan = instr_start;
    let mut depth = 0usize;
    let mut after_leave = None;
    let mut first = true;
    while scan < code.len() {
        let op = Opcode::from_byte(code[scan]).ok()?;
        scan += 1;
        skip_opcode_operands(op, code, &mut scan).ok()?;
        if first {
            first = false;
            continue;
        }
        match op {
            Opcode::EnterExpectValidationError => depth += 1,
            Opcode::LeaveExpectValidationError => {
                if depth == 0 {
                    after_leave = Some(scan);
                    break;
                }
                depth -= 1;
            }
            _ => {}
        }
    }
    let after_leave = after_leave?;
    while guards.len() > target_pos + 1 {
        match guards.pop().unwrap() {
            ActiveGuard::Env(prev) => *env = prev,
            ActiveGuard::Handle => {
                rt.cap_handlers.pop();
            }
            ActiveGuard::Transaction => rt.rollback_transaction(),
            ActiveGuard::ExpectValidation { .. } => {
                rt.expect_validation_depth = rt.expect_validation_depth.saturating_sub(1);
            }
        }
    }
    if let Some(ActiveGuard::ExpectValidation { stack_depth }) = guards.pop() {
        stack.truncate(stack_depth);
        rt.expect_validation_depth = rt.expect_validation_depth.saturating_sub(1);
    }
    Some(after_leave)
}

fn skip_opcode_operands(op: Opcode, code: &[u8], pos: &mut usize) -> BsResult<()> {
    match op {
        Opcode::PopN
        | Opcode::ConstIdx
        | Opcode::LoadLocal
        | Opcode::LoadLocalBorrow
        | Opcode::StoreLocal
        | Opcode::CloseLocal
        | Opcode::LoadUpvalue
        | Opcode::LoadUpvalueBorrow
        | Opcode::StoreUpvalue
        | Opcode::LoadGlobal
        | Opcode::LoadGlobalBorrow
        | Opcode::DefineGlobal
        | Opcode::StoreGlobal
        | Opcode::MakeList
        | Opcode::MakeMap
        | Opcode::MakeStruct
        | Opcode::MakeTuple
        | Opcode::MakeStructDesc
        | Opcode::FormatString
        | Opcode::MakeClosure
        | Opcode::GetField
        | Opcode::SetField
        | Opcode::Call
        | Opcode::FunctionRef
        | Opcode::FunctionIdx
        | Opcode::CallNamed
        | Opcode::CallMethodNamed
        | Opcode::Jump
        | Opcode::JumpIfFalse
        | Opcode::JumpIfTrue
        | Opcode::JumpIfNullish
        | Opcode::JumpIfFalsePeek
        | Opcode::JumpIfTruePeek
        | Opcode::JumpIfSomeUnwrap
        | Opcode::JumpIfNullishPop
        | Opcode::IterNext
        | Opcode::Destructure
        | Opcode::CheckTypeRefinement
        | Opcode::Declassify
        | Opcode::Attest
        | Opcode::InitStore
        | Opcode::PushHandle
        | Opcode::HandleComponent
        | Opcode::StartTask
        | Opcode::ExecDecl
        | Opcode::RegisterOnHook
        | Opcode::CheckCapability
        | Opcode::ReadState
        | Opcode::WriteState
        | Opcode::ReadDerived
        | Opcode::RenderComponent
        | Opcode::UpdateStyle
        | Opcode::EmitEvent => {
            let _ = read_uleb(code, pos)?;
        }
        Opcode::ConstBool | Opcode::MakeRange | Opcode::GradExpr => {
            if *pos >= code.len() {
                return Err(BsError::new("BSC-VM-005", "truncated 1-byte operand"));
            }
            *pos += 1;
        }
        Opcode::ConstInt => {
            let _ = read_sleb(code, pos)?;
        }
        Opcode::ConstFloat => {
            *pos += 8;
        }
        Opcode::ConstDecimal => {
            let _ = read_sleb128(code, pos)?;
            let _ = read_uleb(code, pos)?;
        }
        Opcode::ConstChar | Opcode::ConstBytes => {
            let len = read_uleb(code, pos)? as usize;
            *pos += len;
        }
        Opcode::ConstStr => {
            let _ = read_uleb(code, pos)?;
        }
        Opcode::ConstQuantity => {
            *pos += 8;
            let _ = read_uleb(code, pos)?;
        }
        Opcode::InitLocal | Opcode::DefineGlobalEx => {
            let _ = read_uleb(code, pos)?;
            *pos += 1;
        }
        Opcode::TokenRef
        | Opcode::CallMethod
        | Opcode::MatchOrFail
        | Opcode::DefineDerived
        | Opcode::QueryDatalog => {
            let _ = read_uleb(code, pos)?;
            let _ = read_uleb(code, pos)?;
        }
        Opcode::DefineEffect => {
            let _ = read_uleb(code, pos)?;
            let _ = read_uleb(code, pos)?;
            let _ = read_uleb(code, pos)?;
        }
        _ => {}
    }
    Ok(())
}
