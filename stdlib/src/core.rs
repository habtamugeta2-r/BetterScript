use bs_diagnostics::{BsError, BsResult, Span};
use bs_ir::value::{RuntimeHost, Value};
use bs_units::Unit;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub(crate) fn native(
    name: &str,
    caps: &[&str],
    f: impl Fn(Vec<Value>, &mut dyn RuntimeHost) -> BsResult<Value> + 'static,
) -> Value {
    Value::NativeFn {
        name: name.to_string(),
        required_caps: caps.iter().map(|s| s.to_string()).collect(),
        func: Rc::new(f),
    }
}

pub(crate) fn arg_at<'a>(args: &'a [Value], i: usize, function: &str) -> BsResult<&'a Value> {
    args.get(i)
        .ok_or_else(|| BsError::new("R-101", format!("{function}: missing argument {}", i + 1)))
}

pub(crate) fn str_at<'a>(args: &'a [Value], i: usize, function: &str) -> BsResult<&'a str> {
    match arg_at(args, i, function)? {
        Value::Str(s) => Ok(s.as_str()),
        other => Err(BsError::new(
            "T-214",
            format!("{function}: expected str, found {}", other.type_name()),
        )),
    }
}

pub(crate) fn int_at(args: &[Value], i: usize, function: &str) -> BsResult<i64> {
    match arg_at(args, i, function)? {
        Value::Int(n) => Ok(*n),
        other => Err(BsError::new(
            "T-214",
            format!("{function}: expected i64, found {}", other.type_name()),
        )),
    }
}

pub(crate) fn as_bool(v: &Value) -> BsResult<bool> {
    match v {
        Value::Bool(b) => Ok(*b),
        other => Err(BsError::new(
            "T-214",
            format!("expected 'bool', found {}", other.type_name()),
        )),
    }
}

pub(crate) fn number(v: &Value) -> BsResult<f64> {
    match v {
        Value::Int(i) => Ok(*i as f64),
        Value::Float(f) => Ok(*f),
        Value::Decimal(d) => Ok(d.as_f64()),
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
        state: Rc::new(RefCell::new(None)),
    }
}

pub(crate) fn field(v: &Value, name: &str) -> BsResult<Value> {
    match v {
        Value::Struct { fields, .. } => fields
            .borrow()
            .get(name)
            .cloned()
            .ok_or_else(|| BsError::new("R-105", format!("missing field '{name}'"))),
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
                    format!("unit mismatch: expected '{unit}', found '{u}'"),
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
                total = number(&items[0])? + number(v)?;
                continue;
            }
            total += in_unit(v, u)?;
        } else if let Value::Quantity { unit: u, .. } = v {
            unit = Some(u.clone());
            total = in_unit(&items[0], u)? + in_unit(v, u)?;
        } else {
            total += number(v)?;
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

fn build_handler_module(
    cap_name: &'static str,
    policy: &str,
    scope: Option<Vec<String>>,
    quota_bytes: Option<f64>,
    rate_hz: Option<f64>,
    ops: &'static [&'static str],
    base_ops: HashMap<String, Value>,
) -> Value {
    let mut h = HashMap::new();
    h.insert("__cap_name".into(), Value::Str(cap_name.into()));
    h.insert("__cap_policy".into(), Value::Str(policy.into()));

    if let Some(ref sc) = scope {
        h.insert(
            "__cap_scope".into(),
            list_value(sc.iter().cloned().map(Value::Str).collect()),
        );
    }
    if let Some(q) = quota_bytes {
        h.insert("__cap_quota".into(), Value::Float(q));
    }
    if let Some(r) = rate_hz {
        h.insert("__cap_rate".into(), Value::Float(r));
    }

    if policy == "deny" {
        for op in ops {
            let msg = format!("CapabilityDenied: {cap_name}.{op} is denied by handler");
            let fn_name = format!("{cap_name}.deny.{op}");
            h.insert(
                (*op).into(),
                native(&fn_name, &[], move |_, _| {
                    Err(BsError::new("E-403", msg.clone()))
                }),
            );
        }
    } else {
        for (k, v) in &base_ops {
            if k.starts_with("__cap_")
                || matches!(
                    k.as_str(),
                    "deny"
                        | "scoped"
                        | "ephemeral"
                        | "rate"
                        | "trace"
                        | "record"
                        | "replay"
                        | "mock"
                )
            {
                continue;
            }
            if let Some(ref allowed_scopes) = scope {
                let sc = allowed_scopes.clone();
                let inner = v.clone();
                let cname = cap_name.to_string();
                let op_name = k.clone();
                let fn_name = format!("{cap_name}.scoped.{k}");
                h.insert(
                    k.clone(),
                    native(&fn_name, &[], move |args, rt| {
                        if let Some(target) = args.first().map(|a| a.display_str()) {
                            let permitted = sc
                                .iter()
                                .any(|pat| pat == &target || target.contains(pat.as_str()));
                            if !permitted {
                                return Err(BsError::new(
                                    "E-403",
                                    format!(
                                        "CapabilityDenied: {cname}.{op_name} target '{target}' outside scoped authority {sc:?}"
                                    ),
                                ));
                            }
                        }
                        rt.call_value(inner.clone(), args, Span::new(1, 1))
                    }),
                );
            } else {
                h.insert(k.clone(), v.clone());
            }
        }
    }

    attach_handler_combinators(&mut h, cap_name, ops, scope, quota_bytes, rate_hz);
    Value::Module(Rc::new(h))
}

