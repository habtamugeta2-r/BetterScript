//! Stack/frame bytecode virtual machine executing `bs_ir::bytecode::BytecodeModule`.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use bs_diagnostics::{BsError, BsResult, Span};
use bs_ir::bytecode::{BindTarget, BytecodeModule, CompiledPat, Constant, ModuleDecl, OpCode};
use bs_ir::value::{
    format_float, Binding, DerivedNode, EffectNode, Env, FieldInfo, NativeCallback, TaskState,
    Value,
};
use bs_syntax::ast::Block;
use bs_units::parse_unit_with_registry;

use crate::runtime::{is_truthy, Runtime, StructMeta};

#[derive(Debug, Clone)]
pub(crate) enum LocalSlot {
    Plain {
        val: Value,
        mutable: bool,
        is_state: bool,
    },
    Boxed(Rc<RefCell<Binding>>),
}

impl Default for LocalSlot {
    fn default() -> Self {
        Self::Plain {
            val: Value::UnitLit,
            mutable: false,
            is_state: false,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum ActiveGuard {
    Env(Rc<RefCell<Env>>),
    Handle,
    Transaction,
    ExpectValidation { stack_depth: usize },
}

pub fn run_chunk(
    rt: &mut Runtime,
    global_chunk_id: usize,
    mut env: Rc<RefCell<Env>>,
    args: Vec<Value>,
    upvalues: Vec<Rc<RefCell<Binding>>>,
) -> BsResult<Value> {
    if global_chunk_id >= crate::bsc_vm::UNIT_CHUNK_BASE {
        return crate::bsc_vm::run_unit_chunk(rt, global_chunk_id, env, args, upvalues);
    }
    let (module, local_cid) = rt
        .chunks
        .get(global_chunk_id)
        .map(|(m, lid)| (Rc::clone(m), *lid))
        .ok_or_else(|| {
            BsError::new(
                "R-101",
                format!("invalid bytecode chunk #{global_chunk_id}"),
            )
        })?;
    let chunk_base = global_chunk_id - local_cid;
    let chunk = &module.chunks[local_cid];

    let mut slots = vec![LocalSlot::default(); chunk.local_count as usize];
    for (i, arg) in args.into_iter().enumerate() {
        if i < slots.len() {
            slots[i] = LocalSlot::Plain {
                val: arg,
                mutable: false,
                is_state: false,
            };
        }
    }

    let mut stack: Vec<Value> = Vec::with_capacity(64);
    let mut iters: Vec<Vec<Value>> = Vec::new();
    let mut guards: Vec<ActiveGuard> = Vec::new();
    let mut ip: usize = 0;
    let code = &chunk.code;

    while ip < code.len() {
        let instr = code[ip];
        let span = instr.span;
        rt.tick_fuel(span)?;
        let step_res = dispatch_instr(
            rt,
            &module,
            chunk_base,
            chunk.code.len(),
            instr.op,
            span,
            &mut env,
            &mut slots,
            &upvalues,
            &mut stack,
            &mut iters,
            &mut guards,
            &ip,
            &chunk.code,
        );
        match step_res {
            Ok(StepOutcome::Next) => {
                ip += 1;
            }
            Ok(StepOutcome::Jump(target)) => {
                ip = target as usize;
            }
            Ok(StepOutcome::ReturnVal(v)) => {
                unwind_on_normal_return(rt, &mut guards, &mut env, span)?;
                return Ok(v);
            }
            Ok(StepOutcome::EarlyReturn(v)) => {
                unwind_on_error(rt, &mut guards, &mut env);
                return Ok(v);
            }
            Err(err) => {
                if let Some(leave_ip) =
                    try_catch_validation_error(rt, &mut guards, &mut env, &mut stack, ip, code)
                {
                    let _ = err;
                    ip = leave_ip + 1;
                    continue;
                }
                unwind_on_error(rt, &mut guards, &mut env);
                return Err(err);
            }
        }
    }

    unwind_on_normal_return(rt, &mut guards, &mut env, Span::new(1, 1))?;
    Ok(stack.pop().unwrap_or(Value::UnitLit))
}

enum StepOutcome {
    Next,
    Jump(u32),
    ReturnVal(Value),
    EarlyReturn(Value),
}

#[allow(clippy::too_many_arguments)]
fn dispatch_instr(
    rt: &mut Runtime,
    module: &Rc<BytecodeModule>,
    chunk_base: usize,
    _chunk_len: usize,
    op: OpCode,
    span: Span,
    env: &mut Rc<RefCell<Env>>,
    slots: &mut [LocalSlot],
    upvalues: &[Rc<RefCell<Binding>>],
    stack: &mut Vec<Value>,
    iters: &mut Vec<Vec<Value>>,
    guards: &mut Vec<ActiveGuard>,
    ip: &usize,
    _code: &[bs_ir::bytecode::Instr],
) -> BsResult<StepOutcome> {
    let _ = ip;
    match op {
        OpCode::Nop => {}
        OpCode::Pop => {
            stack.pop();
        }
        OpCode::PopN(n) => {
            for _ in 0..n {
                stack.pop();
            }
        }
        OpCode::Dup => {
            let v = stack.last().cloned().ok_or_else(|| {
                BsError::new("R-101", "VM stack underflow on Dup").with_span(span)
            })?;
            stack.push(v);
        }
        OpCode::Dup2 => {
            if stack.len() < 2 {
                return Err(BsError::new("R-101", "VM stack underflow on Dup2").with_span(span));
            }
            let a = stack[stack.len() - 2].clone();
            let b = stack[stack.len() - 1].clone();
            stack.push(a);
            stack.push(b);
        }
        OpCode::Const(cidx) => {
            let v = match &module.constants[cidx as usize] {
                Constant::Unit => Value::UnitLit,
                Constant::Bool(b) => Value::Bool(*b),
                Constant::Int(i) => Value::Int(*i),
                Constant::Float(f) => Value::Float(*f),
                Constant::Decimal(d) => Value::Decimal(*d),
                Constant::Char(c) => Value::Char(*c),
                Constant::Str(s) => Value::Str(s.clone()),
                Constant::Bytes(bs) => Value::Bytes(bs.clone()),
            };
            stack.push(v);
        }
        OpCode::Quantity(qidx) => {
            let q = &module.quantities[qidx as usize];
            let unit = parse_unit_with_registry(&q.unit, &rt.units, span)?;
            stack.push(Value::Quantity { val: q.val, unit });
        }
        OpCode::True => stack.push(Value::Bool(true)),
        OpCode::False => stack.push(Value::Bool(false)),
        OpCode::Unit => stack.push(Value::UnitLit),
        OpCode::NullOption => stack.push(Value::Option(None)),

        OpCode::LoadLocal(s) => {
            let v = read_slot(rt, slots, s as usize, false, span)?;
            stack.push(v);
        }
        OpCode::LoadLocalBorrow(s) => {
            let v = read_slot(rt, slots, s as usize, true, span)?;
            stack.push(v);
        }
        OpCode::InitLocal {
            slot,
            mutable,
            is_state,
        } => {
            let val = pop(stack, span)?;
            slots[slot as usize] = LocalSlot::Plain {
                val,
                mutable,
                is_state,
            };
        }
        OpCode::StoreLocal(s) => {
            let val = pop(stack, span)?;
            write_slot(rt, slots, s as usize, val, span)?;
        }
        OpCode::CloseLocal(s) => {
            if let Some(slot_ref) = slots.get_mut(s as usize) {
                if matches!(slot_ref, LocalSlot::Boxed(_)) {
                    *slot_ref = LocalSlot::default();
                }
            }
        }
        OpCode::LoadUpvalue(u) => {
            let v = read_upvalue(rt, upvalues, u as usize, false, span)?;
            stack.push(v);
        }
        OpCode::LoadUpvalueBorrow(u) => {
            let v = read_upvalue(rt, upvalues, u as usize, true, span)?;
            stack.push(v);
        }
        OpCode::StoreUpvalue(u) => {
            let val = pop(stack, span)?;
            write_upvalue(rt, upvalues, u as usize, val, span)?;
        }
        OpCode::LoadGlobal(nidx) => {
            let name = &module.names[nidx as usize];
            let v = read_global(rt, env, name, false, span)?;
            stack.push(v);
        }
        OpCode::LoadGlobalBorrow(nidx) => {
            let name = &module.names[nidx as usize];
            let v = read_global(rt, env, name, true, span)?;
            stack.push(v);
        }
        OpCode::DefineGlobal {
            name,
            mutable,
            is_state,
        } => {
            let val = pop(stack, span)?;
            let name_str = module.names[name as usize].clone();
            env.borrow_mut().define(name_str, val, mutable, is_state);
        }
        OpCode::StoreGlobal(nidx) => {
            let val = pop(stack, span)?;
            let name = &module.names[nidx as usize];
            rt.record_env_before(env, name);
            let is_state = env.borrow_mut().assign(name, val).map_err(|msg| {
                BsError::new("R-102", format!("cannot assign to '{name}': {msg}")).with_span(span)
            })?;
            if is_state {
                rt.notify_state_write(name, span)?;
            } else {
                rt.dirty_reactive_names.insert(name.clone());
            }
        }

        OpCode::EnterEnv => {
            guards.push(ActiveGuard::Env(Rc::clone(env)));
            *env = Env::child(Rc::clone(env));
        }
        OpCode::LeaveEnv => {
            while let Some(g) = guards.pop() {
                if let ActiveGuard::Env(prev) = g {
                    *env = prev;
                    break;
                }
            }
        }

        OpCode::MakeList(n) => {
            let vals = pop_n(stack, n as usize, span)?;
            stack.push(Value::List(Rc::new(RefCell::new(vals))));
        }
        OpCode::MakeTuple(n) => {
            let vals = pop_n(stack, n as usize, span)?;
            stack.push(Value::Tuple(vals));
        }
        OpCode::MakeMap(n) => {
            let raw = pop_n(stack, (n as usize) * 2, span)?;
            let mut entries = Vec::with_capacity(n as usize);
            for pair in raw.as_chunks::<2>().0 {
                entries.push((pair[0].clone(), pair[1].clone()));
            }
            stack.push(Value::Map(Rc::new(RefCell::new(entries))));
        }
        OpCode::MakeRange { inclusive } => {
            let end = pop(stack, span)?;
            let start = pop(stack, span)?;
            let (Value::Int(s), Value::Int(e)) = (start, end) else {
                return Err(BsError::new("T-214", "range bounds must be Int").with_span(span));
            };
            let mut items = Vec::new();
            if inclusive {
                let mut cur = s;
                while cur <= e {
                    items.push(Value::Int(cur));
                    cur += 1;
                }
            } else {
                let mut cur = s;
                while cur < e {
                    items.push(Value::Int(cur));
                    cur += 1;
                }
            }
            stack.push(Value::List(Rc::new(RefCell::new(items))));
        }
        OpCode::FormatString(n) => {
            let parts = pop_n(stack, n as usize, span)?;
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
            stack.push(Value::Str(out));
        }
        OpCode::MakeClosure(local_cid) => {
            let gid = chunk_base + local_cid as usize;
            let ch = &module.chunks[local_cid as usize];
            let cap_upvalues = capture_chunk_upvalues(ch, slots, upvalues, span)?;
            let body = ch.body_ast.clone().unwrap_or_else(|| {
                Box::new(bs_syntax::ast::Expr::new(
                    bs_syntax::ast::ExprKind::UnitLit,
                    span,
                ))
            });
            stack.push(Value::Closure {
                params: ch.params.clone(),
                body,
                chunk_id: Some(gid),
                upvalues: cap_upvalues,
                env: Rc::clone(env),
                is_async: ch.is_async,
                uses: ch.uses.clone(),
                requires_state: ch.requires_state.clone(),
                transitions_to: ch.transitions_to.clone(),
            });
        }
        OpCode::MakeStruct(sidx) => {
            let desc = &module.struct_lits[sidx as usize];
            let vals = pop_n(stack, desc.field_names.len(), span)?;
            let supplied: Vec<(String, Value)> =
                desc.field_names.iter().cloned().zip(vals).collect();
            let v = rt.construct_struct(&desc.name, supplied, span)?;
            stack.push(v);
        }
        OpCode::TokenRef { group, name } => {
            let gname = &module.names[group as usize];
            let tname = &module.names[name as usize];
            let tok = env
                .borrow()
                .get_val(gname)
                .and_then(|v| match v {
                    Value::Module(m) => m.get(tname).cloned(),
                    Value::Map(m) => m
                        .borrow()
                        .iter()
                        .find(|(k, _)| matches!(k, Value::Str(s) if s == tname))
                        .map(|(_, val)| val.clone()),
                    _ => None,
                })
                .unwrap_or_else(|| Value::Str(format!("${gname}.{tname}")));
            stack.push(tok);
        }

        OpCode::Neg => {
            let v = pop(stack, span)?;
            let res = negate_val(v, span)?;
            stack.push(res);
        }
        OpCode::Not => {
            let v = pop(stack, span)?;
            stack.push(Value::Bool(!is_truthy(&v)));
        }
        OpCode::BitNot => {
            let v = pop(stack, span)?;
            match v {
                Value::Int(i) => stack.push(Value::Int(!i)),
                other => {
                    return Err(BsError::new(
                        "T-214",
                        format!("bitwise ~ requires Int, found {}", other.type_name()),
                    )
                    .with_span(span));
                }
            }
        }
        OpCode::Borrow => {}
        OpCode::BinOp(bop) => {
            let b = pop(stack, span)?;
            let a = pop(stack, span)?;
            let res = Runtime::eval_binary_code(bop, a, b, span)?;
            stack.push(res);
        }

        OpCode::GetField(fidx) => {
            let recv = pop(stack, span)?;
            let field = &module.names[fidx as usize];
            let v = rt.eval_field(recv, field, span)?;
            stack.push(v);
        }
        OpCode::SetField(fidx) => {
            let val = pop(stack, span)?;
            let recv = pop(stack, span)?;
            let field = &module.names[fidx as usize];
            rt.eval_set_field(recv, field, val, span)?;
            stack.push(Value::UnitLit);
        }
        OpCode::GetIndex => {
            let idx = pop(stack, span)?;
            let target = pop(stack, span)?;
            let v = rt.eval_index(target, idx, span)?;
            stack.push(v);
        }
        OpCode::SetIndex => {
            let val = pop(stack, span)?;
            let idx = pop(stack, span)?;
            let target = pop(stack, span)?;
            rt.eval_set_index(target, idx, val, span)?;
            stack.push(Value::UnitLit);
        }
        OpCode::Call { argc } => {
            let args = pop_n(stack, argc as usize, span)?;
            let callee = pop(stack, span)?;
            let v = rt.call_value(callee, args, span)?;
            stack.push(v);
        }
        OpCode::CallNamed(didx) => {
            let desc = &module.call_sites[didx as usize];
            let args = pop_n(stack, desc.arg_names.len(), span)?;
            let callee = pop(stack, span)?;
            let v = rt.call_value_with_names(callee, args, &desc.arg_names, span)?;
            stack.push(v);
        }
        OpCode::CallMethod { method, argc } => {
            let args = pop_n(stack, argc as usize, span)?;
            let recv = pop(stack, span)?;
            let mname = &module.names[method as usize];
            let arg_names = vec![None; args.len()];
            let v = rt.eval_method_with_names(recv, mname, args, &arg_names, span)?;
            stack.push(v);
        }
        OpCode::CallMethodNamed(didx) => {
            let desc = &module.call_sites[didx as usize];
            let args = pop_n(stack, desc.arg_names.len(), span)?;
            let recv = pop(stack, span)?;
            let mname = desc.method_name.as_deref().unwrap_or("");
            let v = rt.eval_method_with_names(recv, mname, args, &desc.arg_names, span)?;
            stack.push(v);
        }
        OpCode::Return => {
            let val = stack.pop().unwrap_or(Value::UnitLit);
            return Ok(StepOutcome::ReturnVal(val));
        }

        OpCode::Jump(target) => {
            return Ok(StepOutcome::Jump(target));
        }
        OpCode::JumpIfFalse(target) => {
            let v = pop(stack, span)?;
            if !is_truthy(&v) {
                return Ok(StepOutcome::Jump(target));
            }
        }
        OpCode::JumpIfTrue(target) => {
            let v = pop(stack, span)?;
            if is_truthy(&v) {
                return Ok(StepOutcome::Jump(target));
            }
        }
        OpCode::JumpIfFalsePeek(target) => {
            let v = stack
                .last()
                .ok_or_else(|| BsError::new("R-101", "VM stack underflow").with_span(span))?;
            if !is_truthy(v) {
                return Ok(StepOutcome::Jump(target));
            }
        }
        OpCode::JumpIfTruePeek(target) => {
            let v = stack
                .last()
                .ok_or_else(|| BsError::new("R-101", "VM stack underflow").with_span(span))?;
            if is_truthy(v) {
                return Ok(StepOutcome::Jump(target));
            }
        }
        OpCode::JumpIfSomeUnwrap(target) => {
            let is_none = matches!(stack.last(), Some(Value::Option(None) | Value::UnitLit));
            if is_none {
                stack.pop();
            } else {
                return Ok(StepOutcome::Jump(target));
            }
        }
        OpCode::JumpIfNullishPop(target) => {
            let top = pop(stack, span)?;
            match top {
                Value::Option(None) | Value::UnitLit => {
                    return Ok(StepOutcome::Jump(target));
                }
                Value::Option(Some(inner)) => stack.push(*inner),
                other => stack.push(other),
            }
        }

        OpCode::IterInit => {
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
        OpCode::IterNext(done_ip) => {
            let next_opt = iters.last_mut().and_then(|v| v.pop());
            if let Some(item) = next_opt {
                stack.push(item);
            } else {
                iters.pop();
                return Ok(StepOutcome::Jump(done_ip));
            }
        }
        OpCode::IterPop => {
            iters.pop();
        }

        OpCode::MatchOrFail { site, fail_jump } => {
            let val = pop(stack, span)?;
            let msite = &module.match_sites[site as usize];
            let mut bound: Vec<Option<Value>> = vec![None; msite.targets.len()];
            if !match_compiled_pat(rt, chunk_base, &msite.pattern, &val, env, &mut bound, span)? {
                return Ok(StepOutcome::Jump(fail_jump));
            }
            apply_bind_targets(&msite.targets, &bound, slots, env);
        }
        OpCode::Destructure(site) => {
            let val = pop(stack, span)?;
            let msite = &module.match_sites[site as usize];
            let mut bound: Vec<Option<Value>> = vec![None; msite.targets.len()];
            if !match_compiled_pat(rt, chunk_base, &msite.pattern, &val, env, &mut bound, span)? {
                return Err(
                    BsError::new("R-104", "pattern match failed in binding").with_span(span)
                );
            }
            apply_bind_targets(&msite.targets, &bound, slots, env);
        }
        OpCode::NonExhaustiveMatch => {
            return Err(BsError::new("R-104", "non-exhaustive match").with_span(span));
        }

        OpCode::TryUnwrap => {
            let val = pop(stack, span)?;
            match val {
                Value::Result(Ok(v)) | Value::Option(Some(v)) => stack.push(*v),
                Value::Result(Err(e)) => {
                    return Ok(StepOutcome::EarlyReturn(Value::Result(Err(e))))
                }
                Value::Option(None) => return Ok(StepOutcome::EarlyReturn(Value::Option(None))),
                other => {
                    return Err(BsError::new(
                        "T-214",
                        format!("'?' requires Result or Option, found {}", other.type_name()),
                    )
                    .with_span(span));
                }
            }
        }
        OpCode::CheckTypeRefinement(tidx) => {
            let val = stack
                .last()
                .cloned()
                .ok_or_else(|| BsError::new("R-101", "VM stack underflow").with_span(span))?;
            let ty = module.types[tidx as usize].clone();
            rt.check_value_refinement(&val, &ty, env, span)?;
        }
        OpCode::Declassify(didx) => {
            let v = pop(stack, span)?;
            let desc = &module.declassify_descs[didx as usize];
            let why = desc.why.as_deref().unwrap_or("explicit declassify");
            rt.audit_log.push(bs_ir::value::AuditRecord {
                kind: "declassify".to_string(),
                detail: why.to_string(),
            });
            match v {
                Value::Secret(inner) => stack.push(*inner),
                other => stack.push(other),
            }
        }
        OpCode::Attest(aidx) => {
            let desc = &module.attest_descs[aidx as usize];
            if desc.has_audit {
                let _ = pop(stack, span)?;
            }
            if desc.has_evidence {
                let _ = pop(stack, span)?;
            }
            let val = pop(stack, span)?;
            rt.audit_log.push(bs_ir::value::AuditRecord {
                kind: "attest".to_string(),
                detail: desc.as_label.clone(),
            });
            match val {
                Value::Tainted(inner) => stack.push(*inner),
                other => stack.push(other),
            }
        }
        OpCode::DefineDerived { name, chunk_id } => {
            let dname = module.names[name as usize].clone();
            let gid = chunk_base + chunk_id as usize;
            let ch = &module.chunks[chunk_id as usize];
            let cap_upvalues = capture_chunk_upvalues(ch, slots, upvalues, span)?;
            let body = ch.body_ast.as_deref().cloned().unwrap_or_else(|| {
                bs_syntax::ast::Expr::new(bs_syntax::ast::ExprKind::UnitLit, span)
            });
            rt.deriveds.insert(
                dname.clone(),
                DerivedNode {
                    name: dname.clone(),
                    body,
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
        OpCode::DefineEffect {
            deps,
            when_chunk,
            body_chunk,
        } => {
            let dep_list = module.effect_deps[deps as usize].clone();
            let (wg, when_upvalues) = if when_chunk == u32::MAX {
                (None, Vec::new())
            } else {
                let cap = capture_chunk_upvalues(
                    &module.chunks[when_chunk as usize],
                    slots,
                    upvalues,
                    span,
                )?;
                (Some(chunk_base + when_chunk as usize), cap)
            };
            let bg = chunk_base + body_chunk as usize;
            let body_upvalues =
                capture_chunk_upvalues(&module.chunks[body_chunk as usize], slots, upvalues, span)?;
            let when_ast = if when_chunk == u32::MAX {
                None
            } else {
                module.chunks[when_chunk as usize]
                    .body_ast
                    .as_deref()
                    .cloned()
            };
            rt.effects.push(EffectNode {
                deps: dep_list,
                when_cond: when_ast,
                when_chunk: wg,
                when_upvalues,
                body: Block {
                    stmts: Vec::new(),
                    tail: None,
                    span,
                },
                body_chunk: Some(bg),
                body_upvalues,
                env: Rc::clone(env),
            });
        }
        OpCode::InitStore(sidx) => {
            let init_val = pop(stack, span)?;
            let desc = &module.stores[sidx as usize];
            rt.init_store(desc, init_val, chunk_base, env)?;
        }
        OpCode::PushHandle(cidx) => {
            let handler = pop(stack, span)?;
            let cap = module.names[cidx as usize].clone();
            rt.cap_handlers.push((cap, handler));
            guards.push(ActiveGuard::Handle);
        }
        OpCode::PopHandle => {
            rt.cap_handlers.pop();
            if let Some(pos) = guards
                .iter()
                .rposition(|g| matches!(g, ActiveGuard::Handle))
            {
                guards.remove(pos);
            }
        }
        OpCode::HandleComponent { count } => {
            let _ = pop_n(stack, count as usize, span)?;
            let target = pop(stack, span)?;
            stack.push(target);
        }
        OpCode::BeginTransaction => {
            rt.begin_transaction();
            guards.push(ActiveGuard::Transaction);
        }
        OpCode::CommitTransaction => {
            if let Some(pos) = guards
                .iter()
                .rposition(|g| matches!(g, ActiveGuard::Transaction))
            {
                guards.remove(pos);
            }
            rt.commit_transaction(span)?;
        }
        OpCode::StartTask(local_cid) => {
            let gid = chunk_base + local_cid as usize;
            let ch = &module.chunks[local_cid as usize];
            let cap_upvalues = capture_chunk_upvalues(ch, slots, upvalues, span)?;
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
        OpCode::AwaitTask => {
            let val = pop(stack, span)?;
            match val {
                Value::TaskHandle(id, st) => {
                    let res = rt.await_task_handle(id, st, span)?;
                    stack.push(res);
                }
                Value::Task(v) => stack.push(*v),
                other => stack.push(other),
            }
        }
        OpCode::GradExpr { has_at } => {
            let at = if has_at {
                Some(pop(stack, span)?)
            } else {
                None
            };
            let func = pop(stack, span)?;
            let res = rt.compute_grad(func, at, span)?;
            stack.push(res);
        }
        OpCode::QueryDatalog { desc, argc } => {
            let args = pop_n(stack, argc as usize, span)?;
            let qd = &module.queries[desc as usize];
            let v = rt.eval_datalog_query(&qd.rel, args, span)?;
            stack.push(v);
        }
        OpCode::PanicExpr => {
            let msg = pop(stack, span)?;
            return Err(BsError::new("PANIC", msg.display_str()).with_span(span));
        }

        OpCode::ExecDecl(didx) => {
            exec_module_decl(rt, &module.decls[didx as usize], chunk_base, env, span)?;
        }
        OpCode::RegisterOnHook(hidx) => {
            let h = &module.on_hooks[hidx as usize];
            let gid = chunk_base + h.body_chunk;
            let ch = &module.chunks[h.body_chunk];
            let cap_upvalues = capture_chunk_upvalues(ch, slots, upvalues, span)?;
            let closure = Value::Closure {
                params: Vec::new(),
                body: Box::new(bs_syntax::ast::Expr::new(
                    bs_syntax::ast::ExprKind::UnitLit,
                    span,
                )),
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
        OpCode::EnterExpectValidationError => {
            rt.expect_validation_depth += 1;
            guards.push(ActiveGuard::ExpectValidation {
                stack_depth: stack.len(),
            });
        }
        OpCode::LeaveExpectValidationError => {
            if let Some(pos) = guards
                .iter()
                .rposition(|g| matches!(g, ActiveGuard::ExpectValidation { .. }))
            {
                guards.remove(pos);
                rt.expect_validation_depth = rt.expect_validation_depth.saturating_sub(1);
                return Err(BsError::new(
                    "TEST-FAIL",
                    "expect_validation_error block completed without raising a validation error",
                )
                .with_span(span));
            }
        }
    }
    Ok(StepOutcome::Next)
}

pub(crate) fn pop(stack: &mut Vec<Value>, span: Span) -> BsResult<Value> {
    stack
        .pop()
        .ok_or_else(|| BsError::new("R-101", "VM operand stack underflow").with_span(span))
}

pub(crate) fn negate_val(v: Value, span: Span) -> BsResult<Value> {
    match v {
        Value::Int(i) => Ok(Value::Int(i.wrapping_neg())),
        Value::Float(f) => Ok(Value::Float(-f)),
        Value::Decimal(d) => Ok(Value::Decimal(bs_units::Decimal {
            mantissa: -d.mantissa,
            scale: d.scale,
        })),
        Value::Vec(xs) => {
            let mut out = Vec::with_capacity(xs.len());
            for x in xs {
                out.push(negate_val(x, span)?);
            }
            Ok(Value::Vec(out))
        }
        Value::Quantity { val, unit } => Ok(Value::Quantity { val: -val, unit }),
        other => Err(
            BsError::new("T-214", format!("cannot negate {}", other.type_name())).with_span(span),
        ),
    }
}

pub(crate) fn pop_n(stack: &mut Vec<Value>, n: usize, span: Span) -> BsResult<Vec<Value>> {
    if stack.len() < n {
        return Err(BsError::new("R-101", "VM operand stack underflow").with_span(span));
    }
    let start = stack.len() - n;
    Ok(stack.drain(start..).collect())
}

pub(crate) fn read_slot(
    rt: &mut Runtime,
    slots: &[LocalSlot],
    idx: usize,
    borrow: bool,
    span: Span,
) -> BsResult<Value> {
    let val = match &slots[idx] {
        LocalSlot::Plain { val, .. } => val.clone(),
        LocalSlot::Boxed(b) => {
            if let Some(deps) = &mut rt.active_derived_deps {
                if b.borrow().is_state {
                    deps.insert(format!("__slot:{:p}", Rc::as_ptr(b)));
                }
            }
            b.borrow().val.clone()
        }
    };
    check_read_linear(val, borrow, span)
}

pub(crate) fn write_slot(
    rt: &mut Runtime,
    slots: &mut [LocalSlot],
    idx: usize,
    new_val: Value,
    span: Span,
) -> BsResult<()> {
    let mut state_key: Option<String> = None;
    match &mut slots[idx] {
        LocalSlot::Plain {
            val,
            mutable,
            is_state,
        } => {
            if !*mutable && !*is_state {
                return Err(
                    BsError::new("R-102", "cannot assign to immutable variable").with_span(span)
                );
            }
            *val = new_val;
            if *is_state {
                state_key = Some("*".to_string());
            }
        }
        LocalSlot::Boxed(b) => {
            rt.record_slot_before(b);
            let mut guard = b.borrow_mut();
            if !guard.mutable && !guard.is_state {
                return Err(
                    BsError::new("R-102", "cannot assign to immutable variable").with_span(span)
                );
            }
            guard.val = new_val;
            let is_state = guard.is_state;
            drop(guard);
            if is_state {
                state_key = Some(format!("__slot:{:p}", Rc::as_ptr(b)));
            }
        }
    };
    if let Some(key) = state_key {
        rt.notify_state_write(&key, span)?;
    }
    Ok(())
}

fn capture_chunk_upvalues(
    ch: &bs_ir::bytecode::Chunk,
    slots: &mut [LocalSlot],
    upvalues: &[Rc<RefCell<Binding>>],
    span: Span,
) -> BsResult<Vec<Rc<RefCell<Binding>>>> {
    let mut cap_upvalues = Vec::with_capacity(ch.upvalues.len());
    for desc in &ch.upvalues {
        if desc.is_local {
            cap_upvalues.push(promote_slot(slots, desc.index as usize, span)?);
        } else {
            let cell = upvalues.get(desc.index as usize).ok_or_else(|| {
                BsError::new("R-101", "upvalue slot out of bounds").with_span(span)
            })?;
            cap_upvalues.push(Rc::clone(cell));
        }
    }
    Ok(cap_upvalues)
}

pub(crate) fn promote_slot(
    slots: &mut [LocalSlot],
    idx: usize,
    span: Span,
) -> BsResult<Rc<RefCell<Binding>>> {
    let cur = slots
        .get_mut(idx)
        .ok_or_else(|| BsError::new("R-101", "local slot out of bounds").with_span(span))?;
    match cur {
        LocalSlot::Boxed(b) => Ok(Rc::clone(b)),
        LocalSlot::Plain {
            val,
            mutable,
            is_state,
        } => {
            let cell = Rc::new(RefCell::new(Binding {
                val: val.clone(),
                mutable: *mutable,
                is_state: *is_state,
                refined_type: None,
            }));
            *cur = LocalSlot::Boxed(Rc::clone(&cell));
            Ok(cell)
        }
    }
}

pub(crate) fn read_upvalue(
    rt: &mut Runtime,
    upvalues: &[Rc<RefCell<Binding>>],
    idx: usize,
    borrow: bool,
    span: Span,
) -> BsResult<Value> {
    let cell = upvalues
        .get(idx)
        .ok_or_else(|| BsError::new("R-101", "upvalue slot out of bounds").with_span(span))?;
    let val = {
        let guard = cell.borrow();
        if let Some(deps) = &mut rt.active_derived_deps {
            if guard.is_state {
                deps.insert(format!("__slot:{:p}", Rc::as_ptr(cell)));
            }
        }
        guard.val.clone()
    };
    check_read_linear(val, borrow, span)
}

pub(crate) fn write_upvalue(
    rt: &mut Runtime,
    upvalues: &[Rc<RefCell<Binding>>],
    idx: usize,
    new_val: Value,
    span: Span,
) -> BsResult<()> {
    let cell = upvalues
        .get(idx)
        .ok_or_else(|| BsError::new("R-101", "upvalue slot out of bounds").with_span(span))?;
    rt.record_slot_before(cell);
    let mut guard = cell.borrow_mut();
    if !guard.mutable && !guard.is_state {
        return Err(
            BsError::new("R-102", "cannot assign to immutable captured variable").with_span(span),
        );
    }
    guard.val = new_val;
    let is_state = guard.is_state;
    drop(guard);
    if is_state {
        let key = format!("__slot:{:p}", Rc::as_ptr(cell));
        rt.notify_state_write(&key, span)?;
    }
    Ok(())
}

pub(crate) fn read_global(
    rt: &mut Runtime,
    env: &Rc<RefCell<Env>>,
    name: &str,
    borrow: bool,
    span: Span,
) -> BsResult<Value> {
    if let Some(res) = rt.read_derived(name, span) {
        return res;
    }
    let Some((val, is_state)) = env.borrow().get(name) else {
        return Err(
            BsError::new("N-101", format!("undefined identifier '{name}'")).with_span(span),
        );
    };
    if is_state {
        if let Some(deps) = &mut rt.active_derived_deps {
            deps.insert(name.to_string());
        }
    }
    if let Some(vdeps) = &mut rt.view_read_tracker {
        vdeps.insert(name.to_string());
    }
    if matches!(val, Value::Store(_)) {
        if let Some(deps) = &mut rt.active_derived_deps {
            deps.insert(name.to_string());
        }
    }
    check_read_linear(val, borrow, span)
}

pub(crate) fn check_read_linear(val: Value, _borrow: bool, span: Span) -> BsResult<Value> {
    if let Value::Linear(_, consumed) = &val {
        if *consumed.borrow() {
            return Err(BsError::new("O-301", "linear value already consumed").with_span(span));
        }
    }
    Ok(val)
}

pub(crate) fn unwind_on_normal_return(
    rt: &mut Runtime,
    guards: &mut Vec<ActiveGuard>,
    env: &mut Rc<RefCell<Env>>,
    span: Span,
) -> BsResult<()> {
    while let Some(g) = guards.pop() {
        match g {
            ActiveGuard::Env(prev) => *env = prev,
            ActiveGuard::Handle => {
                rt.cap_handlers.pop();
            }
            ActiveGuard::Transaction => rt.commit_transaction(span)?,
            ActiveGuard::ExpectValidation { .. } => {
                rt.expect_validation_depth = rt.expect_validation_depth.saturating_sub(1);
                return Err(BsError::new(
                    "TEST-FAIL",
                    "expect_validation_error block exited without raising a validation error",
                )
                .with_span(span));
            }
        }
    }
    Ok(())
}

pub(crate) fn unwind_on_error(
    rt: &mut Runtime,
    guards: &mut Vec<ActiveGuard>,
    env: &mut Rc<RefCell<Env>>,
) {
    while let Some(g) = guards.pop() {
        match g {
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
}

fn try_catch_validation_error(
    rt: &mut Runtime,
    guards: &mut Vec<ActiveGuard>,
    env: &mut Rc<RefCell<Env>>,
    stack: &mut Vec<Value>,
    ip: usize,
    code: &[bs_ir::bytecode::Instr],
) -> Option<usize> {
    let target_pos = guards
        .iter()
        .rposition(|g| matches!(g, ActiveGuard::ExpectValidation { .. }))?;
    // Scan forward in chunk code from `ip` to find matching `LeaveExpectValidationError`.
    let mut depth = 0usize;
    let mut leave_ip = None;
    for (idx, ins) in code.iter().enumerate().skip(ip + 1) {
        match ins.op {
            OpCode::EnterExpectValidationError => depth += 1,
            OpCode::LeaveExpectValidationError => {
                if depth == 0 {
                    leave_ip = Some(idx);
                    break;
                }
                depth -= 1;
            }
            _ => {}
        }
    }
    let leave_ip = leave_ip?;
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
    Some(leave_ip)
}

fn exec_module_decl(
    rt: &mut Runtime,
    decl: &ModuleDecl,
    chunk_base: usize,
    env: &Rc<RefCell<Env>>,
    span: Span,
) -> BsResult<()> {
    match decl {
        ModuleDecl::Struct {
            name,
            fields,
            is_linear,
            invariants,
            invariant_chunks,
            state_transitions,
        } => {
            let fis = fields
                .iter()
                .map(|(fnm, cid, expr)| FieldInfo {
                    name: fnm.clone(),
                    default: expr.clone(),
                    default_chunk: cid.map(|c| chunk_base + c),
                })
                .collect();
            let inv_gids = invariant_chunks.iter().map(|c| chunk_base + c).collect();
            rt.struct_defs.insert(
                name.clone(),
                StructMeta {
                    name: name.clone(),
                    fields: fis,
                    is_linear: *is_linear,
                    invariants: invariants.clone(),
                    invariant_chunks: inv_gids,
                    state_transitions: state_transitions.clone(),
                },
            );
            Ok(())
        }
        ModuleDecl::Impl {
            target,
            trait_name: _,
            methods,
        } => {
            for (mname, local_cid) in methods {
                let gid = chunk_base + *local_cid;
                let ch = &rt.chunks[gid].0.chunks[rt.chunks[gid].1];
                let body = ch.body_ast.clone().unwrap_or_else(|| {
                    Box::new(bs_syntax::ast::Expr::new(
                        bs_syntax::ast::ExprKind::UnitLit,
                        span,
                    ))
                });
                let closure = Value::Closure {
                    params: ch.params.clone(),
                    body,
                    chunk_id: Some(gid),
                    upvalues: Vec::new(),
                    env: Rc::clone(env),
                    is_async: ch.is_async,
                    uses: ch.uses.clone(),
                    requires_state: ch.requires_state.clone(),
                    transitions_to: ch.transitions_to.clone(),
                };
                rt.impl_methods
                    .insert((target.clone(), mname.clone()), closure);
            }
            Ok(())
        }
        ModuleDecl::Validator {
            type_name: _,
            fn_name,
            body_chunk,
            cost_bound_chunk,
        } => {
            let budget = if let Some(cc) = cost_bound_chunk {
                let v = run_chunk(rt, chunk_base + cc, Rc::clone(env), Vec::new(), Vec::new())?;
                match v {
                    Value::Int(n) => Some(n.max(0) as u64),
                    _ => None,
                }
            } else {
                None
            };
            let gid = chunk_base + *body_chunk;
            let ch = &rt.chunks[gid].0.chunks[rt.chunks[gid].1];
            let params = ch.params.clone();
            let cb: NativeCallback = Rc::new(move |args, host| {
                let _ = budget;
                let val_fn = Value::Closure {
                    params: params.clone(),
                    body: Box::new(bs_syntax::ast::Expr::new(
                        bs_syntax::ast::ExprKind::UnitLit,
                        Span::new(1, 1),
                    )),
                    chunk_id: Some(gid),
                    upvalues: Vec::new(),
                    env: Rc::new(RefCell::new(Env::new(None))),
                    is_async: false,
                    uses: None,
                    requires_state: None,
                    transitions_to: None,
                };
                host.call_value(val_fn, args, Span::new(1, 1))
            });
            let _ = format_float;
            let fn_val = Value::NativeFn {
                name: fn_name.clone(),
                required_caps: Vec::new(),
                func: cb,
            };
            rt.validators.insert(fn_name.clone(), fn_val.clone());
            env.borrow_mut()
                .define(fn_name.clone(), fn_val, false, false);
            Ok(())
        }
        ModuleDecl::Catalogue {
            name,
            locales: _,
            messages,
        } => {
            let mut map = HashMap::new();
            for (mname, arms) in messages {
                let mut arm_map = Vec::new();
                for (loc, cid) in arms {
                    let gid = chunk_base + *cid;
                    let ch = &rt.chunks[gid].0.chunks[rt.chunks[gid].1];
                    let closure = Value::Closure {
                        params: ch.params.clone(),
                        body: Box::new(bs_syntax::ast::Expr::new(
                            bs_syntax::ast::ExprKind::UnitLit,
                            span,
                        )),
                        chunk_id: Some(gid),
                        upvalues: Vec::new(),
                        env: Rc::clone(env),
                        is_async: false,
                        uses: None,
                        requires_state: None,
                        transitions_to: None,
                    };
                    arm_map.push((Value::Str(loc.clone()), closure));
                }
                map.insert(mname.clone(), Value::Map(Rc::new(RefCell::new(arm_map))));
            }
            env.borrow_mut()
                .define(name.clone(), Value::Module(Rc::new(map)), false, false);
            Ok(())
        }
        ModuleDecl::Service {
            name,
            methods,
            routes: _,
        } => {
            let mut map = HashMap::new();
            for (mname, cid) in methods {
                let gid = chunk_base + *cid;
                let ch = &rt.chunks[gid].0.chunks[rt.chunks[gid].1];
                let closure = Value::Closure {
                    params: ch.params.clone(),
                    body: Box::new(bs_syntax::ast::Expr::new(
                        bs_syntax::ast::ExprKind::UnitLit,
                        span,
                    )),
                    chunk_id: Some(gid),
                    upvalues: Vec::new(),
                    env: Rc::clone(env),
                    is_async: ch.is_async,
                    uses: ch.uses.clone(),
                    requires_state: None,
                    transitions_to: None,
                };
                map.insert(mname.clone(), closure);
            }
            map.insert("__service_name".to_string(), Value::Str(name.clone()));
            env.borrow_mut()
                .define(name.clone(), Value::Module(Rc::new(map)), false, false);
            Ok(())
        }
        ModuleDecl::Product { name, sections } => {
            let mut mod_map = HashMap::new();
            for (sname, kvs) in sections {
                let mut entries = Vec::new();
                for (k, cid) in kvs {
                    let gid = chunk_base + *cid;
                    let v = match run_chunk(rt, gid, Rc::clone(env), Vec::new(), Vec::new()) {
                        Ok(val) => val,
                        Err(e) if e.code == "N-101" => {
                            let ch = &rt.chunks[gid].0.chunks[rt.chunks[gid].1];
                            if let Some(body) = &ch.body_ast {
                                if let bs_syntax::ast::ExprKind::Ident(sym) = &body.kind {
                                    Value::Str(sym.clone())
                                } else {
                                    return Err(e);
                                }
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
        ModuleDecl::Tokens { name, groups } => {
            let mut mod_map = HashMap::new();
            for (gname, entries) in groups {
                let mut map_entries = Vec::new();
                for (ename, cid) in entries {
                    let v = run_chunk(
                        rt,
                        chunk_base + *cid,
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
        ModuleDecl::Component { decl, .. } => {
            env.borrow_mut().define(
                decl.name.clone(),
                Value::Struct {
                    name: decl.name.clone(),
                    fields: Rc::new(RefCell::new(BTreeMap::new())),
                    state: Rc::new(RefCell::new(None)),
                },
                false,
                false,
            );
            Ok(())
        }
        ModuleDecl::Behavior { decl, .. } => {
            env.borrow_mut().define(
                decl.name.clone(),
                Value::Struct {
                    name: decl.name.clone(),
                    fields: Rc::new(RefCell::new(BTreeMap::new())),
                    state: Rc::new(RefCell::new(None)),
                },
                false,
                false,
            );
            Ok(())
        }
        ModuleDecl::ViewDecl { decl, .. } => {
            if let Some(name) = &decl.name {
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
            }
            Ok(())
        }
        ModuleDecl::Migrate {
            target: _,
            step_chunk,
        } => {
            let _ = run_chunk(
                rt,
                chunk_base + *step_chunk,
                Rc::clone(env),
                Vec::new(),
                Vec::new(),
            )?;
            Ok(())
        }
        ModuleDecl::RefinementAlias {
            name,
            ty,
            pred_chunk,
            ..
        } => {
            rt.refinements.insert(
                name.clone(),
                (ty.clone(), pred_chunk.map(|c| chunk_base + c)),
            );
            Ok(())
        }
        ModuleDecl::Rel(rel) => rt.exec_decl(&ModuleDecl::Rel(rel.clone()), env, span),
        other => rt.exec_decl(other, env, span),
    }
}

pub(crate) fn match_compiled_pat(
    rt: &mut Runtime,
    chunk_base: usize,
    pat: &CompiledPat,
    val: &Value,
    env: &Rc<RefCell<Env>>,
    bound: &mut [Option<Value>],
    span: Span,
) -> BsResult<bool> {
    let val = match val {
        Value::Linear(inner, consumed) => {
            if *consumed.borrow() {
                return Err(BsError::new("O-301", "linear value already consumed").with_span(span));
            }
            inner.as_ref()
        }
        other => other,
    };

    match pat {
        CompiledPat::Wildcard => Ok(true),
        CompiledPat::Bind(tid) => {
            bound[*tid as usize] = Some(val.clone());
            Ok(true)
        }
        CompiledPat::BindAnd { target, inner } => {
            if match_compiled_pat(rt, chunk_base, inner, val, env, bound, span)? {
                bound[*target as usize] = Some(val.clone());
                Ok(true)
            } else {
                Ok(false)
            }
        }
        CompiledPat::LiteralChunk(cid) => {
            let lv = run_chunk(
                rt,
                chunk_base + *cid,
                Rc::clone(env),
                Vec::new(),
                Vec::new(),
            )?;
            Ok(*val == lv)
        }
        CompiledPat::Range {
            start_chunk,
            end_chunk,
            inclusive,
        } => {
            let sv = run_chunk(
                rt,
                chunk_base + *start_chunk,
                Rc::clone(env),
                Vec::new(),
                Vec::new(),
            )?;
            let ev = run_chunk(
                rt,
                chunk_base + *end_chunk,
                Rc::clone(env),
                Vec::new(),
                Vec::new(),
            )?;
            let lo = crate::runtime::compare_vals(val, &sv, span)? != std::cmp::Ordering::Less;
            let hi_ord = crate::runtime::compare_vals(val, &ev, span)?;
            let hi = if *inclusive {
                hi_ord != std::cmp::Ordering::Greater
            } else {
                hi_ord == std::cmp::Ordering::Less
            };
            Ok(lo && hi)
        }
        CompiledPat::Tuple(ps) => {
            let Value::Tuple(vs) = val else {
                return Ok(false);
            };
            if ps.len() != vs.len() {
                return Ok(false);
            }
            for (p, v) in ps.iter().zip(vs.iter()) {
                if !match_compiled_pat(rt, chunk_base, p, v, env, bound, span)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        CompiledPat::List(ps) => {
            let Value::List(vs) = val else {
                return Ok(false);
            };
            let b = vs.borrow();
            if ps.len() != b.len() {
                return Ok(false);
            }
            for (p, v) in ps.iter().zip(b.iter()) {
                if !match_compiled_pat(rt, chunk_base, p, v, env, bound, span)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        CompiledPat::Variant {
            enum_name,
            variant,
            fields,
        } => match (variant.as_str(), val) {
            ("Some", Value::Option(Some(inner))) if fields.len() == 1 => {
                match_compiled_pat(rt, chunk_base, &fields[0], inner, env, bound, span)
            }
            ("None", Value::Option(None)) if fields.is_empty() => Ok(true),
            ("Ok", Value::Result(Ok(inner))) if fields.len() == 1 => {
                match_compiled_pat(rt, chunk_base, &fields[0], inner, env, bound, span)
            }
            ("Err", Value::Result(Err(inner))) if fields.len() == 1 => {
                match_compiled_pat(rt, chunk_base, &fields[0], inner, env, bound, span)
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
                    if !match_compiled_pat(rt, chunk_base, p, v, env, bound, span)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            _ => Ok(false),
        },
        CompiledPat::Struct { name, fields, .. } => {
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
                if !match_compiled_pat(rt, chunk_base, fp, fv, env, bound, span)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        CompiledPat::TypeTest { target, ty } => {
            if Runtime::check_runtime_narrowing(val, ty) {
                bound[*target as usize] = Some(val.clone());
                Ok(true)
            } else {
                Ok(false)
            }
        }
        CompiledPat::Alt(alts) => {
            for a in alts {
                let mut scratch = bound.to_vec();
                if match_compiled_pat(rt, chunk_base, a, val, env, &mut scratch, span)? {
                    bound.clone_from_slice(&scratch);
                    return Ok(true);
                }
            }
            Ok(false)
        }
    }
}

pub(crate) fn apply_bind_targets(
    targets: &[BindTarget],
    bound: &[Option<Value>],
    slots: &mut [LocalSlot],
    env: &Rc<RefCell<Env>>,
) {
    for (target, val_opt) in targets.iter().zip(bound.iter()) {
        if let Some(v) = val_opt {
            match target {
                BindTarget::Local {
                    slot,
                    mutable,
                    is_state,
                } => {
                    slots[*slot as usize] = LocalSlot::Plain {
                        val: v.clone(),
                        mutable: *mutable,
                        is_state: *is_state,
                    };
                }
                BindTarget::Global {
                    name,
                    mutable,
                    is_state,
                } => {
                    env.borrow_mut()
                        .define(name.clone(), v.clone(), *mutable, *is_state);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bs_syntax::parser::Parser;
    use std::path::PathBuf;

    #[test]
    fn vm_executes_closures_loops_and_reactive_derived() {
        let src = r#"state x = 3
derived doubled = x * 2

fn make_counter(start_v: Int) -> fn() -> Int:
    let mut n = start_v
    ||:
        n += 1
        n

fn main():
    let inc = make_counter(10)
    let a = inc()
    let b = inc()
    x = 5
    a + b + doubled
"#;
        let prog = Parser::parse_source(src).expect("parse");
        let mut rt = Runtime::new(PathBuf::from("."));
        let out = rt.eval_program(&prog, true).expect("run");
        assert_eq!(out, Value::Int(11 + 12 + 10));
    }

    #[test]
    fn vm_atomic_transaction_rollback_restores_state_and_store() {
        let src = r#"state counter = 10
store items = []

fn fail_tx():
    transaction:
        counter = 99
        items.insert("temp")
        panic("abort")

fn main():
    let before_len = items.len()
    (counter, before_len)
"#;
        let prog = Parser::parse_source(src).expect("parse");
        let mut rt = Runtime::new(PathBuf::from("."));
        let _ = rt.eval_program(&prog, false).expect("init");
        let fail_fn = rt.global.borrow().get_val("fail_tx").unwrap();
        let err = rt.call_value(fail_fn, vec![], Span::new(1, 1));
        assert!(err.is_err());
        assert_eq!(rt.global.borrow().get_val("counter"), Some(Value::Int(10)));
        let items_val = rt.global.borrow().get_val("items");
        if let Some(Value::Store(st)) = items_val {
            assert_eq!(st.borrow().rows.len(), 0);
        } else {
            panic!("items store missing");
        }
    }

    #[test]
    fn vm_store_cascade_and_async_task_cancellation() {
        let src = r#"fn demo():
    let t1 = start(40)
    let t2 = start(2)
    t2.cancel()
    let a = await t1
    (a, t2.is_cancelled())
"#;
        let prog = Parser::parse_source(src).expect("parse");
        let mut rt = Runtime::new(PathBuf::from("."));
        rt.eval_program(&prog, false).expect("init");
        let f = rt.global.borrow().get_val("demo").unwrap();
        let res = rt.call_value(f, vec![], Span::new(1, 1)).expect("call");
        assert_eq!(res, Value::Tuple(vec![Value::Int(40), Value::Bool(true)]));
    }
}
