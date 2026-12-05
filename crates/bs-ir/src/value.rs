//! Deterministic runtime value representation, StoreData, Environments,
//! Capabilities, Audit logs, Cooperative Task handles, and `RuntimeHost` trait.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

use bs_diagnostics::{BsError, BsResult, Span};
use bs_syntax::ast::{Block, Expr, Param};
use bs_units::{Decimal, Unit};
use bs_util::json::{escape_str, JsonValue};

/// Host interface exposed by `bs-runtime::Vm` / `Runtime` to `bs-stdlib` native functions.
pub trait RuntimeHost {
    fn emit_stdout(&mut self, s: &str, newline: bool);
    fn next_cap_id(&mut self) -> u64;
    fn push_audit(&mut self, kind: String, detail: String);
    fn audit_records(&self) -> Vec<AuditRecord>;
    fn script_args(&self) -> &[String];
    fn call_value(&mut self, func: Value, args: Vec<Value>, span: Span) -> BsResult<Value>;
    fn compute_gradient(
        &mut self,
        params: &[String],
        body: &Expr,
        args: &[Value],
    ) -> BsResult<Value>;
    fn eval_unit_grad(
        &mut self,
        _gid: usize,
        _params: &[String],
        _args: &[Value],
    ) -> BsResult<Value> {
        Err(BsError::new(
            "R-106",
            "unit bytecode gradient evaluation is unsupported on this host",
        ))
    }
    fn datalog_assert(&mut self, _rel: &str, _args: Vec<Value>) -> BsResult<()> {
        Ok(())
    }
    fn datalog_query(&mut self, _rel: &str, _bound: &[Option<Value>]) -> BsResult<Vec<Value>> {
        Ok(Vec::new())
    }
    fn await_all(&mut self, tasks: Vec<Value>, span: Span) -> BsResult<Vec<Value>> {
        let mut out = Vec::with_capacity(tasks.len());
        for t in tasks {
            out.push(self.await_task_val(t, span)?);
        }
        Ok(out)
    }
    fn await_race(&mut self, tasks: Vec<Value>, span: Span) -> BsResult<Value> {
        if let Some(first) = tasks.into_iter().next() {
            return self.await_task_val(first, span);
        }
        Err(BsError::new("R-604", "await_race requires at least one task").with_span(span))
    }
    fn await_task_val(&mut self, task: Value, _span: Span) -> BsResult<Value> {
        match task {
            Value::Task(v) => Ok(*v),
            other => Ok(other),
        }
    }
    fn yield_now(&mut self) -> BsResult<()> {
        Ok(())
    }
    fn parallel_map(&mut self, items: Vec<Value>, func: Value, span: Span) -> BsResult<Vec<Value>> {
        let mut out = Vec::with_capacity(items.len());
        for it in items {
            out.push(self.call_value(func.clone(), vec![it], span)?);
        }
        Ok(out)
    }
    fn task_scope(&mut self, body: Value, span: Span) -> BsResult<Value> {
        self.call_value(body, Vec::new(), span)
    }
}

pub type NativeCallback = Rc<dyn Fn(Vec<Value>, &mut dyn RuntimeHost) -> BsResult<Value>>;

#[derive(Debug, Clone, PartialEq)]
pub struct CapToken {
    pub id: u64,
    pub cap_name: String,
    pub scope: Option<String>,
    pub quota_bytes: Option<f64>,
    pub ttl_s: Option<f64>,
    pub delegate_to: Option<String>,
    pub parent_id: Option<u64>,
    pub ancestors: Vec<u64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AuditRecord {
    pub kind: String,
    pub detail: String,
}

#[derive(Debug, Clone, Default)]
pub struct RevocationSet {
    pub revoked_cap_ids: BTreeSet<u64>,
    pub revoked_targets: BTreeSet<String>,
}

impl RevocationSet {
    pub fn revoke_id(&mut self, id: u64) {
        self.revoked_cap_ids.insert(id);
    }

