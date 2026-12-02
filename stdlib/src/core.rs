use crate::diagnostic::{BsError, BsResult};
use crate::eval::Runtime;
use crate::units::Unit;
use crate::value::Value;
use std::cell::RefCell;
use std::rc::Rc;

pub(crate) fn native(
    name: &str,
    caps: &[&str],
    f: impl Fn(Vec<Value>, &mut Runtime) -> BsResult<Value> + 'static,
) -> Value {
    Value::NativeFn {
        name: name.to_string(),
        required_caps: caps.iter().map(|s| s.to_string()).collect(),
        func: Rc::new(f),
    }
}

// ---------------------------------------------------------------------------
// Shared helpers for the standard library. Every fallible operation returns
// `Result` (§14, rule 2), and units are preserved by quantity-aware helpers
// (§14, rule 3).
// ---------------------------------------------------------------------------

pub(crate) fn arg_at<'a>(args: &'a [Value], i: usize, function: &str) -> BsResult<&'a Value> {
    args.get(i)
        .ok_or_else(|| BsError::new("R-101", format!("{}: missing argument {}", function, i + 1)))
}

pub(crate) fn str_at<'a>(args: &'a [Value], i: usize, function: &str) -> BsResult<&'a str> {
    match arg_at(&args, i, function)? {
        Value::Str(s) => Ok(s.as_str()),
        other => Err(BsError::new(
            "T-214",
            format!("{}: expected str, found {}", function, other.type_name()),
        )),
    }
}

pub(crate) fn int_at(args: &[Value], i: usize, function: &str) -> BsResult<i64> {
    match arg_at(&args, i, function)? {
        Value::Int(n) => Ok(*n),
        other => Err(BsError::new(
            "T-214",
            format!("{}: expected i64, found {}", function, other.type_name()),
        )),
    }
}

pub(crate) fn number(v: &Value) -> BsResult<f64> {
    match v {
        Value::Int(i) => Ok(*i as f64),
        Value::Float(f) => Ok(*f),
        Value::Quantity { val, unit } => Ok(*val * unit.scale),
        other => Err(BsError::new(
            "T-214",
            format!("expected number, found {}", other.type_name()),
        )),
    }
}

/// Copy the elements of any sequence-like value into a plain `Vec`.
pub(crate) fn elements(v: &Value) -> BsResult<Vec<Value>> {
    match v {
        Value::List(items) => Ok(items.borrow().clone()),
        Value::Tuple(items) => Ok(items.clone()),
        Value::Set(items) => Ok(items.borrow().clone()),
        Value::Stream(items) => Ok(items.clone()),
        Value::Map(entries) => Ok(entries.borrow().iter().map(|(k, _)| k.clone()).collect()),
        other => Err(BsError::new(
            "T-214",
            format!("expected a sequence, found {}", other.type_name()),
        )),
    }
}

pub(crate) fn list_value(items: Vec<Value>) -> Value {
    Value::List(Rc::new(RefCell::new(items)))
}

pub(crate) fn struct_value(name: &str, fields: Vec<(&str, Value)>) -> Value {
    Value::Struct {
        name: name.to_string(),
        fields: Rc::new(RefCell::new(
            fields
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
        )),
    }
}

pub(crate) fn field(v: &Value, name: &str) -> BsResult<Value> {
    match v {
        Value::Struct { fields, .. } => fields
            .borrow()
            .get(name)
            .cloned()
            .ok_or_else(|| BsError::new("R-105", format!("missing field '{}'", name))),
        _ => Err(BsError::new("T-214", "expected a struct value")),
    }
}

pub(crate) fn ok_value(v: Value) -> Value {
    Value::Result(Ok(Box::new(v)))
}

pub(crate) fn err_value(message: impl Into<String>) -> Value {
    Value::Result(Err(Box::new(Value::Str(message.into()))))
}

/// A quantity value expressed in the given unit. Scalars pass through.
pub(crate) fn in_unit(v: &Value, unit: &Unit) -> BsResult<f64> {
    match v {
        Value::Quantity { val, unit: u } => {
            if !u.compatible_with(unit) {
                return Err(BsError::new(
                    "T-214",
                    format!("unit mismatch: expected '{}', found '{}'", unit, u),
                ));
            }
            Ok(*val * (u.scale / unit.scale))
        }
        other => number(other),
    }
}

/// Sum a sequence, preserving its dimension and display unit.
pub(crate) fn sum_values(items: &[Value], function: &str) -> BsResult<Value> {
    if items.is_empty() {
        return Ok(Value::Int(0));
    }
    let mut unit: Option<Unit> = match &items[0] {
        Value::Quantity { unit, .. } => Some(unit.clone()),
        _ => None,
    };
    let mut total = 0.0;
    for v in items {
        if let Some(u) = &unit {
            if !matches!(v, Value::Quantity { .. }) {
                unit = None;
                total = number(&items[0])?;
                total += number(v)?;
                continue;
            }
            total += in_unit(v, u)?;
        } else {
            if let Value::Quantity { unit: u, .. } = v {
                // Mixed scalar/quantity: adopt the quantity's unit.
                unit = Some(u.clone());
                total = in_unit(&items[0], u)? + in_unit(v, u)?;
            } else {
                total += number(v)?;
            }
        }
    }
    let _ = function;
    match unit {
        Some(u) if !u.is_dimensionless() => Ok(Value::Quantity {
            val: total,
            unit: u,
        }),
        _ => Ok(Value::Float(total)),
    }
}
