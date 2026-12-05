//! Complete lowering from BetterScript BS-Core bytecode (`BytecodeModule`)
//! to the self-contained portable `.bsc` v4 executable unit (`ExecutableUnit`).
//!
//! Lowers all BetterScript language and post-browser UI features cleanly:
//! - Full operand/constant instructions including raw bytes, decimals, and `ℚ¹²` units
//! - Byte-accurate jump relaxation across variable-length ULEB128 branch encodings
//! - Closures, upvalues, named/method call sites, structs, enums, traits/impls
//! - Pattern matching (`MatchOrFail` / `Destructure`), iterators, type refinements
//! - Reactive `state`/`derived`/`effect`/`store`/transactions, `@diff`/`grad`, Datalog
//! - Object-capabilities, `handle ... with`, `declassify`/`attest`, structured concurrency
//! - Compiled reactive UI templates, component-scoped styles, mixins, tokens, and products

use std::collections::{BTreeMap, BTreeSet};

use bs_diagnostics::{BsError, BsResult};

use crate::bytecode::{
    BinOpCode, BytecodeModule, CompiledViewNodeDesc, Constant, ModuleDecl, OpCode,
};
use crate::executable::{
    CapabilityGrant, CompiledDecl, CompiledFnExtra, CompiledStoreDesc, ExecutableUnit, Function,
    FunctionMeta, Opcode, ReactiveDecl, UiNode, UnitBundle, UnitHeader,
};

#[derive(Debug, Default)]
struct Strings {
    values: Vec<String>,
    indices: BTreeMap<String, u32>,
}

impl Strings {
    fn intern(&mut self, value: impl Into<String>) -> u32 {
        let value = value.into();
        if let Some(index) = self.indices.get(&value) {
            return *index;
        }
        let index = self.values.len() as u32;
        self.indices.insert(value.clone(), index);
        self.values.push(value);
        index
    }
}

