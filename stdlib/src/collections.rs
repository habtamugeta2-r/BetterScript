use super::core::*;
use bs_diagnostics::BsError;
use bs_ir::value::{StoreData, Value};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub(crate) fn build_str_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "split".into(),
        native("str.split", &[], |args, _| {
            let s = str_at(&args, 0, "str.split")?;
            let sep = str_at(&args, 1, "str.split")?;
            let parts = s.split(sep).map(|x| Value::Str(x.to_string())).collect();
            Ok(list_value(parts))
        }),
    );
    m.insert(
        "trim".into(),
        native("str.trim", &[], |args, _| {
            Ok(Value::Str(str_at(&args, 0, "str.trim")?.trim().to_string()))
        }),
    );
    m.insert(
        "trim_start".into(),
        native("str.trim_start", &[], |args, _| {
            Ok(Value::Str(
                str_at(&args, 0, "str.trim_start")?.trim_start().to_string(),
            ))
        }),
    );
    m.insert(
        "trim_end".into(),
        native("str.trim_end", &[], |args, _| {
            Ok(Value::Str(
                str_at(&args, 0, "str.trim_end")?.trim_end().to_string(),
            ))
        }),
    );
    m.insert(
        "upper".into(),
        native("str.upper", &[], |args, _| {
            Ok(Value::Str(str_at(&args, 0, "str.upper")?.to_uppercase()))
        }),
    );
    m.insert(
        "to_upper".into(),
        native("str.to_upper", &[], |args, _| {
            Ok(Value::Str(str_at(&args, 0, "str.to_upper")?.to_uppercase()))
        }),
    );
    m.insert(
        "lower".into(),
        native("str.lower", &[], |args, _| {
            Ok(Value::Str(str_at(&args, 0, "str.lower")?.to_lowercase()))
        }),
    );
    m.insert(
        "to_lower".into(),
        native("str.to_lower", &[], |args, _| {
            Ok(Value::Str(str_at(&args, 0, "str.to_lower")?.to_lowercase()))
        }),
    );
    m.insert(
        "contains".into(),
        native("str.contains", &[], |args, _| {
            let hay = str_at(&args, 0, "str.contains")?;
            let needle = str_at(&args, 1, "str.contains")?;
            Ok(Value::Bool(hay.contains(needle)))
        }),
    );
    m.insert(
        "starts_with".into(),
        native("str.starts_with", &[], |args, _| {
            let hay = str_at(&args, 0, "str.starts_with")?;
            let prefix = str_at(&args, 1, "str.starts_with")?;
            Ok(Value::Bool(hay.starts_with(prefix)))
        }),
    );
    m.insert(
        "ends_with".into(),
        native("str.ends_with", &[], |args, _| {
            let hay = str_at(&args, 0, "str.ends_with")?;
            let suffix = str_at(&args, 1, "str.ends_with")?;
            Ok(Value::Bool(hay.ends_with(suffix)))
        }),
    );
    m.insert(
        "replace".into(),
        native("str.replace", &[], |args, _| {
            let s = str_at(&args, 0, "str.replace")?;
            let from = str_at(&args, 1, "str.replace")?;
            let to = str_at(&args, 2, "str.replace")?;
            Ok(Value::Str(s.replace(from, to)))
        }),
    );
    m.insert(
        "repeat".into(),
        native("str.repeat", &[], |args, _| {
            let s = str_at(&args, 0, "str.repeat")?;
            let n = int_at(&args, 1, "str.repeat").unwrap_or(0).max(0) as usize;
            Ok(Value::Str(s.repeat(n)))
        }),
    );
    // --- additional Str helpers ---
    m.insert(
        "len".into(),
        native("str.len", &[], |args, _| {
            Ok(Value::Int(
                str_at(&args, 0, "str.len")?.chars().count() as i64
            ))
        }),
    );
    m.insert(
        "is_empty".into(),
        native("str.is_empty", &[], |args, _| {
            Ok(Value::Bool(str_at(&args, 0, "str.is_empty")?.is_empty()))
        }),
    );
    m.insert(
        "slice".into(),
        native("str.slice", &[], |args, _| {
            let s = str_at(&args, 0, "str.slice")?;
            let chars: Vec<char> = s.chars().collect();
            let start = int_at(&args, 1, "str.slice")?.max(0) as usize;
            let end = args
                .get(2)
                .and_then(|v| match v {
                    Value::Int(n) => Some(*n.max(&0) as usize),
                    _ => None,
                })
                .unwrap_or(chars.len());
            let end = end.min(chars.len()).max(start);
            Ok(Value::Str(
                chars.into_iter().skip(start).take(end - start).collect(),
            ))
        }),
    );
    m.insert(
        "chars".into(),
        native("str.chars", &[], |args, _| {
            let s = str_at(&args, 0, "str.chars")?;
            Ok(list_value(s.chars().map(Value::Char).collect()))
        }),
    );
    m.insert(
        "lines".into(),
        native("str.lines", &[], |args, _| {
            let s = str_at(&args, 0, "str.lines")?;
            Ok(list_value(
                s.lines().map(|l| Value::Str(l.to_string())).collect(),
            ))
        }),
    );
    m.insert(
        "split_lines".into(),
        native("str.split_lines", &[], |args, _| {
            let s = str_at(&args, 0, "str.split_lines")?;
            Ok(list_value(
                s.lines().map(|l| Value::Str(l.to_string())).collect(),
            ))
        }),
    );
    m.insert(
        "pad_start".into(),
        native("str.pad_start", &[], |args, _| {
            let s = str_at(&args, 0, "str.pad_start")?;
            let width = int_at(&args, 1, "str.pad_start")?.max(0) as usize;
            let pad = args
                .get(2)
                .map(|v| v.display_str())
                .unwrap_or_else(|| " ".to_string());
            let cur = s.chars().count();
            if cur >= width {
                return Ok(Value::Str(s.to_string()));
            }
            let pad_len = pad.chars().count().max(1);
            let need = width - cur;
            let mut prefix = String::new();
            while prefix.chars().count() < need {
                prefix.push_str(&pad);
            }
            let prefix: String = prefix.chars().take(need).collect();
            let _ = pad_len;
            Ok(Value::Str(format!("{prefix}{s}")))
        }),
    );
    m.insert(
        "pad_end".into(),
        native("str.pad_end", &[], |args, _| {
            let s = str_at(&args, 0, "str.pad_end")?;
            let width = int_at(&args, 1, "str.pad_end")?.max(0) as usize;
            let pad = args
                .get(2)
                .map(|v| v.display_str())
                .unwrap_or_else(|| " ".to_string());
            let cur = s.chars().count();
            if cur >= width {
                return Ok(Value::Str(s.to_string()));
            }
            let need = width - cur;
            let mut suffix = String::new();
            while suffix.chars().count() < need {
                suffix.push_str(&pad);
            }
            let suffix: String = suffix.chars().take(need).collect();
            Ok(Value::Str(format!("{s}{suffix}")))
        }),
    );
    m.insert(
        "to_int".into(),
        native("str.to_int", &[], |args, _| {
            let s = str_at(&args, 0, "str.to_int")?;
            match s.trim().parse::<i64>() {
                Ok(n) => Ok(ok_value(Value::Int(n))),
                Err(e) => Ok(err_value(e.to_string())),
            }
        }),
    );
    m.insert(
        "to_float".into(),
        native("str.to_float", &[], |args, _| {
            let s = str_at(&args, 0, "str.to_float")?;
            match s.trim().parse::<f64>() {
                Ok(n) => Ok(ok_value(Value::Float(n))),
                Err(e) => Ok(err_value(e.to_string())),
            }
        }),
    );
    m.insert(
        "starts_with_any".into(),
        native("str.starts_with_any", &[], |args, _| {
            let s = str_at(&args, 0, "str.starts_with_any")?;
            let prefixes = elements(arg_at(&args, 1, "str.starts_with_any")?)?;
            Ok(Value::Bool(
                prefixes.iter().any(|p| s.starts_with(&p.display_str())),
            ))
        }),
    );
    m.insert(
        "count".into(),
        native("str.count", &[], |args, _| {
            let s = str_at(&args, 0, "str.count")?;
            let needle = str_at(&args, 1, "str.count")?;
            if needle.is_empty() {
                return Ok(Value::Int(0));
            }
            Ok(Value::Int(s.matches(needle).count() as i64))
        }),
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_list_module() -> Value {
    let mut m = HashMap::new();

    fn cmp_values(a: &Value, b: &Value) -> std::cmp::Ordering {
        match (a, b) {
            (Value::Int(x), Value::Int(y)) => x.cmp(y),
            (Value::Float(x), Value::Float(y)) => {
                x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal)
            }
            (Value::Quantity { val: x, unit: ux }, Value::Quantity { val: y, unit: uy })
                if ux.compatible_with(uy) =>
            {
                (*x * ux.scale)
                    .partial_cmp(&(*y * uy.scale))
                    .unwrap_or(std::cmp::Ordering::Equal)
            }
            _ => a.display_str().cmp(&b.display_str()),
        }
    }

    // `sort` — stable, order-aware (numeric, quantity-aware, else display order).
    m.insert(
        "sort".into(),
        native("list.sort", &[], |args, _| {
            let mut items = elements(arg_at(&args, 0, "list.sort")?)?;
            items.sort_by(cmp_values);
            Ok(list_value(items))
        }),
    );
    // `sort_by(key)` — sort using a user key function.
    m.insert(
        "sort_by".into(),
        native("list.sort_by", &[], |args, rt| {
            let mut items = elements(arg_at(&args, 0, "list.sort_by")?)?;
            let key_fn = arg_at(&args, 1, "list.sort_by")?.clone();
            let span = bs_diagnostics::Span::new(1, 1);
            // compute keys, stable sort by key
            let mut keyed: Vec<(Value, Value)> = Vec::with_capacity(items.len());
            for it in items.drain(..) {
                let k = rt.call_value(key_fn.clone(), vec![it.clone()], span)?;
                keyed.push((k, it));
            }
            keyed.sort_by(|a, b| cmp_values(&a.0, &b.0));
            Ok(list_value(keyed.into_iter().map(|(_, v)| v).collect()))
        }),
    );
    // `sort_by_descending`
    m.insert(
        "sort_by_descending".into(),
        native("list.sort_by_descending", &[], |args, rt| {
            let mut items = elements(arg_at(&args, 0, "list.sort_by_descending")?)?;
            let key_fn = arg_at(&args, 1, "list.sort_by_descending")?.clone();
            let span = bs_diagnostics::Span::new(1, 1);
            let mut keyed: Vec<(Value, Value)> = Vec::with_capacity(items.len());
            for it in items.drain(..) {
                let k = rt.call_value(key_fn.clone(), vec![it.clone()], span)?;
                keyed.push((k, it));
            }
            keyed.sort_by(|a, b| cmp_values(&a.0, &b.0).reverse());
            Ok(list_value(keyed.into_iter().map(|(_, v)| v).collect()))
        }),
    );

    m.insert(
        "reverse".into(),
        native("list.reverse", &[], |args, _| {
            let mut items = elements(arg_at(&args, 0, "list.reverse")?)?;
            items.reverse();
            Ok(list_value(items))
        }),
    );
    m.insert(
        "unique".into(),
        native("list.unique", &[], |args, _| {
            let items = elements(arg_at(&args, 0, "list.unique")?)?;
            let mut out = Vec::new();
            for v in items {
                if !out.contains(&v) {
                    out.push(v);
                }
            }
            Ok(list_value(out))
        }),
    );
    m.insert(
        "flatten".into(),
        native("list.flatten", &[], |args, _| {
            let items = elements(arg_at(&args, 0, "list.flatten")?)?;
            let mut out = Vec::new();
            for v in items {
                if let Value::List(inner) = v {
                    out.extend(inner.borrow().iter().cloned());
                } else {
                    out.push(v);
                }
            }
            Ok(list_value(out))
        }),
    );
    m.insert(
        "concat".into(),
        native("list.concat", &[], |args, _| {
            let mut out = elements(arg_at(&args, 0, "list.concat")?)?;
            out.extend(elements(arg_at(&args, 1, "list.concat")?)?);
            Ok(list_value(out))
        }),
    );
    m.insert(
        "append".into(),
        native("list.append", &[], |args, _| {
            let mut out = elements(arg_at(&args, 0, "list.append")?)?;
            out.push(arg_at(&args, 1, "list.append")?.clone());
            Ok(list_value(out))
        }),
    );
    m.insert(
        "len".into(),
        native("list.len", &[], |args, _| {
            Ok(Value::Int(
                elements(arg_at(&args, 0, "list.len")?)?.len() as i64
            ))
        }),
    );
    m.insert(
        "is_empty".into(),
        native("list.is_empty", &[], |args, _| {
            Ok(Value::Bool(
                elements(arg_at(&args, 0, "list.is_empty")?)?.is_empty(),
            ))
        }),
    );
    m.insert(
        "contains".into(),
        native("list.contains", &[], |args, _| {
            let items = elements(arg_at(&args, 0, "list.contains")?)?;
            let v = arg_at(&args, 1, "list.contains")?;
            Ok(Value::Bool(items.contains(v)))
        }),
    );
    m.insert(
        "index_of".into(),
        native("list.index_of", &[], |args, _| {
            let items = elements(arg_at(&args, 0, "list.index_of")?)?;
            let v = arg_at(&args, 1, "list.index_of")?;
            Ok(match items.iter().position(|x| x == v) {
                Some(i) => Value::Option(Some(Box::new(Value::Int(i as i64)))),
                None => Value::Option(None),
            })
        }),
    );
    m.insert(
        "take".into(),
        native("list.take", &[], |args, _| {
            let items = elements(arg_at(&args, 0, "list.take")?)?;
            let n = int_at(&args, 1, "list.take")?.max(0) as usize;
            Ok(list_value(items.into_iter().take(n).collect()))
        }),
    );
    m.insert(
        "drop".into(),
        native("list.drop", &[], |args, _| {
            let items = elements(arg_at(&args, 0, "list.drop")?)?;
            let n = int_at(&args, 1, "list.drop")?.max(0) as usize;
            Ok(list_value(items.into_iter().skip(n).collect()))
        }),
    );
    m.insert(
        "slice".into(),
        native("list.slice", &[], |args, _| {
            let items = elements(arg_at(&args, 0, "list.slice")?)?;
            let start = int_at(&args, 1, "list.slice")?.max(0) as usize;
            let end = args
                .get(2)
                .and_then(|v| match v {
                    Value::Int(n) => Some(*n.max(&0) as usize),
                    _ => None,
                })
                .unwrap_or(items.len());
            let end = end.min(items.len()).max(start);
            Ok(list_value(
                items.into_iter().skip(start).take(end - start).collect(),
            ))
        }),
    );
    m.insert(
        "first".into(),
        native("list.first", &[], |args, _| {
            let items = elements(arg_at(&args, 0, "list.first")?)?;
            Ok(match items.into_iter().next() {
                Some(v) => Value::Option(Some(Box::new(v))),
                None => Value::Option(None),
            })
        }),
    );
    m.insert(
        "last".into(),
        native("list.last", &[], |args, _| {
            let items = elements(arg_at(&args, 0, "list.last")?)?;
            Ok(match items.into_iter().last() {
                Some(v) => Value::Option(Some(Box::new(v))),
                None => Value::Option(None),
            })
        }),
    );
    m.insert(
        "zip".into(),
        native("list.zip", &[], |args, _| {
            let a = elements(arg_at(&args, 0, "list.zip")?)?;
            let b = elements(arg_at(&args, 1, "list.zip")?)?;
            Ok(list_value(
                a.into_iter()
                    .zip(b)
                    .map(|(x, y)| Value::Tuple(vec![x, y]))
                    .collect(),
            ))
        }),
    );
    m.insert(
        "enumerate".into(),
        native("list.enumerate", &[], |args, _| {
            let items = elements(arg_at(&args, 0, "list.enumerate")?)?;
            Ok(list_value(
                items
                    .into_iter()
                    .enumerate()
                    .map(|(i, v)| Value::Tuple(vec![Value::Int(i as i64), v]))
                    .collect(),
            ))
        }),
    );
    // `sum`/`min`/`max` preserve dimension; reuse shared helpers.
    m.insert(
        "sum".into(),
        native("list.sum", &[], |args, _| {
            sum_values(&elements(arg_at(&args, 0, "list.sum")?)?, "list.sum")
        }),
    );
    m.insert(
        "min".into(),
        native("list.min", &[], |args, _| {
            let items = elements(arg_at(&args, 0, "list.min")?)?;
            Ok(items
                .into_iter()
                .min_by(cmp_values)
                .unwrap_or(Value::UnitLit))
        }),
    );
    m.insert(
        "max".into(),
        native("list.max", &[], |args, _| {
            let items = elements(arg_at(&args, 0, "list.max")?)?;
            Ok(items
                .into_iter()
                .max_by(cmp_values)
                .unwrap_or(Value::UnitLit))
        }),
    );
    // Higher-order
    m.insert(
        "map".into(),
        native("list.map", &[], |args, rt| {
            let items = elements(arg_at(&args, 0, "list.map")?)?;
            let f = arg_at(&args, 1, "list.map")?.clone();
            let span = bs_diagnostics::Span::new(1, 1);
            let mut out = Vec::with_capacity(items.len());
            for it in items {
                out.push(rt.call_value(f.clone(), vec![it], span)?);
            }
            Ok(list_value(out))
        }),
    );
    m.insert(
        "filter".into(),
        native("list.filter", &[], |args, rt| {
            let items = elements(arg_at(&args, 0, "list.filter")?)?;
            let f = arg_at(&args, 1, "list.filter")?.clone();
            let span = bs_diagnostics::Span::new(1, 1);
            let mut out = Vec::new();
            for it in items {
                let v = rt.call_value(f.clone(), vec![it.clone()], span)?;
                if as_bool(&v)? {
                    out.push(it);
                }
            }
            Ok(list_value(out))
        }),
    );
    m.insert(
        "reduce".into(),
        native("list.reduce", &[], |args, rt| {
            let items = elements(arg_at(&args, 0, "list.reduce")?)?;
            let init = arg_at(&args, 1, "list.reduce")?.clone();
            let f = arg_at(&args, 2, "list.reduce")?.clone();
            let span = bs_diagnostics::Span::new(1, 1);
            let mut acc = init;
            for it in items {
                acc = rt.call_value(f.clone(), vec![acc, it], span)?;
            }
            Ok(acc)
        }),
    );
    m.insert(
        "any".into(),
        native("list.any", &[], |args, rt| {
            let items = elements(arg_at(&args, 0, "list.any")?)?;
            let f = arg_at(&args, 1, "list.any")?.clone();
            let span = bs_diagnostics::Span::new(1, 1);
            for it in items {
                let v = rt.call_value(f.clone(), vec![it], span)?;
                if as_bool(&v)? {
                    return Ok(Value::Bool(true));
                }
            }
            Ok(Value::Bool(false))
        }),
    );
    m.insert(
        "all".into(),
        native("list.all", &[], |args, rt| {
            let items = elements(arg_at(&args, 0, "list.all")?)?;
            let f = arg_at(&args, 1, "list.all")?.clone();
            let span = bs_diagnostics::Span::new(1, 1);
            for it in items {
                let v = rt.call_value(f.clone(), vec![it], span)?;
                if !as_bool(&v)? {
                    return Ok(Value::Bool(false));
                }
            }
            Ok(Value::Bool(true))
        }),
    );
    m.insert(
        "find".into(),
        native("list.find", &[], |args, rt| {
            let items = elements(arg_at(&args, 0, "list.find")?)?;
            let f = arg_at(&args, 1, "list.find")?.clone();
            let span = bs_diagnostics::Span::new(1, 1);
            for it in items {
                let v = rt.call_value(f.clone(), vec![it.clone()], span)?;
                if as_bool(&v)? {
                    return Ok(Value::Option(Some(Box::new(it))));
                }
            }
            Ok(Value::Option(None))
        }),
    );
    m.insert(
        "flat_map".into(),
        native("list.flat_map", &[], |args, rt| {
            let items = elements(arg_at(&args, 0, "list.flat_map")?)?;
            let f = arg_at(&args, 1, "list.flat_map")?.clone();
            let span = bs_diagnostics::Span::new(1, 1);
            let mut out = Vec::new();
            for it in items {
                let r = rt.call_value(f.clone(), vec![it], span)?;
                if let Value::List(inner) = r {
                    out.extend(inner.borrow().iter().cloned());
                } else {
                    out.push(r);
                }
            }
            Ok(list_value(out))
        }),
    );

    Value::Module(Rc::new(m))
}

