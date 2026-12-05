//! Unit Virtual Machine — executes portable `.bsc` `ExecutableUnit` directly.
//!
//! This is the core execution engine of the rebuilt BetterScript. It takes a
//! self-describing executable unit (produced by `bs build`) and runs it on a
//! stack-based virtual machine with:
//!   - reactive state / derived values / effects / transactions
//!   - capability-based sandboxing
//!   - unified UI tree rendering (replaces HTML/CSS/JS)
//!   - deterministic, fuel-metered execution
//!
//! The VM is designed to be mmap-friendly: the executable unit can be loaded
//! once and executed without relocation, making `.bsc` files tiny, portable,
//! and fast to start.

#![allow(dead_code)]

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::rc::Rc;

use bs_diagnostics::{BsError, BsResult, Span};
#[cfg(test)]
use bs_ir::executable::UnitHeader;
use bs_ir::executable::{Constant, ExecutableUnit, FunctionMeta, Opcode, UiNode};
use bs_ir::value::Value;
use bs_units::{parse_unit_with_registry, Decimal, Unit, UnitRegistry};

/// Host interface for the Unit VM — I/O, native functions, reactive services.
pub trait UnitVmHost: std::fmt::Debug {
    /// Print text (no newline).
    fn print(&mut self, s: &str);
    /// Print text with newline.
    fn println(&mut self, s: &str);
    /// Read reactive state by name.
    fn read_state(&mut self, name: &str) -> BsResult<Value>;
    /// Write reactive state by name.
    fn write_state(&mut self, name: &str, val: Value) -> BsResult<()>;
    /// Read a derived value by name.
    fn read_derived(&mut self, name: &str) -> BsResult<Value>;
    /// Begin an ACID transaction.
    fn begin_transaction(&mut self);
    /// Commit the current transaction, flushing effects.
    fn commit_transaction(&mut self) -> BsResult<()>;
    /// Roll back the current transaction.
    fn rollback_transaction(&mut self);
    /// Flush pending reactive effects.
    fn flush_effects(&mut self) -> BsResult<()>;
    /// Check that a capability is granted.
    fn check_capability(&self, cap: &str) -> BsResult<()>;
    /// Get script arguments.
    fn script_args(&self) -> &[String];
    /// Call a native function by name.
    fn call_native(&mut self, name: &str, args: &[Value]) -> BsResult<Value>;
    /// Render a UI node (host-specific, e.g. to a terminal or web view).
    fn render_ui_node(&mut self, node: &UiRenderNode) -> BsResult<()>;
}

/// A UI render node passed to the host for rendering.
#[derive(Debug, Clone)]
pub struct UiRenderNode {
    pub tag: String,
    pub id: Option<String>,
    pub classes: Vec<String>,
    pub props: BTreeMap<String, Value>,
    pub style: BTreeMap<String, Value>,
    pub event_handlers: BTreeMap<String, u32>, // event name -> function index
    pub children: Vec<UiRenderNode>,
}

/// A VM execution result.
#[derive(Debug, Clone)]
pub struct VmResult {
    pub last_value: Value,
    pub instructions_executed: u64,
}

/// A call frame on the VM call stack.
struct CallFrame {
    return_ip: usize,
    locals: Vec<Value>,
    code: Vec<u8>,
}

/// A transaction journal entry for ACID rollback.
#[derive(Debug, Clone, Default)]
pub struct TxJournal {
    pub state_snapshots: Vec<(String, Value)>,
}

/// A derived value entry.
#[derive(Debug, Clone)]
struct DerivedEntry {
    name: String,
    deps: BTreeSet<String>,
    cached: Option<Value>,
    dirty: bool,
}

/// The Unit Virtual Machine.
pub struct UnitVm<'a, H: UnitVmHost> {
    unit: &'a ExecutableUnit,
    globals: BTreeMap<String, Value>,
    stack: Vec<Value>,
    call_stack: Vec<CallFrame>,
    ip: usize,
    code: Vec<u8>,
    constants: Vec<Constant>,
    strings: Vec<String>,
    host: H,
    instructions_executed: u64,

    // Reactive subsystem
    state: BTreeMap<String, Rc<RefCell<Value>>>,
    derived: BTreeMap<String, DerivedEntry>,
    effects: Vec<(Vec<String>, usize, Option<usize>)>, // (deps, body_func_idx, when)
    tx_stack: Vec<TxJournal>,
    pending_effects: bool,
    sandbox_caps: Option<HashSet<String>>,
    /// Instruction budget. `None` is only appropriate for trusted local units.
    fuel_limit: Option<u64>,
    /// Maximum native recursion depth for `.bsc` calls.
    max_call_depth: usize,
    /// Maximum operand-stack size.
    max_stack: usize,
    units: UnitRegistry,
}

impl<'a, H: UnitVmHost> UnitVm<'a, H> {
    /// Create a new VM from an executable unit and host.
    pub fn new(unit: &'a ExecutableUnit, host: H) -> Self {
        Self {
            unit,
            globals: BTreeMap::new(),
            stack: Vec::with_capacity(256),
            call_stack: Vec::new(),
            ip: 0,
            code: Vec::new(),
            constants: unit.constants.clone(),
            strings: unit.strings.clone(),
            host,
            instructions_executed: 0,
            state: BTreeMap::new(),
            derived: BTreeMap::new(),
            effects: Vec::new(),
            tx_stack: Vec::new(),
            pending_effects: false,
            sandbox_caps: None,
            fuel_limit: None,
            max_call_depth: 1024,
            max_stack: 16384,
            units: UnitRegistry::new(),
        }
    }

    /// Set sandbox capabilities (restricts which capabilities the VM can use).
    pub fn with_sandbox(mut self, caps: HashSet<String>) -> Self {
        self.sandbox_caps = Some(caps);
        self
    }

    /// Limit total instructions executed across nested calls.
    pub fn with_fuel(mut self, fuel_limit: u64) -> Self {
        self.fuel_limit = Some(fuel_limit);
        self
    }

