//! Portable executable unit format for BetterScript (`.bsc`).
//!
//! A BetterScript executable unit is a self-describing, position-independent
//! binary blob with a magic header, version, section table, and typed sections.
//! Sections are addressable by relative offsets so the unit can be mmap'd and
//! executed without relocation. This is the "tiny, portable executable code
//! unit" that replaces HTML/CSS/JS bundles — a single `.bsc` file encodes
//! structure (components), style, and behavior together.
//!
//! Sections:
//!   Header      — unit name, entry point, source hash, capability grants
//!   Strings     — interned string table
//!   Constants   — typed constant values (unit, bool, int, float, decimal, str, bytes, quantity)
//!   Types       — type descriptors (reserved for future typed sections)
//!   Functions   — compiled function bodies (opcode streams) with metadata
//!   Reactive    — state / derived / effect declarations
//!   Capabilities — object-capability grants (name, scope, quota, delegate)
//!   UiTree      — unified UI tree (Element / Text / For / If / Component)
//!   Relocations — fix-up entries (reserved)
//!   Debug       — source map / debug info (reserved)
//!
//! All integers are little-endian. String/section lengths use unsigned LEB128.

use bs_diagnostics::{BsError, BsResult};
use bs_syntax::ast::{ImportDecl, Param, RelDef, TypeExpr};
use bs_util::hash::sha256_hex;
use std::collections::BTreeMap;

use crate::bytecode::{
    AttestDesc, CallSiteDesc, CompiledComponentDesc, CompiledMixinDesc, CompiledTest,
    CompiledViewDeclDesc, DeclassifyDesc, MatchSite, OnHookDesc, QuantityConst, QueryDesc,
    StructLitDesc, UpvalueDesc,
};
use crate::codec::{
    decode_component, decode_desc_tables, decode_import_decl, decode_mixin, decode_param,
    decode_partition_plan, decode_rel_def, decode_type_expr, decode_view_decl, encode_component,
    encode_desc_tables, encode_import_decl, encode_mixin, encode_param, encode_partition_plan,
    encode_rel_def, encode_type_expr, encode_view_decl, BinReader, BinWriter,
};
use crate::domain_ir::PartitionPlan;

/// Magic bytes identifying a BetterScript portable executable unit.
pub const MAGIC: &[u8; 4] = b"BSC1";
/// Current bytecode format version (v4 adds complete descriptor/UI/component Bundle section).
pub const VERSION: u32 = 4;

/// Section kinds in a BetterScript executable unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u32)]
pub enum SectionKind {
    Header = 1,
    Strings = 2,
    Constants = 3,
    Types = 4,
    Functions = 5,
    Reactive = 6,
    Capabilities = 7,
    UiTree = 8,
    Relocations = 9,
    Debug = 10,
    Bundle = 11,
}

impl SectionKind {
    pub fn from_u32(v: u32) -> Option<Self> {
        match v {
            1 => Some(SectionKind::Header),
            2 => Some(SectionKind::Strings),
            3 => Some(SectionKind::Constants),
            4 => Some(SectionKind::Types),
            5 => Some(SectionKind::Functions),
            6 => Some(SectionKind::Reactive),
            7 => Some(SectionKind::Capabilities),
            8 => Some(SectionKind::UiTree),
            9 => Some(SectionKind::Relocations),
            10 => Some(SectionKind::Debug),
            11 => Some(SectionKind::Bundle),
            _ => None,
        }
    }
}

/// A typed constant value stored in the Constants section.
#[derive(Debug, Clone, PartialEq)]
pub enum Constant {
    Unit,
    Bool(bool),
    Int(i64),
    Float(f64),
    Decimal { mantissa: i128, scale: u32 },
    Char(char),
    Str(u32),                         // index into Strings section
    Bytes(u32),                       // index into Strings section (raw bytes as UTF-8/latin-1)
    Quantity { val: f64, unit: u32 }, // index into Strings section (unit name)
}

impl Eq for Constant {}

impl std::cmp::Ord for Constant {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        match (self, other) {
            (Constant::Unit, Constant::Unit) => Ordering::Equal,
            (Constant::Unit, _) => Ordering::Less,
            (_, Constant::Unit) => Ordering::Greater,
            (Constant::Bool(a), Constant::Bool(b)) => a.cmp(b),
            (Constant::Bool(_), _) => Ordering::Less,
            (_, Constant::Bool(_)) => Ordering::Greater,
            (Constant::Int(a), Constant::Int(b)) => a.cmp(b),
            (Constant::Int(_), _) => Ordering::Less,
            (_, Constant::Int(_)) => Ordering::Greater,
            (Constant::Float(a), Constant::Float(b)) => a.to_bits().cmp(&b.to_bits()),
            (Constant::Float(_), _) => Ordering::Less,
            (_, Constant::Float(_)) => Ordering::Greater,
            (
                Constant::Decimal {
                    mantissa: a,
                    scale: sa,
                },
                Constant::Decimal {
                    mantissa: b,
                    scale: sb,
                },
            ) => a.cmp(b).then_with(|| sa.cmp(sb)),
            (Constant::Decimal { .. }, _) => Ordering::Less,
            (_, Constant::Decimal { .. }) => Ordering::Greater,
            (Constant::Char(a), Constant::Char(b)) => a.cmp(b),
            (Constant::Char(_), _) => Ordering::Less,
            (_, Constant::Char(_)) => Ordering::Greater,
            (Constant::Str(a), Constant::Str(b)) => a.cmp(b),
            (Constant::Str(_), _) => Ordering::Less,
            (_, Constant::Str(_)) => Ordering::Greater,
            (Constant::Bytes(a), Constant::Bytes(b)) => a.cmp(b),
            (Constant::Bytes(_), _) => Ordering::Less,
            (_, Constant::Bytes(_)) => Ordering::Greater,
            (Constant::Quantity { val: a, unit: ua }, Constant::Quantity { val: b, unit: ub }) => {
                a.to_bits().cmp(&b.to_bits()).then_with(|| ua.cmp(ub))
            }
        }
    }
}

impl std::cmp::PartialOrd for Constant {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// Metadata for a function in the Functions section.
#[derive(Debug, Clone)]
pub struct FunctionMeta {
    pub name: u32, // index into Strings
    pub param_count: u32,
    pub local_count: u32,
    pub code_offset: u32, // offset into the function's code blob (reserved)
    pub code_len: u32,
    pub uses_capabilities: Vec<u32>, // indices into Strings
    pub is_entry: bool,
}

/// A compiled function body (opcode stream).
#[derive(Debug, Clone)]
pub struct Function {
    pub meta: FunctionMeta,
    pub code: Vec<u8>,
}

/// Reactive declaration metadata.
#[derive(Debug, Clone)]
pub enum ReactiveDecl {
    State {
        name: u32,
        ty: u32,
        init_expr_offset: u32,
        mutable: bool,
    },
    Derived {
        name: u32,
        ty: u32,
        body_offset: u32,
        deps: Vec<u32>,
    },
    Effect {
        deps: Vec<u32>,
        body_offset: u32,
        when_offset: Option<u32>,
    },
}

/// Capability grant entry.
#[derive(Debug, Clone)]
pub struct CapabilityGrant {
    pub name: u32,          // index into Strings
    pub scope: Option<u32>, // index into Strings
    pub quota_bytes: Option<f64>,
    pub delegate: bool,
}

/// UI node in the UiTree section — the unified replacement for HTML elements + CSS rules.
#[derive(Debug, Clone)]
pub enum UiNode {
    Element {
        tag: u32,               // index into Strings
        id: Option<u32>,        // index into Strings
        classes: Vec<u32>,      // indices into Strings
        props: Vec<(u32, u32)>, // (name idx, const-or-str idx)
        style: Vec<(u32, u32)>, // (name idx, const-or-str idx)
        children: Vec<UiNode>,
        event_handlers: Vec<(u32, u32)>, // (event name idx, function idx)
    },
    Text {
        content: u32,
    }, // index into Strings
    For {
        iter: u32,
        key: u32,
        body: Vec<UiNode>,
    },
    If {
        cond: u32,
        then: Vec<UiNode>,
        r#else: Vec<UiNode>,
    },
    Component {
        name: u32,
        props: Vec<(u32, u32)>,
        children: Vec<UiNode>,
    },
}

/// Per-function extended metadata stored in the `.bsc` v4 bundle.
#[derive(Debug, Clone, Default)]
pub struct CompiledFnExtra {
    pub upvalues: Vec<UpvalueDesc>,
    pub params: Vec<Param>,
    pub default_fns: Vec<Option<usize>>,
    pub is_async: bool,
    pub requires_state: Option<String>,
    pub transitions_to: Option<String>,
}

/// Compiled `store` declaration metadata stored in `.bsc` v4.
#[derive(Debug, Clone)]
pub struct CompiledStoreDesc {
    pub name: String,
    pub key_field: String,
    pub max_history: usize,
    pub invariant_fn: Option<usize>,
    pub cascade: Option<(String, String)>,
}

/// Compiled module-level declaration inside `.bsc` v4 (zero source AST dependency where lowered).
#[derive(Debug, Clone)]
pub enum CompiledDecl {
    Import(ImportDecl),
    UnitDecl {
        name: String,
        expr: String,
    },
    Struct {
        name: String,
        fields: Vec<(String, Option<usize>)>,
        is_linear: bool,
        invariant_fns: Vec<usize>,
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
        body_fn: usize,
        cost_bound_fn: Option<usize>,
    },
    Impl {
        target: String,
        trait_name: Option<String>,
        methods: Vec<(String, usize)>,
    },
    Rel(Box<RelDef>),
    Catalogue {
        name: String,
        locales: Vec<String>,
        messages: Vec<(String, Vec<(String, usize)>)>,
    },
    Session {
        name: String,
    },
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
        name: String,
        component_idx: Option<usize>,
    },
    Behavior {
        name: String,
        init_fn: Option<usize>,
    },
    ViewDecl {
        view_idx: Option<usize>,
    },
    Capability {
        name: String,
        scope: Option<String>,
    },
    Migrate {
        target: String,
        step_fn: usize,
    },
    RefinementAlias {
        name: String,
        ty: TypeExpr,
        pred_fn: Option<usize>,
    },
}

