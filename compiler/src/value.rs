use crate::ast::{Block, Expr, Param};
use crate::diagnostic::{BsError, BsResult};
use crate::units::Unit;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq)]
pub struct CapToken {
    pub id: u64,
    pub cap_name: String,
    pub scope: Option<String>,
    pub quota_bytes: Option<u64>,
    pub ttl_s: Option<f64>,
    pub delegate_to: Option<String>,
    pub parent_id: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct StoreData {
    pub rows: Vec<(Value, Value)>,
    pub history: Vec<Vec<(Value, Value)>>,
    pub redo_stack: Vec<Vec<(Value, Value)>>,
    pub history_limit: usize,
    pub invariant: Option<Expr>,
    pub cascade: Option<(String, String)>,
}

impl StoreData {
    pub fn new(history_limit: usize) -> Self {
        Self {
            rows: Vec::new(),
            history: Vec::new(),
            redo_stack: Vec::new(),
            history_limit,
            invariant: None,
            cascade: None,
        }
    }

    pub fn snapshot(&mut self) {
        if self.history_limit == 0 {
            return;
        }
        self.history.push(self.rows.clone());
        if self.history.len() > self.history_limit {
            self.history.remove(0);
        }
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.history.pop() {
            self.redo_stack.push(self.rows.clone());
            self.rows = prev;
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo_stack.pop() {
            self.history.push(self.rows.clone());
            self.rows = next;
            true
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub enum Value {
    Int(i64),
    Float(f64),
    Quantity {
        val: f64,
        unit: Unit,
    },
    Bool(bool),
    Char(char),
    Str(String),
    Bytes(Vec<u8>),
    UnitLit,
    Uid {
        tag: String,
        id: String,
    },
    Color(String),
    Secret(Box<Value>),
    Linear(Box<Value>, Rc<RefCell<bool>>), // (inner, consumed)
    Cap(CapToken),
    Task(Box<Value>),
    Stream(Vec<Value>),
    Store(Rc<RefCell<StoreData>>),
    List(Rc<RefCell<Vec<Value>>>),
    Map(Rc<RefCell<Vec<(Value, Value)>>>),
    Set(Rc<RefCell<Vec<Value>>>),
    Tuple(Vec<Value>),
    Struct {
        name: String,
        fields: Rc<RefCell<HashMap<String, Value>>>,
        state: Option<String>,
    },
    Enum {
        enum_name: Option<String>,
        variant: String,
        fields: Vec<Value>,
    },
    Option(Option<Box<Value>>),
    Result(Result<Box<Value>, Box<Value>>),
    Closure {
        params: Vec<Param>,
        body: Expr,
        uses: Option<Vec<String>>,
        is_diff: bool,
        env: Rc<RefCell<Env>>,
        /// `@requires(State)` — method can only be called when receiver is in this state.
        requires_state: Option<String>,
        /// `@transitions(to: State)` — after the call, receiver moves to this state.
        transitions_to: Option<String>,
    },
    NativeFn {
        name: String,
        required_caps: Vec<String>,
        func: Rc<dyn Fn(Vec<Value>, &mut crate::eval::Runtime) -> BsResult<Value>>,
    },
    Module(Rc<HashMap<String, Value>>),
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.display_repr())
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::Int(a), Value::Int(b)) => a == b,
            (Value::Float(a), Value::Float(b)) => a == b,
            (Value::Int(a), Value::Float(b)) => (*a as f64) == *b,
            (Value::Float(a), Value::Int(b)) => *a == (*b as f64),
            (Value::Quantity { val: v1, unit: u1 }, Value::Quantity { val: v2, unit: u2 }) => {
                u1.compatible_with(u2) && (v1 * u1.scale - v2 * u2.scale).abs() < 1e-9
            }
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Char(a), Value::Char(b)) => a == b,
            (Value::Str(a), Value::Str(b)) => a == b,
            (Value::Bytes(a), Value::Bytes(b)) => a == b,
            (Value::UnitLit, Value::UnitLit) => true,
            (Value::Uid { tag: t1, id: i1 }, Value::Uid { tag: t2, id: i2 }) => {
                t1 == t2 && i1 == i2
            }
            (Value::Color(a), Value::Color(b)) => a == b,
            (Value::Secret(a), Value::Secret(b)) => a == b,
            (Value::Cap(a), Value::Cap(b)) => a == b,
            (Value::List(a), Value::List(b)) => *a.borrow() == *b.borrow(),
            (Value::Map(a), Value::Map(b)) => *a.borrow() == *b.borrow(),
            (Value::Set(a), Value::Set(b)) => *a.borrow() == *b.borrow(),
            (Value::Tuple(a), Value::Tuple(b)) => a == b,
            (
                Value::Struct {
                    name: n1,
                    state: s1,
                    fields: f1,
                },
                Value::Struct {
                    name: n2,
                    state: s2,
                    fields: f2,
                },
            ) => n1 == n2 && s1 == s2 && *f1.borrow() == *f2.borrow(),
            (
                Value::Enum {
                    enum_name: e1,
                    variant: v1,
                    fields: f1,
                },
                Value::Enum {
                    enum_name: e2,
                    variant: v2,
                    fields: f2,
                },
            ) => (e1.is_none() || e2.is_none() || e1 == e2) && v1 == v2 && f1 == f2,
            (Value::Option(a), Value::Option(b)) => a == b,
            (Value::Result(a), Value::Result(b)) => a == b,
            _ => false,
        }
    }
}