    /// Set call-depth and operand-stack resource limits.
    pub fn with_stack_limits(mut self, max_call_depth: usize, max_stack: usize) -> Self {
        self.max_call_depth = max_call_depth.max(1);
        self.max_stack = max_stack.max(1);
        self
    }

    /// Run the entry point function of the unit.
    pub fn run_entry(&mut self) -> BsResult<VmResult> {
        let entry_idx = self
            .unit
            .functions
            .iter()
            .position(|f| f.meta.is_entry)
            .ok_or_else(|| BsError::new("BSC-VM-001", "no entry point function in unit"))?;
        let entry = &self.unit.functions[entry_idx];
        let result = self.run_function_by_index(entry_idx, &entry.meta);
        self.call_stack.clear();
        result
    }

    /// Run a function by its index in the unit's function table.
    pub fn run_function_by_index(
        &mut self,
        func_idx: usize,
        _func: &FunctionMeta,
    ) -> BsResult<VmResult> {
        self.call_function_index(func_idx, &[])
    }

    /// Invoke a portable BetterScript function with bound arguments.
    pub fn call_function_by_index(&mut self, func_idx: usize, args: &[Value]) -> BsResult<Value> {
        self.call_function_index(func_idx, args)
            .map(|result| result.last_value)
    }

    /// Dispatch a semantic scene event to a portable event handler.
    pub fn dispatch_event(&mut self, func_idx: usize, event: &Value) -> BsResult<Value> {
        self.call_function_by_index(func_idx, std::slice::from_ref(event))
    }

    /// Invoke a portable BetterScript function with bound arguments.
    fn call_function_index(&mut self, func_idx: usize, args: &[Value]) -> BsResult<VmResult> {
        let function = self
            .unit
            .functions
            .get(func_idx)
            .ok_or_else(|| BsError::new("BSC-VM-001", "invalid function index"))?
            .clone();
        if self.call_stack.len() >= self.max_call_depth {
            return Err(BsError::new(
                "BSC-VM-DEPTH",
                "BetterScript call-depth limit exceeded",
            ));
        }
        if args.len() != function.meta.param_count as usize {
            return Err(BsError::new(
                "BSC-VM-009",
                format!(
                    "function '{}' expects {} arguments, got {}",
                    self.strings
                        .get(function.meta.name as usize)
                        .cloned()
                        .unwrap_or_default(),
                    function.meta.param_count,
                    args.len()
                ),
            ));
        }
        let saved_code = std::mem::replace(&mut self.code, function.code.clone());
        let saved_ip = self.ip;
        let mut locals = vec![Value::UnitLit; function.meta.local_count as usize];
        for (index, value) in args.iter().enumerate() {
            if index < locals.len() {
                locals[index] = value.clone();
            }
        }
        self.call_stack.push(CallFrame {
            return_ip: saved_ip,
            locals,
            code: saved_code.clone(),
        });
        self.ip = 0;
        let result = self.execute_loop();
        self.call_stack.pop();
        self.code = saved_code;
        self.ip = saved_ip;
        result
    }