pub(crate) fn build_collections_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "Set".into(),
        native("std/collections.Set", &[], |args, _| {
            let mut unique = Vec::new();
            for v in args {
                if !unique.contains(&v) {
                    unique.push(v);
                }
            }
            Ok(Value::Set(Rc::new(RefCell::new(unique))))
        }),
    );
    m.insert(
        "Table".into(),
        native("std/collections.Table", &[], |_, _| {
            Ok(Value::Store(Rc::new(RefCell::new(StoreData::new(100)))))
        }),
    );

    // Queue: bounded FIFO with an explicit capacity (Ch. 11/26).
    m.insert(
        "Queue".into(),
        native("std/collections.Queue", &[], |args, _| {
            let cap = args.first().map(number).transpose()?.unwrap_or(16.0) as i64;
            if cap <= 0 {
                return Err(BsError::new("R-101", "Queue capacity must be positive"));
            }
            Ok(struct_value(
                "Queue",
                vec![
                    ("items", list_value(Vec::new())),
                    ("capacity", Value::Int(cap)),
                ],
            ))
        }),
    );
    m.insert(
        "push".into(),
        native("std/collections.push", &[], |args, _| {
            let q = arg_at(&args, 0, "Queue.push")?;
            let items = match field(q, "items")? {
                Value::List(l) => l.clone(),
                _ => return Err(BsError::new("T-214", "Queue.items is not a List")),
            };
            let cap = number(&field(q, "capacity")?)? as usize;
            if items.borrow().len() >= cap {
                return Ok(err_value(
                    "QueueFull: queue has reached its declared capacity",
                ));
            }
            items
                .borrow_mut()
                .push(arg_at(&args, 1, "Queue.push")?.clone());
            Ok(ok_value(Value::UnitLit))
        }),
    );
    m.insert(
        "pop".into(),
        native("std/collections.pop", &[], |args, _| {
            let q = arg_at(&args, 0, "Queue.pop")?;
            let items = match field(q, "items")? {
                Value::List(l) => l.clone(),
                _ => return Err(BsError::new("T-214", "Queue.items is not a List")),
            };
            let mut items = items.borrow_mut();
            Ok(if items.is_empty() {
                Value::Option(None)
            } else {
                Value::Option(Some(Box::new(items.remove(0))))
            })
        }),
    );
    m.insert(
        "peek".into(),
        native("std/collections.peek", &[], |args, _| {
            let items = field(arg_at(&args, 0, "Queue.peek")?, "items")?;
            match items {
                Value::List(l) => Ok(match l.borrow().first() {
                    Some(v) => Value::Option(Some(Box::new(v.clone()))),
                    None => Value::Option(None),
                }),
                _ => Err(BsError::new("T-214", "Queue.items is not a List")),
            }
        }),
    );

    m.insert(
        "PriorityQueue".into(),
        native("std/collections.PriorityQueue", &[], |_, _| {
            Ok(struct_value(
                "PriorityQueue",
                vec![("items", list_value(Vec::new()))],
            ))
        }),
    );
    m.insert(
        "push_priority".into(),
        native("std/collections.push_priority", &[], |args, _| {
            let q = arg_at(&args, 0, "Queue.push_priority")?;
            let item = arg_at(&args, 1, "Queue.push_priority")?.clone();
            let priority = number(arg_at(&args, 2, "Queue.push_priority")?)?;
            let entry = struct_value(
                "PriorityEntry",
                vec![("item", item), ("priority", Value::Float(priority))],
            );
            match field(q, "items")? {
                Value::List(l) => l.borrow_mut().push(entry),
                _ => return Err(BsError::new("T-214", "PriorityQueue.items is not a List")),
            }
            Ok(Value::UnitLit)
        }),
    );
    m.insert(
        "pop_priority".into(),
        native("std/collections.pop_priority", &[], |args, _| {
            let q = arg_at(&args, 0, "Queue.pop_priority")?;
            let items = match field(q, "items")? {
                Value::List(l) => l.clone(),
                _ => return Err(BsError::new("T-214", "PriorityQueue.items is not a List")),
            };
            let mut items = items.borrow_mut();
            if items.is_empty() {
                return Ok(Value::Option(None));
            }
            let min = items
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| {
                    number(&field(a, "priority").unwrap_or(Value::Float(0.0)))
                        .unwrap_or(0.0)
                        .partial_cmp(
                            &number(&field(b, "priority").unwrap_or(Value::Float(0.0)))
                                .unwrap_or(0.0),
                        )
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|(i, _)| i)
                .unwrap();
            let entry = items.remove(min);
            Ok(Value::Option(Some(Box::new(field(&entry, "item")?))))
        }),
    );

    m.insert(
        "Index".into(),
        native("std/collections.Index", &[], |args, _| {
            let rows = elements(arg_at(&args, 0, "Index.build")?)?;
            let key = str_at(&args, 1, "Index.build")?;
            let mut index: Vec<(Value, Value)> = Vec::new();
            for row in &rows {
                let k = field(row, key)?.display_str();
                let entry = index
                    .iter_mut()
                    .find(|(existing, _)| existing.display_str() == k);
                match entry {
                    Some((_, Value::List(bucket))) => bucket.borrow_mut().push(row.clone()),
                    Some((_, existing)) => {
                        *existing = list_value(vec![existing.clone(), row.clone()]);
                    }
                    None => index.push((Value::Str(k), list_value(vec![row.clone()]))),
                }
            }
            Ok(Value::Map(Rc::new(RefCell::new(index))))
        }),
    );
    m.insert(
        "lookup".into(),
        native("std/collections.lookup", &[], |args, _| {
            let idx = match arg_at(&args, 0, "Index.lookup")? {
                Value::Map(m) => m,
                other => {
                    return Err(BsError::new(
                        "T-214",
                        format!("expected index, found {}", other.type_name()),
                    ))
                }
            };
            let key = arg_at(&args, 1, "Index.lookup")?.display_str();
            let found = idx
                .borrow()
                .iter()
                .find(|(k, _)| k.display_str() == key)
                .map(|(_, v)| v.clone())
                .unwrap_or_else(|| list_value(Vec::new()));
            Ok(found)
        }),
    );

    m.insert(
        "GCounter".into(),
        native("std/collections.GCounter", &[], |_, _| {
            Ok(struct_value(
                "GCounter",
                vec![("counts", Value::Map(Rc::new(RefCell::new(Vec::new()))))],
            ))
        }),
    );
    m.insert(
        "increment".into(),
        native("std/collections.increment", &[], |args, _| {
            let counter = arg_at(&args, 0, "GCounter.increment")?;
            let replica = arg_at(&args, 1, "GCounter.increment")?.display_str();
            let delta = int_at(&args, 2, "GCounter.increment").unwrap_or(1);
            if delta < 0 {
                return Err(BsError::new("R-101", "GCounter cannot decrement"));
            }
            let counts = match field(counter, "counts")? {
                Value::Map(m) => m.clone(),
                _ => return Err(BsError::new("T-214", "GCounter.counts is not a Map")),
            };
            let mut counts = counts.borrow_mut();
            if let Some(entry) = counts.iter_mut().find(|(k, _)| k.display_str() == replica) {
                match &mut entry.1 {
                    Value::Int(n) => *n += delta,
                    _ => entry.1 = Value::Int(delta),
                }
            } else {
                counts.push((Value::Str(replica), Value::Int(delta)));
            }
            Ok(Value::UnitLit)
        }),
    );
    m.insert(
        "value".into(),
        native("std/collections.value", &[], |args, _| {
            let counter = arg_at(&args, 0, "GCounter.value")?;
            let total = match field(counter, "counts")? {
                Value::Map(m) => m
                    .borrow()
                    .iter()
                    .map(|(_, v)| number(v).unwrap_or(0.0))
                    .sum::<f64>(),
                _ => 0.0,
            };
            Ok(Value::Int(total as i64))
        }),
    );
    m.insert(
        "merge".into(),
        native("std/collections.merge", &[], |args, _| {
            let a = arg_at(&args, 0, "GCounter.merge")?;
            let b = arg_at(&args, 1, "GCounter.merge")?;
            let left = match field(a, "counts")? {
                Value::Map(m) => m.clone(),
                _ => return Err(BsError::new("T-214", "not a counter")),
            };
            let right = match field(b, "counts")? {
                Value::Map(m) => m.clone(),
                _ => return Err(BsError::new("T-214", "not a counter")),
            };
            let mut merged: Vec<(Value, Value)> = Vec::new();
            for (k, v) in left.borrow().iter().chain(right.borrow().iter()) {
                let key = k.display_str();
                let val = number(v)? as i64;
                if let Some((_, Value::Int(existing))) =
                    merged.iter_mut().find(|(mk, _)| mk.display_str() == key)
                {
                    *existing = (*existing).max(val);
                } else {
                    merged.push((Value::Str(key), Value::Int(val)));
                }
            }
            Ok(struct_value(
                "GCounter",
                vec![("counts", Value::Map(Rc::new(RefCell::new(merged))))],
            ))
        }),
    );

    m.insert(
        "reverse".into(),
        native("std/collections.reverse", &[], |args, _| {
            let mut items = elements(arg_at(&args, 0, "reverse")?)?;
            items.reverse();
            Ok(list_value(items))
        }),
    );
    m.insert(
        "unique".into(),
        native("std/collections.unique", &[], |args, _| {
            let items = elements(arg_at(&args, 0, "unique")?)?;
            let mut out = Vec::new();
            for v in items {
                if !out.contains(&v) {
                    out.push(v);
                }
            }
            Ok(list_value(out))
        }),
    );
    m.insert(
        "chunk".into(),
        native("std/collections.chunk", &[], |args, _| {
            let items = elements(arg_at(&args, 0, "chunk")?)?;
            let size = int_at(&args, 1, "chunk")?.max(1) as usize;
            Ok(list_value(
                items.chunks(size).map(|c| list_value(c.to_vec())).collect(),
            ))
        }),
    );
    m.insert(
        "zip".into(),
        native("std/collections.zip", &[], |args, _| {
            let a = elements(arg_at(&args, 0, "zip")?)?;
            let b = elements(arg_at(&args, 1, "zip")?)?;
            Ok(list_value(
                a.into_iter()
                    .zip(b)
                    .map(|(x, y)| Value::Tuple(vec![x, y]))
                    .collect(),
            ))
        }),
    );

    m.insert(
        "map_get".into(),
        native("std/collections.map_get", &[], |args, _| {
            let m = arg_at(&args, 0, "Map.get")?;
            let key = arg_at(&args, 1, "Map.get")?;
            if let Value::Map(mm) = m {
                let entries = mm.borrow();
                let found = entries.iter().find(|(k, _)| k == key);
                return Ok(match found {
                    Some((_, v)) => Value::Option(Some(Box::new(v.clone()))),
                    None => Value::Option(None),
                });
            }
            Err(BsError::new("T-214", "Map.get expects a Map"))
        }),
    );
    m.insert(
        "map_insert".into(),
        native("std/collections.map_insert", &[], |args, _| {
            let m = arg_at(&args, 0, "Map.insert")?;
            let key = arg_at(&args, 1, "Map.insert")?.clone();
            let val = arg_at(&args, 2, "Map.insert")?.clone();
            if let Value::Map(mm) = m {
                let mut entries = mm.borrow().clone();
                entries.retain(|(k, _)| *k != key);
                entries.push((key, val));
                *mm.borrow_mut() = entries;
            }
            Ok(ok_value(Value::UnitLit))
        }),
    );
    m.insert(
        "map_remove".into(),
        native("std/collections.map_remove", &[], |args, _| {
            let m = arg_at(&args, 0, "Map.remove")?;
            let key = arg_at(&args, 1, "Map.remove")?;
            if let Value::Map(mm) = m {
                let mut found: Option<Value> = None;
                let entries = std::mem::take(&mut *mm.borrow_mut());
                let mut out: Vec<(Value, Value)> = Vec::new();
                for (k, v) in entries {
                    if &k == key {
                        found = Some(v);
                    } else {
                        out.push((k, v));
                    }
                }
                *mm.borrow_mut() = out;
                return Ok(match found {
                    Some(v) => Value::Option(Some(Box::new(v))),
                    None => Value::Option(None),
                });
            }
            Err(BsError::new("T-214", "Map.remove expects a Map"))
        }),
    );
    m.insert(
        "map_keys".into(),
        native("std/collections.map_keys", &[], |args, _| {
            let m = arg_at(&args, 0, "Map.keys")?;
            if let Value::Map(mm) = m {
                let keys = mm
                    .borrow()
                    .iter()
                    .map(|(k, _)| k.clone())
                    .collect::<Vec<Value>>();
                return Ok(list_value(keys));
            }
            Err(BsError::new("T-214", "Map.keys expects a Map"))
        }),
    );
    m.insert(
        "map_values".into(),
        native("std/collections.map_values", &[], |args, _| {
            let m = arg_at(&args, 0, "Map.values")?;
            if let Value::Map(mm) = m {
                let vals = mm
                    .borrow()
                    .iter()
                    .map(|(_, v)| v.clone())
                    .collect::<Vec<Value>>();
                return Ok(list_value(vals));
            }
            Err(BsError::new("T-214", "Map.values expects a Map"))
        }),
    );
    m.insert(
        "map_merge".into(),
        native("std/collections.map_merge", &[], |args, _| {
            let a = arg_at(&args, 0, "Map.merge")?;
            let b = arg_at(&args, 1, "Map.merge")?;
            let out = match (a, b) {
                (Value::Map(am), Value::Map(bm)) => {
                    let mut entries = am.borrow().clone();
                    for (k, v) in bm.borrow().iter() {
                        entries.retain(|(ek, _)| ek != k);
                        entries.push((k.clone(), v.clone()));
                    }
                    entries
                }
                _ => return Err(BsError::new("T-214", "Map.merge expects Maps")),
            };
            Ok(Value::Map(Rc::new(RefCell::new(out))))
        }),
    );

    m.insert(
        "set_add".into(),
        native("std/collections.set_add", &[], |args, _| {
            let s = arg_at(&args, 0, "Set.add")?;
            let v = arg_at(&args, 1, "Set.add")?.clone();
            if let Value::Set(ss) = s {
                let mut items = ss.borrow().clone();
                if !items.contains(&v) {
                    items.push(v);
                }
                *ss.borrow_mut() = items;
            }
            Ok(ok_value(Value::UnitLit))
        }),
    );
    m.insert(
        "set_has".into(),
        native("std/collections.set_has", &[], |args, _| {
            let s = arg_at(&args, 0, "Set.has")?;
            let v = arg_at(&args, 1, "Set.has")?;
            Ok(Value::Bool(if let Value::Set(ss) = s {
                ss.borrow().contains(v)
            } else {
                false
            }))
        }),
    );
    m.insert(
        "set_size".into(),
        native("std/collections.set_size", &[], |args, _| {
            let s = arg_at(&args, 0, "Set.size")?;
            Ok(Value::Int(if let Value::Set(ss) = s {
                ss.borrow().len() as i64
            } else {
                0
            }))
        }),
    );
    m.insert(
        "set_union".into(),
        native("std/collections.set_union", &[], |args, _| {
            let a = arg_at(&args, 0, "Set.union")?;
            let b = arg_at(&args, 1, "Set.union")?;
            let out = if let (Value::Set(sa), Value::Set(sb)) = (a, b) {
                let mut items = sa.borrow().clone();
                for v in sb.borrow().iter() {
                    if !items.contains(v) {
                        items.push(v.clone());
                    }
                }
                items
            } else {
                return Err(BsError::new("T-214", "Set.union expects Sets"));
            };
            Ok(Value::Set(Rc::new(RefCell::new(out))))
        }),
    );

    m.insert(
        "list_flatten".into(),
        native("std/collections.list_flatten", &[], |args, _| {
            let xs = arg_at(&args, 0, "list.flatten")?;
            let mut out = Vec::new();
            if let Value::List(ll) = xs {
                for v in ll.borrow().iter() {
                    if let Value::List(inner) = v {
                        out.extend(inner.borrow().iter().cloned());
                    } else {
                        out.push(v.clone());
                    }
                }
            }
            Ok(list_value(out))
        }),
    );
    m.insert(
        "list_index_of".into(),
        native("std/collections.list_index_of", &[], |args, _| {
            let xs = arg_at(&args, 0, "list.index_of")?;
            let v = arg_at(&args, 1, "list.index_of")?;
            let mut idx: Option<i64> = None;
            if let Value::List(ll) = xs {
                for (i, item) in ll.borrow().iter().enumerate() {
                    if item == v {
                        idx = Some(i as i64);
                        break;
                    }
                }
            }
            Ok(match idx {
                Some(i) => Value::Option(Some(Box::new(Value::Int(i)))),
                None => Value::Option(None),
            })
        }),
    );

    Value::Module(Rc::new(m))
}