/// Complete v4 descriptor tables, compiled reactive UI templates, style rules,
/// mixins, tokens, Datalog rules, and module declarations carried in `.bsc`.
#[derive(Debug, Clone, Default)]
pub struct UnitBundle {
    pub bytes_pool: Vec<Vec<u8>>,
    pub quantities: Vec<QuantityConst>,
    pub types: Vec<TypeExpr>,
    pub effect_deps: Vec<Vec<String>>,
    pub struct_lits: Vec<StructLitDesc>,
    pub call_sites: Vec<CallSiteDesc>,
    pub match_sites: Vec<MatchSite>,
    pub stores: Vec<CompiledStoreDesc>,
    pub attest_descs: Vec<AttestDesc>,
    pub declassify_descs: Vec<DeclassifyDesc>,
    pub queries: Vec<QueryDesc>,
    pub on_hooks: Vec<OnHookDesc>,
    pub decls: Vec<CompiledDecl>,
    pub tests: Vec<CompiledTest>,
    pub fn_extras: Vec<CompiledFnExtra>,
    pub components: Vec<CompiledComponentDesc>,
    pub mixins: Vec<CompiledMixinDesc>,
    pub views: Vec<CompiledViewDeclDesc>,
    pub partition: PartitionPlan,
}

impl UnitBundle {
    pub fn is_empty(&self) -> bool {
        self.bytes_pool.is_empty()
            && self.quantities.is_empty()
            && self.types.is_empty()
            && self.effect_deps.is_empty()
            && self.struct_lits.is_empty()
            && self.call_sites.is_empty()
            && self.match_sites.is_empty()
            && self.stores.is_empty()
            && self.attest_descs.is_empty()
            && self.declassify_descs.is_empty()
            && self.queries.is_empty()
            && self.on_hooks.is_empty()
            && self.decls.is_empty()
            && self.tests.is_empty()
            && self.fn_extras.is_empty()
            && self.components.is_empty()
            && self.mixins.is_empty()
            && self.views.is_empty()
            && self.partition.assignments.is_empty()
            && self.partition.component_profiles.is_empty()
            && self.partition.services.is_empty()
    }
}

/// Header metadata for the executable unit.
#[derive(Debug, Clone, Default)]
pub struct UnitHeader {
    pub name: Option<u32>,
    pub entry_point: Option<u32>,
    pub source_hash: Option<[u8; 32]>,
    pub capability_grants: Vec<CapabilityGrant>,
}

/// A complete BetterScript executable unit, ready to be serialized to `.bsc`.
#[derive(Debug, Clone, Default)]
pub struct ExecutableUnit {
    pub header: UnitHeader,
    pub strings: Vec<String>,
    pub constants: Vec<Constant>,
    pub types: Vec<u8>,
    pub functions: Vec<Function>,
    pub reactive: Vec<ReactiveDecl>,
    pub capabilities: Vec<CapabilityGrant>,
    pub ui_tree: Vec<UiNode>,
    pub debug: Vec<u8>,
    pub bundle: UnitBundle,
}

/// Error type for bytecode operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BytecodeError {
    InvalidMagic,
    UnsupportedVersion(u32),
    Truncated,
    UnknownSection(u32),
    SectionOutOfBounds,
    InvalidInstruction(u8),
    StackUnderflow,
    TypeMismatch,
    MissingSection(SectionKind),
    Io(String),
}

impl std::fmt::Display for BytecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BytecodeError::InvalidMagic => write!(f, "invalid BetterScript bytecode magic"),
            BytecodeError::UnsupportedVersion(v) => write!(f, "unsupported bytecode version {v}"),
            BytecodeError::Truncated => write!(f, "truncated bytecode unit"),
            BytecodeError::UnknownSection(t) => write!(f, "unknown section type {t}"),
            BytecodeError::SectionOutOfBounds => write!(f, "section offset out of bounds"),
            BytecodeError::InvalidInstruction(op) => {
                write!(f, "invalid instruction opcode 0x{op:02x}")
            }
            BytecodeError::StackUnderflow => write!(f, "VM stack underflow"),
            BytecodeError::TypeMismatch => write!(f, "bytecode type mismatch"),
            BytecodeError::MissingSection(s) => write!(f, "missing required section {:?}", s),
            BytecodeError::Io(s) => write!(f, "I/O error: {s}"),
        }
    }
}

impl std::error::Error for BytecodeError {}

impl From<std::io::Error> for BytecodeError {
    fn from(e: std::io::Error) -> Self {
        BytecodeError::Io(e.to_string())
    }
}

/// Opcodes for the BetterScript portable virtual machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Opcode {
    Nop = 0x00,
    Pop = 0x01,
    Dup = 0x02,
    Dup2 = 0x03,
    ConstUnit = 0x04,
    ConstBool = 0x05,
    ConstInt = 0x06,
    ConstFloat = 0x07,
    ConstDecimal = 0x08,
    ConstChar = 0x09,
    ConstStr = 0x0A,
    ConstBytes = 0x0B,
    ConstQuantity = 0x0C,
    PopN = 0x0D,
    NullOption = 0x0E,
    ConstIdx = 0x0F,
    // Variables & scopes
    LoadLocal = 0x10,
    StoreLocal = 0x11,
    LoadGlobal = 0x12,
    StoreGlobal = 0x13,
    DefineGlobal = 0x14,
    DefineGlobalEx = 0x15,
    LoadLocalBorrow = 0x16,
    InitLocal = 0x17,
    CloseLocal = 0x18,
    LoadUpvalue = 0x19,
    LoadUpvalueBorrow = 0x1A,
    StoreUpvalue = 0x1B,
    LoadGlobalBorrow = 0x1C,
    EnterEnv = 0x1D,
    LeaveEnv = 0x1E,
    TokenRef = 0x1F,
    // Aggregates & fields
    MakeList = 0x20,
    MakeMap = 0x21,
    MakeStruct = 0x22,
    GetField = 0x23,
    SetField = 0x24,
    GetIndex = 0x25,
    SetIndex = 0x26,
    MakeTuple = 0x27,
    MakeRange = 0x28,
    MakeStructDesc = 0x29,
    FormatString = 0x2A,
    MakeClosure = 0x2B,
    // Calls
    Call = 0x30,
    FunctionRef = 0x31,
    Return = 0x32,
    CallNamed = 0x33,
    CallMethod = 0x34,
    CallMethodNamed = 0x35,
    FunctionIdx = 0x36,
    // Control flow, iterators & matching
    Jump = 0x40,
    JumpIfFalse = 0x41,
    JumpIfTrue = 0x42,
    JumpIfNullish = 0x43,
    JumpIfFalsePeek = 0x44,
    JumpIfTruePeek = 0x45,
    JumpIfSomeUnwrap = 0x46,
    JumpIfNullishPop = 0x47,
    IterInit = 0x48,
    IterNext = 0x49,
    IterPop = 0x4A,
    MatchOrFail = 0x4B,
    Destructure = 0x4C,
    NonExhaustiveMatch = 0x4D,
    // Operators
    Add = 0x50,
    Sub = 0x51,
    Mul = 0x52,
    Div = 0x53,
    Eq = 0x54,
    Ne = 0x55,
    Lt = 0x56,
    Gt = 0x57,
    Neg = 0x58,
    Not = 0x59,
    Mod = 0x5A,
    Pow = 0x5B,
    Le = 0x5C,
    Ge = 0x5D,
    BitNot = 0x5E,
    Borrow = 0x5F,
    BitAnd = 0x90,
    BitOr = 0x91,
    BitXor = 0x92,
    // Reactive & transactions
    ReadState = 0x60,
    WriteState = 0x61,
    ReadDerived = 0x62,
    BeginTransaction = 0x63,
    CommitTransaction = 0x64,
    RollbackTransaction = 0x65,
    FlushEffects = 0x66,
    DefineDerived = 0x67,
    DefineEffect = 0x68,
    InitStore = 0x69,
    // Capabilities, flow & refinements
    CheckCapability = 0x70,
    PushHandle = 0x71,
    PopHandle = 0x72,
    HandleComponent = 0x73,
    Declassify = 0x74,
    Attest = 0x75,
    TryUnwrap = 0x76,
    CheckTypeRefinement = 0x77,
    // UI, tasks, autodiff, Datalog, declarations & testing
    RenderComponent = 0x80,
    UpdateStyle = 0x81,
    EmitEvent = 0x82,
    StartTask = 0x83,
    AwaitTask = 0x84,
    GradExpr = 0x85,
    QueryDatalog = 0x86,
    PanicExpr = 0x87,
    ExecDecl = 0x88,
    RegisterOnHook = 0x89,
    EnterExpectValidationError = 0x8A,
    LeaveExpectValidationError = 0x8B,
    Halt = 0xFF,
}