    /// Execute the current code stream.
    fn execute_loop(&mut self) -> BsResult<VmResult> {
        let mut ip = self.ip;
        let mut last = Value::UnitLit;
        let code = self.code.clone();

        while ip < code.len() {
            let op = code[ip];
            ip += 1;
            if let Some(limit) = self.fuel_limit {
                if self.instructions_executed >= limit {
                    return Err(BsError::new(
                        "BSC-VM-FUEL",
                        "BetterScript instruction budget exhausted",
                    ));
                }
            }
            self.instructions_executed += 1;
            if self.stack.len() > self.max_stack {
                return Err(BsError::new(
                    "BSC-VM-STACK",
                    "BetterScript operand-stack limit exceeded",
                ));
            }

            match self.decode_op(op)? {
                // --- Stack ---
                Opcode::Nop => {}
                Opcode::Pop => {
                    self.stack.pop();
                }
                Opcode::Dup => {
                    let v = self
                        .stack
                        .last()
                        .cloned()
                        .ok_or_else(|| BsError::new("BSC-VM-001", "stack underflow on Dup"))?;
                    self.stack.push(v.clone());
                }
                Opcode::Dup2 => {
                    if self.stack.len() < 2 {
                        return Err(BsError::new("BSC-VM-002", "stack underflow on Dup2"));
                    }
                    let a = self.stack[self.stack.len() - 2].clone();
                    let b = self.stack[self.stack.len() - 1].clone();
                    self.stack.push(a);
                    self.stack.push(b);
                }

                // --- Constants ---
                Opcode::ConstUnit => self.stack.push(Value::UnitLit),
                Opcode::ConstBool => {
                    let v = code[ip] != 0;
                    ip += 1;
                    self.stack.push(Value::Bool(v));
                }
                Opcode::ConstInt => {
                    let v = self.read_sleb128(&code, &mut ip)?;
                    self.stack.push(Value::Int(v));
                }
                Opcode::ConstFloat => {
                    if ip + 8 > code.len() {
                        return Err(BsError::new("BSC-VM-003", "truncated float constant"));
                    }
                    let bits = u64::from_le_bytes(code[ip..ip + 8].try_into().unwrap());
                    ip += 8;
                    self.stack.push(Value::Float(f64::from_bits(bits)));
                }
                Opcode::ConstDecimal => {
                    // Decimal stored as two LEB128s: exact mantissa and scale.
                    let mantissa = self.read_sleb128_i128(&code, &mut ip)?;
                    let scale = self.read_leb128(&code, &mut ip)? as u32;
                    self.stack.push(Value::Decimal(Decimal { mantissa, scale }));
                }
                Opcode::ConstChar => {
                    let len = self.read_leb128(&code, &mut ip)? as usize;
                    let end = ip
                        .checked_add(len)
                        .ok_or_else(|| BsError::new("BSC-VM-004", "truncated char constant"))?;
                    if end > code.len() {
                        return Err(BsError::new("BSC-VM-004", "truncated char constant"));
                    }
                    let text = std::str::from_utf8(&code[ip..end])
                        .map_err(|_| BsError::new("BSC-VM-004", "invalid UTF-8 char constant"))?;
                    let mut chars = text.chars();
                    let value = chars
                        .next()
                        .ok_or_else(|| BsError::new("BSC-VM-004", "empty char constant"))?;
                    if chars.next().is_some() {
                        return Err(BsError::new(
                            "BSC-VM-004",
                            "char constant has multiple characters",
                        ));
                    }
                    ip = end;
                    self.stack.push(Value::Char(value));
                }
                Opcode::ConstStr => {
                    let idx = self.read_leb128(&code, &mut ip)? as usize;
                    let s = self.strings.get(idx).cloned().unwrap_or_default();
                    self.stack.push(Value::Str(s));
                }
                Opcode::ConstBytes => {
                    let idx = self.read_leb128(&code, &mut ip)? as usize;
                    let s = self.strings.get(idx).cloned().unwrap_or_default();
                    self.stack.push(Value::Bytes(s.into_bytes()));
                }
                Opcode::ConstQuantity => {
                    if ip + 8 > code.len() {
                        return Err(BsError::new("BSC-VM-005", "truncated quantity constant"));
                    }
                    let bits = u64::from_le_bytes(code[ip..ip + 8].try_into().unwrap());
                    ip += 8;
                    let val = f64::from_bits(bits);
                    let unit_idx = self.read_leb128(&code, &mut ip)? as usize;
                    let unit_name = self.strings.get(unit_idx).cloned().unwrap_or_default();
                    let unit = parse_unit_with_registry(&unit_name, &self.units, Span::new(1, 1))
                        .unwrap_or_else(|_| Unit::dimensionless());
                    self.stack.push(Value::Quantity { val, unit });
                }

                // --- Locals / Globals ---
                Opcode::LoadLocal => {
                    let idx = self.read_leb128(&code, &mut ip)? as usize;
                    let frame = self.call_stack.last_mut().ok_or_else(|| {
                        BsError::new("BSC-VM-006", "no active call frame for LoadLocal")
                    })?;
                    let v = frame
                        .locals
                        .get(idx)
                        .cloned()
                        .unwrap_or(Value::UnitLit)
                        .clone();
                    self.stack.push(v);
                }
                Opcode::StoreLocal => {
                    let idx = self.read_leb128(&code, &mut ip)? as usize;
                    let val = self.stack.pop().unwrap_or(Value::UnitLit);
                    let frame = self.call_stack.last_mut().ok_or_else(|| {
                        BsError::new("BSC-VM-007", "no active call frame for StoreLocal")
                    })?;
                    if idx < frame.locals.len() {
                        frame.locals[idx] = val;
                    } else {
                        return Err(BsError::new("BSC-VM-008", "local slot out of bounds"));
                    }
                }
                Opcode::LoadGlobal => {
                    let idx = self.read_leb128(&code, &mut ip)? as usize;
                    let name = self.strings.get(idx).cloned().unwrap_or_default();
                    let v = self.globals.get(&name).cloned().unwrap_or(Value::UnitLit);
                    self.stack.push(v);
                }
                Opcode::StoreGlobal => {
                    let idx = self.read_leb128(&code, &mut ip)? as usize;
                    let val = self.stack.pop().unwrap_or(Value::UnitLit);
                    let name = self.strings.get(idx).cloned().unwrap_or_default();
                    self.globals.insert(name, val);
                }
                Opcode::DefineGlobal => {
                    let idx = self.read_leb128(&code, &mut ip)? as usize;
                    let val = self.stack.pop().unwrap_or(Value::UnitLit);
                    let name = self.strings.get(idx).cloned().unwrap_or_default();
                    self.globals.insert(name, val);
                }

                // --- Constructors ---
                Opcode::MakeList => {
                    let n = self.read_leb128(&code, &mut ip)? as usize;
                    let mut items = Vec::with_capacity(n);
                    for _ in 0..n {
                        items.push(self.stack.pop().unwrap_or(Value::UnitLit));
                    }
                    items.reverse();
                    self.stack.push(Value::List(Rc::new(RefCell::new(items))));
                }
                Opcode::MakeMap => {
                    let n = self.read_leb128(&code, &mut ip)? as usize;
                    let mut entries = Vec::with_capacity(n);
                    for _ in 0..n {
                        let val = self.stack.pop().unwrap_or(Value::UnitLit);
                        let key = self.stack.pop().unwrap_or(Value::UnitLit);
                        entries.push((key, val));
                    }
                    entries.reverse();
                    self.stack.push(Value::Map(Rc::new(RefCell::new(entries))));
                }
                Opcode::MakeStruct => {
                    let name_idx = self.read_leb128(&code, &mut ip)? as usize;
                    let nfields = self.read_leb128(&code, &mut ip)? as usize;
                    let name = self.strings.get(name_idx).cloned().unwrap_or_default();
                    let mut fields = BTreeMap::new();
                    for _ in 0..nfields {
                        let field_name_idx = self.read_leb128(&code, &mut ip)? as usize;
                        let field_name = self
                            .strings
                            .get(field_name_idx)
                            .cloned()
                            .unwrap_or_default();
                        let field_val = self.stack.pop().unwrap_or(Value::UnitLit);
                        fields.insert(field_name, field_val);
                    }
                    self.stack.push(Value::Struct {
                        name,
                        fields: Rc::new(RefCell::new(fields)),
                        state: Rc::new(RefCell::new(None)),
                    });
                }
                Opcode::GetField => {
                    let idx = self.read_leb128(&code, &mut ip)? as usize;
                    let field = self.strings.get(idx).cloned().unwrap_or_default();
                    let obj = self.stack.pop().unwrap_or(Value::UnitLit);
                    let v = match &obj {
                        Value::Map(entries) => entries
                            .borrow()
                            .iter()
                            .find(|(k, _)| *k == Value::Str(field.clone()))
                            .map(|(_, v)| v.clone())
                            .unwrap_or(Value::UnitLit),
                        Value::Struct { fields, .. } => fields
                            .borrow()
                            .get(&field)
                            .cloned()
                            .unwrap_or(Value::UnitLit),
                        _ => Value::UnitLit,
                    };
                    self.stack.push(v);
                }
                Opcode::SetField => {
                    let idx = self.read_leb128(&code, &mut ip)? as usize;
                    let field = self.strings.get(idx).cloned().unwrap_or_default();
                    let val = self.stack.pop().unwrap_or(Value::UnitLit);
                    let obj = self.stack.pop().unwrap_or(Value::UnitLit);
                    match obj {
                        Value::Map(entries) => {
                            let mut new_entries = entries.borrow().clone();
                            if let Some(pos) = new_entries
                                .iter()
                                .position(|(k, _)| *k == Value::Str(field.clone()))
                            {
                                new_entries[pos] = (Value::Str(field), val);
                            } else {
                                new_entries.push((Value::Str(field), val));
                            }
                            self.stack
                                .push(Value::Map(Rc::new(RefCell::new(new_entries))));
                        }
                        _ => self.stack.push(Value::UnitLit),
                    }
                }
                Opcode::GetIndex => {
                    let idx_val = self.stack.pop().unwrap_or(Value::UnitLit);
                    let target = self.stack.pop().unwrap_or(Value::UnitLit);
                    let v = match (&target, &idx_val) {
                        (Value::List(items), Value::Int(i)) => {
                            let items = items.borrow();
                            let idx = if *i < 0 { items.len() as i64 + *i } else { *i };
                            if idx < 0 || idx as usize >= items.len() {
                                Value::UnitLit
                            } else {
                                items[idx as usize].clone()
                            }
                        }
                        _ => Value::UnitLit,
                    };
                    self.stack.push(v);
                }
                Opcode::SetIndex => {
                    let val = self.stack.pop().unwrap_or(Value::UnitLit);
                    let idx_val = self.stack.pop().unwrap_or(Value::UnitLit);
                    let target = self.stack.pop().unwrap_or(Value::UnitLit);
                    match (&target, &idx_val) {
                        (Value::List(items), Value::Int(i)) => {
                            let mut new_items = items.borrow().clone();
                            let idx = if *i < 0 {
                                new_items.len() as i64 + *i
                            } else {
                                *i
                            };
                            if idx >= 0 && (idx as usize) < new_items.len() {
                                new_items[idx as usize] = val;
                            }
                            self.stack
                                .push(Value::List(Rc::new(RefCell::new(new_items))));
                        }
                        _ => self.stack.push(Value::UnitLit),
                    }
                }

                // --- Calls ---
                Opcode::FunctionRef => {
                    let name_idx = self.read_leb128(&code, &mut ip)? as usize;
                    let name = self.strings.get(name_idx).cloned().unwrap_or_default();
                    self.stack.push(Value::NativeFn {
                        name,
                        required_caps: Vec::new(),
                        func: std::rc::Rc::new(|_, _| Ok(Value::UnitLit)),
                    });
                }
                Opcode::Call => {
                    let argc = self.read_leb128(&code, &mut ip)? as usize;
                    let mut args = Vec::with_capacity(argc);
                    for _ in 0..argc {
                        args.push(self.stack.pop().unwrap_or(Value::UnitLit));
                    }
                    args.reverse();
                    let callee = self.stack.pop().unwrap_or(Value::UnitLit);
                    last = self.call_value(callee, &args)?;
                    self.stack.push(last.clone());
                }
                Opcode::Return => {
                    let val = self.stack.pop().unwrap_or(Value::UnitLit);
                    last = val;
                    self.ip = ip;
                    return Ok(VmResult {
                        last_value: last,
                        instructions_executed: self.instructions_executed,
                    });
                }

                // --- Control flow ---
                Opcode::Jump => {
                    let target = self.read_leb128(&code, &mut ip)? as usize;
                    ip = target;
                }
                Opcode::JumpIfFalse => {
                    let target = self.read_leb128(&code, &mut ip)? as usize;
                    let cond = self.stack.pop().unwrap_or(Value::UnitLit);
                    if !is_truthy(&cond) {
                        ip = target;
                    }
                }
                Opcode::JumpIfTrue => {
                    let target = self.read_leb128(&code, &mut ip)? as usize;
                    let cond = self.stack.pop().unwrap_or(Value::UnitLit);
                    if is_truthy(&cond) {
                        ip = target;
                    }
                }
                Opcode::JumpIfNullish => {
                    let target = self.read_leb128(&code, &mut ip)? as usize;
                    let top = self.stack.last().cloned().unwrap_or(Value::UnitLit);
                    if matches!(top, Value::UnitLit) {
                        self.stack.pop();
                        ip = target;
                    }
                }

                // --- Arithmetic ---
                Opcode::Add => {
                    let b = self.stack.pop().unwrap_or(Value::UnitLit);
                    let a = self.stack.pop().unwrap_or(Value::UnitLit);
                    self.stack.push(bin_op_add(a, b)?);
                }
                Opcode::Sub => {
                    let b = self.stack.pop().unwrap_or(Value::UnitLit);
                    let a = self.stack.pop().unwrap_or(Value::UnitLit);
                    self.stack.push(bin_op_sub(a, b)?);
                }
                Opcode::Mul => {
                    let b = self.stack.pop().unwrap_or(Value::UnitLit);
                    let a = self.stack.pop().unwrap_or(Value::UnitLit);
                    self.stack.push(bin_op_mul(a, b)?);
                }
                Opcode::Div => {
                    let b = self.stack.pop().unwrap_or(Value::UnitLit);
                    let a = self.stack.pop().unwrap_or(Value::UnitLit);
                    self.stack.push(bin_op_div(a, b)?);
                }
                Opcode::Mod => {
                    let b = self.stack.pop().unwrap_or(Value::UnitLit);
                    let a = self.stack.pop().unwrap_or(Value::UnitLit);
                    self.stack.push(bin_op_mod(a, b)?);
                }
                Opcode::Pow => {
                    let b = self.stack.pop().unwrap_or(Value::UnitLit);
                    let a = self.stack.pop().unwrap_or(Value::UnitLit);
                    self.stack.push(bin_op_pow(a, b)?);
                }
                Opcode::Eq => {
                    let b = self.stack.pop().unwrap_or(Value::UnitLit);
                    let a = self.stack.pop().unwrap_or(Value::UnitLit);
                    self.stack.push(Value::Bool(a == b));
                }
                Opcode::Ne => {
                    let b = self.stack.pop().unwrap_or(Value::UnitLit);
                    let a = self.stack.pop().unwrap_or(Value::UnitLit);
                    self.stack.push(Value::Bool(a != b));
                }
                Opcode::Lt => {
                    let b = self.stack.pop().unwrap_or(Value::UnitLit);
                    let a = self.stack.pop().unwrap_or(Value::UnitLit);
                    self.stack
                        .push(Value::Bool(cmp_values(&a, &b)? == std::cmp::Ordering::Less));
                }
                Opcode::Gt => {
                    let b = self.stack.pop().unwrap_or(Value::UnitLit);
                    let a = self.stack.pop().unwrap_or(Value::UnitLit);
                    self.stack.push(Value::Bool(
                        cmp_values(&a, &b)? == std::cmp::Ordering::Greater,
                    ));
                }
                Opcode::Le => {
                    let b = self.stack.pop().unwrap_or(Value::UnitLit);
                    let a = self.stack.pop().unwrap_or(Value::UnitLit);
                    self.stack.push(Value::Bool(
                        cmp_values(&a, &b)? != std::cmp::Ordering::Greater,
                    ));
                }
                Opcode::Ge => {
                    let b = self.stack.pop().unwrap_or(Value::UnitLit);
                    let a = self.stack.pop().unwrap_or(Value::UnitLit);
                    self.stack
                        .push(Value::Bool(cmp_values(&a, &b)? != std::cmp::Ordering::Less));
                }
                Opcode::Neg => {
                    let v = self.stack.pop().unwrap_or(Value::UnitLit);
                    self.stack.push(neg_val(v)?);
                }
                Opcode::Not => {
                    let v = self.stack.pop().unwrap_or(Value::UnitLit);
                    self.stack.push(Value::Bool(!is_truthy(&v)));
                }

                // --- Reactive ---
                Opcode::ReadState => {
                    let idx = self.read_leb128(&code, &mut ip)? as usize;
                    let name = self.strings.get(idx).cloned().unwrap_or_default();
                    let v = self.host.read_state(&name)?;
                    self.stack.push(v);
                }
                Opcode::WriteState => {
                    let idx = self.read_leb128(&code, &mut ip)? as usize;
                    let name = self.strings.get(idx).cloned().unwrap_or_default();
                    let val = self.stack.pop().unwrap_or(Value::UnitLit);
                    self.host.write_state(&name, val)?;
                }
                Opcode::ReadDerived => {
                    let idx = self.read_leb128(&code, &mut ip)? as usize;
                    let name = self.strings.get(idx).cloned().unwrap_or_default();
                    let v = self.host.read_derived(&name)?;
                    self.stack.push(v);
                }
                Opcode::BeginTransaction => {
                    self.host.begin_transaction();
                }
                Opcode::CommitTransaction => {
                    self.host.commit_transaction()?;
                }
                Opcode::RollbackTransaction => {
                    self.host.rollback_transaction();
                }
                Opcode::FlushEffects => {
                    self.host.flush_effects()?;
                }

                // --- Capabilities ---
                Opcode::CheckCapability => {
                    let idx = self.read_leb128(&code, &mut ip)? as usize;
                    let cap = self.strings.get(idx).cloned().unwrap_or_default();
                    if self
                        .sandbox_caps
                        .as_ref()
                        .is_some_and(|caps| !caps.contains(&cap))
                    {
                        return Err(BsError::new(
                            "E-403",
                            format!("capability '{cap}' denied by sandbox"),
                        ));
                    }
                    self.host.check_capability(&cap)?;
                }

                // --- UI ---
                Opcode::RenderComponent => {
                    let idx = self.read_leb128(&code, &mut ip)? as usize;
                    // Render a UI node from the UI tree by index
                    if let Some(node) = self.unit.ui_tree.get(idx) {
                        let render_node = self.ui_node_to_render(node)?;
                        self.host.render_ui_node(&render_node)?;
                    }
                    self.stack.push(Value::UnitLit);
                }
                Opcode::UpdateStyle => {
                    // Style is part of the UI tree; no-op here
                    let _idx = self.read_leb128(&code, &mut ip)? as usize;
                    self.stack.push(Value::UnitLit);
                }
                Opcode::EmitEvent => {
                    let idx = self.read_leb128(&code, &mut ip)? as usize;
                    let _ev = self.strings.get(idx).cloned().unwrap_or_default();
                    self.stack.push(Value::UnitLit);
                }

                Opcode::Halt => {
                    self.ip = ip;
                    return Ok(VmResult {
                        last_value: last,
                        instructions_executed: self.instructions_executed,
                    });
                }
                other => {
                    return Err(BsError::new(
                        "BSC-VM-009",
                        format!("extended opcode {other:?} requires full Runtime via bs_runtime::eval_unit"),
                    ));
                }
            }
        }
        self.ip = ip;
        Ok(VmResult {
            last_value: last,
            instructions_executed: self.instructions_executed,
        })
    }