/// Lower an already-compiled, optimized BetterScript module to `.bsc` v4.
pub fn lower_bytecode(module: &BytecodeModule) -> BsResult<ExecutableUnit> {
    let mut strings = Strings::default();
    let mut function_names = BTreeSet::new();
    let mut bytes_pool: Vec<Vec<u8>> = Vec::new();
    let mut reactive: Vec<ReactiveDecl> = Vec::new();
    let mut cap_names: BTreeSet<String> = BTreeSet::new();
    let mut capability_grants: Vec<CapabilityGrant> = Vec::new();

    for chunk in &module.chunks {
        strings.intern(chunk.name.clone());
        function_names.insert(chunk.name.clone());
        for cap in chunk.uses.iter().flatten() {
            cap_names.insert(cap.clone());
            strings.intern(cap.clone());
        }
    }
    for name in &module.names {
        strings.intern(name.clone());
    }
    for constant in &module.constants {
        if let Constant::Str(value) = constant {
            strings.intern(value.clone());
        }
    }
    for quantity in &module.quantities {
        strings.intern(quantity.unit.clone());
    }

    let constants = module
        .constants
        .iter()
        .map(|constant| convert_constant(constant, &mut strings, &mut bytes_pool))
        .collect::<Vec<_>>();

    let mut functions = Vec::with_capacity(module.chunks.len());
    let mut fn_extras = Vec::with_capacity(module.chunks.len());
    for (chunk_index, chunk) in module.chunks.iter().enumerate() {
        let code = lower_chunk_with_relaxed_jumps(
            chunk,
            module,
            &function_names,
            &mut strings,
            &mut reactive,
        )?;
        let uses_capabilities = chunk
            .uses
            .iter()
            .flatten()
            .map(|cap| strings.intern(cap.clone()))
            .collect();
        functions.push(Function {
            meta: FunctionMeta {
                name: strings.intern(chunk.name.clone()),
                param_count: chunk.param_count as u32,
                local_count: chunk.local_count as u32,
                code_offset: 0,
                code_len: code.len() as u32,
                uses_capabilities,
                is_entry: chunk_index == module.entry_chunk,
            },
            code,
        });
        fn_extras.push(CompiledFnExtra {
            upvalues: chunk.upvalues.clone(),
            params: chunk.params.clone(),
            default_fns: chunk.default_chunks.clone(),
            is_async: chunk.is_async,
            requires_state: chunk.requires_state.clone(),
            transitions_to: chunk.transitions_to.clone(),
        });
    }

    for cap in &cap_names {
        capability_grants.push(CapabilityGrant {
            name: strings.intern(cap.clone()),
            scope: None,
            quota_bytes: None,
            delegate: false,
        });
    }

    let mut decls = Vec::with_capacity(module.decls.len());
    for d in &module.decls {
        let cd = match d {
            ModuleDecl::Import { decl, .. } => CompiledDecl::Import(decl.clone()),
            ModuleDecl::UnitDecl { name, expr, .. } => CompiledDecl::UnitDecl {
                name: name.clone(),
                expr: expr.clone(),
            },
            ModuleDecl::Struct {
                name,
                fields,
                is_linear,
                invariant_chunks,
                state_transitions,
                ..
            } => CompiledDecl::Struct {
                name: name.clone(),
                fields: fields.iter().map(|(n, c, _)| (n.clone(), *c)).collect(),
                is_linear: *is_linear,
                invariant_fns: invariant_chunks.clone(),
                state_transitions: state_transitions.clone(),
            },
            ModuleDecl::Enum {
                name,
                variants,
                is_linear,
            } => CompiledDecl::Enum {
                name: name.clone(),
                variants: variants.clone(),
                is_linear: *is_linear,
            },
            ModuleDecl::Validator {
                type_name,
                fn_name,
                body_chunk,
                cost_bound_chunk,
            } => CompiledDecl::Validator {
                type_name: type_name.clone(),
                fn_name: fn_name.clone(),
                body_fn: *body_chunk,
                cost_bound_fn: *cost_bound_chunk,
            },
            ModuleDecl::Impl {
                target,
                trait_name,
                methods,
            } => CompiledDecl::Impl {
                target: target.clone(),
                trait_name: trait_name.clone(),
                methods: methods.clone(),
            },
            ModuleDecl::Rel(rel) => CompiledDecl::Rel(Box::new(rel.clone())),
            ModuleDecl::Catalogue {
                name,
                locales,
                messages,
            } => CompiledDecl::Catalogue {
                name: name.clone(),
                locales: locales.clone(),
                messages: messages.clone(),
            },
            ModuleDecl::Session(sess) => CompiledDecl::Session {
                name: sess.name.clone(),
            },
            ModuleDecl::Service {
                name,
                methods,
                routes,
            } => CompiledDecl::Service {
                name: name.clone(),
                methods: methods.clone(),
                routes: routes.clone(),
            },
            ModuleDecl::Product { name, sections } => CompiledDecl::Product {
                name: name.clone(),
                sections: sections.clone(),
            },
            ModuleDecl::Tokens { name, groups } => CompiledDecl::Tokens {
                name: name.clone(),
                groups: groups.clone(),
            },
            ModuleDecl::Component { decl, chunk_id } => {
                for u in &decl.uses {
                    if cap_names.insert(u.clone()) {
                        capability_grants.push(CapabilityGrant {
                            name: strings.intern(u.clone()),
                            scope: None,
                            quota_bytes: None,
                            delegate: false,
                        });
                    }
                }
                CompiledDecl::Component {
                    name: decl.name.clone(),
                    component_idx: *chunk_id,
                }
            }
            ModuleDecl::Behavior { decl, chunk_id } => CompiledDecl::Behavior {
                name: decl.name.clone(),
                init_fn: *chunk_id,
            },
            ModuleDecl::ViewDecl { chunk_id, .. } => CompiledDecl::ViewDecl {
                view_idx: *chunk_id,
            },
            ModuleDecl::Capability(cap) => {
                capability_grants.push(CapabilityGrant {
                    name: strings.intern(cap.name.clone()),
                    scope: cap.scope.as_ref().map(|s| strings.intern(s.clone())),
                    quota_bytes: None,
                    delegate: !cap.attenuation.is_empty(),
                });
                CompiledDecl::Capability {
                    name: cap.name.clone(),
                    scope: cap.scope.clone(),
                }
            }
            ModuleDecl::Migrate { target, step_chunk } => CompiledDecl::Migrate {
                target: target.clone(),
                step_fn: *step_chunk,
            },
            ModuleDecl::RefinementAlias {
                name,
                ty,
                pred_chunk,
                ..
            } => CompiledDecl::RefinementAlias {
                name: name.clone(),
                ty: ty.clone(),
                pred_fn: *pred_chunk,
            },
        };
        decls.push(cd);
    }

    let stores = module
        .stores
        .iter()
        .map(|s| CompiledStoreDesc {
            name: s.name.clone(),
            key_field: s.key_field.clone(),
            max_history: s.max_history,
            invariant_fn: s.invariant_chunk,
            cascade: s.cascade.clone(),
        })
        .collect();

    let mut ui_tree = Vec::new();
    for comp in &module.components {
        ui_tree.push(UiNode::Component {
            name: strings.intern(comp.name.clone()),
            props: Vec::new(),
            children: convert_view_nodes_to_ui(&comp.view, &mut strings),
        });
    }
    for view in &module.views {
        ui_tree.extend(convert_view_nodes_to_ui(&view.nodes, &mut strings));
    }

    let bundle = UnitBundle {
        bytes_pool,
        quantities: module.quantities.clone(),
        types: module.types.clone(),
        effect_deps: module.effect_deps.clone(),
        struct_lits: module.struct_lits.clone(),
        call_sites: module.call_sites.clone(),
        match_sites: module.match_sites.clone(),
        stores,
        attest_descs: module.attest_descs.clone(),
        declassify_descs: module.declassify_descs.clone(),
        queries: module.queries.clone(),
        on_hooks: module.on_hooks.clone(),
        decls,
        tests: module.tests.clone(),
        fn_extras,
        components: module.components.clone(),
        mixins: module.mixins.clone(),
        views: module.views.clone(),
        partition: module.partition.clone(),
    };

    Ok(ExecutableUnit {
        header: UnitHeader {
            name: Some(strings.intern("main")),
            entry_point: Some(module.entry_chunk as u32),
            source_hash: None,
            capability_grants: capability_grants.clone(),
        },
        strings: strings.values,
        constants,
        types: Vec::new(),
        functions,
        reactive,
        capabilities: capability_grants,
        ui_tree,
        debug: Vec::new(),
        bundle,
    })
}