impl Value {
    pub fn type_name(&self) -> String {
        match self {
            Value::Int(_) => "i64".into(),
            Value::Float(_) => "f64".into(),
            Value::Quantity { unit, .. } => format!("{}", unit),
            Value::Bool(_) => "bool".into(),
            Value::Char(_) => "char".into(),
            Value::Str(_) => "str".into(),
            Value::Bytes(_) => "bytes".into(),
            Value::UnitLit => "()".into(),
            Value::Uid { tag, .. } => format!("uid<{}>", tag),
            Value::Color(_) => "color".into(),
            Value::Secret(inner) => format!("Secret<{}>", inner.type_name()),
            Value::Linear(inner, _) => format!("Linear<{}>", inner.type_name()),
            Value::Cap(c) => format!("Cap<{}>", c.cap_name),
            Value::Task(_) => "Task".into(),
            Value::Stream(_) => "Stream".into(),
            Value::Store(_) => "table".into(),
            Value::List(_) => "List".into(),
            Value::Map(_) => "Map".into(),
            Value::Set(_) => "Set".into(),
            Value::Tuple(_) => "Tuple".into(),
            Value::Struct { name, .. } => name.clone(),
            Value::Enum {
                enum_name: Some(e), ..
            } => e.clone(),
            Value::Enum { variant, .. } => variant.clone(),
            Value::Option(_) => "Option".into(),
            Value::Result(_) => "Result".into(),
            Value::Closure { .. } | Value::NativeFn { .. } => "fn".into(),
            Value::Module(_) => "module".into(),
        }
    }

    pub fn contains_secret(&self) -> bool {
        match self {
            Value::Secret(_) => true,
            Value::List(l) => l.borrow().iter().any(|v| v.contains_secret()),
            Value::Tuple(t) => t.iter().any(|v| v.contains_secret()),
            Value::Option(Some(v)) => v.contains_secret(),
            Value::Result(Ok(v)) | Value::Result(Err(v)) => v.contains_secret(),
            Value::Struct { fields, .. } => fields.borrow().values().any(|v| v.contains_secret()),
            _ => false,
        }
    }

    pub fn is_truthy(&self) -> BsResult<bool> {
        match self {
            Value::Bool(b) => Ok(*b),
            other => Err(BsError::new(
                "T-214",
                format!("expected 'bool', found {}", other.type_name()),
            )),
        }
    }

    pub fn as_f64(&self) -> BsResult<f64> {
        match self {
            Value::Int(i) => Ok(*i as f64),
            Value::Float(f) => Ok(*f),
            other => Err(BsError::new(
                "T-214",
                format!("expected number, found {}", other.type_name()),
            )),
        }
    }