    /// Call a value (native function or portable BetterScript function).
    fn call_value(&mut self, callee: Value, args: &[Value]) -> BsResult<Value> {
        match callee {
            Value::NativeFn {
                name,
                required_caps,
                ..
            } => {
                // A `.bsc` FunctionRef uses Value::NativeFn as a transport
                // marker, but portable functions always take precedence over
                // host natives. No external callback is required.
                if let Some(func_idx) = self.unit.functions.iter().position(|function| {
                    self.strings
                        .get(function.meta.name as usize)
                        .map(String::as_str)
                        == Some(name.as_str())
                }) {
                    return self
                        .call_function_index(func_idx, args)
                        .map(|result| result.last_value);
                }
                for cap in &required_caps {
                    if self
                        .sandbox_caps
                        .as_ref()
                        .is_some_and(|caps| !caps.contains(cap))
                    {
                        return Err(BsError::new(
                            "E-403",
                            format!("capability '{cap}' denied by sandbox"),
                        ));
                    }
                }
                self.host.call_native(&name, args)
            }
            other => Err(BsError::new(
                "BSC-VM-009",
                format!("cannot call value of type {:?}", other),
            )),
        }
    }

    /// Convert a `UiNode` from the executable unit to a render node.
    fn ui_node_to_render(&self, node: &UiNode) -> BsResult<UiRenderNode> {
        match node {
            UiNode::Element {
                tag,
                id,
                classes,
                props,
                style,
                event_handlers,
                children,
                ..
            } => {
                let tag_str = self.strings.get(*tag as usize).cloned().unwrap_or_default();
                let id_opt = id
                    .as_ref()
                    .map(|i| self.strings.get(*i as usize).cloned().unwrap_or_default());
                let classes_vec: Vec<String> = classes
                    .iter()
                    .map(|c| self.strings.get(*c as usize).cloned().unwrap_or_default())
                    .collect();
                let props_map: BTreeMap<String, Value> = props
                    .iter()
                    .map(|(n, v)| {
                        let name = self.strings.get(*n as usize).cloned().unwrap_or_default();
                        let val = self.constant_to_value(*v);
                        (name, val)
                    })
                    .collect();
                let style_map: BTreeMap<String, Value> = style
                    .iter()
                    .map(|(n, v)| {
                        let name = self.strings.get(*n as usize).cloned().unwrap_or_default();
                        let val = self.constant_to_value(*v);
                        (name, val)
                    })
                    .collect();
                let handlers: BTreeMap<String, u32> = event_handlers
                    .iter()
                    .map(|(ev, fn_idx)| {
                        let name = self.strings.get(*ev as usize).cloned().unwrap_or_default();
                        (name, *fn_idx)
                    })
                    .collect();
                Ok(UiRenderNode {
                    tag: tag_str,
                    id: id_opt,
                    classes: classes_vec,
                    props: props_map,
                    style: style_map,
                    event_handlers: handlers,
                    children: children
                        .iter()
                        .map(|child| self.ui_node_to_render(child))
                        .collect::<BsResult<Vec<_>>>()?,
                })
            }
            UiNode::Text { content } => {
                let content_str = self
                    .strings
                    .get(*content as usize)
                    .cloned()
                    .unwrap_or_default();
                Ok(UiRenderNode {
                    tag: "text".to_string(),
                    id: None,
                    classes: Vec::new(),
                    props: BTreeMap::from([("content".to_string(), Value::Str(content_str))]),
                    style: BTreeMap::new(),
                    event_handlers: BTreeMap::new(),
                    children: Vec::new(),
                })
            }
            UiNode::For { .. } | UiNode::If { .. } | UiNode::Component { .. } => Ok(UiRenderNode {
                tag: "group".to_string(),
                id: None,
                classes: Vec::new(),
                props: BTreeMap::new(),
                style: BTreeMap::new(),
                event_handlers: BTreeMap::new(),
                children: Vec::new(),
            }),
        }
    }