/// Compile BetterScript source through the normal checker-independent bytecode
/// pipeline and lower it to `.bsc`. Callers remain responsible for `bs-check`.
pub fn lower_source(program: &bs_syntax::ast::Program) -> BsResult<ExecutableUnit> {
    let module = crate::bytecode::BytecodeCompiler::compile_program_optimized(program)?;
    lower_bytecode(&module)
}

fn lower_chunk_with_relaxed_jumps(
    chunk: &crate::bytecode::Chunk,
    module: &BytecodeModule,
    function_names: &BTreeSet<String>,
    strings: &mut Strings,
    reactive: &mut Vec<ReactiveDecl>,
) -> BsResult<Vec<u8>> {
    // Pass-until-fixed-point convergent byte offset solver for ULEB128 jumps.
    let mut offsets: Vec<usize> = vec![0; chunk.code.len() + 1];
    let mut code = Vec::new();
    for pass in 0..8 {
        code.clear();
        let mut next_offsets = Vec::with_capacity(chunk.code.len() + 1);
        for instr in &chunk.code {
            next_offsets.push(code.len());
            lower_op(
                instr.op,
                module,
                &offsets,
                function_names,
                strings,
                if pass == 0 { Some(reactive) } else { None },
                &mut code,
            )?;
        }
        if code.last().copied() != Some(Opcode::Return as u8)
            && code.last().copied() != Some(Opcode::Halt as u8)
        {
            code.push(Opcode::Return as u8);
        }
        next_offsets.push(code.len());
        if next_offsets == offsets {
            break;
        }
        offsets = next_offsets;
    }
    Ok(code)
}

