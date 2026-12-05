//! BetterScript Bytecode IR and AST-to-Bytecode Compiler.
//!
//! Compiles `bs_syntax::ast::Program` (via `desugar::desugar_program`) into an indexed,
//! stack-machine `BytecodeModule` with O(1) local slots, closed-over upvalues, pattern
//! destructuring tables, capability/handler/transaction guards, reactive `derived`/`effect`
//! chunks, `store` invariant chunks, validator chunks, and unit tests.

use std::collections::HashMap;

use bs_diagnostics::{BsError, BsResult, Span};
use bs_syntax::ast::*;
use bs_units::Decimal;

use crate::desugar::desugar_program;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOpCode {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    BitAnd,
    BitOr,
    BitXor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpCode {
    // --- Stack & Constants ---
    Nop,
    Pop,
    PopN(u16),
    Dup,
    Dup2,
    Const(u32),
    Quantity(u32),
    True,
    False,
    Unit,
    NullOption,

    // --- Variables ---
    LoadLocal(u16),
    LoadLocalBorrow(u16),
    InitLocal {
        slot: u16,
        mutable: bool,
        is_state: bool,
    },
    StoreLocal(u16),
    CloseLocal(u16),
    LoadUpvalue(u16),
    LoadUpvalueBorrow(u16),
    StoreUpvalue(u16),
    LoadGlobal(u32),
    LoadGlobalBorrow(u32),
    DefineGlobal {
        name: u32,
        mutable: bool,
        is_state: bool,
    },
    StoreGlobal(u32),

    // --- Lexical Env Guards (top-level blocks / module scopes) ---
    EnterEnv,
    LeaveEnv,

    // --- Constructors ---
    MakeList(u16),
    MakeTuple(u16),
    MakeMap(u16),
    MakeRange {
        inclusive: bool,
    },
    FormatString(u16),
    MakeClosure(u32),
    MakeStruct(u32),
    TokenRef {
        group: u32,
        name: u32,
    },

    // --- Operators ---
    Neg,
    Not,
    BitNot,
    Borrow,
    BinOp(BinOpCode),

    // --- Fields / Indexing / Calls ---
    GetField(u32),
    SetField(u32),
    GetIndex,
    SetIndex,
    Call {
        argc: u16,
    },
    CallNamed(u32),
    CallMethod {
        method: u32,
        argc: u16,
    },
    CallMethodNamed(u32),
    Return,

    // --- Control Flow ---
    Jump(u32),
    JumpIfFalse(u32),
    JumpIfTrue(u32),
    JumpIfFalsePeek(u32),
    JumpIfTruePeek(u32),
    JumpIfSomeUnwrap(u32),
    JumpIfNullishPop(u32),

    // --- Loops / Iterators ---
    IterInit,
    IterNext(u32),
    IterPop,

    // --- Pattern Matching ---
    MatchOrFail {
        site: u32,
        fail_jump: u32,
    },
    Destructure(u32),
    NonExhaustiveMatch,

    // --- Ownership, Security, Reactive, Transactions, Capabilities, Async, Autodiff, Datalog ---
    TryUnwrap,
    CheckTypeRefinement(u32),
    Declassify(u32),
    Attest(u32),
    DefineDerived {
        name: u32,
        chunk_id: u32,
    },
    DefineEffect {
        deps: u32,
        when_chunk: u32,
        body_chunk: u32,
    },
    InitStore(u32),
    PushHandle(u32),
    PopHandle,
    HandleComponent {
        count: u16,
    },
    BeginTransaction,
    CommitTransaction,
    StartTask(u32),
    AwaitTask,
    GradExpr {
        has_at: bool,
    },
    QueryDatalog {
        desc: u32,
        argc: u16,
    },
    PanicExpr,

    // --- Declarations & Testing ---
    ExecDecl(u32),
    RegisterOnHook(u32),
    EnterExpectValidationError,
    LeaveExpectValidationError,
}

#[derive(Debug, Clone, Copy)]
pub struct Instr {
    pub op: OpCode,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpvalueDesc {
    pub is_local: bool,
    pub index: u16,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Constant {
    Unit,
    Bool(bool),
    Int(i64),
    Float(f64),
    Decimal(Decimal),
    Char(char),
    Str(String),
    Bytes(Vec<u8>),
}

#[derive(Debug, Clone)]
pub struct QuantityConst {
    pub val: f64,
    pub unit: String,
}

#[derive(Debug, Clone)]
pub struct Chunk {
    pub id: usize,
    pub name: String,
    pub local_count: u16,
    pub param_count: u16,
    pub params: Vec<Param>,
    pub default_chunks: Vec<Option<usize>>,
    pub body_ast: Option<Box<Expr>>,
    pub upvalues: Vec<UpvalueDesc>,
    pub is_async: bool,
    pub uses: Option<Vec<String>>,
    pub requires_state: Option<String>,
    pub transitions_to: Option<String>,
    pub code: Vec<Instr>,
}

#[derive(Debug, Clone)]
pub struct StructLitDesc {
    pub name: String,
    pub field_names: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct CallSiteDesc {
    pub method_name: Option<String>,
    pub arg_names: Vec<Option<String>>,
}

#[derive(Debug, Clone)]
pub enum BindTarget {
    Local {
        slot: u16,
        mutable: bool,
        is_state: bool,
    },
    Global {
        name: String,
        mutable: bool,
        is_state: bool,
    },
}

#[derive(Debug, Clone)]
pub enum CompiledPat {
    Wildcard,
    Bind(u16),
    BindAnd {
        target: u16,
        inner: Box<CompiledPat>,
    },
    LiteralChunk(usize),
    Range {
        start_chunk: usize,
        end_chunk: usize,
        inclusive: bool,
    },
    Tuple(Vec<CompiledPat>),
    List(Vec<CompiledPat>),
    Variant {
        enum_name: Option<String>,
        variant: String,
        fields: Vec<CompiledPat>,
    },
    Struct {
        name: String,
        fields: Vec<(String, CompiledPat)>,
        rest: bool,
    },
    TypeTest {
        target: u16,
        ty: TypeExpr,
    },
    Alt(Vec<CompiledPat>),
}

#[derive(Debug, Clone)]
pub struct MatchSite {
    pub pattern: CompiledPat,
    pub targets: Vec<BindTarget>,
}

#[derive(Debug, Clone)]
pub struct AttestDesc {
    pub as_label: String,
    pub has_evidence: bool,
    pub has_audit: bool,
}

#[derive(Debug, Clone)]
pub struct DeclassifyDesc {
    pub tier: Option<String>,
    pub why: Option<String>,
}

#[derive(Debug, Clone)]
pub struct QueryDesc {
    pub rel: String,
    pub vars: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct StoreDesc {
    pub name: String,
    pub key_field: String,
    pub max_history: usize,
    pub invariant: Option<Expr>,
    pub invariant_chunk: Option<usize>,
    pub cascade: Option<(String, String)>,
}

#[derive(Debug, Clone)]
pub struct OnHookDesc {
    pub hook: String,
    pub args: Vec<String>,
    pub when_chunk: Option<usize>,
    pub body_chunk: usize,
}

#[derive(Debug, Clone)]
pub enum ModuleDecl {
    Import {
        decl: ImportDecl,
        span: Span,
    },
    UnitDecl {
        name: String,
        expr: String,
        span: Span,
    },
    Struct {
        name: String,
        fields: Vec<(String, Option<usize>, Option<Expr>)>,
        is_linear: bool,
        invariants: Vec<Expr>,
        invariant_chunks: Vec<usize>,
        state_transitions: Vec<String>,
    },
    Enum {
        name: String,
        variants: Vec<(String, usize)>,
        is_linear: bool,
    },
    Validator {
        type_name: String,
        fn_name: String,
        body_chunk: usize,
        cost_bound_chunk: Option<usize>,
    },
    Impl {
        target: String,
        trait_name: Option<String>,
        methods: Vec<(String, usize)>,
    },
    Rel(RelDef),
    Catalogue {
        name: String,
        locales: Vec<String>,
        messages: Vec<(String, Vec<(String, usize)>)>,
    },
    Session(SessionDef),
    Service {
        name: String,
        methods: Vec<(String, usize)>,
        routes: Vec<(String, String)>,
    },
    Product {
        name: String,
        sections: Vec<(String, Vec<(String, usize)>)>,
    },
    Tokens {
        name: String,
        groups: Vec<(String, Vec<(String, usize)>)>,
    },
    Component {
        decl: ComponentDecl,
        chunk_id: Option<usize>,
    },
    Behavior {
        decl: BehaviorDecl,
        chunk_id: Option<usize>,
    },
    ViewDecl {
        decl: ViewDef,
        chunk_id: Option<usize>,
    },
    Capability(CapabilityDef),
    Migrate {
        target: String,
        step_chunk: usize,
    },
    RefinementAlias {
        name: String,
        ty: TypeExpr,
        pred_chunk: Option<usize>,
        pred_expr: Option<Expr>,
    },
}

#[derive(Debug, Clone)]
pub struct CompiledStyleRuleDesc {
    pub selector: String,
    pub props: Vec<(String, usize)>,
    pub whens: Vec<(String, Vec<(String, usize)>)>,
    pub uses: Vec<(String, Vec<(Option<String>, usize)>)>,
}

#[derive(Debug, Clone)]
pub enum CompiledStyleItemDesc {
    Prop {
        name: String,
        value_chunk: usize,
    },
    When {
        cond: String,
        props: Vec<(String, usize)>,
    },
    Rule(CompiledStyleRuleDesc),
    Env {
        conds: Vec<String>,
        rules: Vec<CompiledStyleItemDesc>,
    },
    Use {
        name: String,
        args: Vec<(Option<String>, usize)>,
    },
}

#[derive(Debug, Clone)]
pub struct CompiledMixinDesc {
    pub name: String,
    pub base: Option<String>,
    pub params: Vec<(String, Option<usize>)>,
    pub items: Vec<CompiledStyleItemDesc>,
}

#[derive(Debug, Clone)]
pub struct CompiledViewEventDesc {
    pub hook: String,
    pub modifiers: Vec<String>,
    pub handler_chunk: usize,
}

#[derive(Debug, Clone)]
pub struct CompiledViewBindDesc {
    pub prop_name: String,
    pub getter_chunk: usize,
    pub setter_chunk: Option<usize>,
}

#[derive(Debug, Clone)]
pub enum CompiledViewNodeDesc {
    Element {
        tag: String,
        classes: Vec<String>,
        inline_props: Vec<(String, usize)>,
        text_chunk: Option<usize>,
        dynamic_props: Vec<(String, usize)>,
        bindings: Vec<CompiledViewBindDesc>,
        events: Vec<CompiledViewEventDesc>,
        children: Vec<CompiledViewNodeDesc>,
        uses: Vec<(String, Vec<(Option<String>, usize)>)>,
    },
    For {
        match_site: usize,
        iter_chunk: usize,
        key_chunk: Option<usize>,
        body: Vec<CompiledViewNodeDesc>,
    },
    If {
        cond_chunk: usize,
        then_nodes: Vec<CompiledViewNodeDesc>,
        else_nodes: Vec<CompiledViewNodeDesc>,
    },
    Match {
        expr_chunk: usize,
        arms: Vec<(Option<usize>, Vec<CompiledViewNodeDesc>)>,
    },
    Use {
        name: String,
        args: Vec<(Option<String>, usize)>,
        children: Vec<CompiledViewNodeDesc>,
    },
    Text {
        expr_chunk: usize,
    },
    Let {
        mutable: bool,
        name: String,
        value_chunk: usize,
    },
    Slot {
        name: Option<String>,
        fallback: Vec<CompiledViewNodeDesc>,
    },
}

#[derive(Debug, Clone)]
pub struct CompiledComponentDesc {
    pub name: String,
    pub params: Vec<(String, Option<usize>)>,
    pub uses: Vec<String>,
    pub init_chunk: usize,
    pub style_theme: Option<String>,
    pub styles: Vec<CompiledStyleItemDesc>,
    pub view: Vec<CompiledViewNodeDesc>,
}

#[derive(Debug, Clone)]
pub struct CompiledViewDeclDesc {
    pub name: Option<String>,
    pub params: Vec<(String, Option<usize>)>,
    pub uses: Vec<String>,
    pub nodes: Vec<CompiledViewNodeDesc>,
}

#[derive(Debug, Clone)]
pub struct CompiledTest {
    pub name: String,
    pub is_property: bool,
    pub chunk_id: usize,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct BytecodeModule {
    pub entry_chunk: usize,
    pub chunks: Vec<Chunk>,
    pub constants: Vec<Constant>,
    pub quantities: Vec<QuantityConst>,
    pub names: Vec<String>,
    pub types: Vec<TypeExpr>,
    pub effect_deps: Vec<Vec<String>>,
    pub struct_lits: Vec<StructLitDesc>,
    pub call_sites: Vec<CallSiteDesc>,
    pub match_sites: Vec<MatchSite>,
    pub stores: Vec<StoreDesc>,
    pub attest_descs: Vec<AttestDesc>,
    pub declassify_descs: Vec<DeclassifyDesc>,
    pub queries: Vec<QueryDesc>,
    pub on_hooks: Vec<OnHookDesc>,
    pub decls: Vec<ModuleDecl>,
    pub tests: Vec<CompiledTest>,
    pub components: Vec<CompiledComponentDesc>,
    pub mixins: Vec<CompiledMixinDesc>,
    pub views: Vec<CompiledViewDeclDesc>,
    pub partition: crate::domain_ir::PartitionPlan,
}

impl BytecodeModule {
    /// Human-readable bytecode disassembly for debugging and inspection.
    pub fn disassemble(&self) -> String {
        let mut out = String::new();
        for chunk in &self.chunks {
            out.push_str(&format!(
                "== chunk #{} '{}' (locals={}, params={}, upvalues={}) ==\n",
                chunk.id,
                chunk.name,
                chunk.local_count,
                chunk.param_count,
                chunk.upvalues.len()
            ));
            for (ip, ins) in chunk.code.iter().enumerate() {
                out.push_str(&format!(
                    "  {ip:04}  {:?}  @{}:{}\n",
                    ins.op, ins.span.line, ins.span.col
                ));
            }
        }
        out
    }
}

#[derive(Debug, Clone)]
struct LocalSlot {
    name: String,
    slot: u16,
    scope_depth: usize,
    maybe_captured: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GuardMeta {
    Env,
    Handle,
    Transaction,
}

#[derive(Debug, Clone)]
struct LoopContext {
    label: Option<String>,
    continue_ip: u32,
    continue_patches: Vec<usize>,
    break_patches: Vec<usize>,
    guard_depth: usize,
    local_watermark: usize,
    has_iter: bool,
}

#[derive(Debug, Clone)]
struct FnContext {
    chunk_id: usize,
    name: String,
    is_top_level: bool,
    params: Vec<Param>,
    default_chunks: Vec<Option<usize>>,
    body_ast: Option<Box<Expr>>,
    is_async: bool,
    uses: Option<Vec<String>>,
    requires_state: Option<String>,
    transitions_to: Option<String>,
    locals: Vec<LocalSlot>,
    next_slot: u16,
    max_slots: u16,
    scope_depth: usize,
    upvalues: Vec<UpvalueDesc>,
    loops: Vec<LoopContext>,
    guards: Vec<GuardMeta>,
    code: Vec<Instr>,
}

impl FnContext {
    fn new(chunk_id: usize, name: String, is_top_level: bool) -> Self {
        Self {
            chunk_id,
            name,
            is_top_level,
            params: Vec::new(),
            default_chunks: Vec::new(),
            body_ast: None,
            is_async: false,
            uses: None,
            requires_state: None,
            transitions_to: None,
            locals: Vec::new(),
            next_slot: 0,
            max_slots: 0,
            scope_depth: 0,
            upvalues: Vec::new(),
            loops: Vec::new(),
            guards: Vec::new(),
            code: Vec::new(),
        }
    }

    fn emit(&mut self, op: OpCode, span: Span) -> usize {
        let idx = self.code.len();
        self.code.push(Instr { op, span });
        idx
    }

    fn alloc_local(&mut self, name: String) -> u16 {
        let slot = self.next_slot;
        self.next_slot = self.next_slot.saturating_add(1);
        if self.next_slot > self.max_slots {
            self.max_slots = self.next_slot;
        }
        self.locals.push(LocalSlot {
            name,
            slot,
            scope_depth: self.scope_depth,
            maybe_captured: false,
        });
        slot
    }
}

#[derive(Debug, Clone, Copy)]
enum ResolvedVar {
    Local(u16),
    Upvalue(u16),
    Global(u32),
}

pub struct BytecodeCompiler {
    module: BytecodeModule,
    name_map: HashMap<String, u32>,
    str_const_map: HashMap<String, u32>,
    int_const_map: HashMap<i64, u32>,
    ctxs: Vec<FnContext>,
    chunks_done: Vec<Option<Chunk>>,
}

impl BytecodeCompiler {
    pub fn compile_program(program: &Program) -> BsResult<BytecodeModule> {
        let desugared = desugar_program(program);
        let (partition, _) = crate::domain_ir::analyze_partition(&desugared);
        let mut compiler = Self::new();
        compiler.module.partition = partition;
        let entry_chunk = compiler.compile_root_program(&desugared)?;
        compiler.module.entry_chunk = entry_chunk;
        compiler.finish_chunks();
        Ok(compiler.module)
    }

    /// Compile a program and run [`crate::optimize::optimize_module`] on the
    /// resulting bytecode. Semantics are preserved; the emitted stream is
    /// smaller and avoids re-evaluating constant subexpressions.
    pub fn compile_program_optimized(program: &Program) -> BsResult<BytecodeModule> {
        let mut module = Self::compile_program(program)?;
        crate::optimize::optimize_module(&mut module);
        Ok(module)
    }

    pub fn compile_expr_standalone(expr: &Expr) -> BsResult<BytecodeModule> {
        let mut compiler = Self::new();
        let cid = compiler.alloc_chunk();
        compiler.push_ctx(FnContext::new(cid, "<expr>".into(), true));
        compiler.compile_expr(expr)?;
        compiler.emit(OpCode::Return, expr.span);
        compiler.pop_and_store_chunk();
        compiler.module.entry_chunk = cid;
        compiler.finish_chunks();
        Ok(compiler.module)
    }

    fn new() -> Self {
        Self {
            module: BytecodeModule {
                entry_chunk: 0,
                chunks: Vec::new(),
                constants: Vec::new(),
                quantities: Vec::new(),
                names: Vec::new(),
                types: Vec::new(),
                effect_deps: Vec::new(),
                struct_lits: Vec::new(),
                call_sites: Vec::new(),
                match_sites: Vec::new(),
                stores: Vec::new(),
                attest_descs: Vec::new(),
                declassify_descs: Vec::new(),
                queries: Vec::new(),
                on_hooks: Vec::new(),
                decls: Vec::new(),
                tests: Vec::new(),
                components: Vec::new(),
                mixins: Vec::new(),
                views: Vec::new(),
                partition: crate::domain_ir::PartitionPlan::default(),
            },
            name_map: HashMap::new(),
            str_const_map: HashMap::new(),
            int_const_map: HashMap::new(),
            ctxs: Vec::new(),
            chunks_done: Vec::new(),
        }
    }

    fn finish_chunks(&mut self) {
        self.module.chunks = self
            .chunks_done
            .drain(..)
            .enumerate()
            .map(|(idx, opt)| {
                opt.unwrap_or_else(|| Chunk {
                    id: idx,
                    name: "<empty>".into(),
                    local_count: 0,
                    param_count: 0,
                    params: Vec::new(),
                    default_chunks: Vec::new(),
                    body_ast: None,
                    upvalues: Vec::new(),
                    is_async: false,
                    uses: None,
                    requires_state: None,
                    transitions_to: None,
                    code: Vec::new(),
                })
            })
            .collect();
    }

    fn alloc_chunk(&mut self) -> usize {
        let id = self.chunks_done.len();
        self.chunks_done.push(None);
        id
    }

    fn push_ctx(&mut self, ctx: FnContext) {
        self.ctxs.push(ctx);
    }

    fn pop_and_store_chunk(&mut self) -> usize {
        let ctx = self.ctxs.pop().expect("balanced FnContext stack");
        let id = ctx.chunk_id;
        let chunk = Chunk {
            id,
            name: ctx.name,
            local_count: ctx.max_slots,
            param_count: ctx.params.len() as u16,
            params: ctx.params,
            default_chunks: ctx.default_chunks,
            body_ast: ctx.body_ast,
            upvalues: ctx.upvalues,
            is_async: ctx.is_async,
            uses: ctx.uses,
            requires_state: ctx.requires_state,
            transitions_to: ctx.transitions_to,
            code: ctx.code,
        };
        self.chunks_done[id] = Some(chunk);
        id
    }

    fn cur(&mut self) -> &mut FnContext {
        self.ctxs.last_mut().expect("active FnContext")
    }

    fn emit(&mut self, op: OpCode, span: Span) -> usize {
        self.cur().emit(op, span)
    }

    fn current_ip(&self) -> u32 {
        self.ctxs.last().expect("active FnContext").code.len() as u32
    }

    fn patch_jump(&mut self, instr_idx: usize, target_ip: u32) {
        let instr = &mut self.cur().code[instr_idx];
        match &mut instr.op {
            OpCode::Jump(t)
            | OpCode::JumpIfFalse(t)
            | OpCode::JumpIfTrue(t)
            | OpCode::JumpIfFalsePeek(t)
            | OpCode::JumpIfTruePeek(t)
            | OpCode::JumpIfSomeUnwrap(t)
            | OpCode::JumpIfNullishPop(t)
            | OpCode::IterNext(t)
            | OpCode::MatchOrFail { fail_jump: t, .. } => *t = target_ip,
            other => panic!("patch_jump called on non-jump opcode {other:?}"),
        }
    }

    fn intern_name(&mut self, s: &str) -> u32 {
        if let Some(&id) = self.name_map.get(s) {
            return id;
        }
        let id = self.module.names.len() as u32;
        self.module.names.push(s.to_string());
        self.name_map.insert(s.to_string(), id);
        id
    }

    fn intern_type(&mut self, ty: &TypeExpr) -> u32 {
        let id = self.module.types.len() as u32;
        self.module.types.push(ty.clone());
        id
    }

    fn intern_const(&mut self, c: Constant) -> u32 {
        match &c {
            Constant::Str(s) => {
                if let Some(&id) = self.str_const_map.get(s) {
                    return id;
                }
                let id = self.module.constants.len() as u32;
                self.str_const_map.insert(s.clone(), id);
                self.module.constants.push(c);
                id
            }
            Constant::Int(i) => {
                if let Some(&id) = self.int_const_map.get(i) {
                    return id;
                }
                let id = self.module.constants.len() as u32;
                self.int_const_map.insert(*i, id);
                self.module.constants.push(c);
                id
            }
            _ => {
                let id = self.module.constants.len() as u32;
                self.module.constants.push(c);
                id
            }
        }
    }

    fn resolve_var(&mut self, name: &str) -> ResolvedVar {
        if self.ctxs.is_empty() {
            return ResolvedVar::Global(self.intern_name(name));
        }
        let top = self.ctxs.len() - 1;
        if let Some(res) = self.resolve_in_ctx(top, name) {
            res
        } else {
            ResolvedVar::Global(self.intern_name(name))
        }
    }

    fn resolve_in_ctx(&mut self, ctx_idx: usize, name: &str) -> Option<ResolvedVar> {
        if let Some(local) = self.ctxs[ctx_idx]
            .locals
            .iter()
            .rev()
            .find(|l| l.name == name)
        {
            return Some(ResolvedVar::Local(local.slot));
        }
        if ctx_idx == 0 {
            return None;
        }
        let parent_idx = ctx_idx - 1;
        if self.ctxs[parent_idx].is_top_level {
            return None;
        }
        let parent_res = self.resolve_in_ctx(parent_idx, name)?;
        let desc = match parent_res {
            ResolvedVar::Local(slot) => {
                for l in self.ctxs[parent_idx].locals.iter_mut().rev() {
                    if l.name == name {
                        l.maybe_captured = true;
                        break;
                    }
                }
                UpvalueDesc {
                    is_local: true,
                    index: slot,
                }
            }
            ResolvedVar::Upvalue(idx) => UpvalueDesc {
                is_local: false,
                index: idx,
            },
            ResolvedVar::Global(_) => return Some(parent_res),
        };
        if let Some(pos) = self.ctxs[ctx_idx].upvalues.iter().position(|u| *u == desc) {
            return Some(ResolvedVar::Upvalue(pos as u16));
        }
        let up_idx = self.ctxs[ctx_idx].upvalues.len() as u16;
        self.ctxs[ctx_idx].upvalues.push(desc);
        Some(ResolvedVar::Upvalue(up_idx))
    }

    fn begin_scope(&mut self) {
        self.cur().scope_depth += 1;
    }

    fn end_scope(&mut self, span: Span) {
        let depth = self.cur().scope_depth;
        let mut to_close = Vec::new();
        while let Some(last) = self.cur().locals.last() {
            if last.scope_depth < depth {
                break;
            }
            let popped = self.cur().locals.pop().unwrap();
            if popped.maybe_captured {
                to_close.push(popped.slot);
            }
        }
        for slot in to_close {
            self.emit(OpCode::CloseLocal(slot), span);
        }
        self.cur().scope_depth = depth.saturating_sub(1);
    }

    fn emit_guard_unwind_down_to(&mut self, target_guard_depth: usize, span: Span) {
        let guards: Vec<GuardMeta> = self.cur().guards[target_guard_depth..].to_vec();
        for g in guards.into_iter().rev() {
            let op = match g {
                GuardMeta::Env => OpCode::LeaveEnv,
                GuardMeta::Handle => OpCode::PopHandle,
                GuardMeta::Transaction => OpCode::CommitTransaction,
            };
            self.emit(op, span);
        }
    }

    fn compile_root_program(&mut self, program: &Program) -> BsResult<usize> {
        let cid = self.alloc_chunk();
        self.push_ctx(FnContext::new(cid, "<module>".into(), true));

        let span = Span::new(1, 1);
        for imp in &program.imports {
            let idx = self.module.decls.len() as u32;
            self.module.decls.push(ModuleDecl::Import {
                decl: imp.clone(),
                span: imp.span,
            });
            self.emit(OpCode::ExecDecl(idx), imp.span);
        }

        let item_count = program.items.len();
        for (i, item) in program.items.iter().enumerate() {
            let is_last = i + 1 == item_count;
            if is_last {
                if let ItemKind::Stmt(Stmt::Expr(e)) = &item.kind {
                    self.compile_expr(e)?;
                    self.emit(OpCode::Return, e.span);
                    return Ok(self.pop_and_store_chunk());
                }
            }
            self.compile_item(item)?;
        }
        self.emit(OpCode::Unit, span);
        self.emit(OpCode::Return, span);
        Ok(self.pop_and_store_chunk())
    }

    fn compile_item(&mut self, item: &Item) -> BsResult<()> {
        let span = item.span;
        let is_linear = item.attrs.iter().any(|a| a.name == "linear");
        match &item.kind {
            ItemKind::Fn(f) => {
                let cid = self.compile_fn_decl(f, None)?;
                let name_idx = self.intern_name(&f.name);
                self.emit(OpCode::MakeClosure(cid as u32), span);
                self.emit(
                    OpCode::DefineGlobal {
                        name: name_idx,
                        mutable: false,
                        is_state: false,
                    },
                    span,
                );
            }
            ItemKind::Struct {
                name,
                fields,
                state_transitions,
                ..
            } => {
                let mut compiled_fields = Vec::with_capacity(fields.len());
                for f in fields {
                    let dc = if let Some(d) = &f.default {
                        Some(
                            self.compile_detached_expr(&format!("{name}::{}::default", f.name), d)?,
                        )
                    } else {
                        None
                    };
                    compiled_fields.push((f.name.clone(), dc, f.default.clone()));
                }
                let mut invariants = Vec::new();
                let mut invariant_chunks = Vec::new();
                for a in &item.attrs {
                    if a.name == "invariant" {
                        for arg in &a.args {
                            let inv_chunk = self.compile_detached_expr(
                                &format!("{name}::invariant::{}", invariants.len()),
                                &arg.value,
                            )?;
                            invariant_chunks.push(inv_chunk);
                            invariants.push(arg.value.clone());
                        }
                    }
                }
                let idx = self.module.decls.len() as u32;
                self.module.decls.push(ModuleDecl::Struct {
                    name: name.clone(),
                    fields: compiled_fields,
                    is_linear,
                    invariants,
                    invariant_chunks,
                    state_transitions: state_transitions.clone(),
                });
                self.emit(OpCode::ExecDecl(idx), span);
            }
            ItemKind::Enum { name, variants, .. } => {
                let compiled_variants = variants
                    .iter()
                    .map(|v| (v.name.clone(), v.fields.len()))
                    .collect();
                let idx = self.module.decls.len() as u32;
                self.module.decls.push(ModuleDecl::Enum {
                    name: name.clone(),
                    variants: compiled_variants,
                    is_linear,
                });
                self.emit(OpCode::ExecDecl(idx), span);
            }
            ItemKind::Trait { .. } => {
                // Static-only declaration.
            }
            ItemKind::TypeAlias {
                name,
                ty,
                where_pred,
                ..
            } => {
                let pred_chunk = if let Some(pred) = where_pred {
                    Some(self.compile_param_expr(&format!("type::{name}::refine"), "self", pred)?)
                } else {
                    None
                };
                let idx = self.module.decls.len() as u32;
                self.module.decls.push(ModuleDecl::RefinementAlias {
                    name: name.clone(),
                    ty: ty.clone(),
                    pred_chunk,
                    pred_expr: where_pred.clone(),
                });
                self.emit(OpCode::ExecDecl(idx), span);
            }
            ItemKind::UnitDecl { name, expr } => {
                let idx = self.module.decls.len() as u32;
                self.module.decls.push(ModuleDecl::UnitDecl {
                    name: name.clone(),
                    expr: expr.clone(),
                    span,
                });
                self.emit(OpCode::ExecDecl(idx), span);
            }
            ItemKind::Impl {
                trait_name,
                target,
                methods,
            } => {
                let mut compiled = Vec::with_capacity(methods.len());
                for m in methods {
                    let cid = self.compile_fn_decl(m, Some(target))?;
                    compiled.push((m.name.clone(), cid));
                }
                let idx = self.module.decls.len() as u32;
                self.module.decls.push(ModuleDecl::Impl {
                    target: target.clone(),
                    trait_name: trait_name.clone(),
                    methods: compiled,
                });
                self.emit(OpCode::ExecDecl(idx), span);
            }
            ItemKind::Const {
                name, ty, value, ..
            } => {
                self.compile_expr(value)?;
                if let Some(t) = ty {
                    let tidx = self.intern_type(t);
                    self.emit(OpCode::CheckTypeRefinement(tidx), span);
                }
                let name_idx = self.intern_name(name);
                self.emit(
                    OpCode::DefineGlobal {
                        name: name_idx,
                        mutable: false,
                        is_state: false,
                    },
                    span,
                );
            }
            ItemKind::Let {
                mutable,
                name,
                ty,
                value,
                ..
            } => {
                self.compile_expr(value)?;
                if let Some(t) = ty {
                    let tidx = self.intern_type(t);
                    self.emit(OpCode::CheckTypeRefinement(tidx), span);
                }
                let name_idx = self.intern_name(name);
                self.emit(
                    OpCode::DefineGlobal {
                        name: name_idx,
                        mutable: *mutable,
                        is_state: false,
                    },
                    span,
                );
            }
            ItemKind::State { name, value, .. } => {
                self.compile_expr(value)?;
                let name_idx = self.intern_name(name);
                self.emit(
                    OpCode::DefineGlobal {
                        name: name_idx,
                        mutable: true,
                        is_state: true,
                    },
                    span,
                );
            }
            ItemKind::Store {
                name,
                ty,
                value,
                invariant,
                cascade,
            } => {
                let mut key_field = "id".to_string();
                let mut max_history = 100usize;
                for attr in &item.attrs {
                    if attr.name == "history" {
                        if let Some(arg) = attr.args.first() {
                            if let ExprKind::Int(n, _) = arg.value.kind {
                                max_history = n.max(0) as usize;
                            }
                        }
                    } else if attr.name == "key" {
                        if let Some(arg) = attr.args.first() {
                            if let ExprKind::Ident(k) | ExprKind::RawStr(k) = &arg.value.kind {
                                key_field = k.clone();
                            }
                        }
                    }
                }
                if let Some(TypeExpr::Named(tn, args)) = ty {
                    if tn == "table" && args.len() >= 2 {
                        if let TypeExpr::Named(k, _) = &args[1] {
                            key_field = k.clone();
                        }
                    }
                }
                let inv_chunk = if let Some(inv) = invariant {
                    Some(self.compile_param_expr(
                        &format!("store::{name}::invariant"),
                        "row",
                        inv,
                    )?)
                } else {
                    None
                };
                self.compile_expr(value)?;
                let sidx = self.module.stores.len() as u32;
                self.module.stores.push(StoreDesc {
                    name: name.clone(),
                    key_field,
                    max_history,
                    invariant: invariant.clone(),
                    invariant_chunk: inv_chunk,
                    cascade: cascade.clone(),
                });
                self.emit(OpCode::InitStore(sidx), span);
            }
            ItemKind::Derived { name, body, .. } | ItemKind::Lens { name, body, .. } => {
                let cid = self.compile_detached_expr(&format!("derived::{name}"), body)?;
                let name_idx = self.intern_name(name);
                self.emit(
                    OpCode::DefineDerived {
                        name: name_idx,
                        chunk_id: cid as u32,
                    },
                    span,
                );
            }
            ItemKind::Effect {
                deps,
                when_cond,
                body,
            } => {
                let deps_idx = self.module.effect_deps.len() as u32;
                self.module.effect_deps.push(deps.clone());
                let when_chunk = if let Some(w) = when_cond {
                    self.compile_detached_expr("effect::when", w)? as u32
                } else {
                    u32::MAX
                };
                let body_chunk = self.compile_block_chunk("effect::body", body)? as u32;
                self.emit(
                    OpCode::DefineEffect {
                        deps: deps_idx,
                        when_chunk,
                        body_chunk,
                    },
                    span,
                );
            }
            ItemKind::Validator {
                type_name,
                fn_name,
                params,
                cost_bound,
                body,
            } => {
                let bchunk = self.compile_params_block_chunk(
                    &format!("validator::{type_name}::{fn_name}"),
                    params,
                    body,
                )?;
                let cchunk = if let Some(cb) = cost_bound {
                    Some(self.compile_detached_expr(
                        &format!("validator::{type_name}::{fn_name}::cost"),
                        cb,
                    )?)
                } else {
                    None
                };
                let idx = self.module.decls.len() as u32;
                self.module.decls.push(ModuleDecl::Validator {
                    type_name: type_name.clone(),
                    fn_name: fn_name.clone(),
                    body_chunk: bchunk,
                    cost_bound_chunk: cchunk,
                });
                self.emit(OpCode::ExecDecl(idx), span);
            }
            ItemKind::RelDecl(rel) => {
                let idx = self.module.decls.len() as u32;
                self.module.decls.push(ModuleDecl::Rel(rel.clone()));
                self.emit(OpCode::ExecDecl(idx), span);
            }
            ItemKind::CatalogueDecl(cat) => {
                let mut compiled_msgs = Vec::new();
                for msg in &cat.messages {
                    let mut compiled_arms = Vec::new();
                    for (locale, expr) in &msg.arms {
                        let cid = self.compile_params_expr_chunk(
                            &format!("catalogue::{}::{}::{locale}", cat.name, msg.name),
                            &msg.params,
                            expr,
                        )?;
                        compiled_arms.push((locale.clone(), cid));
                    }
                    compiled_msgs.push((msg.name.clone(), compiled_arms));
                }
                let idx = self.module.decls.len() as u32;
                self.module.decls.push(ModuleDecl::Catalogue {
                    name: cat.name.clone(),
                    locales: cat.locales.clone(),
                    messages: compiled_msgs,
                });
                self.emit(OpCode::ExecDecl(idx), span);
            }
            ItemKind::SessionDecl(sess) => {
                let idx = self.module.decls.len() as u32;
                self.module.decls.push(ModuleDecl::Session(sess.clone()));
                self.emit(OpCode::ExecDecl(idx), span);
            }
            ItemKind::ServiceDecl(svc) => {
                let mut methods = Vec::with_capacity(svc.methods.len());
                for m in &svc.methods {
                    let cid = self.compile_fn_decl(m, Some(&svc.name))?;
                    methods.push((m.name.clone(), cid));
                }
                let idx = self.module.decls.len() as u32;
                self.module.decls.push(ModuleDecl::Service {
                    name: svc.name.clone(),
                    methods,
                    routes: svc.routes.clone(),
                });
                self.emit(OpCode::ExecDecl(idx), span);
            }
            ItemKind::ProductDecl(prod) => {
                let mut compiled_sections = Vec::new();
                for (sname, kvs) in &prod.sections {
                    let mut compiled_kvs = Vec::new();
                    for (k, e) in kvs {
                        let cid = self.compile_detached_expr(
                            &format!("product::{}::{sname}::{k}", prod.name),
                            e,
                        )?;
                        compiled_kvs.push((k.clone(), cid));
                    }
                    compiled_sections.push((sname.clone(), compiled_kvs));
                }
                let idx = self.module.decls.len() as u32;
                self.module.decls.push(ModuleDecl::Product {
                    name: prod.name.clone(),
                    sections: compiled_sections,
                });
                self.emit(OpCode::ExecDecl(idx), span);
            }
            ItemKind::TokensDecl(tok) => {
                let mut compiled_groups = Vec::new();
                for (gname, entries) in &tok.groups {
                    let mut compiled_entries = Vec::new();
                    for (ename, eexpr) in entries {
                        let cid = self.compile_style_expr(
                            &format!("tokens::{}::{gname}::{ename}", tok.name),
                            eexpr,
                        )?;
                        compiled_entries.push((ename.clone(), cid));
                    }
                    compiled_groups.push((gname.clone(), compiled_entries));
                }
                let idx = self.module.decls.len() as u32;
                self.module.decls.push(ModuleDecl::Tokens {
                    name: tok.name.clone(),
                    groups: compiled_groups,
                });
                self.emit(OpCode::ExecDecl(idx), span);
            }
            ItemKind::Component(comp) => {
                let comp_idx = self.compile_component_decl(comp, span)?;
                let idx = self.module.decls.len() as u32;
                self.module.decls.push(ModuleDecl::Component {
                    decl: comp.clone(),
                    chunk_id: Some(comp_idx),
                });
                self.emit(OpCode::ExecDecl(idx), span);
            }
            ItemKind::Behavior(beh) => {
                let cid = self.compile_behavior_decl(beh)?;
                let idx = self.module.decls.len() as u32;
                self.module.decls.push(ModuleDecl::Behavior {
                    decl: beh.clone(),
                    chunk_id: Some(cid),
                });
                self.emit(OpCode::ExecDecl(idx), span);
            }
            ItemKind::Mixin(m) => {
                self.compile_mixin_decl(m)?;
            }
            ItemKind::ViewDecl(view) => {
                let vidx = self.compile_view_decl(view)?;
                let idx = self.module.decls.len() as u32;
                self.module.decls.push(ModuleDecl::ViewDecl {
                    decl: view.clone(),
                    chunk_id: Some(vidx),
                });
                self.emit(OpCode::ExecDecl(idx), span);
            }
            ItemKind::CapabilityDecl(cap) => {
                let idx = self.module.decls.len() as u32;
                self.module.decls.push(ModuleDecl::Capability(cap.clone()));
                self.emit(OpCode::ExecDecl(idx), span);
            }
            ItemKind::MigrateDecl(mig) => {
                let b = Block {
                    stmts: mig.steps.clone(),
                    tail: None,
                    span: mig.span,
                };
                let cid = self.compile_block_chunk(&format!("migrate::{}", mig.target), &b)?;
                let idx = self.module.decls.len() as u32;
                self.module.decls.push(ModuleDecl::Migrate {
                    target: mig.target.clone(),
                    step_chunk: cid,
                });
                self.emit(OpCode::ExecDecl(idx), span);
            }
            ItemKind::Test { name, body } => {
                let cid = self.compile_block_chunk(&format!("test::{name}"), body)?;
                self.module.tests.push(CompiledTest {
                    name: name.clone(),
                    is_property: false,
                    chunk_id: cid,
                    span,
                });
            }
            ItemKind::Property { name, body } => {
                let cid = self.compile_block_chunk(&format!("property::{name}"), body)?;
                self.module.tests.push(CompiledTest {
                    name: name.clone(),
                    is_property: true,
                    chunk_id: cid,
                    span,
                });
            }
            ItemKind::Stmt(st) => {
                self.compile_stmt(st, false)?;
            }
        }
        Ok(())
    }

    fn compile_fn_decl(&mut self, f: &FnDecl, self_owner: Option<&str>) -> BsResult<usize> {
        let label = match self_owner {
            Some(o) => format!("{o}::{}", f.name),
            None => f.name.clone(),
        };
        let mut default_chunks = Vec::with_capacity(f.params.len());
        for p in &f.params {
            let dc = if let Some(d) = &p.default {
                Some(self.compile_detached_expr(&format!("{label}::default::{}", p.name), d)?)
            } else {
                None
            };
            default_chunks.push(dc);
        }

        let cid = self.alloc_chunk();
        let mut ctx = FnContext::new(cid, label, false);
        ctx.params = f.params.clone();
        ctx.default_chunks = default_chunks;
        ctx.body_ast = Some(Box::new(f.body.clone()));
        ctx.is_async = f.is_async;
        ctx.uses = f.uses.clone();
        ctx.requires_state = f.requires_state.clone();
        ctx.transitions_to = f.transitions_to.clone();
        for p in &f.params {
            ctx.alloc_local(p.name.clone());
        }
        self.push_ctx(ctx);
        for (i, p) in f.params.iter().enumerate() {
            if let Some(t) = &p.ty {
                let tidx = self.intern_type(t);
                self.emit(OpCode::LoadLocalBorrow(i as u16), f.span);
                self.emit(OpCode::CheckTypeRefinement(tidx), f.span);
                self.emit(OpCode::Pop, f.span);
            }
        }
        self.compile_expr(&f.body)?;
        self.emit(OpCode::Return, f.body.span);
        Ok(self.pop_and_store_chunk())
    }

    fn compile_params_block_chunk(
        &mut self,
        name: &str,
        params: &[Param],
        body: &Block,
    ) -> BsResult<usize> {
        let mut default_chunks = Vec::with_capacity(params.len());
        for p in params {
            let dc = if let Some(d) = &p.default {
                Some(self.compile_detached_expr(&format!("{name}::default::{}", p.name), d)?)
            } else {
                None
            };
            default_chunks.push(dc);
        }
        let cid = self.alloc_chunk();
        let mut ctx = FnContext::new(cid, name.to_string(), false);
        ctx.params = params.to_vec();
        ctx.default_chunks = default_chunks;
        for p in params {
            ctx.alloc_local(p.name.clone());
        }
        self.push_ctx(ctx);
        self.compile_block_value(body, body.span)?;
        self.emit(OpCode::Return, body.span);
        Ok(self.pop_and_store_chunk())
    }

    fn compile_params_expr_chunk(
        &mut self,
        name: &str,
        params: &[Param],
        expr: &Expr,
    ) -> BsResult<usize> {
        let mut default_chunks = Vec::with_capacity(params.len());
        for p in params {
            let dc = if let Some(d) = &p.default {
                Some(self.compile_detached_expr(&format!("{name}::default::{}", p.name), d)?)
            } else {
                None
            };
            default_chunks.push(dc);
        }
        let cid = self.alloc_chunk();
        let mut ctx = FnContext::new(cid, name.to_string(), false);
        ctx.params = params.to_vec();
        ctx.default_chunks = default_chunks;
        ctx.body_ast = Some(Box::new(expr.clone()));
        for p in params {
            ctx.alloc_local(p.name.clone());
        }
        self.push_ctx(ctx);
        self.compile_expr(expr)?;
        self.emit(OpCode::Return, expr.span);
        Ok(self.pop_and_store_chunk())
    }

    fn compile_detached_expr(&mut self, name: &str, expr: &Expr) -> BsResult<usize> {
        let cid = self.alloc_chunk();
        let mut ctx = FnContext::new(cid, name.to_string(), false);
        ctx.body_ast = Some(Box::new(expr.clone()));
        self.push_ctx(ctx);
        self.compile_expr(expr)?;
        self.emit(OpCode::Return, expr.span);
        Ok(self.pop_and_store_chunk())
    }

    fn compile_param_expr(&mut self, name: &str, param_name: &str, expr: &Expr) -> BsResult<usize> {
        let cid = self.alloc_chunk();
        let mut ctx = FnContext::new(cid, name.to_string(), false);
        ctx.params.push(Param {
            name: param_name.to_string(),
            ty: None,
            default: None,
        });
        ctx.default_chunks.push(None);
        ctx.alloc_local(param_name.to_string());
        ctx.body_ast = Some(Box::new(expr.clone()));
        self.push_ctx(ctx);
        self.compile_expr(expr)?;
        self.emit(OpCode::Return, expr.span);
        Ok(self.pop_and_store_chunk())
    }

    fn compile_block_chunk(&mut self, name: &str, block: &Block) -> BsResult<usize> {
        let cid = self.alloc_chunk();
        let ctx = FnContext::new(cid, name.to_string(), false);
        self.push_ctx(ctx);
        self.compile_block_value(block, block.span)?;
        self.emit(OpCode::Return, block.span);
        Ok(self.pop_and_store_chunk())
    }

    fn compile_block_value(&mut self, block: &Block, span: Span) -> BsResult<()> {
        let is_top = self.ctxs.last().map(|c| c.is_top_level).unwrap_or(false);
        let guard_mark = self.ctxs.last().map(|c| c.guards.len()).unwrap_or(0);
        if is_top {
            self.emit(OpCode::EnterEnv, span);
            self.cur().guards.push(GuardMeta::Env);
        } else {
            self.begin_scope();
        }

        let stmt_count = block.stmts.len();
        for (i, st) in block.stmts.iter().enumerate() {
            let is_last = i + 1 == stmt_count && block.tail.is_none();
            self.compile_stmt(st, is_last)?;
        }
        if let Some(tail) = &block.tail {
            self.compile_expr(tail)?;
        } else if stmt_count == 0 {
            self.emit(OpCode::Unit, span);
        }

        let cur_guards = self.ctxs.last().map(|c| c.guards.len()).unwrap_or(0);
        if cur_guards > guard_mark {
            self.emit_guard_unwind_down_to(guard_mark, span);
            self.cur().guards.truncate(guard_mark);
        }
        if !is_top {
            self.end_scope(span);
        }
        Ok(())
    }

    fn compile_stmt(&mut self, stmt: &Stmt, yield_value: bool) -> BsResult<()> {
        let is_top = self.ctxs.last().map(|c| c.is_top_level).unwrap_or(false);
        match stmt {
            Stmt::Let {
                mutable,
                name,
                ty,
                value,
                span,
            } => {
                self.compile_expr(value)?;
                if let Some(t) = ty {
                    let tidx = self.intern_type(t);
                    self.emit(OpCode::CheckTypeRefinement(tidx), *span);
                }
                if is_top {
                    let name_idx = self.intern_name(name);
                    self.emit(
                        OpCode::DefineGlobal {
                            name: name_idx,
                            mutable: *mutable,
                            is_state: false,
                        },
                        *span,
                    );
                } else {
                    let slot = self.cur().alloc_local(name.clone());
                    self.emit(
                        OpCode::InitLocal {
                            slot,
                            mutable: *mutable,
                            is_state: false,
                        },
                        *span,
                    );
                }
                if yield_value {
                    self.emit(OpCode::Unit, *span);
                }
            }
            Stmt::State {
                name, value, span, ..
            } => {
                self.compile_expr(value)?;
                if is_top {
                    let name_idx = self.intern_name(name);
                    self.emit(
                        OpCode::DefineGlobal {
                            name: name_idx,
                            mutable: true,
                            is_state: true,
                        },
                        *span,
                    );
                } else {
                    let slot = self.cur().alloc_local(name.clone());
                    self.emit(
                        OpCode::InitLocal {
                            slot,
                            mutable: true,
                            is_state: true,
                        },
                        *span,
                    );
                }
                if yield_value {
                    self.emit(OpCode::Unit, *span);
                }
            }
            Stmt::Derived {
                name, body, span, ..
            } => {
                let cid = self.compile_detached_expr(&format!("derived::{name}"), body)?;
                let name_idx = self.intern_name(name);
                self.emit(
                    OpCode::DefineDerived {
                        name: name_idx,
                        chunk_id: cid as u32,
                    },
                    *span,
                );
                if yield_value {
                    self.emit(OpCode::Unit, *span);
                }
            }
            Stmt::Effect {
                deps,
                when_cond,
                body,
                span,
            } => {
                let deps_idx = self.module.effect_deps.len() as u32;
                self.module.effect_deps.push(deps.clone());
                let when_chunk = if let Some(w) = when_cond {
                    self.compile_detached_expr("effect::when", w)? as u32
                } else {
                    u32::MAX
                };
                let body_chunk = self.compile_block_chunk("effect::body", body)? as u32;
                self.emit(
                    OpCode::DefineEffect {
                        deps: deps_idx,
                        when_chunk,
                        body_chunk,
                    },
                    *span,
                );
                if yield_value {
                    self.emit(OpCode::Unit, *span);
                }
            }
            Stmt::OnHandler {
                hook,
                args,
                when_cond,
                body,
                span,
            } => {
                let when_chunk = if let Some(w) = when_cond {
                    Some(self.compile_detached_expr("on_hook::when", w)?)
                } else {
                    None
                };
                let body_chunk = self.compile_block_chunk(&format!("on_hook::{hook}"), body)?;
                let idx = self.module.on_hooks.len() as u32;
                self.module.on_hooks.push(OnHookDesc {
                    hook: hook.clone(),
                    args: args.clone(),
                    when_chunk,
                    body_chunk,
                });
                self.emit(OpCode::RegisterOnHook(idx), *span);
                if yield_value {
                    self.emit(OpCode::Unit, *span);
                }
            }
            Stmt::Return(opt, span) => {
                if let Some(e) = opt {
                    self.compile_expr(e)?;
                } else {
                    self.emit(OpCode::Unit, *span);
                }
                self.emit(OpCode::Return, *span);
            }
            Stmt::Break(label, span) => {
                self.compile_break(label.as_deref(), *span)?;
            }
            Stmt::Continue(span) => {
                self.compile_continue(*span)?;
            }
            Stmt::For {
                pattern,
                iter,
                body,
                span,
                ..
            } => {
                self.compile_for_loop(None, pattern, iter, body, *span)?;
                if !yield_value {
                    self.emit(OpCode::Pop, *span);
                }
            }
            Stmt::While {
                pattern,
                cond,
                body,
                span,
            } => {
                if let Some(pat) = pattern {
                    self.compile_while_let_loop(None, pat, cond, body, *span)?;
                } else {
                    self.compile_while_loop(None, cond, body, *span)?;
                }
                if !yield_value {
                    self.emit(OpCode::Pop, *span);
                }
            }
            Stmt::Loop { label, body, span } => {
                self.compile_infinite_loop(label.clone(), body, *span)?;
                if !yield_value {
                    self.emit(OpCode::Pop, *span);
                }
            }
            Stmt::Transaction { body, span } => {
                self.emit(OpCode::BeginTransaction, *span);
                self.cur().guards.push(GuardMeta::Transaction);
                self.compile_block_value(body, body.span)?;
                self.cur().guards.pop();
                self.emit(OpCode::CommitTransaction, *span);
                if !yield_value {
                    self.emit(OpCode::Pop, *span);
                }
            }
            Stmt::Handle {
                cap,
                handler,
                body,
                span,
            } => {
                self.compile_expr(handler)?;
                let cap_idx = self.intern_name(cap);
                self.emit(OpCode::PushHandle(cap_idx), *span);
                self.cur().guards.push(GuardMeta::Handle);
                self.compile_block_value(body, body.span)?;
                self.cur().guards.pop();
                self.emit(OpCode::PopHandle, *span);
                if !yield_value {
                    self.emit(OpCode::Pop, *span);
                }
            }
            Stmt::HandleComponent {
                target,
                withs,
                span,
            } => {
                self.compile_expr(target)?;
                for w in withs {
                    self.compile_expr(w)?;
                }
                self.emit(
                    OpCode::HandleComponent {
                        count: withs.len() as u16,
                    },
                    *span,
                );
                if !yield_value {
                    self.emit(OpCode::Pop, *span);
                }
            }
            Stmt::Attest {
                expr,
                as_label,
                evidence,
                audit,
                span,
            } => {
                self.compile_expr(expr)?;
                if let Some(ev) = evidence {
                    self.compile_expr(ev)?;
                }
                if let Some(au) = audit {
                    self.compile_expr(au)?;
                }
                let idx = self.module.attest_descs.len() as u32;
                self.module.attest_descs.push(AttestDesc {
                    as_label: as_label.clone(),
                    has_evidence: evidence.is_some(),
                    has_audit: audit.is_some(),
                });
                self.emit(OpCode::Attest(idx), *span);
                if !yield_value {
                    self.emit(OpCode::Pop, *span);
                }
            }
            Stmt::ExpectValidationError { body, span } => {
                self.emit(OpCode::EnterExpectValidationError, *span);
                self.compile_block_value(body, body.span)?;
                self.emit(OpCode::Pop, body.span);
                self.emit(OpCode::LeaveExpectValidationError, *span);
                if yield_value {
                    self.emit(OpCode::Unit, *span);
                }
            }
            Stmt::RelDecl(rel) => {
                let idx = self.module.decls.len() as u32;
                let rel_span = rel.span;
                self.module.decls.push(ModuleDecl::Rel((**rel).clone()));
                self.emit(OpCode::ExecDecl(idx), rel_span);
                if yield_value {
                    self.emit(OpCode::Unit, rel_span);
                }
            }
            Stmt::Expr(e) => {
                self.compile_expr(e)?;
                if !yield_value {
                    self.emit(OpCode::Pop, e.span);
                }
            }
        }
        Ok(())
    }

    fn compile_assign(
        &mut self,
        target: &Expr,
        op: AssignOp,
        val: &Expr,
        span: Span,
    ) -> BsResult<()> {
        match op {
            AssignOp::Assign => match &target.kind {
                ExprKind::Ident(name) => {
                    self.compile_expr(val)?;
                    self.emit_store_var(name, span);
                }
                ExprKind::Field { expr, name: field } => {
                    self.compile_expr(expr)?;
                    self.compile_expr(val)?;
                    let fidx = self.intern_name(field);
                    self.emit(OpCode::SetField(fidx), span);
                    self.emit(OpCode::Pop, span);
                }
                ExprKind::Index { expr, index } => {
                    self.compile_expr(expr)?;
                    self.compile_expr(index)?;
                    self.compile_expr(val)?;
                    self.emit(OpCode::SetIndex, span);
                    self.emit(OpCode::Pop, span);
                }
                _ => {
                    return Err(BsError::new("R-102", "invalid assignment target").with_span(span));
                }
            },
            AssignOp::CoalesceAssign => match &target.kind {
                ExprKind::Ident(name) => {
                    self.emit_load_var(name, false, span);
                    let jump_some = self.emit(OpCode::JumpIfSomeUnwrap(0), span);
                    self.compile_expr(val)?;
                    self.emit_store_var(name, span);
                    let jump_end = self.emit(OpCode::Jump(0), span);
                    let some_ip = self.current_ip();
                    self.patch_jump(jump_some, some_ip);
                    self.emit(OpCode::Pop, span);
                    let end_ip = self.current_ip();
                    self.patch_jump(jump_end, end_ip);
                }
                ExprKind::Field { expr, name: field } => {
                    let fidx = self.intern_name(field);
                    self.compile_expr(expr)?;
                    self.emit(OpCode::Dup, span);
                    self.emit(OpCode::GetField(fidx), span);
                    let jump_some = self.emit(OpCode::JumpIfSomeUnwrap(0), span);
                    self.compile_expr(val)?;
                    self.emit(OpCode::SetField(fidx), span);
                    self.emit(OpCode::Pop, span);
                    let jump_end = self.emit(OpCode::Jump(0), span);
                    let some_ip = self.current_ip();
                    self.patch_jump(jump_some, some_ip);
                    self.emit(OpCode::PopN(2), span);
                    let end_ip = self.current_ip();
                    self.patch_jump(jump_end, end_ip);
                }
                ExprKind::Index { expr, index } => {
                    self.compile_expr(expr)?;
                    self.compile_expr(index)?;
                    self.emit(OpCode::Dup2, span);
                    self.emit(OpCode::GetIndex, span);
                    let jump_some = self.emit(OpCode::JumpIfSomeUnwrap(0), span);
                    self.compile_expr(val)?;
                    self.emit(OpCode::SetIndex, span);
                    self.emit(OpCode::Pop, span);
                    let jump_end = self.emit(OpCode::Jump(0), span);
                    let some_ip = self.current_ip();
                    self.patch_jump(jump_some, some_ip);
                    self.emit(OpCode::PopN(3), span);
                    let end_ip = self.current_ip();
                    self.patch_jump(jump_end, end_ip);
                }
                _ => {
                    return Err(BsError::new("R-102", "invalid assignment target").with_span(span));
                }
            },
            AssignOp::AddAssign
            | AssignOp::SubAssign
            | AssignOp::MulAssign
            | AssignOp::DivAssign => {
                let bop = match op {
                    AssignOp::AddAssign => BinOpCode::Add,
                    AssignOp::SubAssign => BinOpCode::Sub,
                    AssignOp::MulAssign => BinOpCode::Mul,
                    AssignOp::DivAssign => BinOpCode::Div,
                    _ => unreachable!(),
                };
                match &target.kind {
                    ExprKind::Ident(name) => {
                        self.emit_load_var(name, false, span);
                        self.compile_expr(val)?;
                        self.emit(OpCode::BinOp(bop), span);
                        self.emit_store_var(name, span);
                    }
                    ExprKind::Field { expr, name: field } => {
                        let fidx = self.intern_name(field);
                        self.compile_expr(expr)?;
                        self.emit(OpCode::Dup, span);
                        self.emit(OpCode::GetField(fidx), span);
                        self.compile_expr(val)?;
                        self.emit(OpCode::BinOp(bop), span);
                        self.emit(OpCode::SetField(fidx), span);
                        self.emit(OpCode::Pop, span);
                    }
                    ExprKind::Index { expr, index } => {
                        self.compile_expr(expr)?;
                        self.compile_expr(index)?;
                        self.emit(OpCode::Dup2, span);
                        self.emit(OpCode::GetIndex, span);
                        self.compile_expr(val)?;
                        self.emit(OpCode::BinOp(bop), span);
                        self.emit(OpCode::SetIndex, span);
                        self.emit(OpCode::Pop, span);
                    }
                    _ => {
                        return Err(
                            BsError::new("R-102", "invalid assignment target").with_span(span)
                        );
                    }
                }
            }
        }
        Ok(())
    }

    fn emit_load_var(&mut self, name: &str, borrow: bool, span: Span) {
        match self.resolve_var(name) {
            ResolvedVar::Local(s) => {
                let op = if borrow {
                    OpCode::LoadLocalBorrow(s)
                } else {
                    OpCode::LoadLocal(s)
                };
                self.emit(op, span);
            }
            ResolvedVar::Upvalue(u) => {
                let op = if borrow {
                    OpCode::LoadUpvalueBorrow(u)
                } else {
                    OpCode::LoadUpvalue(u)
                };
                self.emit(op, span);
            }
            ResolvedVar::Global(g) => {
                let op = if borrow {
                    OpCode::LoadGlobalBorrow(g)
                } else {
                    OpCode::LoadGlobal(g)
                };
                self.emit(op, span);
            }
        }
    }

    fn emit_store_var(&mut self, name: &str, span: Span) {
        match self.resolve_var(name) {
            ResolvedVar::Local(s) => {
                self.emit(OpCode::StoreLocal(s), span);
            }
            ResolvedVar::Upvalue(u) => {
                self.emit(OpCode::StoreUpvalue(u), span);
            }
            ResolvedVar::Global(g) => {
                self.emit(OpCode::StoreGlobal(g), span);
            }
        }
    }

    fn compile_expr(&mut self, expr: &Expr) -> BsResult<()> {
        let span = expr.span;
        match &expr.kind {
            ExprKind::UnitLit => {
                self.emit(OpCode::Unit, span);
            }
            ExprKind::Bool(b) => {
                self.emit(if *b { OpCode::True } else { OpCode::False }, span);
            }
            ExprKind::Int(i, unit) => {
                if let Some(u) = unit {
                    let qidx = self.module.quantities.len() as u32;
                    self.module.quantities.push(QuantityConst {
                        val: *i as f64,
                        unit: u.clone(),
                    });
                    self.emit(OpCode::Quantity(qidx), span);
                } else {
                    let c = self.intern_const(Constant::Int(*i));
                    self.emit(OpCode::Const(c), span);
                }
            }
            ExprKind::Float(f, unit) => {
                if let Some(u) = unit {
                    let qidx = self.module.quantities.len() as u32;
                    self.module.quantities.push(QuantityConst {
                        val: *f,
                        unit: u.clone(),
                    });
                    self.emit(OpCode::Quantity(qidx), span);
                } else {
                    let c = self.intern_const(Constant::Float(*f));
                    self.emit(OpCode::Const(c), span);
                }
            }
            ExprKind::Decimal(s, _) => {
                let dec = Decimal::parse(s).map_err(|msg| {
                    BsError::new("R-101", format!("invalid decimal literal: {msg}")).with_span(span)
                })?;
                let c = self.intern_const(Constant::Decimal(dec));
                self.emit(OpCode::Const(c), span);
            }
            ExprKind::Char(ch) => {
                let c = self.intern_const(Constant::Char(*ch));
                self.emit(OpCode::Const(c), span);
            }
            ExprKind::RawStr(s) => {
                let c = self.intern_const(Constant::Str(s.clone()));
                self.emit(OpCode::Const(c), span);
            }
            ExprKind::Bytes(b) => {
                let c = self.intern_const(Constant::Bytes(b.clone()));
                self.emit(OpCode::Const(c), span);
            }
            ExprKind::Str(parts) => {
                if parts.len() == 1 {
                    if let StrInterpPart::Literal(s) = &parts[0] {
                        let c = self.intern_const(Constant::Str(s.clone()));
                        self.emit(OpCode::Const(c), span);
                        return Ok(());
                    }
                }
                for part in parts {
                    match part {
                        StrInterpPart::Literal(s) => {
                            let c = self.intern_const(Constant::Str(s.clone()));
                            self.emit(OpCode::Const(c), span);
                        }
                        StrInterpPart::Expr(e) => {
                            self.compile_expr(e)?;
                        }
                    }
                }
                self.emit(OpCode::FormatString(parts.len() as u16), span);
            }
            ExprKind::Ident(name) => {
                if name == "None" {
                    self.emit(OpCode::NullOption, span);
                } else {
                    self.emit_load_var(name, false, span);
                }
            }
            ExprKind::TokenRef { group, name } => {
                let gidx = self.intern_name(group);
                let nidx = self.intern_name(name);
                self.emit(
                    OpCode::TokenRef {
                        group: gidx,
                        name: nidx,
                    },
                    span,
                );
            }
            ExprKind::Unary { op, expr } => match op {
                UnaryOp::Borrow | UnaryOp::BorrowMut => {
                    if let ExprKind::Ident(name) = &expr.kind {
                        self.emit_load_var(name, true, expr.span);
                    } else {
                        self.compile_expr(expr)?;
                    }
                    self.emit(OpCode::Borrow, span);
                }
                UnaryOp::Neg => {
                    self.compile_expr(expr)?;
                    self.emit(OpCode::Neg, span);
                }
                UnaryOp::Not => {
                    self.compile_expr(expr)?;
                    self.emit(OpCode::Not, span);
                }
                UnaryOp::Bnot => {
                    self.compile_expr(expr)?;
                    self.emit(OpCode::BitNot, span);
                }
            },
            ExprKind::Binary { op, left, right } => match op {
                BinOp::And => {
                    self.compile_expr(left)?;
                    let j_false = self.emit(OpCode::JumpIfFalsePeek(0), span);
                    self.emit(OpCode::Pop, span);
                    self.compile_expr(right)?;
                    let end = self.current_ip();
                    self.patch_jump(j_false, end);
                }
                BinOp::Or => {
                    self.compile_expr(left)?;
                    let j_true = self.emit(OpCode::JumpIfTruePeek(0), span);
                    self.emit(OpCode::Pop, span);
                    self.compile_expr(right)?;
                    let end = self.current_ip();
                    self.patch_jump(j_true, end);
                }
                BinOp::Coalesce => {
                    self.compile_expr(left)?;
                    let j_null = self.emit(OpCode::JumpIfNullishPop(0), span);
                    let j_end = self.emit(OpCode::Jump(0), span);
                    let null_ip = self.current_ip();
                    self.patch_jump(j_null, null_ip);
                    self.compile_expr(right)?;
                    let end_ip = self.current_ip();
                    self.patch_jump(j_end, end_ip);
                }
                _ => {
                    self.compile_expr(left)?;
                    self.compile_expr(right)?;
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
                        BinOp::And | BinOp::Or | BinOp::Coalesce => unreachable!(),
                    };
                    self.emit(OpCode::BinOp(code), span);
                }
            },
            ExprKind::Assign { op, target, value } => {
                self.compile_assign(target, *op, value, span)?;
                self.emit(OpCode::Unit, span);
            }
            ExprKind::Call { callee, args, .. } => {
                self.compile_expr(callee)?;
                let has_named = args.iter().any(|a| a.name.is_some());
                for a in args {
                    self.compile_expr(&a.value)?;
                }
                if !has_named {
                    self.emit(
                        OpCode::Call {
                            argc: args.len() as u16,
                        },
                        span,
                    );
                } else {
                    let desc_idx = self.module.call_sites.len() as u32;
                    self.module.call_sites.push(CallSiteDesc {
                        method_name: None,
                        arg_names: args.iter().map(|a| a.name.clone()).collect(),
                    });
                    self.emit(OpCode::CallNamed(desc_idx), span);
                }
            }
            ExprKind::MethodCall {
                expr: recv,
                method,
                args,
                ..
            } => {
                if let ExprKind::Ident(name) = &recv.kind {
                    self.emit_load_var(name, true, recv.span);
                } else {
                    self.compile_expr(recv)?;
                }
                let has_named = args.iter().any(|a| a.name.is_some());
                for a in args {
                    self.compile_expr(&a.value)?;
                }
                if !has_named {
                    let midx = self.intern_name(method);
                    self.emit(
                        OpCode::CallMethod {
                            method: midx,
                            argc: args.len() as u16,
                        },
                        span,
                    );
                } else {
                    let desc_idx = self.module.call_sites.len() as u32;
                    self.module.call_sites.push(CallSiteDesc {
                        method_name: Some(method.clone()),
                        arg_names: args.iter().map(|a| a.name.clone()).collect(),
                    });
                    self.emit(OpCode::CallMethodNamed(desc_idx), span);
                }
            }
            ExprKind::Field {
                expr: recv,
                name: field,
            } => {
                if let ExprKind::Ident(name) = &recv.kind {
                    self.emit_load_var(name, true, recv.span);
                } else {
                    self.compile_expr(recv)?;
                }
                let fidx = self.intern_name(field);
                self.emit(OpCode::GetField(fidx), span);
            }
            ExprKind::Index {
                expr: target,
                index,
            } => {
                if let ExprKind::Ident(name) = &target.kind {
                    self.emit_load_var(name, true, target.span);
                } else {
                    self.compile_expr(target)?;
                }
                self.compile_expr(index)?;
                self.emit(OpCode::GetIndex, span);
            }
            ExprKind::Tuple(elems) => {
                for e in elems {
                    self.compile_expr(e)?;
                }
                self.emit(OpCode::MakeTuple(elems.len() as u16), span);
            }
            ExprKind::List(elems) => {
                for e in elems {
                    self.compile_expr(e)?;
                }
                self.emit(OpCode::MakeList(elems.len() as u16), span);
            }
            ExprKind::Map(entries) => {
                for (k, v) in entries {
                    self.compile_expr(k)?;
                    self.compile_expr(v)?;
                }
                self.emit(OpCode::MakeMap(entries.len() as u16), span);
            }
            ExprKind::Range {
                start,
                end,
                inclusive,
            } => {
                self.compile_expr(start)?;
                self.compile_expr(end)?;
                self.emit(
                    OpCode::MakeRange {
                        inclusive: *inclusive,
                    },
                    span,
                );
            }
            ExprKind::StructLit { name, fields } => {
                let mut field_names = Vec::with_capacity(fields.len());
                for (fname, fexpr) in fields {
                    self.compile_expr(fexpr)?;
                    field_names.push(fname.clone());
                }
                let sidx = self.module.struct_lits.len() as u32;
                self.module.struct_lits.push(StructLitDesc {
                    name: name.clone(),
                    field_names,
                });
                self.emit(OpCode::MakeStruct(sidx), span);
            }
            ExprKind::Closure {
                is_async,
                params,
                body,
            } => {
                let mut default_chunks = Vec::with_capacity(params.len());
                for p in params {
                    let dc =
                        if let Some(d) = &p.default {
                            Some(self.compile_detached_expr(
                                &format!("closure::default::{}", p.name),
                                d,
                            )?)
                        } else {
                            None
                        };
                    default_chunks.push(dc);
                }
                let cid = self.alloc_chunk();
                let mut ctx = FnContext::new(cid, "<closure>".into(), false);
                ctx.params = params.clone();
                ctx.default_chunks = default_chunks;
                ctx.body_ast = Some(body.clone());
                ctx.is_async = *is_async;
                for p in params {
                    ctx.alloc_local(p.name.clone());
                }
                self.push_ctx(ctx);
                self.compile_expr(body)?;
                self.emit(OpCode::Return, body.span);
                let finished = self.pop_and_store_chunk();
                self.emit(OpCode::MakeClosure(finished as u32), span);
            }
            ExprKind::Block(block) => {
                self.compile_block_value(block, span)?;
            }
            ExprKind::Ternary {
                cond,
                then_expr,
                else_expr,
            } => {
                self.compile_expr(cond)?;
                let j_else = self.emit(OpCode::JumpIfFalse(0), span);
                self.compile_expr(then_expr)?;
                let j_end = self.emit(OpCode::Jump(0), span);
                let else_ip = self.current_ip();
                self.patch_jump(j_else, else_ip);
                self.compile_expr(else_expr)?;
                let end_ip = self.current_ip();
                self.patch_jump(j_end, end_ip);
            }
            ExprKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                self.compile_expr(cond)?;
                let j_else = self.emit(OpCode::JumpIfFalse(0), span);
                self.compile_expr(then_branch)?;
                let j_end = self.emit(OpCode::Jump(0), span);
                let else_ip = self.current_ip();
                self.patch_jump(j_else, else_ip);
                if let Some(eb) = else_branch {
                    self.compile_expr(eb)?;
                } else {
                    self.emit(OpCode::Unit, span);
                }
                let end_ip = self.current_ip();
                self.patch_jump(j_end, end_ip);
            }
            ExprKind::IfLet {
                pattern,
                expr: scrut,
                then_block,
                else_branch,
            } => {
                let is_top = self.ctxs.last().map(|c| c.is_top_level).unwrap_or(false);
                if is_top {
                    self.emit(OpCode::EnterEnv, span);
                    self.cur().guards.push(GuardMeta::Env);
                } else {
                    self.begin_scope();
                }
                self.compile_expr(scrut)?;
                let mut targets = Vec::new();
                let mut name_map = HashMap::new();
                let compiled_pat = self.compile_pattern(
                    pattern,
                    false,
                    false,
                    is_top,
                    &mut targets,
                    &mut name_map,
                    span,
                )?;
                let site_idx = self.module.match_sites.len() as u32;
                self.module.match_sites.push(MatchSite {
                    pattern: compiled_pat,
                    targets,
                });
                let j_fail = self.emit(
                    OpCode::MatchOrFail {
                        site: site_idx,
                        fail_jump: 0,
                    },
                    span,
                );
                self.compile_block_value(then_block, then_block.span)?;
                if is_top {
                    self.emit(OpCode::LeaveEnv, span);
                } else {
                    self.end_scope(span);
                }
                let j_end = self.emit(OpCode::Jump(0), span);
                let fail_ip = self.current_ip();
                self.patch_jump(j_fail, fail_ip);
                if is_top {
                    self.emit(OpCode::LeaveEnv, span);
                    self.cur().guards.pop();
                }
                if let Some(eb) = else_branch {
                    self.compile_expr(eb)?;
                } else {
                    self.emit(OpCode::Unit, span);
                }
                let end_ip = self.current_ip();
                self.patch_jump(j_end, end_ip);
            }
            ExprKind::Match { expr: scrut, arms } => {
                self.compile_match(scrut, arms, span)?;
            }
            ExprKind::Try(inner) => {
                self.compile_expr(inner)?;
                self.emit(OpCode::TryUnwrap, span);
            }
            ExprKind::Transaction(block) => {
                self.emit(OpCode::BeginTransaction, span);
                self.cur().guards.push(GuardMeta::Transaction);
                self.compile_block_value(block, block.span)?;
                self.cur().guards.pop();
                self.emit(OpCode::CommitTransaction, span);
            }
            ExprKind::Handle { cap, handler, body } => {
                self.compile_expr(handler)?;
                let cap_idx = self.intern_name(cap);
                self.emit(OpCode::PushHandle(cap_idx), span);
                self.cur().guards.push(GuardMeta::Handle);
                self.compile_block_value(body, body.span)?;
                self.cur().guards.pop();
                self.emit(OpCode::PopHandle, span);
            }
            ExprKind::Declassify { tier, expr, why } => {
                self.compile_expr(expr)?;
                let idx = self.module.declassify_descs.len() as u32;
                self.module.declassify_descs.push(DeclassifyDesc {
                    tier: tier.clone(),
                    why: why.clone(),
                });
                self.emit(OpCode::Declassify(idx), span);
            }
            ExprKind::Start(inner) => {
                let cid = match &inner.kind {
                    ExprKind::Block(b) => self.compile_block_chunk("task", b)?,
                    _ => self.compile_detached_expr("task", inner)?,
                };
                self.emit(OpCode::StartTask(cid as u32), span);
            }
            ExprKind::Await(inner) => {
                self.compile_expr(inner)?;
                self.emit(OpCode::AwaitTask, span);
            }
            ExprKind::Query { vars, rel, args } => {
                for a in args {
                    // Query variables (`query(|x| rel(..., x))`) are outputs bound
                    // by the relation, not names in the enclosing scope. Emit an
                    // unbound marker instead of a runtime name lookup.
                    if let ExprKind::Ident(name) = &a.kind {
                        if vars.iter().any(|v| v == name) {
                            self.emit(OpCode::Unit, span);
                            continue;
                        }
                    }
                    self.compile_expr(a)?;
                }
                let qidx = self.module.queries.len() as u32;
                self.module.queries.push(QueryDesc {
                    rel: rel.clone(),
                    vars: vars.clone(),
                });
                self.emit(
                    OpCode::QueryDatalog {
                        desc: qidx,
                        argc: args.len() as u16,
                    },
                    span,
                );
            }
            ExprKind::Grad { func, at } => {
                self.compile_expr(func)?;
                if let Some(pt) = at {
                    self.compile_expr(pt)?;
                }
                self.emit(
                    OpCode::GradExpr {
                        has_at: at.is_some(),
                    },
                    span,
                );
            }
            ExprKind::Panic(msg) => {
                self.compile_expr(msg)?;
                self.emit(OpCode::PanicExpr, span);
            }
        }
        Ok(())
    }

    fn compile_match(&mut self, scrut: &Expr, arms: &[MatchArm], span: Span) -> BsResult<()> {
        let is_top = self.ctxs.last().map(|c| c.is_top_level).unwrap_or(false);
        self.compile_expr(scrut)?;
        let mut end_jumps = Vec::with_capacity(arms.len());

        for arm in arms {
            if is_top {
                self.emit(OpCode::EnterEnv, span);
                self.cur().guards.push(GuardMeta::Env);
            } else {
                self.begin_scope();
            }

            self.emit(OpCode::Dup, span);
            let mut targets = Vec::new();
            let mut name_map = HashMap::new();
            let compiled_pat = self.compile_pattern(
                &arm.pattern,
                false,
                false,
                is_top,
                &mut targets,
                &mut name_map,
                span,
            )?;
            let site_idx = self.module.match_sites.len() as u32;
            self.module.match_sites.push(MatchSite {
                pattern: compiled_pat,
                targets,
            });
            let j_pat_fail = self.emit(
                OpCode::MatchOrFail {
                    site: site_idx,
                    fail_jump: 0,
                },
                span,
            );
            let mut j_guard_fail = None;
            if let Some(guard) = &arm.guard {
                self.compile_expr(guard)?;
                j_guard_fail = Some(self.emit(OpCode::JumpIfFalse(0), span));
            }
            self.emit(OpCode::Pop, span);
            self.compile_expr(&arm.body)?;
            if is_top {
                self.emit(OpCode::LeaveEnv, span);
            } else {
                self.end_scope(span);
            }
            end_jumps.push(self.emit(OpCode::Jump(0), span));

            let fail_ip = self.current_ip();
            self.patch_jump(j_pat_fail, fail_ip);
            if let Some(jg) = j_guard_fail {
                self.patch_jump(jg, fail_ip);
            }
            if is_top {
                self.emit(OpCode::LeaveEnv, span);
                self.cur().guards.pop();
            }
        }

        self.emit(OpCode::Pop, span);
        self.emit(OpCode::NonExhaustiveMatch, span);
        let end_ip = self.current_ip();
        for j in end_jumps {
            self.patch_jump(j, end_ip);
        }
        Ok(())
    }

    fn compile_for_loop(
        &mut self,
        label: Option<String>,
        pat: &Pattern,
        iter: &Expr,
        body: &Block,
        span: Span,
    ) -> BsResult<()> {
        let is_top = self.ctxs.last().map(|c| c.is_top_level).unwrap_or(false);
        self.compile_expr(iter)?;
        self.emit(OpCode::IterInit, span);

        let guard_depth = self.cur().guards.len();
        let local_watermark = self.cur().locals.len();

        let iter_top = self.current_ip();
        let j_done = self.emit(OpCode::IterNext(0), span);

        if is_top {
            self.emit(OpCode::EnterEnv, span);
            self.cur().guards.push(GuardMeta::Env);
        } else {
            self.begin_scope();
        }

        let mut targets = Vec::new();
        let mut name_map = HashMap::new();
        let compiled_pat =
            self.compile_pattern(pat, false, false, is_top, &mut targets, &mut name_map, span)?;
        let site_idx = self.module.match_sites.len() as u32;
        self.module.match_sites.push(MatchSite {
            pattern: compiled_pat,
            targets,
        });
        self.emit(OpCode::Destructure(site_idx), span);

        self.cur().loops.push(LoopContext {
            label,
            continue_ip: iter_top,
            continue_patches: Vec::new(),
            break_patches: Vec::new(),
            guard_depth,
            local_watermark,
            has_iter: true,
        });

        self.compile_block_value(body, body.span)?;
        self.emit(OpCode::Pop, body.span);

        if is_top {
            self.emit(OpCode::LeaveEnv, span);
            self.cur().guards.pop();
        } else {
            self.end_scope(span);
        }
        self.emit(OpCode::Jump(iter_top), span);

        let after_ip = self.current_ip();
        self.patch_jump(j_done, after_ip);
        let lctx = self.cur().loops.pop().unwrap();
        for bp in lctx.break_patches {
            self.patch_jump(bp, after_ip);
        }
        for cp in lctx.continue_patches {
            self.patch_jump(cp, iter_top);
        }
        self.emit(OpCode::Unit, span);
        Ok(())
    }

    fn compile_while_loop(
        &mut self,
        label: Option<String>,
        cond: &Expr,
        body: &Block,
        span: Span,
    ) -> BsResult<()> {
        let guard_depth = self.cur().guards.len();
        let local_watermark = self.cur().locals.len();

        let top_ip = self.current_ip();
        self.compile_expr(cond)?;
        let j_done = self.emit(OpCode::JumpIfFalse(0), span);

        self.cur().loops.push(LoopContext {
            label,
            continue_ip: top_ip,
            continue_patches: Vec::new(),
            break_patches: Vec::new(),
            guard_depth,
            local_watermark,
            has_iter: false,
        });

        self.compile_block_value(body, body.span)?;
        self.emit(OpCode::Pop, body.span);
        self.emit(OpCode::Jump(top_ip), span);

        let after_ip = self.current_ip();
        self.patch_jump(j_done, after_ip);
        let lctx = self.cur().loops.pop().unwrap();
        for bp in lctx.break_patches {
            self.patch_jump(bp, after_ip);
        }
        for cp in lctx.continue_patches {
            self.patch_jump(cp, top_ip);
        }
        self.emit(OpCode::Unit, span);
        Ok(())
    }

    fn compile_while_let_loop(
        &mut self,
        label: Option<String>,
        pat: &Pattern,
        scrut: &Expr,
        body: &Block,
        span: Span,
    ) -> BsResult<()> {
        let is_top = self.ctxs.last().map(|c| c.is_top_level).unwrap_or(false);
        let guard_depth = self.cur().guards.len();
        let local_watermark = self.cur().locals.len();

        let top_ip = self.current_ip();
        if is_top {
            self.emit(OpCode::EnterEnv, span);
            self.cur().guards.push(GuardMeta::Env);
        } else {
            self.begin_scope();
        }
        self.compile_expr(scrut)?;
        let mut targets = Vec::new();
        let mut name_map = HashMap::new();
        let compiled_pat =
            self.compile_pattern(pat, false, false, is_top, &mut targets, &mut name_map, span)?;
        let site_idx = self.module.match_sites.len() as u32;
        self.module.match_sites.push(MatchSite {
            pattern: compiled_pat,
            targets,
        });
        let j_done = self.emit(
            OpCode::MatchOrFail {
                site: site_idx,
                fail_jump: 0,
            },
            span,
        );

        self.cur().loops.push(LoopContext {
            label,
            continue_ip: top_ip,
            continue_patches: Vec::new(),
            break_patches: Vec::new(),
            guard_depth,
            local_watermark,
            has_iter: false,
        });

        self.compile_block_value(body, body.span)?;
        self.emit(OpCode::Pop, body.span);
        if is_top {
            self.emit(OpCode::LeaveEnv, span);
            self.cur().guards.pop();
        } else {
            self.end_scope(span);
        }
        self.emit(OpCode::Jump(top_ip), span);

        let done_ip = self.current_ip();
        self.patch_jump(j_done, done_ip);
        if is_top {
            self.emit(OpCode::LeaveEnv, span);
        }
        let after_ip = self.current_ip();
        let lctx = self.cur().loops.pop().unwrap();
        for bp in lctx.break_patches {
            self.patch_jump(bp, after_ip);
        }
        for cp in lctx.continue_patches {
            self.patch_jump(cp, top_ip);
        }
        self.emit(OpCode::Unit, span);
        Ok(())
    }

    fn compile_infinite_loop(
        &mut self,
        label: Option<String>,
        body: &Block,
        span: Span,
    ) -> BsResult<()> {
        let guard_depth = self.cur().guards.len();
        let local_watermark = self.cur().locals.len();

        let top_ip = self.current_ip();
        self.cur().loops.push(LoopContext {
            label,
            continue_ip: top_ip,
            continue_patches: Vec::new(),
            break_patches: Vec::new(),
            guard_depth,
            local_watermark,
            has_iter: false,
        });

        self.compile_block_value(body, body.span)?;
        self.emit(OpCode::Pop, body.span);
        self.emit(OpCode::Jump(top_ip), span);

        let after_ip = self.current_ip();
        let lctx = self.cur().loops.pop().unwrap();
        for bp in lctx.break_patches {
            self.patch_jump(bp, after_ip);
        }
        for cp in lctx.continue_patches {
            self.patch_jump(cp, top_ip);
        }
        self.emit(OpCode::Unit, span);
        Ok(())
    }

    fn find_loop_idx(&self, label: Option<&str>, span: Span) -> BsResult<usize> {
        let loops = &self.ctxs.last().expect("active FnContext").loops;
        if let Some(lbl) = label {
            loops
                .iter()
                .rposition(|l| l.label.as_deref() == Some(lbl))
                .ok_or_else(|| {
                    BsError::new("R-102", format!("unknown loop label '{lbl}'")).with_span(span)
                })
        } else if let Some(idx) = loops.len().checked_sub(1) {
            Ok(idx)
        } else {
            Err(BsError::new("R-102", "'break'/'continue' outside of loop").with_span(span))
        }
    }

    fn compile_break(&mut self, label: Option<&str>, span: Span) -> BsResult<()> {
        let idx = self.find_loop_idx(label, span)?;
        let lctx = self.cur().loops[idx].clone();
        self.emit_guard_unwind_down_to(lctx.guard_depth, span);
        let close_slots: Vec<u16> = self.cur().locals[lctx.local_watermark..]
            .iter()
            .filter(|l| l.maybe_captured)
            .map(|l| l.slot)
            .collect();
        for slot in close_slots {
            self.emit(OpCode::CloseLocal(slot), span);
        }
        let iter_count = self.cur().loops[idx..]
            .iter()
            .filter(|l| l.has_iter)
            .count();
        for _ in 0..iter_count {
            self.emit(OpCode::IterPop, span);
        }
        let j = self.emit(OpCode::Jump(0), span);
        self.cur().loops[idx].break_patches.push(j);
        Ok(())
    }

    fn compile_continue(&mut self, span: Span) -> BsResult<()> {
        let idx = self.find_loop_idx(None, span)?;
        let lctx = self.cur().loops[idx].clone();
        self.emit_guard_unwind_down_to(lctx.guard_depth, span);
        let close_slots: Vec<u16> = self.cur().locals[lctx.local_watermark..]
            .iter()
            .filter(|l| l.maybe_captured)
            .map(|l| l.slot)
            .collect();
        for slot in close_slots {
            self.emit(OpCode::CloseLocal(slot), span);
        }
        let inner_iters = self.cur().loops[idx + 1..]
            .iter()
            .filter(|l| l.has_iter)
            .count();
        for _ in 0..inner_iters {
            self.emit(OpCode::IterPop, span);
        }
        let j = self.emit(OpCode::Jump(lctx.continue_ip), span);
        self.cur().loops[idx].continue_patches.push(j);
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn compile_pattern(
        &mut self,
        pat: &Pattern,
        mutable: bool,
        is_state: bool,
        is_top: bool,
        targets: &mut Vec<BindTarget>,
        name_map: &mut HashMap<String, u16>,
        span: Span,
    ) -> BsResult<CompiledPat> {
        let _ = span;
        let mut alloc_bind = |name: &str, compiler: &mut Self| -> u16 {
            if let Some(&idx) = name_map.get(name) {
                return idx;
            }
            let target = if is_top {
                BindTarget::Global {
                    name: name.to_string(),
                    mutable,
                    is_state,
                }
            } else {
                let slot = compiler.cur().alloc_local(name.to_string());
                BindTarget::Local {
                    slot,
                    mutable,
                    is_state,
                }
            };
            let idx = targets.len() as u16;
            targets.push(target);
            name_map.insert(name.to_string(), idx);
            idx
        };

        Ok(match pat {
            Pattern::Wildcard => CompiledPat::Wildcard,
            Pattern::Ident(name) => {
                if name == "None" {
                    CompiledPat::Variant {
                        enum_name: None,
                        variant: "None".into(),
                        fields: Vec::new(),
                    }
                } else {
                    let tid = alloc_bind(name, self);
                    CompiledPat::Bind(tid)
                }
            }
            Pattern::Literal(expr) => {
                let cid = self.compile_detached_expr("pat::lit", expr)?;
                CompiledPat::LiteralChunk(cid)
            }
            Pattern::Range {
                start,
                end,
                inclusive,
            } => {
                let sc = self.compile_detached_expr("pat::range_start", start)?;
                let ec = self.compile_detached_expr("pat::range_end", end)?;
                CompiledPat::Range {
                    start_chunk: sc,
                    end_chunk: ec,
                    inclusive: *inclusive,
                }
            }
            Pattern::Tuple(elems) => {
                let mut out = Vec::with_capacity(elems.len());
                for p in elems {
                    out.push(
                        self.compile_pattern(
                            p, mutable, is_state, is_top, targets, name_map, span,
                        )?,
                    );
                }
                CompiledPat::Tuple(out)
            }
            Pattern::List(elems) => {
                let mut out = Vec::with_capacity(elems.len());
                for p in elems {
                    out.push(
                        self.compile_pattern(
                            p, mutable, is_state, is_top, targets, name_map, span,
                        )?,
                    );
                }
                CompiledPat::List(out)
            }
            Pattern::Variant {
                enum_name,
                variant,
                fields,
            } => {
                let mut out = Vec::with_capacity(fields.len());
                for p in fields {
                    out.push(
                        self.compile_pattern(
                            p, mutable, is_state, is_top, targets, name_map, span,
                        )?,
                    );
                }
                CompiledPat::Variant {
                    enum_name: enum_name.clone(),
                    variant: variant.clone(),
                    fields: out,
                }
            }
            Pattern::Struct { name, fields, rest } => {
                let mut out = Vec::with_capacity(fields.len());
                for (fname, fpat) in fields {
                    let cp = self.compile_pattern(
                        fpat, mutable, is_state, is_top, targets, name_map, span,
                    )?;
                    out.push((fname.clone(), cp));
                }
                CompiledPat::Struct {
                    name: name.clone(),
                    fields: out,
                    rest: *rest,
                }
            }
            Pattern::BindAt(name, inner) => {
                let tid = alloc_bind(name, self);
                let cp = self
                    .compile_pattern(inner, mutable, is_state, is_top, targets, name_map, span)?;
                CompiledPat::BindAnd {
                    target: tid,
                    inner: Box::new(cp),
                }
            }
            Pattern::TypeTest { name, ty } => {
                let tid = alloc_bind(name, self);
                CompiledPat::TypeTest {
                    target: tid,
                    ty: ty.clone(),
                }
            }
            Pattern::Alt(alts) => {
                let mut out = Vec::with_capacity(alts.len());
                for p in alts {
                    out.push(
                        self.compile_pattern(
                            p, mutable, is_state, is_top, targets, name_map, span,
                        )?,
                    );
                }
                CompiledPat::Alt(out)
            }
        })
    }

    fn compile_component_decl(&mut self, comp: &ComponentDecl, span: Span) -> BsResult<usize> {
        let mut params = Vec::with_capacity(comp.params.len());
        for p in &comp.params {
            let dc = if let Some(d) = &p.default {
                Some(self.compile_detached_expr(&format!("{}::default::{}", comp.name, p.name), d)?)
            } else {
                None
            };
            params.push((p.name.clone(), dc));
        }

        let init_cid = self.alloc_chunk();
        let ctx = FnContext::new(init_cid, format!("component::{}::init", comp.name), true);
        self.push_ctx(ctx);
        for item in &comp.logic {
            self.compile_item(item)?;
        }
        let view = self.compile_view_nodes(&comp.view, &comp.name)?;
        let styles = self.compile_style_items(&comp.style, &comp.name)?;
        self.emit(OpCode::Unit, span);
        self.emit(OpCode::Return, span);
        let finished_init = self.pop_and_store_chunk();

        let idx = self.module.components.len();
        self.module.components.push(CompiledComponentDesc {
            name: comp.name.clone(),
            params,
            uses: comp.uses.clone(),
            init_chunk: finished_init,
            style_theme: comp.style_theme.clone(),
            styles,
            view,
        });
        Ok(idx)
    }

    fn compile_behavior_decl(&mut self, beh: &BehaviorDecl) -> BsResult<usize> {
        let init_cid = self.alloc_chunk();
        let ctx = FnContext::new(init_cid, format!("behavior::{}::init", beh.name), true);
        self.push_ctx(ctx);
        for item in &beh.logic {
            self.compile_item(item)?;
        }
        self.emit(OpCode::Unit, beh.span);
        self.emit(OpCode::Return, beh.span);
        Ok(self.pop_and_store_chunk())
    }

    fn compile_mixin_decl(&mut self, mixin: &MixinDecl) -> BsResult<usize> {
        let mut params = Vec::with_capacity(mixin.params.len());
        for p in &mixin.params {
            let dc = if let Some(d) = &p.default {
                Some(self.compile_detached_expr(
                    &format!("mixin::{}::default::{}", mixin.name, p.name),
                    d,
                )?)
            } else {
                None
            };
            params.push((p.name.clone(), dc));
        }
        let items = self.compile_style_items(&mixin.items, &format!("mixin::{}", mixin.name))?;
        let idx = self.module.mixins.len();
        self.module.mixins.push(CompiledMixinDesc {
            name: mixin.name.clone(),
            base: mixin.base.clone(),
            params,
            items,
        });
        Ok(idx)
    }

    fn compile_view_decl(&mut self, view: &ViewDef) -> BsResult<usize> {
        let label = view.name.as_deref().unwrap_or("<anon>");
        let mut params = Vec::with_capacity(view.params.len());
        for p in &view.params {
            let dc = if let Some(d) = &p.default {
                Some(self.compile_detached_expr(&format!("view::{label}::default::{}", p.name), d)?)
            } else {
                None
            };
            params.push((p.name.clone(), dc));
        }
        let nodes = self.compile_view_nodes(&view.nodes, &format!("view::{label}"))?;
        let idx = self.module.views.len();
        self.module.views.push(CompiledViewDeclDesc {
            name: view.name.clone(),
            params,
            uses: view.uses.clone(),
            nodes,
        });
        Ok(idx)
    }

    fn compile_view_nodes(
        &mut self,
        nodes: &[ViewNode],
        owner: &str,
    ) -> BsResult<Vec<CompiledViewNodeDesc>> {
        let mut out = Vec::with_capacity(nodes.len());
        for node in nodes {
            out.push(self.compile_view_node(node, owner)?);
        }
        Ok(out)
    }

    fn compile_view_node(
        &mut self,
        node: &ViewNode,
        owner: &str,
    ) -> BsResult<CompiledViewNodeDesc> {
        Ok(match node {
            ViewNode::Element {
                tag,
                classes,
                inline_props,
                text,
                props,
                children,
                uses,
                span: _,
            } => {
                let mut compiled_inline = Vec::with_capacity(inline_props.len());
                for (k, v) in inline_props {
                    let cid = self.compile_style_expr(&format!("{owner}::inline::{k}"), v)?;
                    compiled_inline.push((k.clone(), cid));
                }
                let text_chunk = if let Some(t) = text {
                    Some(self.compile_detached_expr(&format!("{owner}::{tag}::text"), t)?)
                } else {
                    None
                };
                let mut dynamic_props = Vec::new();
                let mut bindings = Vec::new();
                let mut events = Vec::new();
                for prop in props {
                    match &prop.value {
                        ViewPropVal::Expr(e) => {
                            let cid = self.compile_style_expr(
                                &format!("{owner}::{tag}::prop::{}", prop.name),
                                e,
                            )?;
                            dynamic_props.push((prop.name.clone(), cid));
                        }
                        ViewPropVal::Bind(target) => {
                            let getter_chunk = self.compile_detached_expr(
                                &format!("{owner}::{tag}::bind_get::{}", prop.name),
                                target,
                            )?;
                            let setter_chunk = self
                                .compile_bind_setter(
                                    &format!("{owner}::{tag}::bind_set::{}", prop.name),
                                    target,
                                )
                                .ok();
                            bindings.push(CompiledViewBindDesc {
                                prop_name: prop.name.clone(),
                                getter_chunk,
                                setter_chunk,
                            });
                        }
                        ViewPropVal::Event {
                            hook,
                            modifiers,
                            handler,
                        } => {
                            let handler_chunk = self.compile_detached_expr(
                                &format!("{owner}::{tag}::on_{hook}"),
                                handler,
                            )?;
                            events.push(CompiledViewEventDesc {
                                hook: hook.clone(),
                                modifiers: modifiers.clone(),
                                handler_chunk,
                            });
                        }
                    }
                }
                let mut compiled_uses = Vec::with_capacity(uses.len());
                for (uname, uargs) in uses {
                    let cargs =
                        self.compile_style_args(&format!("{owner}::{tag}::use::{uname}"), uargs)?;
                    compiled_uses.push((uname.clone(), cargs));
                }
                let compiled_children = self.compile_view_nodes(children, owner)?;
                CompiledViewNodeDesc::Element {
                    tag: tag.clone(),
                    classes: classes.clone(),
                    inline_props: compiled_inline,
                    text_chunk,
                    dynamic_props,
                    bindings,
                    events,
                    children: compiled_children,
                    uses: compiled_uses,
                }
            }
            ViewNode::For {
                pattern,
                iter,
                key,
                body,
                span,
            } => {
                let iter_chunk =
                    self.compile_detached_expr(&format!("{owner}::for::iter"), iter)?;
                let mut targets = Vec::new();
                let mut name_map = HashMap::new();
                let compiled_pat = self.compile_pattern(
                    pattern,
                    false,
                    false,
                    true,
                    &mut targets,
                    &mut name_map,
                    *span,
                )?;
                let match_site = self.module.match_sites.len();
                self.module.match_sites.push(MatchSite {
                    pattern: compiled_pat,
                    targets,
                });
                let key_chunk = if let Some(k) = key {
                    Some(self.compile_detached_expr(&format!("{owner}::for::key"), k)?)
                } else {
                    None
                };
                let body = self.compile_view_nodes(body, owner)?;
                CompiledViewNodeDesc::For {
                    match_site,
                    iter_chunk,
                    key_chunk,
                    body,
                }
            }
            ViewNode::If {
                cond,
                then_nodes,
                else_nodes,
                ..
            } => {
                let cond_chunk = self.compile_detached_expr(&format!("{owner}::if::cond"), cond)?;
                let then_nodes = self.compile_view_nodes(then_nodes, owner)?;
                let else_nodes = self.compile_view_nodes(else_nodes, owner)?;
                CompiledViewNodeDesc::If {
                    cond_chunk,
                    then_nodes,
                    else_nodes,
                }
            }
            ViewNode::Match { expr, arms, span } => {
                let expr_chunk =
                    self.compile_detached_expr(&format!("{owner}::match::scrut"), expr)?;
                let mut compiled_arms = Vec::with_capacity(arms.len());
                for (opt_pat, nodes) in arms {
                    let site = if let Some(pat) = opt_pat {
                        let mut targets = Vec::new();
                        let mut name_map = HashMap::new();
                        let cp = self.compile_pattern(
                            pat,
                            false,
                            false,
                            true,
                            &mut targets,
                            &mut name_map,
                            *span,
                        )?;
                        let idx = self.module.match_sites.len();
                        self.module.match_sites.push(MatchSite {
                            pattern: cp,
                            targets,
                        });
                        Some(idx)
                    } else {
                        None
                    };
                    let compiled_nodes = self.compile_view_nodes(nodes, owner)?;
                    compiled_arms.push((site, compiled_nodes));
                }
                CompiledViewNodeDesc::Match {
                    expr_chunk,
                    arms: compiled_arms,
                }
            }
            ViewNode::Use {
                name,
                args,
                children,
                ..
            } => {
                let cargs = self.compile_style_args(&format!("{owner}::use::{name}"), args)?;
                let children = self.compile_view_nodes(children, owner)?;
                CompiledViewNodeDesc::Use {
                    name: name.clone(),
                    args: cargs,
                    children,
                }
            }
            ViewNode::Text { expr, .. } => {
                let expr_chunk = self.compile_detached_expr(&format!("{owner}::text"), expr)?;
                CompiledViewNodeDesc::Text { expr_chunk }
            }
            ViewNode::Let {
                mutable,
                name,
                value,
                ..
            } => {
                let value_chunk =
                    self.compile_detached_expr(&format!("{owner}::let::{name}"), value)?;
                CompiledViewNodeDesc::Let {
                    mutable: *mutable,
                    name: name.clone(),
                    value_chunk,
                }
            }
            ViewNode::Slot { name, fallback, .. } => {
                let fallback = self.compile_view_nodes(fallback, owner)?;
                CompiledViewNodeDesc::Slot {
                    name: name.clone(),
                    fallback,
                }
            }
        })
    }

    fn compile_style_items(
        &mut self,
        items: &[StyleItem],
        owner: &str,
    ) -> BsResult<Vec<CompiledStyleItemDesc>> {
        let mut out = Vec::with_capacity(items.len());
        for item in items {
            out.push(self.compile_style_item(item, owner)?);
        }
        Ok(out)
    }

    fn compile_style_item(
        &mut self,
        item: &StyleItem,
        owner: &str,
    ) -> BsResult<CompiledStyleItemDesc> {
        Ok(match item {
            StyleItem::Prop { name, value } => {
                let value_chunk =
                    self.compile_style_expr(&format!("{owner}::prop::{name}"), value)?;
                CompiledStyleItemDesc::Prop {
                    name: name.clone(),
                    value_chunk,
                }
            }
            StyleItem::When { cond, props } => {
                let mut cprops = Vec::with_capacity(props.len());
                for (k, v) in props {
                    let cid = self.compile_style_expr(&format!("{owner}::when::{cond}::{k}"), v)?;
                    cprops.push((k.clone(), cid));
                }
                CompiledStyleItemDesc::When {
                    cond: cond.clone(),
                    props: cprops,
                }
            }
            StyleItem::Rule {
                selector,
                props,
                whens,
                uses,
            } => {
                let mut cprops = Vec::with_capacity(props.len());
                for (k, v) in props {
                    let cid = self.compile_style_expr(&format!("{owner}::{selector}::{k}"), v)?;
                    cprops.push((k.clone(), cid));
                }
                let mut cwhens = Vec::with_capacity(whens.len());
                for (cond, wprops) in whens {
                    let mut wp = Vec::with_capacity(wprops.len());
                    for (k, v) in wprops {
                        let cid = self
                            .compile_style_expr(&format!("{owner}::{selector}::{cond}::{k}"), v)?;
                        wp.push((k.clone(), cid));
                    }
                    cwhens.push((cond.clone(), wp));
                }
                let mut cuses = Vec::with_capacity(uses.len());
                for (uname, uargs) in uses {
                    let ca = self
                        .compile_style_args(&format!("{owner}::{selector}::use::{uname}"), uargs)?;
                    cuses.push((uname.clone(), ca));
                }
                CompiledStyleItemDesc::Rule(CompiledStyleRuleDesc {
                    selector: selector.clone(),
                    props: cprops,
                    whens: cwhens,
                    uses: cuses,
                })
            }
            StyleItem::Env { conds, rules } => {
                let compiled = self.compile_style_items(rules, owner)?;
                CompiledStyleItemDesc::Env {
                    conds: conds.clone(),
                    rules: compiled,
                }
            }
            StyleItem::Use { name, args } => {
                let ca = self.compile_style_args(&format!("{owner}::use::{name}"), args)?;
                CompiledStyleItemDesc::Use {
                    name: name.clone(),
                    args: ca,
                }
            }
        })
    }

    fn compile_style_args(
        &mut self,
        owner: &str,
        args: &[Arg],
    ) -> BsResult<Vec<(Option<String>, usize)>> {
        let mut out = Vec::with_capacity(args.len());
        for (i, a) in args.iter().enumerate() {
            let cid = self.compile_style_expr(&format!("{owner}::arg{i}"), &a.value)?;
            out.push((a.name.clone(), cid));
        }
        Ok(out)
    }

    fn compile_style_expr(&mut self, name: &str, expr: &Expr) -> BsResult<usize> {
        let normalized = normalize_style_expr(expr);
        self.compile_detached_expr(name, &normalized)
    }

    fn compile_bind_setter(&mut self, name: &str, target: &Expr) -> BsResult<usize> {
        let cid = self.alloc_chunk();
        let mut ctx = FnContext::new(cid, name.to_string(), false);
        ctx.params.push(Param {
            name: "__val".into(),
            ty: None,
            default: None,
        });
        ctx.default_chunks.push(None);
        let slot = ctx.alloc_local("__val".into());
        self.push_ctx(ctx);
        match &target.kind {
            ExprKind::Ident(var) => {
                self.emit(OpCode::LoadLocal(slot), target.span);
                self.emit_store_var(var, target.span);
            }
            ExprKind::Field {
                expr: base,
                name: f,
            } => {
                self.compile_expr(base)?;
                self.emit(OpCode::LoadLocal(slot), target.span);
                let fidx = self.intern_name(f);
                self.emit(OpCode::SetField(fidx), target.span);
            }
            _ => {
                self.emit(OpCode::Unit, target.span);
            }
        }
        self.emit(OpCode::Unit, target.span);
        self.emit(OpCode::Return, target.span);
        Ok(self.pop_and_store_chunk())
    }
}

fn is_style_keyword(s: &str) -> bool {
    matches!(
        s,
        "vertical"
            | "horizontal"
            | "row"
            | "column"
            | "stack"
            | "grid"
            | "overlay"
            | "pin"
            | "center"
            | "start"
            | "end"
            | "stretch"
            | "between"
            | "around"
            | "evenly"
            | "wrap"
            | "nowrap"
            | "none"
            | "auto"
            | "fill"
            | "full"
            | "hidden"
            | "visible"
            | "scroll"
            | "solid"
            | "dashed"
            | "dotted"
            | "bold"
            | "semibold"
            | "medium"
            | "normal"
            | "pointer"
            | "transparent"
            | "relative"
            | "absolute"
            | "fixed"
            | "left"
            | "right"
            | "top"
            | "bottom"
            | "dark"
            | "light"
    )
}

fn normalize_style_expr(expr: &Expr) -> Expr {
    match &expr.kind {
        ExprKind::Ident(s) if is_style_keyword(s) => Expr::new(
            ExprKind::Str(vec![StrInterpPart::Literal(s.clone())]),
            expr.span,
        ),
        ExprKind::Call { callee, args, .. } => {
            if let ExprKind::Ident(fn_name) = &callee.kind {
                if matches!(
                    fn_name.as_str(),
                    "stack"
                        | "row"
                        | "column"
                        | "grid"
                        | "overlay"
                        | "pin"
                        | "flex"
                        | "rgb"
                        | "rgba"
                        | "hsl"
                        | "hsla"
                        | "oklch"
                        | "oklab"
                        | "srgb"
                        | "p3"
                        | "linear-gradient"
                        | "calc"
                ) {
                    let mut parts = Vec::new();
                    parts.push(StrInterpPart::Literal(format!("{fn_name}(")));
                    for (idx, a) in args.iter().enumerate() {
                        if idx > 0 {
                            parts.push(StrInterpPart::Literal(", ".to_string()));
                        }
                        if let Some(k) = &a.name {
                            parts.push(StrInterpPart::Literal(format!("{k}: ")));
                        }
                        parts.push(StrInterpPart::Expr(normalize_style_expr(&a.value)));
                    }
                    parts.push(StrInterpPart::Literal(")".to_string()));
                    return Expr::new(ExprKind::Str(parts), expr.span);
                }
            }
            expr.clone()
        }
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => Expr::new(
            ExprKind::If {
                cond: cond.clone(),
                then_branch: Box::new(normalize_style_expr(then_branch)),
                else_branch: else_branch
                    .as_ref()
                    .map(|e| Box::new(normalize_style_expr(e))),
            },
            expr.span,
        ),
        _ => expr.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bs_syntax::parser::Parser;

    #[test]
    fn compiles_functions_closures_and_loops_to_bytecode() {
        let src = r#"fn make_adder(base: Int) -> fn(Int) -> Int:
    let k = base + 1
    |x| x + k

fn main():
    let f = make_adder(10)
    let mut acc = 0
    for i in 0..4:
        acc += f(i)
    acc
"#;
        let prog = Parser::parse_source(src).expect("parse program");
        let bc = BytecodeCompiler::compile_program(&prog).expect("compile bytecode");
        assert!(bc.chunks.len() >= 3);
        let dis = bc.disassemble();
        assert!(dis.contains("MakeClosure"));
        assert!(dis.contains("IterInit"));
        assert!(dis.contains("LoadUpvalue"));
    }

    #[test]
    fn compiles_transaction_and_match() {
        let src = r#"fn demo(v: Option<Int>) -> Int:
    transaction:
        match v:
            case Some(x): x
            default: 0
"#;
        let prog = Parser::parse_source(src).expect("parse");
        let bc = BytecodeCompiler::compile_program(&prog).expect("compile");
        let dis = bc.disassemble();
        assert!(dis.contains("BeginTransaction"));
        assert!(dis.contains("MatchOrFail"));
        assert!(dis.contains("CommitTransaction"));
    }

    #[test]
    fn compiles_reactive_store_handle_and_async() {
        let src = r#"state count = 0
derived doubled = count * 2
store items = []

fn worker(n: Int) -> Int:
    let t = start(n + 1)
    await t
"#;
        let prog = Parser::parse_source(src).expect("parse");
        let bc = BytecodeCompiler::compile_program(&prog).expect("compile");
        let dis = bc.disassemble();
        assert!(dis.contains("DefineGlobal"));
        assert!(dis.contains("DefineDerived"));
        assert!(dis.contains("InitStore"));
        assert!(dis.contains("StartTask"));
        assert!(dis.contains("AwaitTask"));
    }
}