    pub fn is_revoked(&self, tok: &CapToken) -> bool {
        if self.revoked_cap_ids.contains(&tok.id) {
            return true;
        }
        if let Some(pid) = tok.parent_id {
            if self.revoked_cap_ids.contains(&pid) {
                return true;
            }
        }
        tok.ancestors
            .iter()
            .any(|aid| self.revoked_cap_ids.contains(aid))
    }
}

#[derive(Debug, Clone)]
pub struct StoreData {
    pub name: String,
    pub rows: Vec<(Value, Value)>,
    pub key_field: String,
    pub max_history: usize,
    pub history: Vec<Vec<(Value, Value)>>,
    pub redo: Vec<Vec<(Value, Value)>>,
    pub invariant: Option<Expr>,
    pub invariant_chunk: Option<usize>,
    pub cascade: Option<(String, String)>,
}

impl StoreData {
    pub fn new(max_history: usize) -> Self {
        Self {
            name: String::new(),
            rows: Vec::new(),
            key_field: "id".to_string(),
            max_history,
            history: Vec::new(),
            redo: Vec::new(),
            invariant: None,
            invariant_chunk: None,
            cascade: None,
        }
    }

    pub fn snapshot(&mut self) {
        if self.max_history == 0 {
            return;
        }
        self.history.push(self.rows.clone());
        if self.history.len() > self.max_history {
            self.history.remove(0);
        }
        self.redo.clear();
    }

    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.history.pop() {
            self.redo.push(self.rows.clone());
            self.rows = prev;
            true
        } else {
            false
        }
    }

    pub fn redo_step(&mut self) -> bool {
        if let Some(next) = self.redo.pop() {
            self.history.push(self.rows.clone());
            self.rows = next;
            true
        } else {
            false
        }
    }
}

/// Metadata for a struct field (default expression + optional compiled default chunk).
#[derive(Debug, Clone)]
pub struct FieldInfo {
    pub name: String,
    pub default: Option<Expr>,
    pub default_chunk: Option<usize>,
}

/// Metadata for an enum variant.
#[derive(Debug, Clone)]
pub struct VariantInfo {
    pub name: String,
    pub arity: usize,
}

/// Cooperative async task state for `start(...)`, `await`, `cancel(...)`, `await_or_cancelled(...)`.
#[derive(Clone, Debug)]
pub enum TaskState {
    Pending {
        chunk_id: usize,
        env: Rc<RefCell<Env>>,
        upvalues: Vec<Rc<RefCell<Binding>>>,
    },
    Completed(Value),
    Cancelled,
    Failed(BsError),
}

#[derive(Clone)]
pub enum Value {
    UnitLit,
    Bool(bool),
    Int(i64),
    Float(f64),
    Decimal(Decimal),
    Char(char),
    Str(String),
    Bytes(Vec<u8>),
    Quantity {
        val: f64,
        unit: Unit,
    },
    Vec(Vec<Value>),
    Color(String),
    List(Rc<RefCell<Vec<Value>>>),
    Tuple(Vec<Value>),
    Map(Rc<RefCell<Vec<(Value, Value)>>>),
    Set(Rc<RefCell<Vec<Value>>>),
    Stream(Vec<Value>),
    Struct {
        name: String,
        fields: Rc<RefCell<BTreeMap<String, Value>>>,
        state: Rc<RefCell<Option<String>>>,
    },
    Enum {
        name: String,
        variant: String,
        fields: Vec<Value>,
    },
    Option(Option<Box<Value>>),
    Result(Result<Box<Value>, Box<Value>>),
    Store(Rc<RefCell<StoreData>>),
    Linear(Box<Value>, Rc<RefCell<bool>>),
    Secret(Box<Value>),
    Tainted(Box<Value>),
    Uid {
        tag: String,
        id: String,
    },
    Task(Box<Value>),
    TaskHandle(u64, Rc<RefCell<TaskState>>),
    Cap(CapToken),
    Closure {
        params: Vec<Param>,
        body: Box<Expr>,
        chunk_id: Option<usize>,
        upvalues: Vec<Rc<RefCell<Binding>>>,
        env: Rc<RefCell<Env>>,
        is_async: bool,
        uses: Option<Vec<String>>,
        requires_state: Option<String>,
        transitions_to: Option<String>,
    },
    NativeFn {
        name: String,
        required_caps: Vec<String>,
        func: NativeCallback,
    },
    Module(Rc<HashMap<String, Value>>),
}