    /// Convert a constant index into a `Value`.
    fn constant_to_value(&self, idx: u32) -> Value {
        match self.constants.get(idx as usize) {
            Some(Constant::Unit) => Value::UnitLit,
            Some(Constant::Bool(b)) => Value::Bool(*b),
            Some(Constant::Int(i)) => Value::Int(*i),
            Some(Constant::Float(f)) => Value::Float(*f),
            Some(Constant::Decimal { mantissa, scale }) => Value::Decimal(Decimal {
                mantissa: *mantissa,
                scale: *scale,
            }),
            Some(Constant::Char(c)) => Value::Char(*c),
            Some(Constant::Str(sidx)) => Value::Str(
                self.strings
                    .get(*sidx as usize)
                    .cloned()
                    .unwrap_or_default(),
            ),
            Some(Constant::Bytes(sidx)) => Value::Bytes(
                self.strings
                    .get(*sidx as usize)
                    .cloned()
                    .unwrap_or_default()
                    .into_bytes(),
            ),
            Some(Constant::Quantity { val, unit }) => {
                let unit_name = self
                    .strings
                    .get(*unit as usize)
                    .cloned()
                    .unwrap_or_default();
                let unit = parse_unit_with_registry(
                    &unit_name,
                    &self.units,
                    bs_diagnostics::Span::new(1, 1),
                )
                .unwrap_or_else(|_| Unit::dimensionless());
                Value::Quantity { val: *val, unit }
            }
            None => Value::UnitLit,
        }
    }