impl Opcode {
    pub fn from_byte(b: u8) -> BsResult<Self> {
        match b {
            0x00 => Ok(Opcode::Nop),
            0x01 => Ok(Opcode::Pop),
            0x02 => Ok(Opcode::Dup),
            0x03 => Ok(Opcode::Dup2),
            0x04 => Ok(Opcode::ConstUnit),
            0x05 => Ok(Opcode::ConstBool),
            0x06 => Ok(Opcode::ConstInt),
            0x07 => Ok(Opcode::ConstFloat),
            0x08 => Ok(Opcode::ConstDecimal),
            0x09 => Ok(Opcode::ConstChar),
            0x0A => Ok(Opcode::ConstStr),
            0x0B => Ok(Opcode::ConstBytes),
            0x0C => Ok(Opcode::ConstQuantity),
            0x0D => Ok(Opcode::PopN),
            0x0E => Ok(Opcode::NullOption),
            0x0F => Ok(Opcode::ConstIdx),
            0x10 => Ok(Opcode::LoadLocal),
            0x11 => Ok(Opcode::StoreLocal),
            0x12 => Ok(Opcode::LoadGlobal),
            0x13 => Ok(Opcode::StoreGlobal),
            0x14 => Ok(Opcode::DefineGlobal),
            0x15 => Ok(Opcode::DefineGlobalEx),
            0x16 => Ok(Opcode::LoadLocalBorrow),
            0x17 => Ok(Opcode::InitLocal),
            0x18 => Ok(Opcode::CloseLocal),
            0x19 => Ok(Opcode::LoadUpvalue),
            0x1A => Ok(Opcode::LoadUpvalueBorrow),
            0x1B => Ok(Opcode::StoreUpvalue),
            0x1C => Ok(Opcode::LoadGlobalBorrow),
            0x1D => Ok(Opcode::EnterEnv),
            0x1E => Ok(Opcode::LeaveEnv),
            0x1F => Ok(Opcode::TokenRef),
            0x20 => Ok(Opcode::MakeList),
            0x21 => Ok(Opcode::MakeMap),
            0x22 => Ok(Opcode::MakeStruct),
            0x23 => Ok(Opcode::GetField),
            0x24 => Ok(Opcode::SetField),
            0x25 => Ok(Opcode::GetIndex),
            0x26 => Ok(Opcode::SetIndex),
            0x27 => Ok(Opcode::MakeTuple),
            0x28 => Ok(Opcode::MakeRange),
            0x29 => Ok(Opcode::MakeStructDesc),
            0x2A => Ok(Opcode::FormatString),
            0x2B => Ok(Opcode::MakeClosure),
            0x30 => Ok(Opcode::Call),
            0x31 => Ok(Opcode::FunctionRef),
            0x32 => Ok(Opcode::Return),
            0x33 => Ok(Opcode::CallNamed),
            0x34 => Ok(Opcode::CallMethod),
            0x35 => Ok(Opcode::CallMethodNamed),
            0x36 => Ok(Opcode::FunctionIdx),
            0x40 => Ok(Opcode::Jump),
            0x41 => Ok(Opcode::JumpIfFalse),
            0x42 => Ok(Opcode::JumpIfTrue),
            0x43 => Ok(Opcode::JumpIfNullish),
            0x44 => Ok(Opcode::JumpIfFalsePeek),
            0x45 => Ok(Opcode::JumpIfTruePeek),
            0x46 => Ok(Opcode::JumpIfSomeUnwrap),
            0x47 => Ok(Opcode::JumpIfNullishPop),
            0x48 => Ok(Opcode::IterInit),
            0x49 => Ok(Opcode::IterNext),
            0x4A => Ok(Opcode::IterPop),
            0x4B => Ok(Opcode::MatchOrFail),
            0x4C => Ok(Opcode::Destructure),
            0x4D => Ok(Opcode::NonExhaustiveMatch),
            0x50 => Ok(Opcode::Add),
            0x51 => Ok(Opcode::Sub),
            0x52 => Ok(Opcode::Mul),
            0x53 => Ok(Opcode::Div),
            0x54 => Ok(Opcode::Eq),
            0x55 => Ok(Opcode::Ne),
            0x56 => Ok(Opcode::Lt),
            0x57 => Ok(Opcode::Gt),
            0x58 => Ok(Opcode::Neg),
            0x59 => Ok(Opcode::Not),
            0x5A => Ok(Opcode::Mod),
            0x5B => Ok(Opcode::Pow),
            0x5C => Ok(Opcode::Le),
            0x5D => Ok(Opcode::Ge),
            0x5E => Ok(Opcode::BitNot),
            0x5F => Ok(Opcode::Borrow),
            0x90 => Ok(Opcode::BitAnd),
            0x91 => Ok(Opcode::BitOr),
            0x92 => Ok(Opcode::BitXor),
            0x60 => Ok(Opcode::ReadState),
            0x61 => Ok(Opcode::WriteState),
            0x62 => Ok(Opcode::ReadDerived),
            0x63 => Ok(Opcode::BeginTransaction),
            0x64 => Ok(Opcode::CommitTransaction),
            0x65 => Ok(Opcode::RollbackTransaction),
            0x66 => Ok(Opcode::FlushEffects),
            0x67 => Ok(Opcode::DefineDerived),
            0x68 => Ok(Opcode::DefineEffect),
            0x69 => Ok(Opcode::InitStore),
            0x70 => Ok(Opcode::CheckCapability),
            0x71 => Ok(Opcode::PushHandle),
            0x72 => Ok(Opcode::PopHandle),
            0x73 => Ok(Opcode::HandleComponent),
            0x74 => Ok(Opcode::Declassify),
            0x75 => Ok(Opcode::Attest),
            0x76 => Ok(Opcode::TryUnwrap),
            0x77 => Ok(Opcode::CheckTypeRefinement),
            0x80 => Ok(Opcode::RenderComponent),
            0x81 => Ok(Opcode::UpdateStyle),
            0x82 => Ok(Opcode::EmitEvent),
            0x83 => Ok(Opcode::StartTask),
            0x84 => Ok(Opcode::AwaitTask),
            0x85 => Ok(Opcode::GradExpr),
            0x86 => Ok(Opcode::QueryDatalog),
            0x87 => Ok(Opcode::PanicExpr),
            0x88 => Ok(Opcode::ExecDecl),
            0x89 => Ok(Opcode::RegisterOnHook),
            0x8A => Ok(Opcode::EnterExpectValidationError),
            0x8B => Ok(Opcode::LeaveExpectValidationError),
            0xFF => Ok(Opcode::Halt),
            other => Err(BsError::new(
                "BSC-025",
                format!("unknown opcode 0x{other:02x}"),
            )),
        }
    }
}

/// LEB128 unsigned encoding.
fn encode_uleb128(mut value: u64, out: &mut Vec<u8>) {
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            out.push(byte | 0x80);
        } else {
            out.push(byte);
            break;
        }
    }
}

/// LEB128 unsigned decoding.
fn decode_uleb128(data: &[u8], pos: &mut usize) -> BsResult<u64> {
    let mut result: u64 = 0;
    let mut shift = 0u32;
    loop {
        if *pos >= data.len() {
            return Err(BsError::new("BSC-001", "truncated LEB128"));
        }
        let byte = data[*pos];
        *pos += 1;
        result |= ((byte & 0x7f) as u64) << shift;
        if byte & 0x80 == 0 {
            break;
        }
        shift += 7;
        if shift > 63 {
            return Err(BsError::new("BSC-002", "LEB128 overflow"));
        }
    }
    Ok(result)
}