fn convert_view_nodes_to_ui(nodes: &[CompiledViewNodeDesc], strings: &mut Strings) -> Vec<UiNode> {
    let mut out = Vec::with_capacity(nodes.len());
    for node in nodes {
        match node {
            CompiledViewNodeDesc::Element {
                tag,
                classes,
                children,
                ..
            } => out.push(UiNode::Element {
                tag: strings.intern(tag.clone()),
                id: None,
                classes: classes.iter().map(|c| strings.intern(c.clone())).collect(),
                props: Vec::new(),
                style: Vec::new(),
                children: convert_view_nodes_to_ui(children, strings),
                event_handlers: Vec::new(),
            }),
            CompiledViewNodeDesc::Text { .. } => out.push(UiNode::Text {
                content: strings.intern("<expr>"),
            }),
            CompiledViewNodeDesc::For { body, .. } => out.push(UiNode::For {
                iter: strings.intern("<iter>"),
                key: 0,
                body: convert_view_nodes_to_ui(body, strings),
            }),
            CompiledViewNodeDesc::If {
                then_nodes,
                else_nodes,
                ..
            } => out.push(UiNode::If {
                cond: strings.intern("<cond>"),
                then: convert_view_nodes_to_ui(then_nodes, strings),
                r#else: convert_view_nodes_to_ui(else_nodes, strings),
            }),
            CompiledViewNodeDesc::Use { name, children, .. } => out.push(UiNode::Component {
                name: strings.intern(name.clone()),
                props: Vec::new(),
                children: convert_view_nodes_to_ui(children, strings),
            }),
            CompiledViewNodeDesc::Match { arms, .. } => {
                for (_, body) in arms {
                    out.extend(convert_view_nodes_to_ui(body, strings));
                }
            }
            CompiledViewNodeDesc::Slot { fallback, .. } => {
                out.extend(convert_view_nodes_to_ui(fallback, strings));
            }
            CompiledViewNodeDesc::Let { .. } => {}
        }
    }
    out
}

fn convert_constant(
    constant: &Constant,
    strings: &mut Strings,
    bytes_pool: &mut Vec<Vec<u8>>,
) -> crate::executable::Constant {
    match constant {
        Constant::Unit => crate::executable::Constant::Unit,
        Constant::Bool(value) => crate::executable::Constant::Bool(*value),
        Constant::Int(value) => crate::executable::Constant::Int(*value),
        Constant::Float(value) => crate::executable::Constant::Float(*value),
        Constant::Decimal(value) => crate::executable::Constant::Decimal {
            mantissa: value.mantissa,
            scale: value.scale,
        },
        Constant::Char(value) => crate::executable::Constant::Char(*value),
        Constant::Str(value) => crate::executable::Constant::Str(strings.intern(value.clone())),
        Constant::Bytes(bs) => {
            let idx = bytes_pool.len() as u32;
            bytes_pool.push(bs.clone());
            crate::executable::Constant::Bytes(idx)
        }
    }
}

fn resolve_jump_byte_offset(target_instr: u32, offsets: &[usize]) -> u64 {
    let idx = target_instr as usize;
    if idx < offsets.len() {
        offsets[idx] as u64
    } else {
        offsets.last().copied().unwrap_or(0) as u64
    }
}