impl std::fmt::Debug for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.display_repr())
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::UnitLit, Value::UnitLit) => true,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Int(a), Value::Int(b)) => a == b,
            (Value::Float(a), Value::Float(b)) => {
                if a.is_nan() && b.is_nan() {
                    true
                } else {
                    (a - b).abs() < 1e-12
                }
            }
            (Value::Int(a), Value::Float(b)) => ((*a as f64) - b).abs() < 1e-12,
            (Value::Float(a), Value::Int(b)) => (a - (*b as f64)).abs() < 1e-12,
            (Value::Decimal(a), Value::Decimal(b)) => a == b,
            (Value::Char(a), Value::Char(b)) => a == b,
            (Value::Str(a), Value::Str(b)) => a == b,
            (Value::Bytes(a), Value::Bytes(b)) => a == b,
            (Value::Quantity { val: v1, unit: u1 }, Value::Quantity { val: v2, unit: u2 }) => {
                u1.same_dimension(u2) && ((*v1 * u1.scale) - (*v2 * u2.scale)).abs() < 1e-9
            }
            (Value::Vec(a), Value::Vec(b)) => a == b,
            (Value::Color(a), Value::Color(b)) => a == b,
            (Value::List(a), Value::List(b)) => *a.borrow() == *b.borrow(),
            (Value::Tuple(a), Value::Tuple(b)) => a == b,
            (Value::Map(a), Value::Map(b)) => *a.borrow() == *b.borrow(),
            (Value::Set(a), Value::Set(b)) => *a.borrow() == *b.borrow(),
            (Value::Stream(a), Value::Stream(b)) => a == b,
            (
                Value::Struct {
                    name: n1,
                    fields: f1,
                    state: s1,
                },
                Value::Struct {
                    name: n2,
                    fields: f2,
                    state: s2,
                },
            ) => n1 == n2 && *f1.borrow() == *f2.borrow() && *s1.borrow() == *s2.borrow(),
            (
                Value::Enum {
                    name: n1,
                    variant: v1,
                    fields: f1,
                },
                Value::Enum {
                    name: n2,
                    variant: v2,
                    fields: f2,
                },
            ) => n1 == n2 && v1 == v2 && f1 == f2,
            (Value::Option(a), Value::Option(b)) => a == b,
            (Value::Result(a), Value::Result(b)) => a == b,
            (Value::Uid { tag: t1, id: i1 }, Value::Uid { tag: t2, id: i2 }) => {
                t1 == t2 && i1 == i2
            }
            (Value::Task(a), Value::Task(b)) => a == b,
            (Value::TaskHandle(a, _), Value::TaskHandle(b, _)) => a == b,
            (Value::Cap(a), Value::Cap(b)) => a == b,
            _ => false,
        }
    }
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::UnitLit => "()",
            Value::Bool(_) => "bool",
            Value::Int(_) => "i64",
            Value::Float(_) => "f64",
            Value::Decimal(_) => "decimal",
            Value::Char(_) => "char",
            Value::Str(_) => "str",
            Value::Bytes(_) => "bytes",
            Value::Quantity { .. } => "Quantity",
            Value::Vec(_) => "Vec",
            Value::Color(_) => "Color",
            Value::List(_) => "List",
            Value::Tuple(_) => "Tuple",
            Value::Map(_) => "Map",
            Value::Set(_) => "Set",
            Value::Stream(_) => "Stream",
            Value::Struct { .. } => "Struct",
            Value::Enum { .. } => "Enum",
            Value::Option(_) => "Option",
            Value::Result(_) => "Result",
            Value::Store(_) => "Store",
            Value::Linear(_, _) => "Linear",
            Value::Secret(_) => "Secret",
            Value::Tainted(_) => "Tainted",
            Value::Uid { .. } => "uid",
            Value::Task(_) | Value::TaskHandle(_, _) => "Task",
            Value::Cap(_) => "Cap",
            Value::Closure { .. } | Value::NativeFn { .. } => "fn",
            Value::Module(_) => "Module",
        }
    }

    pub fn contains_secret(&self) -> bool {
        match self {
            Value::Secret(_) => true,
            Value::Option(Some(inner)) | Value::Task(inner) | Value::Linear(inner, _) => {
                inner.contains_secret()
            }
            Value::Result(Ok(v)) | Value::Result(Err(v)) => v.contains_secret(),
            Value::List(l) | Value::Set(l) => l.borrow().iter().any(|x| x.contains_secret()),
            Value::Tuple(xs) | Value::Vec(xs) | Value::Stream(xs) => {
                xs.iter().any(|x| x.contains_secret())
            }
            Value::Map(m) => m
                .borrow()
                .iter()
                .any(|(k, v)| k.contains_secret() || v.contains_secret()),
            Value::Struct { fields, .. } => fields.borrow().values().any(|v| v.contains_secret()),
            Value::Enum { fields, .. } => fields.iter().any(|v| v.contains_secret()),
            _ => false,
        }
    }

    pub fn as_f64(&self) -> BsResult<f64> {
        match self {
            Value::Int(i) => Ok(*i as f64),
            Value::Float(f) => Ok(*f),
            Value::Decimal(d) => Ok(d.as_f64()),
            Value::Quantity { val, .. } => Ok(*val),
            Value::Str(s) => s
                .trim()
                .parse::<f64>()
                .map_err(|_| BsError::new("R-102", format!("cannot parse '{s}' as f64"))),
            Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
            other => Err(BsError::new(
                "R-102",
                format!("cannot convert {} to f64", other.type_name()),
            )),
        }
    }

    pub fn is_truthy(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Int(i) => *i != 0,
            Value::Option(opt) => opt.is_some(),
            _ => false,
        }
    }

    pub fn display_str(&self) -> String {
        match self {
            Value::UnitLit => "()".to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Int(n) => n.to_string(),
            Value::Float(f) => format_float(*f),
            Value::Decimal(d) => d.to_string(),
            Value::Char(c) => c.to_string(),
            Value::Str(s) => s.clone(),
            Value::Bytes(b) => format!("b\"{}\"", String::from_utf8_lossy(b)),
            Value::Quantity { val, unit } => format!("{}{}", format_float(*val), unit),
            Value::Color(c) => c.clone(),
            Value::Uid { id, .. } => id.clone(),
            _ => self.display_repr(),
        }
    }

    pub fn display_repr(&self) -> String {
        match self {
            Value::UnitLit => "()".to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Int(n) => n.to_string(),
            Value::Float(f) => format_float(*f),
            Value::Decimal(d) => d.to_string(),
            Value::Char(c) => format!("'{c}'"),
            Value::Str(s) => format!("{s:?}"),
            Value::Bytes(b) => format!("Bytes({})", b.len()),
            Value::Quantity { val, unit } => format!("{}{}", format_float(*val), unit),
            Value::Vec(xs) => {
                let s: Vec<String> = xs.iter().map(|x| x.display_str()).collect();
                format!("[{}]", s.join(", "))
            }
            Value::Color(c) => c.clone(),
            Value::List(xs) => {
                let s: Vec<String> = xs.borrow().iter().map(|x| x.display_repr()).collect();
                format!("[{}]", s.join(", "))
            }
            Value::Tuple(xs) => {
                let s: Vec<String> = xs.iter().map(|x| x.display_repr()).collect();
                format!("({})", s.join(", "))
            }
            Value::Map(m) => {
                let s: Vec<String> = m
                    .borrow()
                    .iter()
                    .map(|(k, v)| format!("{}: {}", k.display_repr(), v.display_repr()))
                    .collect();
                format!("[{}]", s.join(", "))
            }
            Value::Set(s) => {
                let ps: Vec<String> = s.borrow().iter().map(|x| x.display_repr()).collect();
                format!("Set({})", ps.join(", "))
            }
            Value::Stream(s) => format!("Stream({})", s.len()),
            Value::Struct {
                name,
                fields,
                state,
            } => {
                let fs: Vec<String> = fields
                    .borrow()
                    .iter()
                    .map(|(k, v)| format!("{k}: {}", v.display_repr()))
                    .collect();
                if let Some(st) = &*state.borrow() {
                    format!("{name}@{st}({})", fs.join(", "))
                } else {
                    format!("{name}({})", fs.join(", "))
                }
            }
            Value::Enum {
                name,
                variant,
                fields,
            } => {
                if fields.is_empty() {
                    format!("{name}.{variant}")
                } else {
                    let fs: Vec<String> = fields.iter().map(|x| x.display_repr()).collect();
                    format!("{name}.{variant}({})", fs.join(", "))
                }
            }
            Value::Option(None) => "None".to_string(),
            Value::Option(Some(v)) => format!("Some({})", v.display_repr()),
            Value::Result(Ok(v)) => format!("Ok({})", v.display_repr()),
            Value::Result(Err(v)) => format!("Err({})", v.display_repr()),
            Value::Store(st) => format!("Store({} rows)", st.borrow().rows.len()),
            Value::Linear(inner, consumed) => {
                if *consumed.borrow() {
                    "Linear(<consumed>)".to_string()
                } else {
                    format!("Linear({})", inner.display_repr())
                }
            }
            Value::Secret(_) => "Secret(<redacted>)".to_string(),
            Value::Tainted(v) => format!("Tainted({})", v.display_repr()),
            Value::Uid { tag, id } => format!("uid<{tag}>({id})"),
            Value::Task(_) | Value::TaskHandle(_, _) => "Task(...)".to_string(),
            Value::Cap(c) => format!("Cap<{}>(#{})", c.cap_name, c.id),
            Value::Closure { .. } => "<closure>".to_string(),
            Value::NativeFn { name, .. } => format!("<fn {name}>"),
            Value::Module(_) => "<module>".to_string(),
        }
    }
}