/// LEB128 signed encoding.
fn encode_sleb128(mut value: i64, out: &mut Vec<u8>) {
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

/// LEB128 signed (i64) decoding.
fn decode_sleb128(data: &[u8], pos: &mut usize) -> BsResult<i64> {
    let mut result: i64 = 0;
    let mut shift = 0u32;
    let mut byte: u8;
    loop {
        if *pos >= data.len() {
            return Err(BsError::new("BSC-003", "truncated SLEB128"));
        }
        byte = data[*pos];
        *pos += 1;
        result |= ((byte & 0x7f) as i64).wrapping_shl(shift);
        shift += 7;
        if byte & 0x80 == 0 {
            break;
        }
        if shift >= 64 {
            return Err(BsError::new("BSC-004", "SLEB128 overflow"));
        }
    }
    // Sign-extend if the sign bit of the last byte is set.
    if shift < 64 && (byte & 0x40) != 0 {
        result |= (!0i64).wrapping_shl(shift);
    }
    Ok(result)
}

/// LEB128 signed 128-bit encoding for exact BetterScript decimals.
fn encode_sleb128_i128(mut value: i128, out: &mut Vec<u8>) {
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

/// LEB128 signed 128-bit decoding with explicit overflow checking.
fn decode_sleb128_i128(data: &[u8], pos: &mut usize) -> BsResult<i128> {
    let mut result: i128 = 0;
    let mut shift = 0u32;
    let mut byte: u8;
    loop {
        if *pos >= data.len() {
            return Err(BsError::new("BSC-003", "truncated SLEB128"));
        }
        byte = data[*pos];
        *pos += 1;
        if shift >= 128 && byte & 0x7f != 0 {
            return Err(BsError::new("BSC-004", "SLEB128 overflow"));
        }
        result |= ((byte & 0x7f) as i128).wrapping_shl(shift);
        shift += 7;
        if byte & 0x80 == 0 {
            break;
        }
        if shift >= 128 {
            return Err(BsError::new("BSC-004", "SLEB128 overflow"));
        }
    }
    if shift < 128 && (byte & 0x40) != 0 {
        result |= (!0i128).wrapping_shl(shift);
    }
    Ok(result)
}

#[derive(Clone)]
struct SectionEntry {
    kind: u32,
    offset: u64,
    size: u64,
}

/// Serialize an `ExecutableUnit` into a `.bsc` byte vector.
pub fn write_unit(unit: &ExecutableUnit) -> BsResult<Vec<u8>> {
    let mut sections: BTreeMap<SectionKind, Vec<u8>> = BTreeMap::new();

    // Strings section
    let mut strings_buf = Vec::new();
    for s in &unit.strings {
        let bytes = s.as_bytes();
        encode_uleb128(bytes.len() as u64, &mut strings_buf);
        strings_buf.extend_from_slice(bytes);
    }
    sections.insert(SectionKind::Strings, strings_buf);

    // Constants section
    let mut const_buf = Vec::new();
    encode_uleb128(unit.constants.len() as u64, &mut const_buf);
    for c in &unit.constants {
        match c {
            Constant::Unit => const_buf.push(0x00),
            Constant::Bool(b) => {
                const_buf.push(0x01);
                const_buf.push(if *b { 1 } else { 0 });
            }
            Constant::Int(i) => {
                const_buf.push(0x02);
                encode_sleb128(*i, &mut const_buf);
            }
            Constant::Float(f) => {
                const_buf.push(0x03);
                const_buf.extend_from_slice(&f.to_le_bytes());
            }
            Constant::Decimal { mantissa, scale } => {
                const_buf.push(0x04);
                encode_sleb128_i128(*mantissa, &mut const_buf);
                encode_uleb128(*scale as u64, &mut const_buf);
            }
            Constant::Char(ch) => {
                const_buf.push(0x05);
                let mut buf = [0u8; 4];
                let s = ch.encode_utf8(&mut buf);
                encode_uleb128(s.len() as u64, &mut const_buf);
                const_buf.extend_from_slice(s.as_bytes());
            }
            Constant::Str(idx) => {
                const_buf.push(0x06);
                encode_uleb128(*idx as u64, &mut const_buf);
            }
            Constant::Bytes(idx) => {
                const_buf.push(0x07);
                encode_uleb128(*idx as u64, &mut const_buf);
            }
            Constant::Quantity { val, unit } => {
                const_buf.push(0x08);
                const_buf.extend_from_slice(&val.to_le_bytes());
                encode_uleb128(*unit as u64, &mut const_buf);
            }
        }
    }
    sections.insert(SectionKind::Constants, const_buf);

    // Functions section
    let mut func_buf = Vec::new();
    encode_uleb128(unit.functions.len() as u64, &mut func_buf);
    for f in &unit.functions {
        encode_uleb128(f.meta.name as u64, &mut func_buf);
        encode_uleb128(f.meta.param_count as u64, &mut func_buf);
        encode_uleb128(f.meta.local_count as u64, &mut func_buf);
        encode_uleb128(f.meta.code_offset as u64, &mut func_buf);
        encode_uleb128(f.meta.code_len as u64, &mut func_buf);
        encode_uleb128(f.meta.uses_capabilities.len() as u64, &mut func_buf);
        for cap in &f.meta.uses_capabilities {
            encode_uleb128(*cap as u64, &mut func_buf);
        }
        func_buf.push(if f.meta.is_entry { 1 } else { 0 });
        encode_uleb128(f.code.len() as u64, &mut func_buf);
        func_buf.extend_from_slice(&f.code);
    }
    sections.insert(SectionKind::Functions, func_buf);

    // Reactive section
    let mut react_buf = Vec::new();
    encode_uleb128(unit.reactive.len() as u64, &mut react_buf);
    for decl in &unit.reactive {
        match decl {
            ReactiveDecl::State {
                name,
                ty,
                init_expr_offset,
                mutable,
            } => {
                react_buf.push(0x00);
                encode_uleb128(*name as u64, &mut react_buf);
                encode_uleb128(*ty as u64, &mut react_buf);
                encode_uleb128(*init_expr_offset as u64, &mut react_buf);
                react_buf.push(if *mutable { 1 } else { 0 });
            }
            ReactiveDecl::Derived {
                name,
                ty,
                body_offset,
                deps,
            } => {
                react_buf.push(0x01);
                encode_uleb128(*name as u64, &mut react_buf);
                encode_uleb128(*ty as u64, &mut react_buf);
                encode_uleb128(*body_offset as u64, &mut react_buf);
                encode_uleb128(deps.len() as u64, &mut react_buf);
                for d in deps {
                    encode_uleb128(*d as u64, &mut react_buf);
                }
            }
            ReactiveDecl::Effect {
                deps,
                body_offset,
                when_offset,
            } => {
                react_buf.push(0x02);
                encode_uleb128(deps.len() as u64, &mut react_buf);
                for d in deps {
                    encode_uleb128(*d as u64, &mut react_buf);
                }
                encode_uleb128(*body_offset as u64, &mut react_buf);
                match when_offset {
                    Some(o) => {
                        react_buf.push(1);
                        encode_uleb128(*o as u64, &mut react_buf);
                    }
                    None => react_buf.push(0),
                }
            }
        }
    }
    sections.insert(SectionKind::Reactive, react_buf);

    // Capabilities section
    let mut cap_buf = Vec::new();
    encode_uleb128(unit.capabilities.len() as u64, &mut cap_buf);
    for cap in &unit.capabilities {
        encode_uleb128(cap.name as u64, &mut cap_buf);
        match &cap.scope {
            Some(s) => {
                cap_buf.push(1);
                encode_uleb128(*s as u64, &mut cap_buf);
            }
            None => cap_buf.push(0),
        }
        match cap.quota_bytes {
            Some(q) => {
                cap_buf.push(1);
                cap_buf.extend_from_slice(&q.to_le_bytes());
            }
            None => cap_buf.push(0),
        }
        cap_buf.push(if cap.delegate { 1 } else { 0 });
    }
    sections.insert(SectionKind::Capabilities, cap_buf);

    // UI tree section
    let mut ui_buf = Vec::new();
    encode_uleb128(unit.ui_tree.len() as u64, &mut ui_buf);
    write_ui_nodes(&unit.ui_tree, &mut ui_buf)?;
    sections.insert(SectionKind::UiTree, ui_buf);

    // Types section (placeholder, reserved)
    sections.insert(SectionKind::Types, unit.types.clone());

    // Relocations section (placeholder, reserved)
    sections.insert(SectionKind::Relocations, Vec::new());

    // Debug section (placeholder, reserved)
    sections.insert(SectionKind::Debug, unit.debug.clone());

    // Header section
    let mut header_buf = Vec::new();
    encode_uleb128(
        unit.header.name.map(|n| n as u64).unwrap_or(u64::MAX),
        &mut header_buf,
    );
    match &unit.header.entry_point {
        Some(ep) => {
            header_buf.push(1);
            encode_uleb128(*ep as u64, &mut header_buf);
        }
        None => header_buf.push(0),
    }
    match &unit.header.source_hash {
        Some(h) => {
            header_buf.push(1);
            header_buf.extend_from_slice(h);
        }
        None => header_buf.push(0),
    }
    encode_uleb128(unit.header.capability_grants.len() as u64, &mut header_buf);
    for cap in &unit.header.capability_grants {
        encode_uleb128(cap.name as u64, &mut header_buf);
        match &cap.scope {
            Some(s) => {
                header_buf.push(1);
                encode_uleb128(*s as u64, &mut header_buf);
            }
            None => header_buf.push(0),
        }
        match cap.quota_bytes {
            Some(q) => {
                header_buf.push(1);
                header_buf.extend_from_slice(&q.to_le_bytes());
            }
            None => header_buf.push(0),
        }
        header_buf.push(if cap.delegate { 1 } else { 0 });
    }
    sections.insert(SectionKind::Header, header_buf);

    let mut buf = Vec::new();
    // Reserve Header last, insert Bundle section when non-empty.
    if !unit.bundle.is_empty() {
        sections.insert(SectionKind::Bundle, encode_bundle(&unit.bundle));
    }

    let num_sections = sections.len() as u32;
    let mut section_table: Vec<SectionEntry> = Vec::new();
    let mut cursor: u64 = 16 + (num_sections as u64) * 20;

    for (kind, payload) in &sections {
        section_table.push(SectionEntry {
            kind: *kind as u32,
            offset: cursor,
            size: payload.len() as u64,
        });
        cursor += payload.len() as u64;
    }

    buf.extend_from_slice(MAGIC);
    buf.extend_from_slice(&VERSION.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes()); // reserved flags
    buf.extend_from_slice(&num_sections.to_le_bytes());
    for entry in &section_table {
        buf.extend_from_slice(&entry.kind.to_le_bytes());
        buf.extend_from_slice(&entry.offset.to_le_bytes());
        buf.extend_from_slice(&entry.size.to_le_bytes());
    }
    for payload in sections.values() {
        buf.extend_from_slice(payload);
    }
    Ok(buf)
}

/// Deserialize a `.bsc` byte vector into an `ExecutableUnit`.
pub fn read_unit(data: &[u8]) -> BsResult<ExecutableUnit> {
    if data.len() < 16 {
        return Err(BsError::new("BSC-005", "bytecode too short for header"));
    }
    if &data[0..4] != MAGIC {
        return Err(BsError::new(
            "BSC-006",
            "invalid BetterScript bytecode magic",
        ));
    }
    let version = u32::from_le_bytes(data[4..8].try_into().unwrap());
    if version != 3 && version != VERSION {
        return Err(BsError::new(
            "BSC-007",
            format!("unsupported bytecode version {version}, expected 3 or {VERSION}"),
        ));
    }
    let num_sections = u32::from_le_bytes(data[12..16].try_into().unwrap());

    let mut sections: BTreeMap<u32, (u64, u64)> = BTreeMap::new();
    let mut pos = 16usize;
    for _ in 0..num_sections {
        if pos + 20 > data.len() {
            return Err(BsError::new("BSC-008", "truncated section table"));
        }
        let kind = u32::from_le_bytes(data[pos..pos + 4].try_into().unwrap());
        let offset = u64::from_le_bytes(data[pos + 4..pos + 12].try_into().unwrap());
        let size = u64::from_le_bytes(data[pos + 12..pos + 20].try_into().unwrap());
        sections.insert(kind, (offset, size));
        pos += 20;
    }

    let get_section = |kind: SectionKind| -> BsResult<&[u8]> {
        let (offset, size) = sections.get(&(kind as u32)).ok_or_else(|| {
            BsError::new("BSC-009", format!("missing required section {:?}", kind))
        })?;
        let off = *offset as usize;
        let sz = *size as usize;
        if off + sz > data.len() {
            return Err(BsError::new("BSC-010", "section out of bounds"));
        }
        Ok(&data[off..off + sz])
    };

    // Strings
    let strings_data = get_section(SectionKind::Strings)?;
    let mut strings = Vec::new();
    let mut spos = 0usize;
    while spos < strings_data.len() {
        let len = decode_uleb128(strings_data, &mut spos)? as usize;
        if spos + len > strings_data.len() {
            return Err(BsError::new("BSC-011", "truncated string"));
        }
        strings.push(String::from_utf8_lossy(&strings_data[spos..spos + len]).into_owned());
        spos += len;
    }

    // Constants
    let const_data = get_section(SectionKind::Constants)?;
    let mut constants = Vec::new();
    let mut cpos = 0usize;
    let nconsts = decode_uleb128(const_data, &mut cpos)? as usize;
    for _ in 0..nconsts {
        if cpos >= const_data.len() {
            return Err(BsError::new("BSC-012", "truncated constant"));
        }
        let tag = const_data[cpos];
        cpos += 1;
        match tag {
            0x00 => constants.push(Constant::Unit),
            0x01 => {
                if cpos >= const_data.len() {
                    return Err(BsError::new("BSC-013", "truncated bool constant"));
                }
                constants.push(Constant::Bool(const_data[cpos] != 0));
                cpos += 1;
            }
            0x02 => {
                let v = decode_sleb128(const_data, &mut cpos)?;
                constants.push(Constant::Int(v));
            }
            0x03 => {
                if cpos + 8 > const_data.len() {
                    return Err(BsError::new("BSC-014", "truncated float constant"));
                }
                let v = f64::from_le_bytes(const_data[cpos..cpos + 8].try_into().unwrap());
                cpos += 8;
                constants.push(Constant::Float(v));
            }
            0x04 => {
                let mantissa = decode_sleb128_i128(const_data, &mut cpos)?;
                let scale = decode_uleb128(const_data, &mut cpos)? as u32;
                constants.push(Constant::Decimal { mantissa, scale });
            }
            0x05 => {
                let len = decode_uleb128(const_data, &mut cpos)? as usize;
                if cpos + len > const_data.len() {
                    return Err(BsError::new("BSC-015", "truncated char constant"));
                }
                let ch = std::str::from_utf8(&const_data[cpos..cpos + len])
                    .ok()
                    .and_then(|s| s.chars().next())
                    .ok_or_else(|| BsError::new("BSC-015", "invalid UTF-8 char constant"))?;
                constants.push(Constant::Char(ch));
                cpos += len;
            }
            0x06 => {
                let idx = decode_uleb128(const_data, &mut cpos)? as u32;
                constants.push(Constant::Str(idx));
            }
            0x07 => {
                let idx = decode_uleb128(const_data, &mut cpos)? as u32;
                constants.push(Constant::Bytes(idx));
            }
            0x08 => {
                if cpos + 8 > const_data.len() {
                    return Err(BsError::new("BSC-016", "truncated quantity constant"));
                }
                let val = f64::from_le_bytes(const_data[cpos..cpos + 8].try_into().unwrap());
                cpos += 8;
                let unit = decode_uleb128(const_data, &mut cpos)? as u32;
                constants.push(Constant::Quantity { val, unit });
            }
            _ => {
                return Err(BsError::new(
                    "BSC-017",
                    format!("unknown constant tag 0x{tag:02x}"),
                ))
            }
        }
    }

    // Functions
    let func_data = get_section(SectionKind::Functions)?;
    let mut functions = Vec::new();
    let mut fpos = 0usize;
    let nfuncs = decode_uleb128(func_data, &mut fpos)? as usize;
    for _ in 0..nfuncs {
        let name = decode_uleb128(func_data, &mut fpos)? as u32;
        let param_count = decode_uleb128(func_data, &mut fpos)? as u32;
        let local_count = decode_uleb128(func_data, &mut fpos)? as u32;
        let _code_offset = decode_uleb128(func_data, &mut fpos)? as u32;
        let _code_len = decode_uleb128(func_data, &mut fpos)? as u32;
        let ncaps = decode_uleb128(func_data, &mut fpos)? as u32;
        let mut uses_capabilities = Vec::new();
        for _ in 0..ncaps {
            uses_capabilities.push(decode_uleb128(func_data, &mut fpos)? as u32);
        }
        let is_entry = func_data[fpos] != 0;
        fpos += 1;
        let code_blob_len = decode_uleb128(func_data, &mut fpos)? as usize;
        if fpos + code_blob_len > func_data.len() {
            return Err(BsError::new("BSC-018", "truncated function code"));
        }
        let code = func_data[fpos..fpos + code_blob_len].to_vec();
        fpos += code_blob_len;
        functions.push(Function {
            meta: FunctionMeta {
                name,
                param_count,
                local_count,
                code_offset: _code_offset,
                code_len: _code_len,
                uses_capabilities,
                is_entry,
            },
            code,
        });
    }

    // Reactive
    let react_data = get_section(SectionKind::Reactive)?;
    let mut reactive = Vec::new();
    let mut rpos = 0usize;
    let nreact = decode_uleb128(react_data, &mut rpos)? as usize;
    for _ in 0..nreact {
        if rpos >= react_data.len() {
            return Err(BsError::new("BSC-019", "truncated reactive decl"));
        }
        let tag = react_data[rpos];
        rpos += 1;
        match tag {
            0x00 => {
                let name = decode_uleb128(react_data, &mut rpos)? as u32;
                let ty = decode_uleb128(react_data, &mut rpos)? as u32;
                let init = decode_uleb128(react_data, &mut rpos)? as u32;
                let mutable = react_data[rpos] != 0;
                rpos += 1;
                reactive.push(ReactiveDecl::State {
                    name,
                    ty,
                    init_expr_offset: init,
                    mutable,
                });
            }
            0x01 => {
                let name = decode_uleb128(react_data, &mut rpos)? as u32;
                let ty = decode_uleb128(react_data, &mut rpos)? as u32;
                let body = decode_uleb128(react_data, &mut rpos)? as u32;
                let nd = decode_uleb128(react_data, &mut rpos)? as u32;
                let mut deps = Vec::new();
                for _ in 0..nd {
                    deps.push(decode_uleb128(react_data, &mut rpos)? as u32);
                }
                reactive.push(ReactiveDecl::Derived {
                    name,
                    ty,
                    body_offset: body,
                    deps,
                });
            }
            0x02 => {
                let nd = decode_uleb128(react_data, &mut rpos)? as u32;
                let mut deps = Vec::new();
                for _ in 0..nd {
                    deps.push(decode_uleb128(react_data, &mut rpos)? as u32);
                }
                let body = decode_uleb128(react_data, &mut rpos)? as u32;
                let has_when = react_data[rpos] != 0;
                rpos += 1;
                let when_offset = if has_when {
                    Some(decode_uleb128(react_data, &mut rpos)? as u32)
                } else {
                    None
                };
                reactive.push(ReactiveDecl::Effect {
                    deps,
                    body_offset: body,
                    when_offset,
                });
            }
            _ => {
                return Err(BsError::new(
                    "BSC-020",
                    format!("unknown reactive tag 0x{tag:02x}"),
                ))
            }
        }
    }

    // Capabilities
    let cap_data = get_section(SectionKind::Capabilities)?;
    let mut capabilities = Vec::new();
    let mut cpos2 = 0usize;
    let ncaps = decode_uleb128(cap_data, &mut cpos2)? as usize;
    for _ in 0..ncaps {
        let name = decode_uleb128(cap_data, &mut cpos2)? as u32;
        if cpos2 >= cap_data.len() {
            return Err(BsError::new("BSC-021", "truncated capability scope flag"));
        }
        let scope = if cap_data[cpos2] != 0 {
            cpos2 += 1;
            Some(decode_uleb128(cap_data, &mut cpos2)? as u32)
        } else {
            cpos2 += 1;
            None
        };
        if cpos2 >= cap_data.len() {
            return Err(BsError::new("BSC-021", "truncated capability quota flag"));
        }
        let quota = if cap_data[cpos2] != 0 {
            cpos2 += 1;
            if cpos2 + 8 > cap_data.len() {
                return Err(BsError::new("BSC-021", "truncated quota"));
            }
            Some(f64::from_le_bytes(
                cap_data[cpos2..cpos2 + 8].try_into().unwrap(),
            ))
        } else {
            cpos2 += 1;
            None
        };
        if cpos2 >= cap_data.len() {
            return Err(BsError::new(
                "BSC-021",
                "truncated capability delegate flag",
            ));
        }
        let delegate = cap_data[cpos2] != 0;
        cpos2 += 1;
        capabilities.push(CapabilityGrant {
            name,
            scope,
            quota_bytes: quota,
            delegate,
        });
    }

    // UI tree
    let ui_data = get_section(SectionKind::UiTree)?;
    let mut ui_tree = Vec::new();
    let mut upos = 0usize;
    let nnodes = decode_uleb128(ui_data, &mut upos)? as u32;
    for _ in 0..nnodes {
        let node = read_ui_node(ui_data, &mut upos)?;
        ui_tree.push(node);
    }

    // Types
    let types = get_section(SectionKind::Types)?.to_vec();
    // Relocations
    let _reloc_data = get_section(SectionKind::Relocations)?;
    // Debug
    let debug = get_section(SectionKind::Debug)?.to_vec();

    // Header
    let header_data = get_section(SectionKind::Header)?;
    let mut hpos = 0usize;
    let name_idx = decode_uleb128(header_data, &mut hpos)?;
    let name = if name_idx == u64::MAX {
        None
    } else {
        Some(name_idx as u32)
    };
    let has_ep = header_data[hpos] != 0;
    hpos += 1;
    let entry_point = if has_ep {
        Some(decode_uleb128(header_data, &mut hpos)? as u32)
    } else {
        None
    };
    let has_hash = header_data[hpos] != 0;
    hpos += 1;
    let source_hash = if has_hash {
        if hpos + 32 > header_data.len() {
            return Err(BsError::new("BSC-022", "truncated source hash"));
        }
        let mut h = [0u8; 32];
        h.copy_from_slice(&header_data[hpos..hpos + 32]);
        hpos += 32;
        Some(h)
    } else {
        None
    };
    let ncaps_h = decode_uleb128(header_data, &mut hpos)? as usize;
    let mut capability_grants = Vec::new();
    for _ in 0..ncaps_h {
        let name = decode_uleb128(header_data, &mut hpos)? as u32;
        let scope = if header_data[hpos] != 0 {
            hpos += 1;
            Some(decode_uleb128(header_data, &mut hpos)? as u32)
        } else {
            hpos += 1;
            None
        };
        let quota = if header_data[hpos] != 0 {
            hpos += 1;
            if hpos + 8 > header_data.len() {
                return Err(BsError::new("BSC-023", "truncated quota"));
            }
            Some(f64::from_le_bytes(
                header_data[hpos..hpos + 8].try_into().unwrap(),
            ))
        } else {
            hpos += 1;
            None
        };
        let delegate = header_data[hpos] != 0;
        hpos += 1;
        capability_grants.push(CapabilityGrant {
            name,
            scope,
            quota_bytes: quota,
            delegate,
        });
    }

    let bundle = if let Some((offset, size)) = sections.get(&(SectionKind::Bundle as u32)) {
        let off = *offset as usize;
        let sz = *size as usize;
        if off + sz > data.len() {
            return Err(BsError::new("BSC-010", "bundle section out of bounds"));
        }
        decode_bundle(&data[off..off + sz])?
    } else {
        UnitBundle::default()
    };

    Ok(ExecutableUnit {
        header: UnitHeader {
            name,
            entry_point,
            source_hash,
            capability_grants,
        },
        strings,
        constants,
        types,
        functions,
        reactive,
        capabilities,
        ui_tree,
        debug,
        bundle,
    })
}

fn encode_bundle(b: &UnitBundle) -> Vec<u8> {
    let mut w = BinWriter::new();
    w.push_vec(&b.bytes_pool, |w, bs| w.push_bytes(bs));
    w.push_vec(&b.types, encode_type_expr);
    w.push_vec(&b.stores, |w, s| {
        w.push_str(&s.name);
        w.push_str(&s.key_field);
        w.push_uleb(s.max_history as u64);
        w.push_opt(&s.invariant_fn, |w, c| w.push_uleb(*c as u64));
        w.push_opt(&s.cascade, |w, (a, b)| {
            w.push_str(a);
            w.push_str(b);
        });
    });
    let upvalues: Vec<Vec<UpvalueDesc>> = b.fn_extras.iter().map(|e| e.upvalues.clone()).collect();
    encode_desc_tables(
        &mut w,
        &b.quantities,
        &b.effect_deps,
        &b.struct_lits,
        &b.call_sites,
        &b.match_sites,
        &b.attest_descs,
        &b.declassify_descs,
        &b.queries,
        &b.on_hooks,
        &upvalues,
        &b.tests,
    );
    w.push_vec(&b.fn_extras, |w, f| {
        w.push_vec(&f.params, encode_param);
        w.push_vec(&f.default_fns, |w, o| {
            w.push_opt(o, |w, c| w.push_uleb(*c as u64))
        });
        w.push_bool(f.is_async);
        w.push_opt(&f.requires_state, |w, s| w.push_str(s));
        w.push_opt(&f.transitions_to, |w, s| w.push_str(s));
    });
    w.push_vec(&b.components, encode_component);
    w.push_vec(&b.mixins, encode_mixin);
    w.push_vec(&b.views, encode_view_decl);
    w.push_vec(&b.decls, encode_decl);
    encode_partition_plan(&mut w, &b.partition);
    w.buf
}

fn decode_bundle(data: &[u8]) -> BsResult<UnitBundle> {
    let mut r = BinReader::new(data);
    let bytes_pool = r.read_vec(|r| r.read_bytes())?;
    let types = r.read_vec(decode_type_expr)?;
    let stores = r.read_vec(|r| {
        Ok(CompiledStoreDesc {
            name: r.read_str()?,
            key_field: r.read_str()?,
            max_history: r.read_uleb()? as usize,
            invariant_fn: r.read_opt(|r| Ok(r.read_uleb()? as usize))?,
            cascade: r.read_opt(|r| Ok((r.read_str()?, r.read_str()?)))?,
        })
    })?;
    let (
        quantities,
        effect_deps,
        struct_lits,
        call_sites,
        match_sites,
        attest_descs,
        declassify_descs,
        queries,
        on_hooks,
        upvalues,
        tests,
    ) = decode_desc_tables(&mut r)?;
    let fn_extras_meta = r.read_vec(|r| {
        Ok((
            r.read_vec(decode_param)?,
            r.read_vec(|r| r.read_opt(|r| Ok(r.read_uleb()? as usize)))?,
            r.read_bool()?,
            r.read_opt(|r| r.read_str())?,
            r.read_opt(|r| r.read_str())?,
        ))
    })?;
    let mut fn_extras = Vec::with_capacity(fn_extras_meta.len().max(upvalues.len()));
    for (idx, (params, default_fns, is_async, requires_state, transitions_to)) in
        fn_extras_meta.into_iter().enumerate()
    {
        fn_extras.push(CompiledFnExtra {
            upvalues: upvalues.get(idx).cloned().unwrap_or_default(),
            params,
            default_fns,
            is_async,
            requires_state,
            transitions_to,
        });
    }
    let components = r.read_vec(decode_component)?;
    let mixins = r.read_vec(decode_mixin)?;
    let views = r.read_vec(decode_view_decl)?;
    let decls = r.read_vec(decode_decl)?;
    let partition = if r.pos < r.data.len() {
        decode_partition_plan(&mut r)?
    } else {
        PartitionPlan::default()
    };
    Ok(UnitBundle {
        bytes_pool,
        quantities,
        types,
        effect_deps,
        struct_lits,
        call_sites,
        match_sites,
        stores,
        attest_descs,
        declassify_descs,
        queries,
        on_hooks,
        decls,
        tests,
        fn_extras,
        components,
        mixins,
        views,
        partition,
    })
}

fn encode_decl(w: &mut BinWriter, d: &CompiledDecl) {
    match d {
        CompiledDecl::Import(imp) => {
            w.push_u8(0);
            encode_import_decl(w, imp);
        }
        CompiledDecl::UnitDecl { name, expr } => {
            w.push_u8(1);
            w.push_str(name);
            w.push_str(expr);
        }
        CompiledDecl::Struct {
            name,
            fields,
            is_linear,
            invariant_fns,
            state_transitions,
        } => {
            w.push_u8(2);
            w.push_str(name);
            w.push_vec(fields, |w, (k, dc)| {
                w.push_str(k);
                w.push_opt(dc, |w, c| w.push_uleb(*c as u64));
            });
            w.push_bool(*is_linear);
            w.push_vec(invariant_fns, |w, c| w.push_uleb(*c as u64));
            w.push_vec(state_transitions, |w, s| w.push_str(s));
        }
        CompiledDecl::Enum {
            name,
            variants,
            is_linear,
        } => {
            w.push_u8(3);
            w.push_str(name);
            w.push_vec(variants, |w, (n, ar)| {
                w.push_str(n);
                w.push_uleb(*ar as u64);
            });
            w.push_bool(*is_linear);
        }
        CompiledDecl::Validator {
            type_name,
            fn_name,
            body_fn,
            cost_bound_fn,
        } => {
            w.push_u8(4);
            w.push_str(type_name);
            w.push_str(fn_name);
            w.push_uleb(*body_fn as u64);
            w.push_opt(cost_bound_fn, |w, c| w.push_uleb(*c as u64));
        }
        CompiledDecl::Impl {
            target,
            trait_name,
            methods,
        } => {
            w.push_u8(5);
            w.push_str(target);
            w.push_opt(trait_name, |w, s| w.push_str(s));
            w.push_vec(methods, |w, (m, c)| {
                w.push_str(m);
                w.push_uleb(*c as u64);
            });
        }
        CompiledDecl::Rel(rel) => {
            w.push_u8(6);
            encode_rel_def(w, rel);
        }
        CompiledDecl::Catalogue {
            name,
            locales,
            messages,
        } => {
            w.push_u8(7);
            w.push_str(name);
            w.push_vec(locales, |w, s| w.push_str(s));
            w.push_vec(messages, |w, (mn, arms)| {
                w.push_str(mn);
                w.push_vec(arms, |w, (loc, cid)| {
                    w.push_str(loc);
                    w.push_uleb(*cid as u64);
                });
            });
        }
        CompiledDecl::Session { name } => {
            w.push_u8(8);
            w.push_str(name);
        }
        CompiledDecl::Service {
            name,
            methods,
            routes,
        } => {
            w.push_u8(9);
            w.push_str(name);
            w.push_vec(methods, |w, (m, c)| {
                w.push_str(m);
                w.push_uleb(*c as u64);
            });
            w.push_vec(routes, |w, (a, b)| {
                w.push_str(a);
                w.push_str(b);
            });
        }
        CompiledDecl::Product { name, sections } => {
            w.push_u8(10);
            encode_sections_kvs(w, name, sections);
        }
        CompiledDecl::Tokens { name, groups } => {
            w.push_u8(11);
            encode_sections_kvs(w, name, groups);
        }
        CompiledDecl::Component {
            name,
            component_idx,
        } => {
            w.push_u8(12);
            w.push_str(name);
            w.push_opt(component_idx, |w, c| w.push_uleb(*c as u64));
        }
        CompiledDecl::Behavior { name, init_fn } => {
            w.push_u8(13);
            w.push_str(name);
            w.push_opt(init_fn, |w, c| w.push_uleb(*c as u64));
        }
        CompiledDecl::ViewDecl { view_idx } => {
            w.push_u8(14);
            w.push_opt(view_idx, |w, c| w.push_uleb(*c as u64));
        }
        CompiledDecl::Capability { name, scope } => {
            w.push_u8(15);
            w.push_str(name);
            w.push_opt(scope, |w, s| w.push_str(s));
        }
        CompiledDecl::Migrate { target, step_fn } => {
            w.push_u8(16);
            w.push_str(target);
            w.push_uleb(*step_fn as u64);
        }
        CompiledDecl::RefinementAlias { name, ty, pred_fn } => {
            w.push_u8(17);
            w.push_str(name);
            encode_type_expr(w, ty);
            w.push_opt(pred_fn, |w, c| w.push_uleb(*c as u64));
        }
    }
}

fn decode_decl(r: &mut BinReader<'_>) -> BsResult<CompiledDecl> {
    Ok(match r.read_u8()? {
        0 => CompiledDecl::Import(decode_import_decl(r)?),
        1 => CompiledDecl::UnitDecl {
            name: r.read_str()?,
            expr: r.read_str()?,
        },
        2 => CompiledDecl::Struct {
            name: r.read_str()?,
            fields: r
                .read_vec(|r| Ok((r.read_str()?, r.read_opt(|r| Ok(r.read_uleb()? as usize))?)))?,
            is_linear: r.read_bool()?,
            invariant_fns: r.read_vec(|r| Ok(r.read_uleb()? as usize))?,
            state_transitions: r.read_vec(|r| r.read_str())?,
        },
        3 => CompiledDecl::Enum {
            name: r.read_str()?,
            variants: r.read_vec(|r| Ok((r.read_str()?, r.read_uleb()? as usize)))?,
            is_linear: r.read_bool()?,
        },
        4 => CompiledDecl::Validator {
            type_name: r.read_str()?,
            fn_name: r.read_str()?,
            body_fn: r.read_uleb()? as usize,
            cost_bound_fn: r.read_opt(|r| Ok(r.read_uleb()? as usize))?,
        },
        5 => CompiledDecl::Impl {
            target: r.read_str()?,
            trait_name: r.read_opt(|r| r.read_str())?,
            methods: r.read_vec(|r| Ok((r.read_str()?, r.read_uleb()? as usize)))?,
        },
        6 => CompiledDecl::Rel(Box::new(decode_rel_def(r)?)),
        7 => CompiledDecl::Catalogue {
            name: r.read_str()?,
            locales: r.read_vec(|r| r.read_str())?,
            messages: r.read_vec(|r| {
                Ok((
                    r.read_str()?,
                    r.read_vec(|r| Ok((r.read_str()?, r.read_uleb()? as usize)))?,
                ))
            })?,
        },
        8 => CompiledDecl::Session {
            name: r.read_str()?,
        },
        9 => CompiledDecl::Service {
            name: r.read_str()?,
            methods: r.read_vec(|r| Ok((r.read_str()?, r.read_uleb()? as usize)))?,
            routes: r.read_vec(|r| Ok((r.read_str()?, r.read_str()?)))?,
        },
        10 => {
            let (name, sections) = decode_sections_kvs(r)?;
            CompiledDecl::Product { name, sections }
        }
        11 => {
            let (name, groups) = decode_sections_kvs(r)?;
            CompiledDecl::Tokens { name, groups }
        }
        12 => CompiledDecl::Component {
            name: r.read_str()?,
            component_idx: r.read_opt(|r| Ok(r.read_uleb()? as usize))?,
        },
        13 => CompiledDecl::Behavior {
            name: r.read_str()?,
            init_fn: r.read_opt(|r| Ok(r.read_uleb()? as usize))?,
        },
        14 => CompiledDecl::ViewDecl {
            view_idx: r.read_opt(|r| Ok(r.read_uleb()? as usize))?,
        },
        15 => CompiledDecl::Capability {
            name: r.read_str()?,
            scope: r.read_opt(|r| r.read_str())?,
        },
        16 => CompiledDecl::Migrate {
            target: r.read_str()?,
            step_fn: r.read_uleb()? as usize,
        },
        17 => CompiledDecl::RefinementAlias {
            name: r.read_str()?,
            ty: decode_type_expr(r)?,
            pred_fn: r.read_opt(|r| Ok(r.read_uleb()? as usize))?,
        },
        _ => return Err(BsError::new("BSC-036", "unknown CompiledDecl tag")),
    })
}

fn encode_sections_kvs(w: &mut BinWriter, name: &str, secs: &[(String, Vec<(String, usize)>)]) {
    w.push_str(name);
    w.push_vec(secs, |w, (sname, kvs)| {
        w.push_str(sname);
        w.push_vec(kvs, |w, (k, cid)| {
            w.push_str(k);
            w.push_uleb(*cid as u64);
        });
    });
}

fn decode_sections_kvs(
    r: &mut BinReader<'_>,
) -> BsResult<(String, Vec<(String, Vec<(String, usize)>)>)> {
    let name = r.read_str()?;
    let secs = r.read_vec(|r| {
        Ok((
            r.read_str()?,
            r.read_vec(|r| Ok((r.read_str()?, r.read_uleb()? as usize)))?,
        ))
    })?;
    Ok((name, secs))
}

/// Compute the SHA-256 fingerprint of a serialized executable unit.
pub fn fingerprint_unit(data: &[u8]) -> String {
    sha256_hex(data)
}

fn write_ui_nodes(nodes: &[UiNode], buf: &mut Vec<u8>) -> BsResult<()> {
    for node in nodes {
        match node {
            UiNode::Element {
                tag,
                id,
                classes,
                props,
                style,
                children,
                event_handlers,
            } => {
                buf.push(0x00);
                encode_uleb128(*tag as u64, buf);
                match id {
                    Some(i) => {
                        buf.push(1);
                        encode_uleb128(*i as u64, buf);
                    }
                    None => buf.push(0),
                }
                encode_uleb128(classes.len() as u64, buf);
                for c in classes {
                    encode_uleb128(*c as u64, buf);
                }
                encode_uleb128(props.len() as u64, buf);
                for (n, v) in props {
                    encode_uleb128(*n as u64, buf);
                    encode_uleb128(*v as u64, buf);
                }
                encode_uleb128(style.len() as u64, buf);
                for (n, v) in style {
                    encode_uleb128(*n as u64, buf);
                    encode_uleb128(*v as u64, buf);
                }
                encode_uleb128(children.len() as u64, buf);
                write_ui_nodes(children, buf)?;
                encode_uleb128(event_handlers.len() as u64, buf);
                for (ev, fn_idx) in event_handlers {
                    encode_uleb128(*ev as u64, buf);
                    encode_uleb128(*fn_idx as u64, buf);
                }
            }
            UiNode::Text { content } => {
                buf.push(0x01);
                encode_uleb128(*content as u64, buf);
            }
            UiNode::For { iter, key, body } => {
                buf.push(0x02);
                encode_uleb128(*iter as u64, buf);
                encode_uleb128(*key as u64, buf);
                encode_uleb128(body.len() as u64, buf);
                write_ui_nodes(body, buf)?;
            }
            UiNode::If { cond, then, r#else } => {
                buf.push(0x03);
                encode_uleb128(*cond as u64, buf);
                encode_uleb128(then.len() as u64, buf);
                write_ui_nodes(then, buf)?;
                encode_uleb128(r#else.len() as u64, buf);
                write_ui_nodes(r#else, buf)?;
            }
            UiNode::Component {
                name,
                props,
                children,
            } => {
                buf.push(0x04);
                encode_uleb128(*name as u64, buf);
                encode_uleb128(props.len() as u64, buf);
                for (n, v) in props {
                    encode_uleb128(*n as u64, buf);
                    encode_uleb128(*v as u64, buf);
                }
                encode_uleb128(children.len() as u64, buf);
                write_ui_nodes(children, buf)?;
            }
        }
    }
    Ok(())
}

fn read_ui_node(data: &[u8], pos: &mut usize) -> BsResult<UiNode> {
    if *pos >= data.len() {
        return Err(BsError::new("BSC-024", "truncated UI node"));
    }
    let tag = data[*pos];
    *pos += 1;
    match tag {
        0x00 => {
            let tag_str = decode_uleb128(data, pos)? as u32;
            let has_id = data[*pos] != 0;
            *pos += 1;
            let id = if has_id {
                Some(decode_uleb128(data, pos)? as u32)
            } else {
                None
            };
            let nclasses = decode_uleb128(data, pos)? as u32;
            let mut classes = Vec::new();
            for _ in 0..nclasses {
                classes.push(decode_uleb128(data, pos)? as u32);
            }
            let nprops = decode_uleb128(data, pos)? as u32;
            let mut props = Vec::new();
            for _ in 0..nprops {
                props.push((
                    decode_uleb128(data, pos)? as u32,
                    decode_uleb128(data, pos)? as u32,
                ));
            }
            let nstyle = decode_uleb128(data, pos)? as u32;
            let mut style = Vec::new();
            for _ in 0..nstyle {
                style.push((
                    decode_uleb128(data, pos)? as u32,
                    decode_uleb128(data, pos)? as u32,
                ));
            }
            let nchildren = decode_uleb128(data, pos)? as u32;
            let mut children = Vec::new();
            for _ in 0..nchildren {
                children.push(read_ui_node(data, pos)?);
            }
            let neh = decode_uleb128(data, pos)? as u32;
            let mut event_handlers = Vec::new();
            for _ in 0..neh {
                event_handlers.push((
                    decode_uleb128(data, pos)? as u32,
                    decode_uleb128(data, pos)? as u32,
                ));
            }
            Ok(UiNode::Element {
                tag: tag_str,
                id,
                classes,
                props,
                style,
                children,
                event_handlers,
            })
        }
        0x01 => {
            let content = decode_uleb128(data, pos)? as u32;
            Ok(UiNode::Text { content })
        }
        0x02 => {
            let iter = decode_uleb128(data, pos)? as u32;
            let key = decode_uleb128(data, pos)? as u32;
            let nbody = decode_uleb128(data, pos)? as u32;
            let mut body = Vec::new();
            for _ in 0..nbody {
                body.push(read_ui_node(data, pos)?);
            }
            Ok(UiNode::For { iter, key, body })
        }
        0x03 => {
            let cond = decode_uleb128(data, pos)? as u32;
            let nthen = decode_uleb128(data, pos)? as u32;
            let mut then = Vec::new();
            for _ in 0..nthen {
                then.push(read_ui_node(data, pos)?);
            }
            let nrelse = decode_uleb128(data, pos)? as u32;
            let mut relse = Vec::new();
            for _ in 0..nrelse {
                relse.push(read_ui_node(data, pos)?);
            }
            Ok(UiNode::If {
                cond,
                then,
                r#else: relse,
            })
        }
        0x04 => {
            let name = decode_uleb128(data, pos)? as u32;
            let nprops = decode_uleb128(data, pos)? as u32;
            let mut props = Vec::new();
            for _ in 0..nprops {
                props.push((
                    decode_uleb128(data, pos)? as u32,
                    decode_uleb128(data, pos)? as u32,
                ));
            }
            let nchildren = decode_uleb128(data, pos)? as u32;
            let mut children = Vec::new();
            for _ in 0..nchildren {
                children.push(read_ui_node(data, pos)?);
            }
            Ok(UiNode::Component {
                name,
                props,
                children,
            })
        }
        _ => Err(BsError::new(
            "BSC-025",
            format!("unknown UI node tag 0x{tag:02x}"),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roundtrip_unit() -> ExecutableUnit {
        ExecutableUnit {
            header: UnitHeader {
                name: Some(0),
                entry_point: Some(1),
                source_hash: None,
                capability_grants: vec![],
            },
            strings: vec![
                "main".to_string(),
                "Console".to_string(),
                "count".to_string(),
            ],
            constants: vec![
                Constant::Int(42),
                Constant::Bool(true),
                Constant::Float(3.15),
                Constant::Str(0),
            ],
            types: Vec::new(),
            functions: vec![Function {
                meta: FunctionMeta {
                    name: 0,
                    param_count: 0,
                    local_count: 0,
                    code_offset: 0,
                    code_len: 0,
                    uses_capabilities: vec![],
                    is_entry: true,
                },
                code: vec![Opcode::ConstInt as u8, 0x2a, Opcode::Halt as u8],
            }],
            reactive: vec![ReactiveDecl::State {
                name: 2,
                ty: 0,
                init_expr_offset: 0,
                mutable: true,
            }],
            capabilities: vec![],
            ui_tree: vec![UiNode::Element {
                tag: 0,
                id: None,
                classes: vec![],
                props: vec![],
                style: vec![],
                children: vec![],
                event_handlers: vec![],
            }],
            debug: Vec::new(),
            bundle: UnitBundle::default(),
        }
    }

    #[test]
    fn write_read_roundtrip() {
        let unit = roundtrip_unit();
        let data = write_unit(&unit).unwrap();
        assert!(&data[0..4] == MAGIC);
        let parsed = read_unit(&data).unwrap();
        assert_eq!(parsed.strings, unit.strings);
        assert_eq!(parsed.constants, unit.constants);
        assert_eq!(parsed.functions.len(), unit.functions.len());
        assert_eq!(parsed.reactive.len(), unit.reactive.len());
        assert_eq!(parsed.ui_tree.len(), unit.ui_tree.len());
    }

    #[test]
    fn fingerprint_is_deterministic() {
        let unit = roundtrip_unit();
        let a = write_unit(&unit).unwrap();
        let b = write_unit(&unit).unwrap();
        assert_eq!(a, b);
        assert_eq!(fingerprint_unit(&a), fingerprint_unit(&b));
    }

    fn unit_with_constants(consts: Vec<Constant>) -> ExecutableUnit {
        ExecutableUnit {
            header: UnitHeader {
                name: None,
                entry_point: None,
                source_hash: None,
                capability_grants: vec![],
            },
            strings: vec![],
            constants: consts,
            types: vec![0xAA, 0xBB],
            functions: vec![],
            reactive: vec![],
            capabilities: vec![],
            ui_tree: vec![],
            debug: vec![1, 2, 3, 4],
            bundle: UnitBundle::default(),
        }
    }

    #[test]
    fn int_roundtrip_signed_and_extremes() {
        let consts = vec![
            Constant::Int(0),
            Constant::Int(-1),
            Constant::Int(1),
            Constant::Int(i64::MIN),
            Constant::Int(i64::MAX),
            Constant::Int(-1234567890123),
            Constant::Int(63),
            Constant::Int(64),
            Constant::Int(-64),
            Constant::Int(-65),
        ];
        let data = write_unit(&unit_with_constants(consts.clone())).unwrap();
        let parsed = read_unit(&data).unwrap();
        assert_eq!(parsed.constants, consts);
    }

    #[test]
    fn char_roundtrip_unicode() {
        let consts = vec![
            Constant::Char('a'),
            Constant::Char('\u{0}'),
            Constant::Char('é'),
            Constant::Char('\u{1F600}'),
            Constant::Char('界'),
        ];
        let data = write_unit(&unit_with_constants(consts.clone())).unwrap();
        let parsed = read_unit(&data).unwrap();
        assert_eq!(parsed.constants, consts);
    }

    #[test]
    fn types_and_debug_sections_roundtrip() {
        let unit = unit_with_constants(vec![]);
        let data = write_unit(&unit).unwrap();
        let parsed = read_unit(&data).unwrap();
        assert_eq!(parsed.types, vec![0xAA, 0xBB]);
        assert_eq!(parsed.debug, vec![1, 2, 3, 4]);
    }

    #[test]
    fn rejects_bad_magic() {
        let mut bad = vec![0u8; 20];
        bad[4..8].copy_from_slice(&VERSION.to_le_bytes());
        assert!(read_unit(&bad).is_err());
    }

    #[test]
    fn ui_tree_roundtrip_with_for_if_component() {
        let unit = ExecutableUnit {
            header: UnitHeader {
                name: None,
                entry_point: None,
                source_hash: None,
                capability_grants: vec![],
            },
            strings: vec![
                "div".to_string(),
                "span".to_string(),
                "items".to_string(),
                "Button".to_string(),
            ],
            constants: vec![],
            types: Vec::new(),
            functions: Vec::new(),
            reactive: Vec::new(),
            capabilities: Vec::new(),
            ui_tree: vec![UiNode::Element {
                tag: 0,
                id: None,
                classes: vec![],
                props: vec![(1, 0)],
                style: vec![],
                children: vec![
                    UiNode::For {
                        iter: 2,
                        key: 0,
                        body: vec![UiNode::Element {
                            tag: 1,
                            id: None,
                            classes: vec![],
                            props: vec![],
                            style: vec![],
                            children: vec![],
                            event_handlers: vec![],
                        }],
                    },
                    UiNode::If {
                        cond: 0,
                        then: vec![UiNode::Text { content: 0 }],
                        r#else: vec![],
                    },
                    UiNode::Component {
                        name: 3,
                        props: vec![],
                        children: vec![],
                    },
                ],
                event_handlers: vec![],
            }],
            debug: Vec::new(),
            bundle: UnitBundle::default(),
        };
        let data = write_unit(&unit).unwrap();
        let parsed = read_unit(&data).unwrap();
        assert_eq!(parsed.ui_tree.len(), unit.ui_tree.len());
        match &parsed.ui_tree[0] {
            UiNode::Element { children, .. } => {
                assert_eq!(children.len(), 3);
                matches!(children[0], UiNode::For { .. });
                matches!(children[1], UiNode::If { .. });
                matches!(children[2], UiNode::Component { .. });
            }
            _ => panic!("expected element"),
        }
    }
}