    /// Decode an opcode from a byte using the authoritative `ExecutableUnit` decoder.
    fn decode_op(&self, op: u8) -> BsResult<Opcode> {
        Opcode::from_byte(op)
    }

    /// Read an unsigned LEB128 value.
    fn read_leb128(&self, data: &[u8], pos: &mut usize) -> BsResult<u64> {
        let mut result: u64 = 0;
        let mut shift = 0u32;
        loop {
            if *pos >= data.len() {
                return Err(BsError::new("BSC-VM-010", "truncated LEB128 in code"));
            }
            let byte = data[*pos];
            *pos += 1;
            if shift >= 64 || (shift == 63 && (byte & 0x7f) > 1) {
                return Err(BsError::new("BSC-VM-011", "LEB128 overflow"));
            }
            result |= ((byte & 0x7f) as u64) << shift;
            if byte & 0x80 == 0 {
                break;
            }
            shift += 7;
        }
        Ok(result)
    }

    /// Read a signed 128-bit LEB128 value used by exact decimal constants.
    fn read_sleb128_i128(&self, data: &[u8], pos: &mut usize) -> BsResult<i128> {
        let mut result: i128 = 0;
        let mut shift = 0u32;
        let mut byte: u8;
        loop {
            if *pos >= data.len() {
                return Err(BsError::new("BSC-VM-012", "truncated SLEB128 in code"));
            }
            byte = data[*pos];
            *pos += 1;
            if shift >= 128 && byte & 0x7f != 0 {
                return Err(BsError::new("BSC-VM-013", "SLEB128 overflow"));
            }
            result |= ((byte & 0x7f) as i128).wrapping_shl(shift);
            shift += 7;
            if byte & 0x80 == 0 {
                break;
            }
            if shift >= 128 {
                return Err(BsError::new("BSC-VM-013", "SLEB128 overflow"));
            }
        }
        if shift < 128 && (byte & 0x40) != 0 {
            result |= (!0i128).wrapping_shl(shift);
        }
        Ok(result)
    }