pub fn format_float(f: f64) -> String {
    if f.is_nan() {
        "NaN".to_string()
    } else if f.is_infinite() {
        if f.is_sign_positive() {
            "Infinity".to_string()
        } else {
            "-Infinity".to_string()
        }
    } else if (f - f.round()).abs() < 1e-12 && f.abs() < 1e12 {
        format!("{f}")
    } else {
        let s = format!("{f:.10}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Serialize a `Value` to JSON deterministically (redacting `Secret<T>`).
pub fn to_json_string(v: &Value) -> String {
    match v {
        Value::UnitLit | Value::Option(None) => "null".to_string(),
        Value::Option(Some(x)) => to_json_string(x),
        Value::Result(Ok(x)) => to_json_string(x),
        Value::Result(Err(err)) => format!("{{\"__error__\":{}}}", to_json_string(err)),
        Value::Bool(b) => b.to_string(),
        Value::Int(i) => i.to_string(),
        Value::Float(f) => {
            if f.is_nan() || f.is_infinite() {
                "null".to_string()
            } else {
                format_float(*f)
            }
        }
        Value::Decimal(d) => d.to_string(),
        Value::Quantity { val, unit } => format!("\"{}{}\"", format_float(*val), unit),
        Value::Str(s) => format!("\"{}\"", escape_str(s)),
        Value::Uid { id, .. } => format!("\"{}\"", escape_str(id)),
        Value::Char(c) => format!("\"{}\"", escape_str(&c.to_string())),
        Value::Bytes(b) => {
            let hex: String = b.iter().map(|byte| format!("{byte:02x}")).collect();
            format!("\"{{bytes:{hex}}}\"")
        }
        Value::Secret(_) => "\"<redacted>\"".to_string(),
        Value::List(l) => {
            let items: Vec<String> = l.borrow().iter().map(to_json_string).collect();
            format!("[{}]", items.join(", "))
        }
        Value::Tuple(t) => {
            let items: Vec<String> = t.iter().map(to_json_string).collect();
            format!("[{}]", items.join(", "))
        }
        Value::Map(m) => {
            let items: Vec<String> = m
                .borrow()
                .iter()
                .map(|(k, v)| {
                    format!(
                        "\"{}\": {}",
                        escape_str(&k.display_str()),
                        to_json_string(v)
                    )
                })
                .collect();
            format!("{{{}}}", items.join(", "))
        }
        Value::Struct { fields, .. } => {
            let f = fields.borrow();
            let items: Vec<String> = f
                .iter()
                .map(|(k, v)| format!("\"{}\": {}", escape_str(k), to_json_string(v)))
                .collect();
            format!("{{{}}}", items.join(", "))
        }
        other => format!("\"{}\"", escape_str(&other.display_repr())),
    }
}

/// Convert `bs_util::json::JsonValue` into a BetterScript `Value`.
pub fn json_to_value(j: JsonValue) -> Value {
    match j {
        JsonValue::Null => Value::UnitLit,
        JsonValue::Bool(b) => Value::Bool(b),
        JsonValue::Int(n) => Value::Int(n),
        JsonValue::Float(f) => Value::Float(f),
        JsonValue::Str(s) => Value::Str(s),
        JsonValue::Array(xs) => Value::List(Rc::new(RefCell::new(
            xs.into_iter().map(json_to_value).collect(),
        ))),
        JsonValue::Object(m) => Value::Map(Rc::new(RefCell::new(
            m.into_iter()
                .map(|(k, v)| (Value::Str(k), json_to_value(v)))
                .collect(),
        ))),
    }
}

/// Parse JSON text into a BetterScript `Value`.
pub fn parse_json_value(s: &str) -> Result<Value, String> {
    bs_util::json::parse(s).map(json_to_value)
}

#[derive(Debug, Clone)]
pub struct Binding {
    pub val: Value,
    pub mutable: bool,
    pub is_state: bool,
    pub refined_type: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Env {
    pub parent: Option<Rc<RefCell<Env>>>,
    pub bindings: BTreeMap<String, Binding>,
}

impl Env {
    pub fn new(parent: Option<Rc<RefCell<Env>>>) -> Self {
        Self {
            parent,
            bindings: BTreeMap::new(),
        }
    }

    pub fn child(parent: Rc<RefCell<Env>>) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            parent: Some(parent),
            bindings: BTreeMap::new(),
        }))
    }

    pub fn define(&mut self, name: String, val: Value, mutable: bool, is_state: bool) {
        self.bindings.insert(
            name,
            Binding {
                val,
                mutable,
                is_state,
                refined_type: None,
            },
        );
    }

    pub fn define_refined(
        &mut self,
        name: String,
        val: Value,
        mutable: bool,
        is_state: bool,
        refined_type: Option<String>,
    ) {
        self.bindings.insert(
            name,
            Binding {
                val,
                mutable,
                is_state,
                refined_type,
            },
        );
    }

    pub fn get(&self, name: &str) -> Option<(Value, bool)> {
        if let Some(b) = self.bindings.get(name) {
            return Some((b.val.clone(), b.is_state));
        }
        if let Some(p) = &self.parent {
            return p.borrow().get(name);
        }
        None
    }

    pub fn get_val(&self, name: &str) -> Option<Value> {
        self.get(name).map(|(v, _)| v)
    }

    pub fn get_binding(&self, name: &str) -> Option<Binding> {
        if let Some(b) = self.bindings.get(name) {
            return Some(b.clone());
        }
        if let Some(p) = &self.parent {
            return p.borrow().get_binding(name);
        }
        None
    }

    pub fn assign(&mut self, name: &str, val: Value) -> Result<bool, &'static str> {
        if let Some(b) = self.bindings.get_mut(name) {
            if !b.mutable && !b.is_state {
                return Err("immutable binding");
            }
            b.val = val;
            return Ok(b.is_state);
        }
        if let Some(p) = &self.parent {
            return p.borrow_mut().assign(name, val);
        }
        Err("undefined binding")
    }
}