fn lower_op(
    op: OpCode,
    module: &BytecodeModule,
    offsets: &[usize],
    _function_names: &BTreeSet<String>,
    strings: &mut Strings,
    reactive: Option<&mut Vec<ReactiveDecl>>,
    out: &mut Vec<u8>,
) -> BsResult<()> {
    match op {
        OpCode::Nop => out.push(Opcode::Nop as u8),
        OpCode::Pop => out.push(Opcode::Pop as u8),
        OpCode::PopN(count) => {
            out.push(Opcode::PopN as u8);
            push_uleb(count as u64, out);
        }
        OpCode::Dup => out.push(Opcode::Dup as u8),
        OpCode::Dup2 => out.push(Opcode::Dup2 as u8),
        OpCode::Const(index) => {
            let constant = module
                .constants
                .get(index as usize)
                .ok_or_else(|| err_lower("invalid constant index"))?;
            lower_constant(constant, strings, out);
        }
        OpCode::Quantity(index) => {
            let quantity = module
                .quantities
                .get(index as usize)
                .ok_or_else(|| err_lower("invalid quantity index"))?;
            out.push(Opcode::ConstQuantity as u8);
            out.extend_from_slice(&quantity.val.to_le_bytes());
            push_uleb(strings.intern(quantity.unit.clone()) as u64, out);
        }
        OpCode::True => {
            out.push(Opcode::ConstBool as u8);
            out.push(1);
        }
        OpCode::False => {
            out.push(Opcode::ConstBool as u8);
            out.push(0);
        }
        OpCode::Unit => out.push(Opcode::ConstUnit as u8),
        OpCode::NullOption => out.push(Opcode::NullOption as u8),
        OpCode::LoadLocal(slot) => {
            out.push(Opcode::LoadLocal as u8);
            push_uleb(slot as u64, out);
        }
        OpCode::LoadLocalBorrow(slot) => {
            out.push(Opcode::LoadLocalBorrow as u8);
            push_uleb(slot as u64, out);
        }
        OpCode::InitLocal {
            slot,
            mutable,
            is_state,
        } => {
            out.push(Opcode::InitLocal as u8);
            push_uleb(slot as u64, out);
            out.push((mutable as u8) | ((is_state as u8) << 1));
        }
        OpCode::StoreLocal(slot) => {
            out.push(Opcode::StoreLocal as u8);
            push_uleb(slot as u64, out);
        }
        OpCode::CloseLocal(slot) => {
            out.push(Opcode::CloseLocal as u8);
            push_uleb(slot as u64, out);
        }
        OpCode::LoadUpvalue(slot) => {
            out.push(Opcode::LoadUpvalue as u8);
            push_uleb(slot as u64, out);
        }
        OpCode::LoadUpvalueBorrow(slot) => {
            out.push(Opcode::LoadUpvalueBorrow as u8);
            push_uleb(slot as u64, out);
        }
        OpCode::StoreUpvalue(slot) => {
            out.push(Opcode::StoreUpvalue as u8);
            push_uleb(slot as u64, out);
        }
        OpCode::LoadGlobal(index) => {
            let name = name_at(module, index)?;
            out.push(Opcode::LoadGlobal as u8);
            push_uleb(strings.intern(name) as u64, out);
        }
        OpCode::LoadGlobalBorrow(index) => {
            let name = name_at(module, index)?;
            out.push(Opcode::LoadGlobalBorrow as u8);
            push_uleb(strings.intern(name) as u64, out);
        }
        OpCode::DefineGlobal {
            name,
            mutable,
            is_state,
        } => {
            let n = name_at(module, name)?;
            let nidx = strings.intern(n.clone());
            out.push(Opcode::DefineGlobalEx as u8);
            push_uleb(nidx as u64, out);
            out.push((mutable as u8) | ((is_state as u8) << 1));
            if is_state {
                if let Some(r) = reactive {
                    r.push(ReactiveDecl::State {
                        name: nidx,
                        ty: 0,
                        init_expr_offset: 0,
                        mutable,
                    });
                }
            }
        }
        OpCode::StoreGlobal(index) => {
            let name = name_at(module, index)?;
            out.push(Opcode::StoreGlobal as u8);
            push_uleb(strings.intern(name) as u64, out);
        }
        OpCode::EnterEnv => out.push(Opcode::EnterEnv as u8),
        OpCode::LeaveEnv => out.push(Opcode::LeaveEnv as u8),
        OpCode::MakeList(count) => {
            out.push(Opcode::MakeList as u8);
            push_uleb(count as u64, out);
        }
        OpCode::MakeTuple(count) => {
            out.push(Opcode::MakeTuple as u8);
            push_uleb(count as u64, out);
        }
        OpCode::MakeMap(count) => {
            out.push(Opcode::MakeMap as u8);
            push_uleb(count as u64, out);
        }
        OpCode::MakeRange { inclusive } => {
            out.push(Opcode::MakeRange as u8);
            out.push(if inclusive { 1 } else { 0 });
        }
        OpCode::FormatString(count) => {
            out.push(Opcode::FormatString as u8);
            push_uleb(count as u64, out);
        }
        OpCode::MakeClosure(cid) => {
            out.push(Opcode::MakeClosure as u8);
            push_uleb(cid as u64, out);
        }
        OpCode::MakeStruct(sidx) => {
            out.push(Opcode::MakeStructDesc as u8);
            push_uleb(sidx as u64, out);
        }
        OpCode::TokenRef { group, name } => {
            let g = name_at(module, group)?;
            let n = name_at(module, name)?;
            out.push(Opcode::TokenRef as u8);
            push_uleb(strings.intern(g) as u64, out);
            push_uleb(strings.intern(n) as u64, out);
        }
        OpCode::GetField(name) => {
            let n = name_at(module, name)?;
            out.push(Opcode::GetField as u8);
            push_uleb(strings.intern(n) as u64, out);
        }
        OpCode::SetField(name) => {
            let n = name_at(module, name)?;
            out.push(Opcode::SetField as u8);
            push_uleb(strings.intern(n) as u64, out);
        }
        OpCode::GetIndex => out.push(Opcode::GetIndex as u8),
        OpCode::SetIndex => out.push(Opcode::SetIndex as u8),
        OpCode::Neg => out.push(Opcode::Neg as u8),
        OpCode::Not => out.push(Opcode::Not as u8),
        OpCode::BitNot => out.push(Opcode::BitNot as u8),
        OpCode::Borrow => out.push(Opcode::Borrow as u8),
        OpCode::BinOp(operation) => out.push(match operation {
            BinOpCode::Add => Opcode::Add,
            BinOpCode::Sub => Opcode::Sub,
            BinOpCode::Mul => Opcode::Mul,
            BinOpCode::Div => Opcode::Div,
            BinOpCode::Mod => Opcode::Mod,
            BinOpCode::Pow => Opcode::Pow,
            BinOpCode::Eq => Opcode::Eq,
            BinOpCode::Ne => Opcode::Ne,
            BinOpCode::Lt => Opcode::Lt,
            BinOpCode::Le => Opcode::Le,
            BinOpCode::Gt => Opcode::Gt,
            BinOpCode::Ge => Opcode::Ge,
            BinOpCode::BitAnd => Opcode::BitAnd,
            BinOpCode::BitOr => Opcode::BitOr,
            BinOpCode::BitXor => Opcode::BitXor,
        } as u8),
        OpCode::Call { argc } => {
            out.push(Opcode::Call as u8);
            push_uleb(argc as u64, out);
        }
        OpCode::CallNamed(cidx) => {
            out.push(Opcode::CallNamed as u8);
            push_uleb(cidx as u64, out);
        }
        OpCode::CallMethod { method, argc } => {
            let m = name_at(module, method)?;
            out.push(Opcode::CallMethod as u8);
            push_uleb(strings.intern(m) as u64, out);
            push_uleb(argc as u64, out);
        }
        OpCode::CallMethodNamed(cidx) => {
            out.push(Opcode::CallMethodNamed as u8);
            push_uleb(cidx as u64, out);
        }
        OpCode::Return => out.push(Opcode::Return as u8),
        OpCode::Jump(target) => {
            out.push(Opcode::Jump as u8);
            push_uleb(resolve_jump_byte_offset(target, offsets), out);
        }
        OpCode::JumpIfFalse(target) => {
            out.push(Opcode::JumpIfFalse as u8);
            push_uleb(resolve_jump_byte_offset(target, offsets), out);
        }
        OpCode::JumpIfTrue(target) => {
            out.push(Opcode::JumpIfTrue as u8);
            push_uleb(resolve_jump_byte_offset(target, offsets), out);
        }
        OpCode::JumpIfFalsePeek(target) => {
            out.push(Opcode::JumpIfFalsePeek as u8);
            push_uleb(resolve_jump_byte_offset(target, offsets), out);
        }
        OpCode::JumpIfTruePeek(target) => {
            out.push(Opcode::JumpIfTruePeek as u8);
            push_uleb(resolve_jump_byte_offset(target, offsets), out);
        }
        OpCode::JumpIfSomeUnwrap(target) => {
            out.push(Opcode::JumpIfSomeUnwrap as u8);
            push_uleb(resolve_jump_byte_offset(target, offsets), out);
        }
        OpCode::JumpIfNullishPop(target) => {
            out.push(Opcode::JumpIfNullishPop as u8);
            push_uleb(resolve_jump_byte_offset(target, offsets), out);
        }
        OpCode::IterInit => out.push(Opcode::IterInit as u8),
        OpCode::IterNext(target) => {
            out.push(Opcode::IterNext as u8);
            push_uleb(resolve_jump_byte_offset(target, offsets), out);
        }
        OpCode::IterPop => out.push(Opcode::IterPop as u8),
        OpCode::MatchOrFail { site, fail_jump } => {
            out.push(Opcode::MatchOrFail as u8);
            push_uleb(site as u64, out);
            push_uleb(resolve_jump_byte_offset(fail_jump, offsets), out);
        }
        OpCode::Destructure(site) => {
            out.push(Opcode::Destructure as u8);
            push_uleb(site as u64, out);
        }
        OpCode::NonExhaustiveMatch => out.push(Opcode::NonExhaustiveMatch as u8),
        OpCode::TryUnwrap => out.push(Opcode::TryUnwrap as u8),
        OpCode::CheckTypeRefinement(tidx) => {
            out.push(Opcode::CheckTypeRefinement as u8);
            push_uleb(tidx as u64, out);
        }
        OpCode::Declassify(didx) => {
            out.push(Opcode::Declassify as u8);
            push_uleb(didx as u64, out);
        }
        OpCode::Attest(aidx) => {
            out.push(Opcode::Attest as u8);
            push_uleb(aidx as u64, out);
        }
        OpCode::DefineDerived { name, chunk_id } => {
            let n = name_at(module, name)?;
            let nidx = strings.intern(n);
            out.push(Opcode::DefineDerived as u8);
            push_uleb(nidx as u64, out);
            push_uleb(chunk_id as u64, out);
            if let Some(r) = reactive {
                r.push(ReactiveDecl::Derived {
                    name: nidx,
                    ty: 0,
                    body_offset: chunk_id,
                    deps: Vec::new(),
                });
            }
        }
        OpCode::DefineEffect {
            deps,
            when_chunk,
            body_chunk,
        } => {
            out.push(Opcode::DefineEffect as u8);
            push_uleb(deps as u64, out);
            let encoded_when = if when_chunk == u32::MAX {
                0
            } else {
                when_chunk as u64 + 1
            };
            push_uleb(encoded_when, out);
            push_uleb(body_chunk as u64, out);
            if let Some(r) = reactive {
                let dep_idxs = module
                    .effect_deps
                    .get(deps as usize)
                    .map(|ds| ds.iter().map(|s| strings.intern(s.clone())).collect())
                    .unwrap_or_default();
                r.push(ReactiveDecl::Effect {
                    deps: dep_idxs,
                    body_offset: body_chunk,
                    when_offset: if when_chunk == u32::MAX {
                        None
                    } else {
                        Some(when_chunk)
                    },
                });
            }
        }
        OpCode::InitStore(sidx) => {
            out.push(Opcode::InitStore as u8);
            push_uleb(sidx as u64, out);
        }
        OpCode::PushHandle(cidx) => {
            let cname = name_at(module, cidx)?;
            out.push(Opcode::PushHandle as u8);
            push_uleb(strings.intern(cname) as u64, out);
        }
        OpCode::PopHandle => out.push(Opcode::PopHandle as u8),
        OpCode::HandleComponent { count } => {
            out.push(Opcode::HandleComponent as u8);
            push_uleb(count as u64, out);
        }
        OpCode::BeginTransaction => out.push(Opcode::BeginTransaction as u8),
        OpCode::CommitTransaction => out.push(Opcode::CommitTransaction as u8),
        OpCode::StartTask(cid) => {
            out.push(Opcode::StartTask as u8);
            push_uleb(cid as u64, out);
        }
        OpCode::AwaitTask => out.push(Opcode::AwaitTask as u8),
        OpCode::GradExpr { has_at } => {
            out.push(Opcode::GradExpr as u8);
            out.push(if has_at { 1 } else { 0 });
        }
        OpCode::QueryDatalog { desc, argc } => {
            out.push(Opcode::QueryDatalog as u8);
            push_uleb(desc as u64, out);
            push_uleb(argc as u64, out);
        }
        OpCode::PanicExpr => out.push(Opcode::PanicExpr as u8),
        OpCode::ExecDecl(didx) => {
            out.push(Opcode::ExecDecl as u8);
            push_uleb(didx as u64, out);
        }
        OpCode::RegisterOnHook(hidx) => {
            out.push(Opcode::RegisterOnHook as u8);
            push_uleb(hidx as u64, out);
        }
        OpCode::EnterExpectValidationError => {
            out.push(Opcode::EnterExpectValidationError as u8);
        }
        OpCode::LeaveExpectValidationError => {
            out.push(Opcode::LeaveExpectValidationError as u8);
        }
    }
    Ok(())
}