    /// Read a signed LEB128 value.
    fn read_sleb128(&self, data: &[u8], pos: &mut usize) -> BsResult<i64> {
        let mut result: i64 = 0;
        let mut shift = 0u32;
        let mut byte: u8;
        loop {
            if *pos >= data.len() {
                return Err(BsError::new("BSC-VM-012", "truncated SLEB128 in code"));
            }
            byte = data[*pos];
            *pos += 1;
            result |= ((byte & 0x7f) as i64).wrapping_shl(shift);
            shift += 7;
            if byte & 0x80 == 0 {
                break;
            }
            if shift >= 64 {
                return Err(BsError::new("BSC-VM-013", "SLEB128 overflow"));
            }
        }
        if shift < 64 && (byte & 0x40) != 0 {
            result |= (!0i64).wrapping_shl(shift);
        }
        Ok(result)
    }
}

fn is_truthy(v: &Value) -> bool {
    crate::runtime::is_truthy(v)
}

fn cmp_values(a: &Value, b: &Value) -> BsResult<std::cmp::Ordering> {
    crate::runtime::compare_vals(a, b, bs_diagnostics::Span::new(1, 1))
}

fn bin_op_add(a: Value, b: Value) -> BsResult<Value> {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => Ok(Value::Int(x.wrapping_add(y))),
        (Value::Float(x), Value::Float(y)) => Ok(Value::Float(x + y)),
        (Value::Int(x), Value::Float(y)) => Ok(Value::Float(x as f64 + y)),
        (Value::Float(x), Value::Int(y)) => Ok(Value::Float(x + y as f64)),
        (Value::Decimal(x), Value::Decimal(y)) => x
            .add(y)
            .map(Value::Decimal)
            .map_err(|e| BsError::new(e.code, e.message)),
        (Value::Str(x), Value::Str(y)) => Ok(Value::Str(format!("{x}{y}"))),
        _ => Err(BsError::new(
            "BSC-VM-014",
            "unsupported operand types for +",
        )),
    }
}

fn bin_op_sub(a: Value, b: Value) -> BsResult<Value> {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => Ok(Value::Int(x.wrapping_sub(y))),
        (Value::Float(x), Value::Float(y)) => Ok(Value::Float(x - y)),
        (Value::Int(x), Value::Float(y)) => Ok(Value::Float(x as f64 - y)),
        (Value::Float(x), Value::Int(y)) => Ok(Value::Float(x - y as f64)),
        (Value::Decimal(x), Value::Decimal(y)) => x
            .sub(y)
            .map(Value::Decimal)
            .map_err(|e| BsError::new(e.code, e.message)),
        _ => Err(BsError::new(
            "BSC-VM-015",
            "unsupported operand types for -",
        )),
    }
}

fn bin_op_mul(a: Value, b: Value) -> BsResult<Value> {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => Ok(Value::Int(x.wrapping_mul(y))),
        (Value::Float(x), Value::Float(y)) => Ok(Value::Float(x * y)),
        (Value::Int(x), Value::Float(y)) => Ok(Value::Float(x as f64 * y)),
        (Value::Float(x), Value::Int(y)) => Ok(Value::Float(x * y as f64)),
        (Value::Decimal(x), Value::Decimal(y)) => x
            .mul(y)
            .map(Value::Decimal)
            .map_err(|e| BsError::new(e.code, e.message)),
        _ => Err(BsError::new(
            "BSC-VM-016",
            "unsupported operand types for *",
        )),
    }
}

fn bin_op_div(a: Value, b: Value) -> BsResult<Value> {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => {
            if y == 0 {
                return Err(BsError::new("BSC-VM-017", "integer division by zero"));
            }
            Ok(Value::Int(x.wrapping_div(y)))
        }
        (Value::Float(x), Value::Float(y)) => {
            if y == 0.0 {
                return Err(BsError::new("BSC-VM-018", "float division by zero"));
            }
            Ok(Value::Float(x / y))
        }
        (Value::Int(x), Value::Float(y)) => {
            if y == 0.0 {
                return Err(BsError::new("BSC-VM-019", "float division by zero"));
            }
            Ok(Value::Float(x as f64 / y))
        }
        (Value::Float(x), Value::Int(y)) => {
            if y == 0 {
                return Err(BsError::new("BSC-VM-020", "float division by zero"));
            }
            Ok(Value::Float(x / y as f64))
        }
        _ => Err(BsError::new(
            "BSC-VM-021",
            "unsupported operand types for /",
        )),
    }
}