#[derive(Debug, Clone)]
pub struct DerivedNode {
    pub name: String,
    pub body: Expr,
    pub chunk_id: Option<usize>,
    pub upvalues: Vec<Rc<RefCell<Binding>>>,
    pub cached: Option<Value>,
    pub deps: BTreeSet<String>,
    pub env: Rc<RefCell<Env>>,
}

#[derive(Debug, Clone)]
pub struct EffectNode {
    pub deps: Vec<String>,
    pub when_cond: Option<Expr>,
    pub when_chunk: Option<usize>,
    pub when_upvalues: Vec<Rc<RefCell<Binding>>>,
    pub body: Block,
    pub body_chunk: Option<usize>,
    pub body_upvalues: Vec<Rc<RefCell<Binding>>>,
    pub env: Rc<RefCell<Env>>,
}

/// Thread-safe immutable value snapshot for zero-race multi-core parallel execution of pure tasks.
#[derive(Debug, Clone, PartialEq)]
pub enum SendValue {
    UnitLit,
    Bool(bool),
    Int(i64),
    Float(f64),
    Decimal(Decimal),
    Char(char),
    Str(String),
    Bytes(Vec<u8>),
    Quantity {
        val: f64,
        unit: Unit,
    },
    Vec(Vec<SendValue>),
    Color(String),
    List(Vec<SendValue>),
    Tuple(Vec<SendValue>),
    Map(Vec<(SendValue, SendValue)>),
    Set(Vec<SendValue>),
    Stream(Vec<SendValue>),
    Struct {
        name: String,
        fields: BTreeMap<String, SendValue>,
        state: Option<String>,
    },
    Enum {
        name: String,
        variant: String,
        fields: Vec<SendValue>,
    },
    Option(Option<Box<SendValue>>),
    Result(Result<Box<SendValue>, Box<SendValue>>),
    Uid {
        tag: String,
        id: String,
    },
}