    pub fn display_str(&self) -> String {
        match self {
            Value::Int(i) => i.to_string(),
            Value::Float(f) => format_float(*f),
            Value::Quantity { val, unit } => format!("{}{}", format_float(*val), unit),
            Value::Bool(b) => b.to_string(),
            Value::Char(c) => c.to_string(),
            Value::Str(s) => s.clone(),
            Value::Bytes(b) => format!("b\"{}\"", String::from_utf8_lossy(b)),
            Value::UnitLit => "()".to_string(),
            Value::Uid { id, .. } => id.clone(),
            Value::Color(c) => c.clone(),
            Value::Secret(_) => "<Secret:[redacted]>".to_string(),
            Value::Linear(inner, _) => format!("Linear({})", inner.display_repr()),
            Value::Cap(c) => format!("Cap<{}>(id:{})", c.cap_name, c.id),
            Value::Task(v) => format!("Task({})", v.display_repr()),
            Value::Stream(vs) => format!("Stream({} items)", vs.len()),
            Value::Store(s) => format!("table({} rows)", s.borrow().rows.len()),
            Value::List(items) => {
                let parts: Vec<String> = items.borrow().iter().map(|v| v.display_repr()).collect();
                format!("[{}]", parts.join(", "))
            }
            Value::Set(items) => {
                let parts: Vec<String> = items.borrow().iter().map(|v| v.display_repr()).collect();
                format!("Set({})", parts.join(", "))
            }
            Value::Map(entries) => {
                let parts: Vec<String> = entries
                    .borrow()
                    .iter()
                    .map(|(k, v)| format!("{}: {}", k.display_repr(), v.display_repr()))
                    .collect();
                if parts.is_empty() {
                    "[:]".to_string()
                } else {
                    format!("[{}]", parts.join(", "))
                }
            }
            Value::Tuple(elems) => {
                let parts: Vec<String> = elems.iter().map(|v| v.display_repr()).collect();
                format!("({})", parts.join(", "))
            }
            Value::Struct { name, state, fields } => {
                let f = fields.borrow();
                let mut keys: Vec<_> = f.keys().cloned().collect();
                keys.sort();
                let parts: Vec<String> = keys
                    .into_iter()
                    .map(|k| format!("{}: {}", k, f[&k].display_repr()))
                    .collect();
                let state_part = state
                    .as_ref()
                    .map(|s| format!(" @{}", s))
                    .unwrap_or_default();
                format!("{}{}({})", name, state_part, parts.join(", "))
            }
            Value::Enum {
                enum_name,
                variant,
                fields,
            } => {
                let prefix = match enum_name {
                    Some(e) => format!("{}.{}", e, variant),
                    None => variant.clone(),
                };
                if fields.is_empty() {
                    prefix
                } else {
                    let parts: Vec<String> = fields.iter().map(|v| v.display_repr()).collect();
                    format!("{}({})", prefix, parts.join(", "))
                }
            }
            Value::Option(Some(v)) => format!("Some({})", v.display_repr()),
            Value::Option(None) => "None".to_string(),
            Value::Result(Ok(v)) => format!("Ok({})", v.display_repr()),
            Value::Result(Err(e)) => format!("Err({})", e.display_repr()),
            Value::Closure { .. } => "<fn>".to_string(),
            Value::NativeFn { name, .. } => format!("<native fn {}>", name),
            Value::Module(_) => "<module>".to_string(),
        }
    }

    pub fn display_repr(&self) -> String {
        match self {
            Value::Str(s) => format!("{:?}", s),
            Value::Char(c) => format!("{:?}", c),
            other => other.display_str(),
        }
    }
}

pub fn format_float(v: f64) -> String {
    if (v - v.round()).abs() < 1e-12 && v.abs() < 1e15 {
        let r = v.round() as i64;
        format!("{}", r)
    } else {
        let s = format!("{:.10}", v);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

#[derive(Debug, Clone)]
pub struct Binding {
    pub value: Value,
    pub mutable: bool,
    pub is_state: bool,
}

#[derive(Debug, Clone)]
pub struct Env {
    pub vars: HashMap<String, Binding>,
    pub parent: Option<Rc<RefCell<Env>>>,
}

impl Env {
    pub fn new() -> Self {
        Self {
            vars: HashMap::new(),
            parent: None,
        }
    }

    pub fn child(parent: Rc<RefCell<Env>>) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            vars: HashMap::new(),
            parent: Some(parent),
        }))
    }

    pub fn define(&mut self, name: String, value: Value, mutable: bool, is_state: bool) {
        self.vars.insert(
            name,
            Binding {
                value,
                mutable,
                is_state,
            },
        );
    }

    pub fn get(&self, name: &str) -> Option<Binding> {
        if let Some(b) = self.vars.get(name) {
            return Some(b.clone());
        }
        if let Some(parent) = &self.parent {
            return parent.borrow().get(name);
        }
        None
    }

    pub fn assign(&mut self, name: &str, new_val: Value) -> BsResult<bool> {
        if let Some(b) = self.vars.get_mut(name) {
            if !b.mutable && !b.is_state {
                return Err(BsError::new(
                    "O-301",
                    format!("cannot assign to immutable binding '{}'", name),
                )
                .with_hint("declare with 'let mut' or 'state' if mutation is intended"));
            }
            let was_state = b.is_state;
            b.value = new_val;
            return Ok(was_state);
        }
        if let Some(parent) = &self.parent {
            return parent.borrow_mut().assign(name, new_val);
        }
        Err(BsError::new(
            "N-201",
            format!("undefined variable '{}'", name),
        ))
    }
}

#[derive(Debug, Clone)]
pub struct DerivedNode {
    pub name: String,
    pub body: Expr,
    pub env: Rc<RefCell<Env>>,
    pub cached: Option<Value>,
    pub deps: Vec<String>,
    pub dirty: bool,
}

#[derive(Debug, Clone)]
pub struct EffectNode {
    pub deps: Vec<String>,
    pub when_cond: Option<Expr>,
    pub body: Block,
    pub env: Rc<RefCell<Env>>,
}

#[derive(Debug, Clone)]
pub struct AuditRecord {
    pub kind: String,
    pub detail: String,
}

#[derive(Debug, Default, Clone)]
pub struct RevocationSet {
    pub revoked_ids: HashSet<u64>,
}