fn bin_op_mod(a: Value, b: Value) -> BsResult<Value> {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => {
            if y == 0 {
                return Err(BsError::new("BSC-VM-023", "integer modulo by zero"));
            }
            Ok(Value::Int(x.wrapping_rem(y)))
        }
        (Value::Float(x), Value::Float(y)) => Ok(Value::Float(x % y)),
        (Value::Int(x), Value::Float(y)) => Ok(Value::Float(x as f64 % y)),
        (Value::Float(x), Value::Int(y)) => Ok(Value::Float(x % y as f64)),
        _ => Err(BsError::new(
            "BSC-VM-024",
            "unsupported operand types for %",
        )),
    }
}

fn bin_op_pow(a: Value, b: Value) -> BsResult<Value> {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) if y >= 0 => Ok(Value::Int(x.wrapping_pow(y as u32))),
        (Value::Int(x), Value::Int(y)) => Ok(Value::Float((x as f64).powi(y as i32))),
        (Value::Float(x), Value::Float(y)) => Ok(Value::Float(x.powf(y))),
        (Value::Int(x), Value::Float(y)) => Ok(Value::Float((x as f64).powf(y))),
        (Value::Float(x), Value::Int(y)) => Ok(Value::Float(x.powi(y as i32))),
        _ => Err(BsError::new(
            "BSC-VM-025",
            "unsupported operand types for ^",
        )),
    }
}

fn neg_val(v: Value) -> BsResult<Value> {
    match v {
        Value::Int(i) => Ok(Value::Int(i.wrapping_neg())),
        Value::Float(f) => Ok(Value::Float(-f)),
        Value::Decimal(d) => Ok(Value::Decimal(Decimal {
            mantissa: -d.mantissa,
            scale: d.scale,
        })),
        _ => Err(BsError::new("BSC-VM-022", "cannot negate value")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    struct TestHost {
        output: Vec<String>,
        state: BTreeMap<String, Value>,
    }

    impl TestHost {
        fn new() -> Self {
            Self {
                output: Vec::new(),
                state: BTreeMap::new(),
            }
        }
    }

    impl UnitVmHost for TestHost {
        fn print(&mut self, s: &str) {
            self.output.push(s.to_string());
        }
        fn println(&mut self, s: &str) {
            self.output.push(format!("{s}\n"));
        }
        fn read_state(&mut self, name: &str) -> BsResult<Value> {
            self.state
                .get(name)
                .cloned()
                .ok_or_else(|| BsError::new("BSC-TEST-001", format!("undefined state '{name}'")))
        }
        fn write_state(&mut self, name: &str, val: Value) -> BsResult<()> {
            self.state.insert(name.to_string(), val);
            Ok(())
        }
        fn read_derived(&mut self, name: &str) -> BsResult<Value> {
            self.state
                .get(name)
                .cloned()
                .ok_or_else(|| BsError::new("BSC-TEST-002", format!("undefined derived '{name}'")))
        }
        fn begin_transaction(&mut self) {}
        fn commit_transaction(&mut self) -> BsResult<()> {
            Ok(())
        }
        fn rollback_transaction(&mut self) {}
        fn flush_effects(&mut self) -> BsResult<()> {
            Ok(())
        }
        fn check_capability(&self, _cap: &str) -> BsResult<()> {
            Ok(())
        }
        fn script_args(&self) -> &[String] {
            &[]
        }
        fn call_native(&mut self, name: &str, args: &[Value]) -> BsResult<Value> {
            if name == "add" && args.len() == 2 {
                match (&args[0], &args[1]) {
                    (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a + b)),
                    _ => Err(BsError::new("BSC-TEST-003", "add expects two ints")),
                }
            } else {
                Err(BsError::new(
                    "BSC-TEST-004",
                    format!("unknown native '{name}'"),
                ))
            }
        }
        fn render_ui_node(&mut self, _node: &UiRenderNode) -> BsResult<()> {
            Ok(())
        }
    }

    fn make_test_unit() -> ExecutableUnit {
        // Program: fn main() -> i64 { 41 + 1 }
        let code = vec![
            Opcode::ConstInt as u8,
            0x29, // 41
            Opcode::ConstInt as u8,
            0x01, // 1
            Opcode::Add as u8,
            Opcode::Return as u8,
            Opcode::Halt as u8,
        ];
        ExecutableUnit {
            header: UnitHeader {
                name: Some(0),
                entry_point: Some(0),
                source_hash: None,
                capability_grants: vec![],
            },
            strings: vec!["main".to_string()],
            constants: vec![],
            types: Vec::new(),
            functions: vec![bs_ir::executable::Function {
                meta: FunctionMeta {
                    name: 0,
                    param_count: 0,
                    local_count: 0,
                    code_offset: 0,
                    code_len: code.len() as u32,
                    uses_capabilities: vec![],
                    is_entry: true,
                },
                code,
            }],
            reactive: Vec::new(),
            capabilities: Vec::new(),
            ui_tree: Vec::new(),
            debug: Vec::new(),
            bundle: Default::default(),
        }
    }

    #[test]
    fn run_simple_addition() {
        let unit = make_test_unit();
        let host = TestHost::new();
        let mut vm = UnitVm::new(&unit, host);
        let result = vm.run_entry().unwrap();
        assert_eq!(result.last_value, Value::Int(42));
    }

    #[test]
    fn roundtrip_executable_unit() {
        let unit = make_test_unit();
        let data = bs_ir::executable::write_unit(&unit).unwrap();
        assert_eq!(&data[0..4], bs_ir::executable::MAGIC);
        let parsed = bs_ir::executable::read_unit(&data).unwrap();
        assert_eq!(parsed.functions.len(), unit.functions.len());
        assert_eq!(parsed.strings, unit.strings);
    }
}