impl Value {
    /// Convert a pure value into a `Send + Sync` transfer value for multi-core worker pools.
    pub fn to_send(&self) -> Result<SendValue, String> {
        match self {
            Value::UnitLit => Ok(SendValue::UnitLit),
            Value::Bool(b) => Ok(SendValue::Bool(*b)),
            Value::Int(i) => Ok(SendValue::Int(*i)),
            Value::Float(f) => Ok(SendValue::Float(*f)),
            Value::Decimal(d) => Ok(SendValue::Decimal(*d)),
            Value::Char(c) => Ok(SendValue::Char(*c)),
            Value::Str(s) => Ok(SendValue::Str(s.clone())),
            Value::Bytes(b) => Ok(SendValue::Bytes(b.clone())),
            Value::Quantity { val, unit } => Ok(SendValue::Quantity {
                val: *val,
                unit: unit.clone(),
            }),
            Value::Vec(xs) => Ok(SendValue::Vec(
                xs.iter().map(Value::to_send).collect::<Result<_, _>>()?,
            )),
            Value::Color(c) => Ok(SendValue::Color(c.clone())),
            Value::List(xs) => Ok(SendValue::List(
                xs.borrow()
                    .iter()
                    .map(Value::to_send)
                    .collect::<Result<_, _>>()?,
            )),
            Value::Tuple(xs) => Ok(SendValue::Tuple(
                xs.iter().map(Value::to_send).collect::<Result<_, _>>()?,
            )),
            Value::Map(m) => {
                let mut out = Vec::new();
                for (k, v) in m.borrow().iter() {
                    out.push((k.to_send()?, v.to_send()?));
                }
                Ok(SendValue::Map(out))
            }
            Value::Set(xs) => Ok(SendValue::Set(
                xs.borrow()
                    .iter()
                    .map(Value::to_send)
                    .collect::<Result<_, _>>()?,
            )),
            Value::Stream(xs) => Ok(SendValue::Stream(
                xs.iter().map(Value::to_send).collect::<Result<_, _>>()?,
            )),
            Value::Struct {
                name,
                fields,
                state,
            } => {
                let mut out = BTreeMap::new();
                for (k, v) in fields.borrow().iter() {
                    out.insert(k.clone(), v.to_send()?);
                }
                Ok(SendValue::Struct {
                    name: name.clone(),
                    fields: out,
                    state: state.borrow().clone(),
                })
            }
            Value::Enum {
                name,
                variant,
                fields,
            } => Ok(SendValue::Enum {
                name: name.clone(),
                variant: variant.clone(),
                fields: fields
                    .iter()
                    .map(Value::to_send)
                    .collect::<Result<_, _>>()?,
            }),
            Value::Option(o) => Ok(SendValue::Option(match o {
                Some(inner) => Some(Box::new(inner.to_send()?)),
                None => None,
            })),
            Value::Result(r) => Ok(SendValue::Result(match r {
                Ok(ok) => Ok(Box::new(ok.to_send()?)),
                Err(er) => Err(Box::new(er.to_send()?)),
            })),
            Value::Uid { tag, id } => Ok(SendValue::Uid {
                tag: tag.clone(),
                id: id.clone(),
            }),
            other => Err(format!(
                "cannot transfer non-pure value of type {} across worker threads",
                other.type_name()
            )),
        }
    }
}

