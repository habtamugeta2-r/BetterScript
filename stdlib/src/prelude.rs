use super::authority::*;
use super::collections::*;
use super::core::*;
use super::math::*;
use super::platform::*;
use super::system::*;
use bs_diagnostics::{BsError, Span};
use bs_ir::value::{parse_json_value, to_json_string, Env, StoreData, TaskState, Value};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

fn build_json_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "stringify".into(),
        native("Json.stringify", &[], |args, _| {
            let v = arg_at(&args, 0, "Json.stringify")?;
            if v.contains_secret() {
                return Err(BsError::new(
                    "F-501",
                    "Secret<T> cannot be serialized to public JSON",
                ));
            }
            Ok(Value::Str(to_json_string(v)))
        }),
    );
    m.insert(
        "parse".into(),
        native("Json.parse", &[], |args, _| {
            let s = str_at(&args, 0, "Json.parse")?;
            match parse_json_value(s) {
                Ok(v) => Ok(ok_value(v)),
                Err(e) => Ok(err_value(e)),
            }
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_decimal_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "parse".into(),
        native("Decimal.parse", &[], |args, _| {
            let s = str_at(&args, 0, "Decimal.parse")?;
            match bs_units::Decimal::parse(s) {
                Ok(d) => Ok(ok_value(Value::Decimal(d))),
                Err(e) => Ok(err_value(e.message)),
            }
        }),
    );
    m.insert(
        "from_int".into(),
        native("Decimal.from_int", &[], |args, _| {
            let n = int_at(&args, 0, "Decimal.from_int")?;
            Ok(Value::Decimal(bs_units::Decimal::from_i64(n)))
        }),
    );
    m.insert(
        "zero".into(),
        native("Decimal.zero", &[], |_, _| {
            Ok(Value::Decimal(bs_units::Decimal::ZERO))
        }),
    );
    Value::Module(Rc::new(m))
}

pub fn install_prelude(env: &Rc<RefCell<Env>>) {
    let mut e = env.borrow_mut();

    // Console output (F-501: blocks Secret<T> at runtime too!)
    e.define(
        "print".into(),
        native("print", &["Console"], |args, rt| {
            for a in &args {
                if a.contains_secret() {
                    return Err(BsError::new(
                        "F-501",
                        "Secret<T> cannot be printed to Console without declassify()",
                    ));
                }
            }
            let s = args
                .iter()
                .map(|a| a.display_str())
                .collect::<Vec<_>>()
                .join(" ");
            rt.emit_stdout(&s, false);
            Ok(Value::UnitLit)
        }),
        false,
        false,
    );
    e.define(
        "println".into(),
        native("println", &["Console"], |args, rt| {
            for a in &args {
                if a.contains_secret() {
                    return Err(BsError::new(
                        "F-501",
                        "Secret<T> cannot be printed to Console without declassify()",
                    ));
                }
            }
            let s = args
                .iter()
                .map(|a| a.display_str())
                .collect::<Vec<_>>()
                .join(" ");
            rt.emit_stdout(&s, true);
            Ok(Value::UnitLit)
        }),
        false,
        false,
    );
    e.define(
        "eprintln".into(),
        native("eprintln", &["Console"], |args, _| {
            for a in &args {
                if a.contains_secret() {
                    return Err(BsError::new(
                        "F-501",
                        "Secret<T> cannot be logged without declassify()",
                    ));
                }
            }
            let s = args
                .iter()
                .map(|a| a.display_str())
                .collect::<Vec<_>>()
                .join(" ");
            eprintln!("{s}");
            Ok(Value::UnitLit)
        }),
        false,
        false,
    );

    // Core functions
    e.define(
        "len".into(),
        native("len", &[], |args, _| {
            let v = arg_at(&args, 0, "len")?;
            let n = match v {
                Value::Str(s) => s.chars().count() as i64,
                Value::Bytes(b) => b.len() as i64,
                Value::List(l) => l.borrow().len() as i64,
                Value::Set(s) => s.borrow().len() as i64,
                Value::Map(m) => m.borrow().len() as i64,
                Value::Store(st) => st.borrow().rows.len() as i64,
                Value::Tuple(t) => t.len() as i64,
                other => {
                    return Err(BsError::new(
                        "T-214",
                        format!("len() unsupported on {}", other.type_name()),
                    ))
                }
            };
            Ok(Value::Int(n))
        }),
        false,
        false,
    );

    e.define(
        "range".into(),
        native("range", &[], |args, _| {
            let (start, end) = match args.as_slice() {
                [Value::Int(e)] => (0, *e),
                [Value::Int(s), Value::Int(e)] => (*s, *e),
                _ => {
                    return Err(BsError::new(
                        "R-101",
                        "range() expects (end) or (start, end)",
                    ))
                }
            };
            Ok(list_value((start..end).map(Value::Int).collect()))
        }),
        false,
        false,
    );

    e.define(
        "str".into(),
        native("str", &[], |args, _| {
            Ok(Value::Str(arg_at(&args, 0, "str")?.display_str()))
        }),
        false,
        false,
    );

    e.define(
        "int".into(),
        native("int", &[], |args, _| match arg_at(&args, 0, "int")? {
            Value::Int(i) => Ok(Value::Int(*i)),
            Value::Float(f) => Ok(Value::Int(*f as i64)),
            Value::Decimal(d) => Ok(Value::Int(d.as_f64() as i64)),
            Value::Bool(b) => Ok(Value::Int(if *b { 1 } else { 0 })),
            Value::Str(s) => s
                .trim()
                .parse::<i64>()
                .map(Value::Int)
                .map_err(|_| BsError::new("R-102", format!("cannot parse '{s}' as int"))),
            other => Err(BsError::new(
                "T-214",
                format!("cannot convert {} to int", other.type_name()),
            )),
        }),
        false,
        false,
    );

    e.define(
        "float".into(),
        native("float", &[], |args, _| match arg_at(&args, 0, "float")? {
            Value::Int(i) => Ok(Value::Float(*i as f64)),
            Value::Float(f) => Ok(Value::Float(*f)),
            Value::Decimal(d) => Ok(Value::Float(d.as_f64())),
            Value::Quantity { val, .. } => Ok(Value::Float(*val)),
            Value::Str(s) => s
                .trim()
                .parse::<f64>()
                .map(Value::Float)
                .map_err(|_| BsError::new("R-102", format!("cannot parse '{s}' as float"))),
            other => Err(BsError::new(
                "T-214",
                format!("cannot convert {} to float", other.type_name()),
            )),
        }),
        false,
        false,
    );

    e.define(
        "type_of".into(),
        native("type_of", &[], |args, _| {
            Ok(Value::Str(
                arg_at(&args, 0, "type_of")?.type_name().to_string(),
            ))
        }),
        false,
        false,
    );

    // Math convenience globals
    e.define(
        "sqrt".into(),
        native("sqrt", &[], |args, _| match arg_at(&args, 0, "sqrt")? {
            Value::Quantity { val, unit } => {
                let result_u = unit.clone().pow_rational(bs_units::Rational::new(1, 2));
                let canonical = (*val * unit.scale).sqrt();
                if result_u.is_dimensionless() {
                    Ok(Value::Float(canonical))
                } else {
                    Ok(Value::Quantity {
                        val: canonical,
                        unit: result_u,
                    })
                }
            }
            other => Ok(Value::Float(number(other)?.sqrt())),
        }),
        false,
        false,
    );
    e.define(
        "abs".into(),
        native("abs", &[], |args, _| match arg_at(&args, 0, "abs")? {
            Value::Int(i) => Ok(Value::Int(i.abs())),
            Value::Float(f) => Ok(Value::Float(f.abs())),
            Value::Quantity { val, unit } => Ok(Value::Quantity {
                val: val.abs(),
                unit: unit.clone(),
            }),
            other => Ok(Value::Float(number(other)?.abs())),
        }),
        false,
        false,
    );
    e.define(
        "min".into(),
        native("min", &[], |args, _| {
            let a = arg_at(&args, 0, "min")?;
            let b = arg_at(&args, 1, "min")?;
            match (a, b) {
                (Value::Int(x), Value::Int(y)) => Ok(Value::Int((*x).min(*y))),
                _ => Ok(Value::Float(number(a)?.min(number(b)?))),
            }
        }),
        false,
        false,
    );
    e.define(
        "max".into(),
        native("max", &[], |args, _| {
            let a = arg_at(&args, 0, "max")?;
            let b = arg_at(&args, 1, "max")?;
            match (a, b) {
                (Value::Int(x), Value::Int(y)) => Ok(Value::Int((*x).max(*y))),
                _ => Ok(Value::Float(number(a)?.max(number(b)?))),
            }
        }),
        false,
        false,
    );

    // Assertions
    e.define(
        "assert".into(),
        native("assert", &[], |args, _| {
            let cond = arg_at(&args, 0, "assert")?;
            if !as_bool(cond)? {
                let msg = args
                    .get(1)
                    .map(|v| v.display_str())
                    .unwrap_or_else(|| "assertion failed".to_string());
                return Err(BsError::new("R-109", msg));
            }
            Ok(Value::UnitLit)
        }),
        false,
        false,
    );
    e.define(
        "expect".into(),
        native("expect", &[], |args, _| {
            let cond = arg_at(&args, 0, "expect")?;
            if !as_bool(cond)? {
                let msg = args
                    .get(1)
                    .map(|v| v.display_str())
                    .unwrap_or_else(|| "expectation failed".to_string());
                return Err(BsError::new("TEST-FAIL", msg));
            }
            Ok(Value::UnitLit)
        }),
        false,
        false,
    );
    let eq_assert = native("expect_eq", &[], |args, _| {
        if args.len() < 2 {
            return Err(BsError::new("R-101", "expect_eq() expects 2 arguments"));
        }
        if args[0] != args[1] {
            return Err(BsError::new(
                "TEST-FAIL",
                format!(
                    "expected {} == {}",
                    args[0].display_repr(),
                    args[1].display_repr()
                ),
            ));
        }
        Ok(Value::UnitLit)
    });
    e.define("expect_eq".into(), eq_assert.clone(), false, false);
    e.define("assert_eq".into(), eq_assert, false, false);
    e.define(
        "assert_ne".into(),
        native("assert_ne", &[], |args, _| {
            if args.len() < 2 {
                return Err(BsError::new("R-101", "assert_ne() expects 2 arguments"));
            }
            if args[0] == args[1] {
                return Err(BsError::new(
                    "TEST-FAIL",
                    format!(
                        "expected {} != {}",
                        args[0].display_repr(),
                        args[1].display_repr()
                    ),
                ));
            }
            Ok(Value::UnitLit)
        }),
        false,
        false,
    );
    e.define(
        "assert_true".into(),
        native("assert_true", &[], |args, _| {
            if !as_bool(arg_at(&args, 0, "assert_true")?)? {
                return Err(BsError::new("TEST-FAIL", "assert_true failed"));
            }
            Ok(Value::UnitLit)
        }),
        false,
        false,
    );
    e.define(
        "assert_false".into(),
        native("assert_false", &[], |args, _| {
            if as_bool(arg_at(&args, 0, "assert_false")?)? {
                return Err(BsError::new("TEST-FAIL", "assert_false failed"));
            }
            Ok(Value::UnitLit)
        }),
        false,
        false,
    );
    let ok_assert = native("assert_ok", &[], |args, _| {
        match arg_at(&args, 0, "assert_ok")? {
            Value::Result(Ok(_)) => Ok(Value::UnitLit),
            other => Err(BsError::new(
                "TEST-FAIL",
                format!("expected Ok(...), got {}", other.display_repr()),
            )),
        }
    });
    e.define("assert_ok".into(), ok_assert.clone(), false, false);
    e.define("expect_ok".into(), ok_assert, false, false);
    let err_assert = native("assert_err", &[], |args, _| {
        match arg_at(&args, 0, "assert_err")? {
            Value::Result(Err(_)) => Ok(Value::UnitLit),
            other => Err(BsError::new(
                "TEST-FAIL",
                format!("expected Err(...), got {}", other.display_repr()),
            )),
        }
    });
    e.define("assert_err".into(), err_assert.clone(), false, false);
    e.define("expect_err".into(), err_assert.clone(), false, false);
    e.define("expect_validation_error".into(), err_assert, false, false);

    // Disclosure record constructor (§4 / Ch. 55)
    e.define(
        "Saw".into(),
        native("Saw", &["Audit"], |args, rt| {
            let summary = args
                .iter()
                .map(|a| a.display_repr())
                .collect::<Vec<_>>()
                .join(", ");
            rt.push_audit("Saw".into(), summary.clone());
            Ok(struct_value(
                "Saw",
                vec![
                    (
                        "at",
                        args.first().cloned().unwrap_or(Value::Str("origin".into())),
                    ),
                    ("by", args.get(1).cloned().unwrap_or(Value::UnitLit)),
                    ("why", args.get(2).cloned().unwrap_or(Value::Str(summary))),
                ],
            ))
        }),
        false,
        false,
    );

    // Language constructors
    e.define("None".into(), Value::Option(None), false, false);
    e.define(
        "Some".into(),
        native("Some", &[], |args, _| {
            Ok(Value::Option(Some(Box::new(
                args.into_iter().next().unwrap_or(Value::UnitLit),
            ))))
        }),
        false,
        false,
    );
    e.define(
        "Ok".into(),
        native("Ok", &[], |args, _| {
            Ok(ok_value(args.into_iter().next().unwrap_or(Value::UnitLit)))
        }),
        false,
        false,
    );
    e.define(
        "Err".into(),
        native("Err", &[], |args, _| {
            Ok(Value::Result(Err(Box::new(
                args.into_iter().next().unwrap_or(Value::UnitLit),
            ))))
        }),
        false,
        false,
    );
    e.define(
        "Secret".into(),
        native("Secret", &[], |args, _| {
            let v = args.into_iter().next().unwrap_or(Value::UnitLit);
            Ok(Value::Secret(Box::new(v)))
        }),
        false,
        false,
    );
    e.define(
        "Linear".into(),
        native("Linear", &[], |args, _| {
            let v = args.into_iter().next().unwrap_or(Value::UnitLit);
            Ok(Value::Linear(Box::new(v), Rc::new(RefCell::new(false))))
        }),
        false,
        false,
    );
    e.define(
        "Set".into(),
        native("Set", &[], |args, _| {
            let items = if let Some(Value::List(l)) = args.first() {
                let mut dedup = Vec::new();
                for it in l.borrow().iter() {
                    if !dedup.contains(it) {
                        dedup.push(it.clone());
                    }
                }
                dedup
            } else {
                args
            };
            Ok(Value::Set(Rc::new(RefCell::new(items))))
        }),
        false,
        false,
    );
    e.define(
        "Stream".into(),
        native("Stream", &[], |args, _| {
            let items = match args.into_iter().next() {
                Some(Value::List(l)) => l.borrow().clone(),
                Some(other) => vec![other],
                None => Vec::new(),
            };
            Ok(Value::Stream(items))
        }),
        false,
        false,
    );
    e.define(
        "Table".into(),
        native("Table", &[], |_, _| {
            Ok(Value::Store(Rc::new(RefCell::new(StoreData::new(100)))))
        }),
        false,
        false,
    );
    e.define(
        "grad".into(),
        native("grad", &[], |args, _| {
            let target = args
                .into_iter()
                .next()
                .ok_or_else(|| BsError::new("R-101", "grad(fn) expects a function"))?;
            let Value::Closure { params, body, .. } = target else {
                return Err(BsError::new("T-214", "grad() requires a pure function"));
            };
            let pnames: Vec<String> = params.into_iter().map(|p| p.name).collect();
            Ok(native("grad_fn", &[], move |call_args, rt| {
                rt.compute_gradient(&pnames, &body, &call_args)
            }))
        }),
        false,
        false,
    );
    e.define(
        "pbr".into(),
        native("pbr", &[], |args, _| {
            let roughness = args.first().and_then(|v| number(v).ok()).unwrap_or(0.5);
            let metalness = args.get(1).and_then(|v| number(v).ok()).unwrap_or(0.0);
            Ok(struct_value(
                "Material",
                vec![
                    ("roughness", Value::Float(roughness)),
                    ("metalness", Value::Float(metalness)),
                ],
            ))
        }),
        false,
        false,
    );
    e.define(
        "cancel".into(),
        native("cancel", &[], |args, _| match args.into_iter().next() {
            Some(Value::TaskHandle(_, state)) => {
                let mut guard = state.borrow_mut();
                match *guard {
                    TaskState::Pending { .. } => {
                        *guard = TaskState::Cancelled;
                        Ok(Value::Bool(true))
                    }
                    _ => Ok(Value::Bool(false)),
                }
            }
            _ => Ok(Value::Bool(false)),
        }),
        false,
        false,
    );
    e.define(
        "await_or_cancelled".into(),
        native("await_or_cancelled", &[], |args, rt| {
            match args.into_iter().next() {
                Some(Value::Task(inner)) => Ok(Value::Option(Some(inner))),
                Some(Value::TaskHandle(_, state)) => {
                    let st = state.borrow().clone();
                    match st {
                        TaskState::Cancelled => Ok(Value::Option(None)),
                        TaskState::Completed(v) => Ok(Value::Option(Some(Box::new(v)))),
                        TaskState::Failed(err) => Err(err),
                        TaskState::Pending {
                            chunk_id,
                            env,
                            upvalues,
                        } => {
                            let closure = Value::Closure {
                                params: Vec::new(),
                                body: Box::new(bs_syntax::ast::Expr::new(
                                    bs_syntax::ast::ExprKind::UnitLit,
                                    Span::new(1, 1),
                                )),
                                chunk_id: Some(chunk_id),
                                upvalues,
                                env,
                                is_async: false,
                                uses: None,
                                requires_state: None,
                                transitions_to: None,
                            };
                            match rt.call_value(closure, Vec::new(), Span::new(1, 1)) {
                                Ok(v) => {
                                    *state.borrow_mut() = TaskState::Completed(v.clone());
                                    Ok(Value::Option(Some(Box::new(v))))
                                }
                                Err(e) => {
                                    *state.borrow_mut() = TaskState::Failed(e.clone());
                                    Err(e)
                                }
                            }
                        }
                    }
                }
                Some(other) => Ok(Value::Option(Some(Box::new(other)))),
                None => Ok(Value::Option(None)),
            }
        }),
        false,
        false,
    );

    // Color & layout constructors
    for space in ["oklch", "oklab", "srgb", "p3", "rgb", "rgba", "hsl"] {
        let sp = space.to_string();
        e.define(
            space.into(),
            native(space, &[], move |args, _| {
                let parts: Vec<String> = args.iter().map(|a| a.display_str()).collect();
                Ok(Value::Color(format!("{sp}({})", parts.join(" "))))
            }),
            false,
            false,
        );
    }
    for layout_kind in ["stack", "grid", "flow", "pin", "overlay", "free", "orbit"] {
        let lk = layout_kind.to_string();
        e.define(
            layout_kind.into(),
            native(layout_kind, &[], move |args, _| {
                let spec = args
                    .first()
                    .map(|v| v.display_str())
                    .unwrap_or_else(|| lk.clone());
                Ok(struct_value(
                    "LayoutSpec",
                    vec![("kind", Value::Str(lk.clone())), ("spec", Value::Str(spec))],
                ))
            }),
            false,
            false,
        );
    }

    // All 20 capabilities + stdlib module namespaces
    e.define("Console".into(), build_console_module(), false, false);
    e.define("Fs".into(), build_fs_module("Fs"), false, false);
    e.define("Files".into(), build_fs_module("Files"), false, false);
    e.define("Env".into(), build_env_module(), false, false);
    e.define("Process".into(), build_process_module(), false, false);
    let clock_mod = build_clock_module();
    e.define("Clock".into(), clock_mod.clone(), false, false);
    e.define("Time".into(), clock_mod, false, false);
    e.define("Random".into(), build_random_module(), false, false);
    e.define("Net".into(), build_net_module(), false, false);
    e.define("Storage".into(), build_storage_module(), false, false);
    e.define("Clipboard".into(), build_clipboard_module(), false, false);
    e.define("Camera".into(), build_camera_module(), false, false);
    e.define("Microphone".into(), build_microphone_module(), false, false);
    e.define(
        "SpatialSensor".into(),
        build_spatial_sensor_module(),
        false,
        false,
    );
    e.define("Haptics".into(), build_haptics_module(), false, false);
    e.define("Gpu".into(), build_gpu_module(), false, false);
    e.define("Npu".into(), build_npu_module(), false, false);
    e.define("Identity".into(), build_identity_module(), false, false);
    e.define("Audit".into(), build_audit_module(), false, false);
    e.define("Deploy".into(), build_deploy_module(), false, false);

    e.define("Security".into(), build_security_module(), false, false);
    e.define("Pedersen".into(), build_pedersen_module(), false, false);
    e.define("uid".into(), build_uid_module(), false, false);
    e.define("Math".into(), build_math_module(), false, false);
    e.define("Json".into(), build_json_module(), false, false);
    e.define("Decimal".into(), build_decimal_module(), false, false);
    e.define("Path".into(), build_path_module(), false, false);
    e.define("Collation".into(), build_collation_module(), false, false);
    e.define("fmt".into(), build_fmt_module(), false, false);
    e.define("Test".into(), build_test_module(), false, false);
    e.define("Str".into(), build_str_module(), false, false);
    e.define("List".into(), build_list_module(), false, false);
    e.define(
        "Collections".into(),
        build_collections_module(),
        false,
        false,
    );
    e.define("Web".into(), build_web_module(), false, false);
    e.define("UI".into(), build_ui_module(), false, false);
    e.define("Color".into(), build_color_module(), false, false);
    e.define("Sanitize".into(), build_sanitize_module(), false, false);
    e.define("Router".into(), build_router_module(), false, false);
    e.define("Url".into(), build_url_module(), false, false);
    e.define("Forms".into(), build_forms_module(), false, false);
    e.define("Layout".into(), build_layout_module(), false, false);
    e.define("Theme".into(), build_theme_module(), false, false);
    let ai_mod = build_ai_module();
    e.define("AI".into(), ai_mod.clone(), false, false);
    e.define("Ai".into(), ai_mod, false, false);
    e.define("Product".into(), build_product_module(), false, false);
    e.define("Media".into(), build_media_module(), false, false);
    e.define("Spatial".into(), build_spatial_module(), false, false);
    e.define(
        "OrbitRig".into(),
        build_rig_module("OrbitRig"),
        false,
        false,
    );
    e.define(
        "PlaneDrag".into(),
        build_rig_module("PlaneDrag"),
        false,
        false,
    );
    e.define(
        "Selectable".into(),
        build_rig_module("Selectable"),
        false,
        false,
    );
    e.define(
        "StudioLights".into(),
        build_studio_lights_module(),
        false,
        false,
    );
}

pub fn load_std_module(spec: &str) -> Option<Value> {
    match spec {
        "std/io" | "std/console" => Some(build_console_module()),
        "std/fs" | "std/files" => Some(build_fs_module("Fs")),
        "std/env" => Some(build_env_module()),
        "std/process" => Some(build_process_module()),
        "std/time" | "std/clock" => Some(build_clock_module()),
        "std/random" => Some(build_random_module()),
        "std/net" | "std/http" => Some(build_net_module()),
        "std/storage" => Some(build_storage_module()),
        "std/security" => Some(build_security_module()),
        "std/math" => Some(build_math_module()),
        "std/json" => Some(build_json_module()),
        "std/path" => Some(build_path_module()),
        "std/str" => Some(build_str_module()),
        "std/list" => Some(build_list_module()),
        "std/collections" => Some(build_collections_module()),
        "std/spatial" => Some(build_spatial_module()),
        "std/web" | "std/ui" => Some(build_web_module()),
        "std/ai" => Some(build_ai_module()),
        "std/media" => Some(build_media_module()),
        "std/test" => Some(build_test_module()),
        "std/product" => Some(build_product_module()),
        "std/deploy" => Some(build_deploy_module()),
        _ => None,
    }
}