fn parse_scope_list(args: &[Value]) -> Vec<String> {
    let mut out = Vec::new();
    for a in args {
        match a {
            Value::List(l) => {
                for item in l.borrow().iter() {
                    out.push(item.display_str());
                }
            }
            other => out.push(other.display_str()),
        }
    }
    out
}

fn attach_handler_combinators(
    target: &mut HashMap<String, Value>,
    cap_name: &'static str,
    ops: &'static [&'static str],
    existing_scope: Option<Vec<String>>,
    existing_quota: Option<f64>,
    existing_rate: Option<f64>,
) {
    let base_snapshot = target.clone();

    target.insert(
        "deny".into(),
        native(&format!("{cap_name}.deny"), &[], move |_, _| {
            Ok(build_handler_module(
                cap_name,
                "deny",
                None,
                None,
                None,
                ops,
                HashMap::new(),
            ))
        }),
    );

    let snap_scoped = base_snapshot.clone();
    let prev_scope = existing_scope.clone();
    target.insert(
        "scoped".into(),
        native(&format!("{cap_name}.scoped"), &[], move |args, _| {
            let requested = parse_scope_list(&args);
            if requested.iter().any(|s| s == "*") {
                return Err(BsError::new(
                    "E-402",
                    format!("{cap_name}.scoped cannot grant wildcard '*'"),
                ));
            }
            if let Some(ref outer) = prev_scope {
                for item in &requested {
                    if !outer.iter().any(|o| item == o || item.contains(o.as_str())) {
                        return Err(BsError::new(
                            "E-402",
                            format!(
                                "handler widens authority: '{item}' is outside outer scope {outer:?}"
                            ),
                        ));
                    }
                }
            }
            Ok(build_handler_module(
                cap_name,
                "scoped",
                Some(requested),
                existing_quota,
                existing_rate,
                ops,
                snap_scoped.clone(),
            ))
        }),
    );

    let snap_eph = base_snapshot.clone();
    let prev_sc_eph = existing_scope.clone();
    target.insert(
        "ephemeral".into(),
        native(&format!("{cap_name}.ephemeral"), &[], move |args, _| {
            let quota = args.first().and_then(|v| number(v).ok());
            if let (Some(outer_q), Some(inner_q)) = (existing_quota, quota) {
                if inner_q > outer_q {
                    return Err(BsError::new(
                        "E-402",
                        format!(
                            "handler widens authority: quota {inner_q} exceeds parent {outer_q}"
                        ),
                    ));
                }
            }
            Ok(build_handler_module(
                cap_name,
                "ephemeral",
                prev_sc_eph.clone(),
                quota.or(existing_quota),
                existing_rate,
                ops,
                snap_eph.clone(),
            ))
        }),
    );

    let snap_rate = base_snapshot.clone();
    let prev_sc_rate = existing_scope.clone();
    target.insert(
        "rate".into(),
        native(&format!("{cap_name}.rate"), &[], move |args, _| {
            let hz = args.first().and_then(|v| number(v).ok());
            if let (Some(outer_r), Some(inner_r)) = (existing_rate, hz) {
                if inner_r > outer_r {
                    return Err(BsError::new(
                        "E-402",
                        format!(
                            "handler widens authority: rate {inner_r} exceeds parent {outer_r}"
                        ),
                    ));
                }
            }
            Ok(build_handler_module(
                cap_name,
                "rate",
                prev_sc_rate.clone(),
                existing_quota,
                hz.or(existing_rate),
                ops,
                snap_rate.clone(),
            ))
        }),
    );

    for mode in ["trace", "record", "replay"] {
        let snap_m = base_snapshot.clone();
        let prev_sc_m = existing_scope.clone();
        target.insert(
            mode.into(),
            native(&format!("{cap_name}.{mode}"), &[], move |_, _| {
                Ok(build_handler_module(
                    cap_name,
                    mode,
                    prev_sc_m.clone(),
                    existing_quota,
                    existing_rate,
                    ops,
                    snap_m.clone(),
                ))
            }),
        );
    }

    let snap_mock = base_snapshot;
    let prev_sc_mock = existing_scope;
    target.insert(
        "mock".into(),
        native(&format!("{cap_name}.mock"), &[], move |args, _| {
            let mut merged = snap_mock.clone();
            if let Some(Value::Map(entries)) = args.first() {
                for (k, v) in entries.borrow().iter() {
                    merged.insert(k.display_str(), v.clone());
                }
            }
            Ok(build_handler_module(
                cap_name,
                "mock",
                prev_sc_mock.clone(),
                existing_quota,
                existing_rate,
                ops,
                merged,
            ))
        }),
    );
}

pub(crate) fn attach_cap_handlers(
    m: &mut HashMap<String, Value>,
    cap_name: &'static str,
    ops: &'static [&'static str],
) {
    attach_handler_combinators(m, cap_name, ops, None, None, None);
}