impl SendValue {
    /// Materialize a thread-safe `SendValue` back into a VM `Value`.
    pub fn into_value(self) -> Value {
        match self {
            SendValue::UnitLit => Value::UnitLit,
            SendValue::Bool(b) => Value::Bool(b),
            SendValue::Int(i) => Value::Int(i),
            SendValue::Float(f) => Value::Float(f),
            SendValue::Decimal(d) => Value::Decimal(d),
            SendValue::Char(c) => Value::Char(c),
            SendValue::Str(s) => Value::Str(s),
            SendValue::Bytes(b) => Value::Bytes(b),
            SendValue::Quantity { val, unit } => Value::Quantity { val, unit },
            SendValue::Vec(xs) => {
                Value::Vec(xs.into_iter().map(SendValue::into_value).collect())
            }
            SendValue::Color(c) => Value::Color(c),
            SendValue::List(xs) => Value::List(Rc::new(RefCell::new(
                xs.into_iter().map(SendValue::into_value).collect(),
            ))),
            SendValue::Tuple(xs) => {
                Value::Tuple(xs.into_iter().map(SendValue::into_value).collect())
            }
            SendValue::Map(m) => Value::Map(Rc::new(RefCell::new(
                m.into_iter()
                    .map(|(k, v)| (k.into_value(), v.into_value()))
                    .collect(),
            ))),
            SendValue::Set(xs) => Value::Set(Rc::new(RefCell::new(
                xs.into_iter().map(SendValue::into_value).collect(),
            ))),
            SendValue::Stream(xs) => {
                Value::Stream(xs.into_iter().map(SendValue::into_value).collect())
            }
            SendValue::Struct {
                name,
                fields,
                state,
            } => Value::Struct {
                name,
                fields: Rc::new(RefCell::new(
                    fields
                        .into_iter()
                        .map(|(k, v)| (k, v.into_value()))
                        .collect(),
                )),
                state: Rc::new(RefCell::new(state)),
            },
            SendValue::Enum {
                name,
                variant,
                fields,
            } => Value::Enum {
                name,
                variant,
                fields: fields.into_iter().map(SendValue::into_value).collect(),
            },
            SendValue::Option(o) => {
                Value::Option(o.map(|inner| Box::new(inner.into_value())))
            }
            SendValue::Result(r) => Value::Result(match r {
                Ok(ok) => Ok(Box::new(ok.into_value())),
                Err(er) => Err(Box::new(er.into_value())),
            }),
            SendValue::Uid { tag, id } => Value::Uid { tag, id },
        }
    }
}