fn name_at(module: &BytecodeModule, index: u32) -> BsResult<String> {
    module
        .names
        .get(index as usize)
        .cloned()
        .ok_or_else(|| err_lower("invalid global-name index"))
}

fn lower_constant(constant: &Constant, strings: &mut Strings, out: &mut Vec<u8>) {
    match constant {
        Constant::Unit => out.push(Opcode::ConstUnit as u8),
        Constant::Bool(true) => {
            out.push(Opcode::ConstBool as u8);
            out.push(1);
        }
        Constant::Bool(false) => {
            out.push(Opcode::ConstBool as u8);
            out.push(0);
        }
        Constant::Int(value) => {
            out.push(Opcode::ConstInt as u8);
            push_sleb(*value, out);
        }
        Constant::Float(value) => {
            out.push(Opcode::ConstFloat as u8);
            out.extend_from_slice(&value.to_le_bytes());
        }
        Constant::Decimal(value) => {
            out.push(Opcode::ConstDecimal as u8);
            push_sleb128(value.mantissa, out);
            push_uleb(value.scale as u64, out);
        }
        Constant::Char(value) => {
            out.push(Opcode::ConstChar as u8);
            let mut encoded = [0; 4];
            let text = value.encode_utf8(&mut encoded);
            push_uleb(text.len() as u64, out);
            out.extend_from_slice(text.as_bytes());
        }
        Constant::Str(value) => {
            out.push(Opcode::ConstStr as u8);
            push_uleb(strings.intern(value.clone()) as u64, out);
        }
        Constant::Bytes(bs) => {
            out.push(Opcode::ConstBytes as u8);
            push_uleb(bs.len() as u64, out);
            out.extend_from_slice(bs);
        }
    }
}

fn push_uleb(mut value: u64, out: &mut Vec<u8>) {
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

fn push_sleb(value: i64, out: &mut Vec<u8>) {
    push_sleb128(value as i128, out);
}

fn push_sleb128(mut value: i128, out: &mut Vec<u8>) {
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        let sign_bit = byte & 0x40 != 0;
        let done = (value == 0 && !sign_bit) || (value == -1 && sign_bit);
        if !done {
            byte |= 0x80;
        }
        out.push(byte);
        if done {
            break;
        }
    }
}

fn err_lower(message: &str) -> BsError {
    BsError::new("BSC-LOWER-001", message.to_string())
}
