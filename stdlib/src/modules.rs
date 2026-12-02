// Recreated BetterScript standard library.
//
// Design rules (LANGUAGE-REFERENCE §14 / BOOK Chapter 48):
// typed capabilities, no hidden effects, units everywhere they apply,
// no global mutable state, small stable surface, declared portability.
//
// Module map (13 std modules):
//   std/collections, std/math, std/time, std/net, std/web, std/storage,
//   std/security, std/media, std/spatial, std/ai, std/test, std/product,
//   std/deploy
// Capability namespaces are installed in `install_prelude`; `load_std_module`
// recreates importable `std/...` modules.
use super::core::*;
use super::json::{parse_json, to_json};
use crate::canon::sha256_hex;
use crate::diagnostic::{BsError, BsResult};
use crate::units::{parse_unit, Rational};
use crate::value::{AuditRecord, CapToken, Env, StoreData, Value};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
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
            eprintln!("{}", s);
            Ok(Value::UnitLit)
        }),
        false,
        false,
    );

    // Core functions
    e.define(
        "len".into(),
        native("len", &[], |args, _| {
            let v = args
                .first()
                .ok_or_else(|| BsError::new("R-101", "len() expects 1 argument"))?;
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
            Ok(Value::List(Rc::new(RefCell::new(
                (start..end).map(Value::Int).collect(),
            ))))
        }),
        false,
        false,
    );

    e.define(
        "str".into(),
        native("str", &[], |args, _| {
            let v = args
                .first()
                .ok_or_else(|| BsError::new("R-101", "str() expects 1 argument"))?;
            Ok(Value::Str(v.display_str()))
        }),
        false,
        false,
    );

    e.define(
        "int".into(),
        native("int", &[], |args, _| {
            let v = args
                .first()
                .ok_or_else(|| BsError::new("R-101", "int() expects 1 argument"))?;
            match v {
                Value::Int(i) => Ok(Value::Int(*i)),
                Value::Float(f) => Ok(Value::Int(*f as i64)),
                Value::Bool(b) => Ok(Value::Int(if *b { 1 } else { 0 })),
                Value::Str(s) => s
                    .trim()
                    .parse::<i64>()
                    .map(Value::Int)
                    .map_err(|_| BsError::new("R-102", format!("cannot parse '{}' as int", s))),
                other => Err(BsError::new(
                    "T-214",
                    format!("cannot convert {} to int", other.type_name()),
                )),
            }
        }),
        false,
        false,
    );

    e.define(
        "float".into(),
        native("float", &[], |args, _| {
            let v = args
                .first()
                .ok_or_else(|| BsError::new("R-101", "float() expects 1 argument"))?;
            match v {
                Value::Int(i) => Ok(Value::Float(*i as f64)),
                Value::Float(f) => Ok(Value::Float(*f)),
                Value::Quantity { val, .. } => Ok(Value::Float(*val)),
                Value::Str(s) => {
                    s.trim().parse::<f64>().map(Value::Float).map_err(|_| {
                        BsError::new("R-102", format!("cannot parse '{}' as float", s))
                    })
                }
                other => Err(BsError::new(
                    "T-214",
                    format!("cannot convert {} to float", other.type_name()),
                )),
            }
        }),
        false,
        false,
    );

    e.define(
        "type_of".into(),
        native("type_of", &[], |args, _| {
            let v = args
                .first()
                .ok_or_else(|| BsError::new("R-101", "type_of() expects 1 argument"))?;
            Ok(Value::Str(v.type_name()))
        }),
        false,
        false,
    );

    e.define(
        "assert".into(),
        native("assert", &[], |args, _| {
            let cond = args
                .first()
                .ok_or_else(|| BsError::new("R-101", "assert() expects condition"))?;
            if !cond.is_truthy()? {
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
            let cond = args
                .first()
                .ok_or_else(|| BsError::new("R-101", "expect() expects condition"))?;
            if !cond.is_truthy()? {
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

    e.define(
        "expect_eq".into(),
        native("expect_eq", &[], |args, _| {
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
        }),
        false,
        false,
    );

    // Language constructors: Option, Result, Secret, Linear, Set, Stream, Color, grad, query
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
            Ok(Value::Result(Ok(Box::new(
                args.into_iter().next().unwrap_or(Value::UnitLit),
            ))))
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
            Ok(native("grad_fn", &[], move |call_args, _| {
                crate::autodiff::compute_gradient(&pnames, &body, &call_args)
            }))
        }),
        false,
        false,
    );

    // Color constructors
    for space in ["oklch", "oklab", "srgb", "p3"] {
        let sp = space.to_string();
        e.define(
            space.into(),
            native(space, &[], move |args, _| {
                let parts: Vec<String> = args.iter().map(|a| a.display_str()).collect();
                Ok(Value::Color(format!("{}({})", sp, parts.join(" "))))
            }),
            false,
            false,
        );
    }

    // Standard capability & utility namespaces
    e.define("Console".into(), build_console_module(), false, false);
    e.define("Fs".into(), build_fs_module("Fs"), false, false);
    e.define("Files".into(), build_fs_module("Files"), false, false);
    e.define("Env".into(), build_env_module(), false, false);
    e.define("Process".into(), build_process_module(), false, false);
    e.define("Clock".into(), build_clock_module(), false, false);
    e.define("Random".into(), build_random_module(), false, false);
    e.define("Net".into(), build_net_module(), false, false);
    e.define("Storage".into(), build_storage_module(), false, false);
    e.define("Audit".into(), build_audit_module(), false, false);
    e.define("Security".into(), build_security_module(), false, false);
    e.define("Identity".into(), build_identity_module(), false, false);
    e.define("uid".into(), build_uid_module(), false, false);
    e.define("Math".into(), build_math_module(), false, false);
    e.define("Json".into(), build_json_module(), false, false);
    e.define("Path".into(), build_path_module(), false, false);
    e.define("Collation".into(), build_collation_module(), false, false);
    e.define("fmt".into(), build_fmt_module(), false, false);
    e.define("Test".into(), build_test_module(), false, false);
    e.define("Str".into(), build_str_module(), false, false);
    e.define("List".into(), build_list_module(), false, false);
    e.define("Collections".into(), build_collections_module(), false, false);
    e.define("Web".into(), build_web_module(), false, false);
    e.define("AI".into(), build_ai_module(), false, false);
    e.define("Deploy".into(), build_deploy_module(), false, false);
    e.define("Product".into(), build_product_module(), false, false);
    e.define("Media".into(), build_media_module(), false, false);
    e.define("Spatial".into(), build_spatial_module(), false, false);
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
        "std/web" => Some(build_web_module()),
        "std/ai" => Some(build_ai_module()),
        "std/media" => Some(build_media_module()),
        "std/test" => Some(build_test_module()),
        "std/product" => Some(build_product_module()),
        "std/deploy" => Some(build_deploy_module()),
        _ => None,
    }
}

fn build_console_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "log".into(),
        native("Console.log", &["Console"], |args, rt| {
            for a in &args {
                if a.contains_secret() {
                    return Err(BsError::new(
                        "F-501",
                        "Secret<T> cannot flow to Console.log",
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
    );
    m.insert(
        "read_line".into(),
        native("Console.read_line", &["Console"], |args, _| {
            if let Some(prompt) = args.first() {
                use std::io::Write;
                print!("{}", prompt.display_str());
                let _ = std::io::stdout().flush();
            }
            let mut line = String::new();
            match std::io::stdin().read_line(&mut line) {
                Ok(_) => Ok(Value::Result(Ok(Box::new(Value::Str(
                    line.trim_end_matches(&['\r', '\n'][..]).to_string(),
                ))))),
                Err(e) => Ok(Value::Result(Err(Box::new(Value::Str(e.to_string()))))),
            }
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_fs_module(cap: &'static str) -> Value {
    let mut m = HashMap::new();
    m.insert(
        "read_text".into(),
        native("Fs.read_text", &[cap], |args, _| {
            let path = match args.first() {
                Some(Value::Str(p)) => p,
                _ => return Err(BsError::new("R-101", "read_text(path) expects string path")),
            };
            match std::fs::read_to_string(path) {
                Ok(s) => Ok(Value::Result(Ok(Box::new(Value::Str(s))))),
                Err(e) => Ok(Value::Result(Err(Box::new(Value::Str(e.to_string()))))),
            }
        }),
    );
    m.insert(
        "write_text".into(),
        native("Fs.write_text", &[cap], |args, _| {
            let (path, content) = match args.as_slice() {
                [Value::Str(p), Value::Str(c)] => (p, c),
                _ => {
                    return Err(BsError::new(
                        "R-101",
                        "write_text(path, content) expects strings",
                    ))
                }
            };
            match std::fs::write(path, content) {
                Ok(()) => Ok(Value::Result(Ok(Box::new(Value::UnitLit)))),
                Err(e) => Ok(Value::Result(Err(Box::new(Value::Str(e.to_string()))))),
            }
        }),
    );
    m.insert(
        "exists".into(),
        native("Fs.exists", &[cap], |args, _| {
            let path = match args.first() {
                Some(Value::Str(p)) => p,
                _ => return Err(BsError::new("R-101", "exists(path) expects string path")),
            };
            Ok(Value::Bool(std::path::Path::new(path).exists()))
        }),
    );
    m.insert(
        "list_dir".into(),
        native("Fs.list_dir", &[cap], |args, _| {
            let path = match args.first() {
                Some(Value::Str(p)) => p.as_str(),
                None => ".",
                _ => return Err(BsError::new("R-101", "list_dir(path) expects string path")),
            };
            match std::fs::read_dir(path) {
                Ok(entries) => {
                    let mut out = Vec::new();
                    for ent in entries.flatten() {
                        out.push(Value::Str(ent.file_name().to_string_lossy().to_string()));
                    }
                    out.sort_by(|a, b| a.display_str().cmp(&b.display_str()));
                    Ok(Value::Result(Ok(Box::new(Value::List(Rc::new(
                        RefCell::new(out),
                    ))))))
                }
                Err(e) => Ok(Value::Result(Err(Box::new(Value::Str(e.to_string()))))),
            }
        }),
    );
    m.insert(
        "mkdir".into(),
        native("Fs.mkdir", &[cap], |args, _| {
            let path = match args.first() {
                Some(Value::Str(p)) => p,
                _ => return Err(BsError::new("R-101", "mkdir(path) expects string path")),
            };
            match std::fs::create_dir_all(path) {
                Ok(()) => Ok(Value::Result(Ok(Box::new(Value::UnitLit)))),
                Err(e) => Ok(Value::Result(Err(Box::new(Value::Str(e.to_string()))))),
            }
        }),
    );
    m.insert(
        "remove".into(),
        native("Fs.remove", &[cap], |args, _| {
            let path = match args.first() {
                Some(Value::Str(p)) => p,
                _ => return Err(BsError::new("R-101", "remove(path) expects string path")),
            };
            let p = std::path::Path::new(path);
            let res = if p.is_dir() {
                std::fs::remove_dir_all(p)
            } else {
                std::fs::remove_file(p)
            };
            match res {
                Ok(()) => Ok(Value::Result(Ok(Box::new(Value::UnitLit)))),
                Err(e) => Ok(Value::Result(Err(Box::new(Value::Str(e.to_string()))))),
            }
        }),
    );

    // File operations: read/write are fallible (`Result`), copies and renames
    // are two-phase operations that must not alias their source.
    m.insert(
        "read_lines".into(),
        native("Fs.read_lines", &[cap], |args, _| {
            let path = match args.first() {
                Some(Value::Str(p)) => p.as_str(),
                _ => return Err(BsError::new("R-101", "read_lines(path) expects string path")),
            };
            match std::fs::read_to_string(path) {
                Ok(s) => {
                    let lines = s
                        .split('\n')
                        .map(|l| Value::Str(l.trim_end_matches('\r').to_string()))
                        .collect();
                    Ok(Value::Result(Ok(Box::new(Value::List(
                        Rc::new(RefCell::new(lines)),
                    )))))
                }
                Err(e) => Ok(Value::Result(Err(Box::new(Value::Str(e.to_string()))))),
            }
        }),
    );
    m.insert(
        "copy".into(),
        native("Fs.copy", &[cap], |args, _| {
            let (src, dst) = match args.as_slice() {
                [Value::Str(s), Value::Str(d)] => (s.as_str(), d.as_str()),
                _ => {
                    return Err(BsError::new(
                        "R-101",
                        "copy(src, dst) expects two string paths",
                    ))
                }
            };
            match std::fs::copy(src, dst) {
                Ok(_) => Ok(Value::Result(Ok(Box::new(Value::UnitLit)))),
                Err(e) => Ok(Value::Result(Err(Box::new(Value::Str(e.to_string()))))),
            }
        }),
    );
    m.insert(
        "rename".into(),
        native("Fs.rename", &[cap], |args, _| {
            let (src, dst) = match args.as_slice() {
                [Value::Str(s), Value::Str(d)] => (s.as_str(), d.as_str()),
                _ => {
                    return Err(BsError::new(
                        "R-101",
                        "rename(src, dst) expects two string paths",
                    ))
                }
            };
            match std::fs::rename(src, dst) {
                Ok(()) => Ok(Value::Result(Ok(Box::new(Value::UnitLit)))),
                Err(e) => Ok(Value::Result(Err(Box::new(Value::Str(e.to_string()))))),
            }
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_env_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "get".into(),
        native("Env.get", &["Env"], |args, _| {
            let key = match args.first() {
                Some(Value::Str(k)) => k,
                _ => return Err(BsError::new("R-101", "Env.get(key) expects string key")),
            };
            match std::env::var(key) {
                Ok(v) => Ok(Value::Option(Some(Box::new(Value::Str(v))))),
                Err(_) => Ok(Value::Option(None)),
            }
        }),
    );
    m.insert(
        "args".into(),
        native("Env.args", &["Env"], |_, rt| {
            let items: Vec<Value> = rt.script_args.iter().cloned().map(Value::Str).collect();
            Ok(Value::List(Rc::new(RefCell::new(items))))
        }),
    );
    m.insert(
        "cwd".into(),
        native("Env.cwd", &["Env"], |_, _| {
            let p = std::env::current_dir()
                .map(|d| d.to_string_lossy().to_string())
                .unwrap_or_else(|_| ".".to_string());
            Ok(Value::Str(p))
        }),
    );
    m.insert(
        "has".into(),
        native("Env.has", &["Env"], |args, _| {
            let key = match args.first() {
                Some(Value::Str(k)) => k.as_str(),
                _ => return Err(BsError::new("R-101", "Env.has(key) expects string key")),
            };
            Ok(Value::Bool(std::env::var(key).is_ok()))
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_process_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "run".into(),
        native("Process.run", &["Process"], |args, _| {
            let cmd = match args.first() {
                Some(Value::Str(c)) => c,
                _ => {
                    return Err(BsError::new(
                        "R-101",
                        "Process.run(cmd, [args]) expects command",
                    ))
                }
            };
            let mut command = std::process::Command::new(cmd);
            if let Some(Value::List(arg_list)) = args.get(1) {
                for a in arg_list.borrow().iter() {
                    command.arg(a.display_str());
                }
            }
            match command.output() {
                Ok(out) => {
                    let mut fields = HashMap::new();
                    fields.insert(
                        "status".into(),
                        Value::Int(out.status.code().unwrap_or(-1) as i64),
                    );
                    fields.insert("ok".into(), Value::Bool(out.status.success()));
                    fields.insert(
                        "stdout".into(),
                        Value::Str(String::from_utf8_lossy(&out.stdout).to_string()),
                    );
                    fields.insert(
                        "stderr".into(),
                        Value::Str(String::from_utf8_lossy(&out.stderr).to_string()),
                    );
                    Ok(Value::Result(Ok(Box::new(Value::Struct {
                        name: "ProcessOutput".into(),
                        fields: Rc::new(RefCell::new(fields)),
                    }))))
                }
                Err(e) => Ok(Value::Result(Err(Box::new(Value::Str(e.to_string()))))),
            }
        }),
    );
    m.insert(
        "exit".into(),
        native("Process.exit", &["Process"], |args, _| {
            let code = match args.first() {
                Some(Value::Int(c)) => *c as i32,
                None => 0,
                _ => 1,
            };
            std::process::exit(code);
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_clock_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "now_ms".into(),
        native("Clock.now_ms", &["Clock"], |_, _| {
            let ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);
            Ok(Value::Int(ms))
        }),
    );
    m.insert(
        "now_s".into(),
        native("Clock.now_s", &["Clock"], |_, _| {
            let s = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs_f64())
                .unwrap_or(0.0);
            Ok(Value::Quantity {
                val: s,
                unit: parse_unit("s")?,
            })
        }),
    );
    m.insert(
        "sleep".into(),
        native("Clock.sleep", &["Clock"], |args, _| {
            let ms = match args.first() {
                Some(Value::Int(n)) => (*n).max(0) as u64,
                Some(Value::Quantity { val, unit }) if unit.is_time() => {
                    ((*val * unit.scale * 1000.0).max(0.0)) as u64
                }
                _ => return Err(BsError::new("R-101", "Clock.sleep expects duration or ms")),
            };
            std::thread::sleep(std::time::Duration::from_millis(ms));
            Ok(Value::UnitLit)
        }),
    );
    m.insert(
        "now_ns".into(),
        native("Clock.now_ns", &["Clock"], |_, _| {
            let ns = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as i64)
                .unwrap_or(0);
            Ok(Value::Int(ns))
        }),
    );
    m.insert(
        "add".into(),
        native("Clock.add", &["Clock"], |args, _| {
            let t = arg_at(&args, 0, "Clock.add")?;
            let d = arg_at(&args, 1, "Clock.add")?;
            if let (
                Value::Quantity { val: tv, unit: tu },
                Value::Quantity { val: dv, unit: du },
            ) = (t, d)
            {
                if !tu.is_time() || !du.is_time() {
                    return Err(BsError::new("T-214", "Clock.add expects durations"));
                }
                return Ok(Value::Quantity { val: tv + dv, unit: tu.clone() });
            }
            Err(BsError::new("T-214", "Clock.add expects durations"))
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_random_module() -> Value {
    let seed = Rc::new(RefCell::new(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64 ^ 0x9E3779B97F4A7C15)
            .unwrap_or(0xCAFEBABEDEADBEEF),
    ));
    let mut m = HashMap::new();
    let s1 = seed.clone();
    m.insert(
        "seed".into(),
        native("Random.seed", &["Random"], move |args, _| {
            let v = match args.first() {
                Some(Value::Int(n)) => *n as u64,
                _ => return Err(BsError::new("R-101", "Random.seed(int) expects integer")),
            };
            *s1.borrow_mut() = if v == 0 { 1 } else { v };
            Ok(Value::UnitLit)
        }),
    );
    let s2 = seed.clone();
    m.insert(
        "float".into(),
        native("Random.float", &["Random"], move |_, _| {
            let mut x = *s2.borrow();
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            *s2.borrow_mut() = x;
            Ok(Value::Float((x as f64) / (u64::MAX as f64)))
        }),
    );
    let s3 = seed.clone();
    m.insert(
        "range".into(),
        native("Random.range", &["Random"], move |args, _| {
            if args.len() < 2 {
                return Err(BsError::new(
                    "R-101",
                    "Random.range(min, max) expects 2 args",
                ));
            }
            let mut x = *s3.borrow();
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            *s3.borrow_mut() = x;
            let t = (x as f64) / (u64::MAX as f64);
            match (&args[0], &args[1]) {
                (Value::Int(a), Value::Int(b)) => {
                    let span = (b - a).max(1);
                    Ok(Value::Int(a + ((t * (span as f64)) as i64).min(span - 1)))
                }
                (Value::Quantity { val: v1, unit: u1 }, Value::Quantity { val: v2, unit: u2 }) => {
                    if !u1.compatible_with(u2) {
                        return Err(BsError::new("T-214", "dimension mismatch in Random.range"));
                    }
                    let v2_in_u1 = *v2 * (u2.scale / u1.scale);
                    Ok(Value::Quantity {
                        val: v1 + t * (v2_in_u1 - v1),
                        unit: u1.clone(),
                    })
                }
                _ => {
                    let a = args[0].as_f64()?;
                    let b = args[1].as_f64()?;
                    Ok(Value::Float(a + t * (b - a)))
                }
            }
        }),
    );

    let s_choice = seed.clone();
    m.insert(
        "choice".into(),
        native("Random.choice", &["Random"], move |args, _| {
            let xs = arg_at(&args, 0, "Random.choice")?;
            if let Value::List(ll) = xs {
                let items = ll.borrow();
                if items.is_empty() {
                    return Err(BsError::new(
                        "R-101",
                        "Random.choice expects a non-empty List",
                    ));
                }
                let mut x = *s_choice.borrow();
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                *s_choice.borrow_mut() = x;
                let idx = ((x as f64) / (u64::MAX as f64) * (items.len() as f64)) as usize;
                return Ok(items[idx].clone());
            }
            Err(BsError::new("T-214", "Random.choice expects a List"))
        }),
    );
    let s_shuffle = seed.clone();
    m.insert(
        "shuffle".into(),
        native("Random.shuffle", &["Random"], move |args, _| {
            let xs = arg_at(&args, 0, "Random.shuffle")?;
            if let Value::List(ll) = xs {
                let mut items = ll.borrow().clone();
                for i in (1..items.len()).rev() {
                    let mut x = *s_shuffle.borrow();
                    x ^= x << 13;
                    x ^= x >> 7;
                    x ^= x << 17;
                    *s_shuffle.borrow_mut() = x;
                    let j = ((x as f64) / (u64::MAX as f64) * (i as f64)) as usize;
                    items.swap(i, j);
                }
                return Ok(Value::List(Rc::new(RefCell::new(items))));
            }
            Err(BsError::new("T-214", "Random.shuffle expects a List"))
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_net_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "get".into(),
        native("Net.get", &["Net"], |args, _| {
            let url = args.first().map(|v| v.display_str()).unwrap_or_default();
            Ok(Value::Result(Err(Box::new(Value::Str(format!(
                "NetError.Offline: Net.get({}) requires a 'handle Net with ...:' handler",
                url
            ))))))
        }),
    );
    m.insert(
        "deny".into(),
        native("Net.deny", &[], |_, _| {
            let mut m = HashMap::new();
            m.insert(
                "get".into(),
                native("Net.deny.get", &[], |_, _| {
                    Err(BsError::new(
                        "E-403",
                        "CapabilityDenied: Net is denied by handler",
                    ))
                }),
            );
            Ok(Value::Module(Rc::new(m)))
        }),
    );

    // Typed HTTP verbs. They ride the same `Net` capability: a handler that
    // declares the verb field supplies the implementation, otherwise the call
    // is refused (design rule: capabilities, not ambient globals).
    for verb in ["post", "put", "delete", "head", "patch"] {
        m.insert(
            verb.into(),
            native(&format!("Net.{}", verb), &["Net"], move |args, _| {
                let _ = args;
                Err(BsError::new(
                    "E-403",
                    format!(
                        "CapabilityDenied: Net.{} requires a 'handle Net with {}:' handler",
                        verb, verb
                    ),
                ))
            }),
        );
    }
    Value::Module(Rc::new(m))
}

fn build_storage_module() -> Value {
    let mut m = HashMap::new();
    let mut cap_mod = HashMap::new();
    cap_mod.insert(
        "scoped".into(),
        native("Storage.cap.scoped", &["Storage"], |args, rt| {
            let scope = args.first().map(|v| v.display_str());
            let id = rt.next_cap_id();
            Ok(Value::Cap(CapToken {
                id,
                cap_name: "Storage".into(),
                scope,
                quota_bytes: None,
                ttl_s: None,
                delegate_to: None,
                parent_id: None,
            }))
        }),
    );
    m.insert("cap".into(), Value::Module(Rc::new(cap_mod)));
    m.insert(
        "durability".into(),
        native("Storage.durability", &["Storage"], |_, _| {
            Ok(Value::Str("local-ephemeral".into()))
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_audit_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "append".into(),
        native("Audit.append", &["Audit"], |args, rt| {
            let detail = args
                .iter()
                .map(|a| a.display_str())
                .collect::<Vec<_>>()
                .join(" ");
            rt.audit_log.push(AuditRecord {
                kind: "Audit.append".into(),
                detail,
            });
            Ok(Value::UnitLit)
        }),
    );
    m.insert(
        "records".into(),
        native("Audit.records", &["Audit"], |_, rt| {
            let items = rt
                .audit_log
                .iter()
                .map(|r| Value::Str(format!("[{}] {}", r.kind, r.detail)))
                .collect();
            Ok(Value::List(Rc::new(RefCell::new(items))))
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_security_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "profile".into(),
        native("Security.profile", &[], |args, _| {
            let name = args
                .first()
                .map(|v| v.display_str())
                .unwrap_or_else(|| "web-2026".into());
            let mut fields = HashMap::new();
            fields.insert("name".into(), Value::Str(name));
            fields.insert("kem".into(), Value::Str("X25519+ML-KEM-768".into()));
            fields.insert("sig".into(), Value::Str("Ed25519+ML-DSA-65".into()));
            fields.insert("hash".into(), Value::Str("SHA-256".into()));
            Ok(Value::Struct {
                name: "SecurityProfile".into(),
                fields: Rc::new(RefCell::new(fields)),
            })
        }),
    );
    m.insert(
        "hash_of".into(),
        native("Security.hash_of", &[], |args, _| {
            let v = args
                .first()
                .ok_or_else(|| BsError::new("R-101", "hash_of(val) expects 1 arg"))?;
            Ok(Value::Str(sha256_hex(v.display_repr().as_bytes())))
        }),
    );
    m.insert(
        "constant_time_eq".into(),
        native("Security.constant_time_eq", &[], |args, _| {
            if args.len() < 2 {
                return Err(BsError::new("R-101", "constant_time_eq expects 2 args"));
            }
            let a = args[0].display_str();
            let b = args[1].display_str();
            let ab = a.as_bytes();
            let bb = b.as_bytes();
            let mut diff = ab.len() ^ bb.len();
            for i in 0..ab.len().min(bb.len()) {
                diff |= (ab[i] ^ bb[i]) as usize;
            }
            Ok(Value::Bool(diff == 0))
        }),
    );
    m.insert(
        "kdf".into(),
        native("Security.kdf", &[], |args, _| {
            let pw = str_at(&args, 0, "Security.kdf")?;
            let salt = str_at(&args, 1, "Security.kdf")?;
            let iterations = int_at(&args, 2, "Security.kdf").unwrap_or(1000);
            let mut key = sha256_hex(format!("{}:{}", pw, salt).as_bytes());
            for _ in 0..iterations.min(10_000) {
                key = sha256_hex(format!("{}{}", key, salt).as_bytes());
            }
            Ok(Value::Str(key))
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_identity_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "new_did".into(),
        native("Identity.new_did", &["Identity"], |args, rt| {
            let seed = args
                .first()
                .map(|v| v.display_str())
                .unwrap_or_else(|| format!("{}", rt.next_cap_id()));
            let digest = sha256_hex(seed.as_bytes());
            Ok(Value::Str(format!("did:bs:{}", &digest[..16])))
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_uid_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "new".into(),
        native("uid.new", &["Identity"], |args, rt| {
            let tag = args
                .first()
                .map(|v| v.display_str())
                .unwrap_or_else(|| "Item".into());
            let seq = rt.next_cap_id();
            let h = sha256_hex(format!("{}:{}", tag, seq).as_bytes());
            let prefix: String = tag.to_lowercase().chars().take(3).collect();
            Ok(Value::Uid {
                tag,
                id: format!("{}_{}", prefix, &h[..12]),
            })
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_math_module() -> Value {
    let mut m = HashMap::new();
    m.insert("pi".into(), Value::Float(std::f64::consts::PI));
    m.insert("e".into(), Value::Float(std::f64::consts::E));
    m.insert("tau".into(), Value::Float(std::f64::consts::TAU));
    m.insert("phi".into(), Value::Float(1.618_033_988_749_894_f64));
    m.insert("sqrt2".into(), Value::Float(std::f64::consts::SQRT_2));

    // Unary functions. Angle-only functions reject non-angle quantities,
    // `abs`/`sqrt` preserve dimensions, all others require a scalar.
    for (name, func) in [
        ("sin", f64::sin as fn(f64) -> f64),
        ("cos", f64::cos),
        ("tan", f64::tan),
        ("asin", f64::asin),
        ("acos", f64::acos),
        ("atan", f64::atan),
        ("sinh", f64::sinh),
        ("cosh", f64::cosh),
        ("tanh", f64::tanh),
        ("sqrt", f64::sqrt),
        ("cbrt", f64::cbrt),
        ("abs", f64::abs),
        ("floor", f64::floor),
        ("ceil", f64::ceil),
        ("round", f64::round),
        ("trunc", f64::trunc),
        ("fract", f64::fract),
        ("ln", f64::ln),
        ("log2", f64::log2),
        ("log10", f64::log10),
        ("exp", f64::exp),
    ] {
        let fname = format!("Math.{}", name);
        m.insert(
            name.into(),
            native(&fname.clone(), &[], move |args, _| {
                let v = arg_at(&args, 0, &fname)?;
                match v {
                    Value::Quantity { val, unit }
                        if matches!(name, "sin" | "cos" | "tan" | "asin" | "acos" | "atan") =>
                    {
                        if !unit.is_angle() {
                            return Err(BsError::new(
                                "T-214",
                                format!("{} requires an angle unit (rad or deg)", name),
                            ));
                        }
                        Ok(Value::Float(func(*val * unit.scale)))
                    }
                    Value::Quantity { val, unit }
                        if matches!(name, "abs" | "floor" | "ceil" | "round" | "trunc") =>
                    {
                        Ok(Value::Quantity {
                            val: func(*val),
                            unit: unit.clone(),
                        })
                    }
                    Value::Quantity { val, unit } if name == "sqrt" || name == "cbrt" => {
                        let power = if name == "sqrt" { 2i64 } else { 3i64 };
                        let result_u = unit
                            .clone()
                            .pow_rational(Rational::new(1, power));
                        let canonical = (*val * unit.scale).powf(1.0 / power as f64);
                        if result_u.is_dimensionless() {
                            Ok(Value::Float(canonical))
                        } else {
                            Ok(Value::Quantity {
                                val: canonical,
                                unit: result_u,
                            })
                        }
                    }
                    other => Ok(Value::Float(func(number(other)?))),
                }
            }),
        );
    }

    for (name, f) in [
        ("min", f64::min as fn(f64, f64) -> f64),
        ("max", f64::max),
        ("pow", f64::powf),
        ("atan2", f64::atan2),
        ("hypot", f64::hypot),
    ] {
        let fname = format!("Math.{}", name);
        m.insert(
            name.into(),
            native(&fname.clone(), &[], move |args, _| {
                let a = number(arg_at(&args, 0, &fname)?)?;
                let b = number(arg_at(&args, 1, &fname)?)?;
                Ok(Value::Float(f(a, b)))
            }),
        );
    }

    m.insert(
        "clamp".into(),
        native("Math.clamp", &[], |args, _| {
            let v = number(arg_at(&args, 0, "Math.clamp")?)?;
            let lo = number(arg_at(&args, 1, "Math.clamp")?)?;
            let hi = number(arg_at(&args, 2, "Math.clamp")?)?;
            Ok(Value::Float(v.max(lo).min(hi)))
        }),
    );

    // Statistics. `sum`/`mean` keep the input dimension, so averaging a
    // list of `m` yields `m`, never a bare number (§14 rule 3).
    m.insert(
        "sum".into(),
        native("Math.sum", &[], |args, _| {
            let items = elements(arg_at(&args, 0, "Math.sum")?)?;
            sum_values(&items, "Math.sum")
        }),
    );
    m.insert(
        "mean".into(),
        native("Math.mean", &[], |args, _| {
            let items = elements(arg_at(&args, 0, "Math.mean")?)?;
            if items.is_empty() {
                return Err(BsError::new("R-101", "Math.mean of empty sequence"));
            }
            let total = sum_values(&items, "Math.mean")?;
            let n = items.len() as f64;
            match total {
                Value::Quantity { val, unit } => Ok(Value::Quantity { val: val / n, unit }),
                Value::Float(f) => Ok(Value::Float(f / n)),
                Value::Int(i) => Ok(Value::Float(i as f64 / n)),
                other => Ok(other),
            }
        }),
    );
    m.insert(
        "median".into(),
        native("Math.median", &[], |args, _| {
            let mut items: Vec<f64> = elements(arg_at(&args, 0, "Math.median")?)?
                .iter()
                .map(number)
                .collect::<BsResult<_>>()?;
            if items.is_empty() {
                return Err(BsError::new("R-101", "Math.median of empty sequence"));
            }
            items.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let mid = items.len() / 2;
            let median = if items.len() % 2 == 0 {
                (items[mid - 1] + items[mid]) / 2.0
            } else {
                items[mid]
            };
            Ok(Value::Float(median))
        }),
    );
    m.insert(
        "variance".into(),
        native("Math.variance", &[], |args, _| {
            let items = elements(arg_at(&args, 0, "Math.variance")?)?;
            if items.len() < 2 {
                return Err(BsError::new("R-101", "Math.variance needs >= 2 samples"));
            }
            let avg = number(&sum_values(&items, "Math.variance")?)? / items.len() as f64;
            let mut squared = 0.0;
            for v in &items {
                let d = number(v)? - avg;
                squared += d * d;
            }
            // Sample variance (n-1), matching statistics convention.
            Ok(Value::Float(squared / (items.len() - 1) as f64))
        }),
    );
    m.insert(
        "stddev".into(),
        native("Math.stddev", &[], |args, _| {
            let variance = number(arg_at(&args, 0, "Math.stddev")?)?;
            Ok(Value::Float(variance.sqrt()))
        }),
    );

    // Linear algebra over lists/vectors.
    m.insert(
        "dot".into(),
        native("Math.dot", &[], |args, _| {
            let a = elements(arg_at(&args, 0, "Math.dot")?)?;
            let b = elements(arg_at(&args, 1, "Math.dot")?)?;
            if a.len() != b.len() {
                return Err(BsError::new("T-214", "Math.dot: vector arity mismatch"));
            }
            let mut result: Option<Value> = None;
            for (x, y) in a.iter().zip(b.iter()) {
                let p = match (x, y) {
                    (
                        Value::Quantity { val: v1, unit: u1 },
                        Value::Quantity { val: v2, unit: u2 },
                    ) => {
                        let prod = u1.mul(u2)?;
                        Value::Quantity {
                            val: v1 * u1.scale * v2 * u2.scale,
                            unit: prod,
                        }
                    }
                    _ => Value::Float(number(x)? * number(y)?),
                };
                result = Some(match result {
                    None => p,
                    Some(acc) => match (acc, p) {
                        (
                            Value::Quantity { val: a1, unit: u1 },
                            Value::Quantity { val: a2, unit: u2 },
                        ) => Value::Quantity {
                            val: a1 + in_unit(&Value::Quantity { val: a2, unit: u2 }, &u1)?,
                            unit: u1,
                        },
                        (a, b) => Value::Float(number(&a)? + number(&b)?),
                    },
                });
            }
            Ok(result.unwrap_or(Value::Float(0.0)))
        }),
    );
    m.insert(
        "cross".into(),
        native("Math.cross", &[], |args, _| {
            let a = elements(arg_at(&args, 0, "Math.cross")?)?;
            let b = elements(arg_at(&args, 1, "Math.cross")?)?;
            if a.len() != 3 || b.len() != 3 {
                return Err(BsError::new("T-214", "Math.cross expects two 3-vectors"));
            }
            let (a1, a2, a3) = (number(&a[0])?, number(&a[1])?, number(&a[2])?);
            let (b1, b2, b3) = (number(&b[0])?, number(&b[1])?, number(&b[2])?);
            Ok(list_value(vec![
                Value::Float(a2 * b3 - a3 * b2),
                Value::Float(a3 * b1 - a1 * b3),
                Value::Float(a1 * b2 - a2 * b1),
            ]))
        }),
    );
    m.insert(
        "norm".into(),
        native("Math.norm", &[], |args, _| {
            let a = elements(arg_at(&args, 0, "Math.norm")?)?;
            let sum: f64 = a
                .iter()
                .map(number)
                .collect::<BsResult<Vec<_>>>()?
                .into_iter()
                .map(|x| x * x)
                .sum();
            Ok(Value::Float(sum.sqrt()))
        }),
    );
    m.insert(
        "distance".into(),
        native("Math.distance", &[], |args, _| {
            let a = elements(arg_at(&args, 0, "Math.distance")?)?;
            let b = elements(arg_at(&args, 1, "Math.distance")?)?;
            if a.len() != b.len() {
                return Err(BsError::new("T-214", "Math.distance: arity mismatch"));
            }
            let mut acc = 0.0;
            for (x, y) in a.iter().zip(b.iter()) {
                let d = match (x, y) {
                    (
                        Value::Quantity { val: v1, unit: u1 },
                        Value::Quantity { val: v2, unit: u2 },
                    ) => {
                        let b1 = v1 * u1.scale;
                        let b2 = v2 * u2.scale;
                        b1 - b2
                    }
                    _ => number(x)? - number(y)?,
                };
                acc += d * d;
            }
            Ok(Value::Float(acc.sqrt()))
        }),
    );
    m.insert(
        "transpose".into(),
        native("Math.transpose", &[], |args, _| {
            let rows = elements(arg_at(&args, 0, "Math.transpose")?)?;
            let mut matrix = Vec::new();
            for row in &rows {
                matrix.push(elements(row)?);
            }
            if matrix.is_empty() {
                return Ok(list_value(Vec::new()));
            }
            let cols = matrix[0].len();
            if matrix.iter().any(|r| r.len() != cols) {
                return Err(BsError::new("T-214", "Math.transpose: ragged matrix"));
            }
            let out = (0..cols)
                .map(|c| list_value(matrix.iter().map(|r| r[c].clone()).collect()))
                .collect();
            Ok(list_value(out))
        }),
    );
    m.insert(
        "mat_mul".into(),
        native("Math.mat_mul", &[], |args, _| {
            let a = elements(arg_at(&args, 0, "Math.mat_mul")?)?;
            let b = elements(arg_at(&args, 1, "Math.mat_mul")?)?;
            let mut left = Vec::new();
            for row in &a {
                left.push(elements(row)?);
            }
            let mut right = Vec::new();
            for row in &b {
                right.push(elements(row)?);
            }
            if left.is_empty() || right.is_empty() || right[0].len() != left.len() {
                return Err(BsError::new("T-214", "Math.mat_mul: shape mismatch"));
            }
            let cols = right[0].len();
            let mut out = Vec::new();
            for row in &left {
                let mut result_row = Vec::new();
                for c in 0..cols {
                    let mut total = 0.0;
                    for (k, x) in row.iter().enumerate() {
                        total += number(x)? * number(&right[k][c])?;
                    }
                    result_row.push(Value::Float(total));
                }
                out.push(list_value(result_row));
            }
            Ok(list_value(out))
        }),
    );

    // Fixed-point helpers make decimal precision explicit (§3.1).
    m.insert(
        "fixed".into(),
        native("Math.fixed", &[], |args, _| {
            let places = int_at(&args, 1, "Math.fixed").unwrap_or(3).max(0) as u32;
            let scale = 10i64.pow(places);
            Ok(Value::Int(
                (number(arg_at(&args, 0, "Math.fixed")?)? * scale as f64).round() as i64,
            ))
        }),
    );
    m.insert(
        "unfixed".into(),
        native("Math.unfixed", &[], |args, _| {
            let places = int_at(&args, 1, "Math.unfixed").unwrap_or(3).max(0) as u32;
            let scale = 10f64.powi(places as i32);
            Ok(Value::Float(
                int_at(&args, 0, "Math.unfixed")? as f64 / scale,
            ))
        }),
    );

    // --- Higher-order and special-function numeric operations ---------
    m.insert(
        "lerp".into(),
        native("Math.lerp", &[], |args, _| {
            let a = arg_at(&args, 0, "Math.lerp")?;
            let b = arg_at(&args, 1, "Math.lerp")?;
            let t = number(arg_at(&args, 2, "Math.lerp")?)?;
            if let (Value::Quantity { val: va, unit }, Value::Quantity { val: vb, .. }) = (a, b) {
                return Ok(Value::Quantity { val: va + (vb - va) * t, unit: unit.clone() });
            }
            let lo = number(&a)?;
            let hi = number(&b)?;
            Ok(Value::Float(lo + (hi - lo) * t))
        }),
    );
    m.insert(
        "gcd".into(),
        native("Math.gcd", &[], |args, _| {
            let a = number(arg_at(&args, 0, "Math.gcd")?)? as i64;
            let b = number(arg_at(&args, 1, "Math.gcd")?)? as i64;
            let (mut x, mut y) = (a.abs(), b.abs());
            while y != 0 {
                let t = x % y;
                x = y;
                y = t;
            }
            Ok(Value::Int(x))
        }),
    );
    m.insert(
        "lcm".into(),
        native("Math.lcm", &[], |args, _| {
            let a = number(arg_at(&args, 0, "Math.lcm")?)? as i64;
            let b = number(arg_at(&args, 1, "Math.lcm")?)? as i64;
            let (mut x, mut y) = (a.abs(), b.abs());
            while y != 0 {
                let t = x % y;
                x = y;
                y = t;
            }
            let g = x;
            Ok(Value::Int((a / g.max(1)).max(1) * b))
        }),
    );
    m.insert(
        "radians".into(),
        native("Math.radians", &[], |args, _| {
            Ok(Value::Float(
                number(arg_at(&args, 0, "Math.radians")?)? * std::f64::consts::PI / 180.0,
            ))
        }),
    );
    m.insert(
        "degrees".into(),
        native("Math.degrees", &[], |args, _| {
            Ok(Value::Float(
                number(arg_at(&args, 0, "Math.degrees")?)? * 180.0 / std::f64::consts::PI,
            ))
        }),
    );
    m.insert(
        "is_nan".into(),
        native("Math.is_nan", &[], |args, _| {
            Ok(Value::Bool(number(arg_at(&args, 0, "Math.is_nan")?)?.is_nan()))
        }),
    );
    m.insert(
        "is_infinite".into(),
        native("Math.is_infinite", &[], |args, _| {
            Ok(Value::Bool(number(arg_at(&args, 0, "Math.is_infinite")?)?.is_infinite()))
        }),
    );
    m.insert(
        "sign".into(),
        native("Math.sign", &[], |args, _| {
            let n = number(arg_at(&args, 0, "Math.sign")?)?;
            Ok(Value::Int(if n > 0.0 { 1 } else if n < 0.0 { -1 } else { 0 }))
        }),
    );
    m.insert(
        "log".into(),
        native("Math.log", &[], |args, _| {
            let x = number(arg_at(&args, 0, "Math.log")?)?;
            match args.get(1) {
                Some(b) => Ok(Value::Float(x.ln() / number(b)? .ln())),
                None => Ok(Value::Float(x.ln())),
            }
        }),
    );
    m.insert(
        "range".into(),
        native("Math.range", &[], |args, _| {
            let min = number(arg_at(&args, 0, "Math.range")?)?;
            let max = number(arg_at(&args, 1, "Math.range")?)?;
            let step = if args.len() > 2 {
                number(arg_at(&args, 2, "Math.range")?)?
            } else {
                (max - min).max(1e-9)
            };
            if step <= 0.0 {
                return Err(BsError::new("R-101", "Math.range step must be positive"));
            }
            let mut out = Vec::new();
            let mut v = min;
            while v < max - 1e-12 {
                out.push(Value::Float(v));
                v += step;
            }
            if out.is_empty() {
                out.push(Value::Float(max));
            }
            Ok(Value::List(Rc::new(RefCell::new(out))))
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_json_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "stringify".into(),
        native("Json.stringify", &[], |args, _| {
            let v = args
                .first()
                .ok_or_else(|| BsError::new("R-101", "Json.stringify expects 1 arg"))?;
            if v.contains_secret() {
                return Err(BsError::new(
                    "F-501",
                    "Secret<T> cannot be serialized to public JSON",
                ));
            }
            Ok(Value::Str(to_json(v)))
        }),
    );
    m.insert(
        "parse".into(),
        native("Json.parse", &[], |args, _| {
            let s = match args.first() {
                Some(Value::Str(s)) => s.as_str(),
                _ => return Err(BsError::new("R-101", "Json.parse expects string")),
            };
            match parse_json(s) {
                Ok(v) => Ok(Value::Result(Ok(Box::new(v)))),
                Err(e) => Ok(Value::Result(Err(Box::new(Value::Str(e))))),
            }
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_path_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "join".into(),
        native("Path.join", &[], |args, _| {
            let mut pb = std::path::PathBuf::new();
            for a in args {
                pb.push(a.display_str());
            }
            Ok(Value::Str(pb.to_string_lossy().to_string()))
        }),
    );
    m.insert(
        "basename".into(),
        native("Path.basename", &[], |args, _| {
            let p = args.first().map(|v| v.display_str()).unwrap_or_default();
            let b = std::path::Path::new(&p)
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            Ok(Value::Str(b))
        }),
    );
    m.insert(
        "dirname".into(),
        native("Path.dirname", &[], |args, _| {
            let p = args.first().map(|v| v.display_str()).unwrap_or_default();
            let d = std::path::Path::new(&p)
                .parent()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            Ok(Value::Str(d))
        }),
    );
    m.insert(
        "ext".into(),
        native("Path.ext", &[], |args, _| {
            let p = args.first().map(|v| v.display_str()).unwrap_or_default();
            let e = std::path::Path::new(&p)
                .extension()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            Ok(Value::Str(e))
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_str_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "split".into(),
        native("str.split", &[], |args, _| {
            let (s, sep) = match args.as_slice() {
                [Value::Str(s), Value::Str(sep)] => (s, sep),
                _ => return Err(BsError::new("R-101", "split(s, sep) expects 2 strings")),
            };
            let parts = s
                .split(sep.as_str())
                .map(|x| Value::Str(x.to_string()))
                .collect();
            Ok(Value::List(Rc::new(RefCell::new(parts))))
        }),
    );

    // --- String operations -------------------------------------------------
    m.insert(
        "trim".into(),
        native("str.trim", &[], |args, _| {
            let s = str_at(&args, 0, "str.trim")?;
            Ok(Value::Str(s.trim().to_string()))
        }),
    );
    m.insert(
        "trim_start".into(),
        native("str.trim_start", &[], |args, _| {
            let s = str_at(&args, 0, "str.trim_start")?;
            Ok(Value::Str(s.trim_start().to_string()))
        }),
    );
    m.insert(
        "trim_end".into(),
        native("str.trim_end", &[], |args, _| {
            let s = str_at(&args, 0, "str.trim_end")?;
            Ok(Value::Str(s.trim_end().to_string()))
        }),
    );
    m.insert(
        "upper".into(),
        native("str.upper", &[], |args, _| {
            let s = str_at(&args, 0, "str.upper")?;
            Ok(Value::Str(s.to_uppercase()))
        }),
    );
    m.insert(
        "lower".into(),
        native("str.lower", &[], |args, _| {
            let s = str_at(&args, 0, "str.lower")?;
            Ok(Value::Str(s.to_lowercase()))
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
    Value::Module(Rc::new(m))
}

fn build_list_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "sort".into(),
        native("list.sort", &[], |args, _| {
            let Some(Value::List(l)) = args.first() else {
                return Err(BsError::new("R-101", "list.sort(xs) expects List"));
            };
            let mut items = l.borrow().clone();
            items.sort_by(|a, b| a.display_str().cmp(&b.display_str()));
            Ok(Value::List(Rc::new(RefCell::new(items))))
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_collections_module() -> Value {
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

    // Queue: bounded FIFO with an explicit capacity (Ch. 11/26). A full queue
    // is a Result error, never a silent drop.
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

    // Priority queue: `push(q, item, priority)` pops the lowest priority.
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

    // Index: a secondary index over rows, keyed by one field.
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

    // CRDT grow-only counter: merge is a pointwise max, so replicas converge.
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

    // Pure sequence helpers used across scripts.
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

    // --- Map operations: maps are vectors of (key, value) pairs -----------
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

    // --- Set operations ------------------------------------------------------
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
            let v = arg_at(&args, 1, "Set.has")?.clone();
            Ok(Value::Bool(
                if let Value::Set(ss) = s {
                    ss.borrow().contains(&v)
                } else {
                    false
                },
            ))
        }),
    );
    m.insert(
        "set_size".into(),
        native("std/collections.set_size", &[], |args, _| {
            let s = arg_at(&args, 0, "Set.size")?;
            Ok(Value::Int(
                if let Value::Set(ss) = s {
                    ss.borrow().len() as i64
                } else {
                    0
                },
            ))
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

    // --- List operations ------------------------------------------------------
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
            let v = arg_at(&args, 1, "list.index_of")?.clone();
            let mut idx: Option<i64> = None;
            if let Value::List(ll) = xs {
                for (i, item) in ll.borrow().iter().enumerate() {
                    if *item == v {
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

fn build_spatial_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "dot".into(),
        native("std/spatial.dot", &[], |args, _| {
            let (Some(Value::List(a)), Some(Value::List(b))) = (args.first(), args.get(1)) else {
                return Err(BsError::new("R-101", "dot(v1, v2) expects two vectors"));
            };
            let va = a.borrow();
            let vb = b.borrow();
            let mut sum = 0.0;
            for (x, y) in va.iter().zip(vb.iter()) {
                sum += x.as_f64().unwrap_or(0.0) * y.as_f64().unwrap_or(0.0);
            }
            Ok(Value::Float(sum))
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_collation_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "codepoint".into(),
        native("Collation.codepoint", &[], |args, _| {
            if args.len() < 2 {
                return Err(BsError::new(
                    "R-101",
                    "Collation.codepoint(a, b) expects 2 strings",
                ));
            }
            let ord = args[0].display_str().cmp(&args[1].display_str());
            Ok(Value::Int(match ord {
                std::cmp::Ordering::Less => -1,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            }))
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_fmt_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "num".into(),
        native("fmt.num", &[], |args, _| {
            let v = args.first().map(|v| v.display_str()).unwrap_or_default();
            Ok(Value::Str(v))
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_web_module() -> Value {
    let mut m = HashMap::new();
    m.insert("Collation".into(), build_collation_module());
    m.insert("fmt".into(), build_fmt_module());
    Value::Module(Rc::new(m))
}

/// `std/media`: images, audio, video, camera, microphone, streams, codecs.
///
/// Capability-gated: this module exposes no ambient access. Real media
/// operations require `Camera`, `Microphone`, `Haptics`, `Gpu`, or a `Net`
/// handler; without one the compiler/runtime rejects the call. The native
/// surface here is intentionally empty rather than pretending to reach
/// hardware.
fn build_media_module() -> Value {
    Value::Module(Rc::new(HashMap::new()))
}

fn build_ai_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "stub".into(),
        native("std/ai.stub", &["Npu"], |args, _| {
            Ok(Value::Result(Ok(Box::new(
                args.into_iter().next().unwrap_or(Value::UnitLit),
            ))))
        }),
    );
    m.insert(
        "complete".into(),
        native("std/ai.complete", &["Npu"], |args, _| {
            let prompt = args
                .first()
                .map(|v| v.display_str())
                .unwrap_or_default();
            let value = Value::Str(format!("AI completion for: {}", prompt));
            Ok(Value::Result(Ok(Box::new(value))))
        }),
    );
    m.insert(
        "embed".into(),
        native("std/ai.embed", &["Npu"], |args, _| {
            let text = args
                .first()
                .map(|v| v.display_str())
                .unwrap_or_default();
            let digest = sha256_hex(text.as_bytes());
            let mut out = Vec::new();
            for b in digest.bytes() {
                out.push(Value::Float((b as f64) / 255.0));
            }
            let value = Value::List(Rc::new(RefCell::new(out)));
            Ok(Value::Result(Ok(Box::new(value))))
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_test_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "expect".into(),
        native("std/test.expect", &[], |args, _| {
            let cond = args
                .first()
                .ok_or_else(|| BsError::new("R-101", "expect(cond)"))?;
            if !cond.is_truthy()? {
                return Err(BsError::new("TEST-FAIL", "expectation failed"));
            }
            Ok(Value::UnitLit)
        }),
    );
    m.insert(
        "assert_eq".into(),
        native("std/test.assert_eq", &[], |args, _| {
            if args.len() < 2 {
                return Err(BsError::new("R-101", "assert_eq expects 2 arguments"));
            }
            if args[0] != args[1] {
                return Err(BsError::new(
                    "TEST-FAIL",
                    format!(
                        "assert_eq failed: expected {} == {}",
                        args[0].display_repr(),
                        args[1].display_repr()
                    ),
                ));
            }
            Ok(Value::UnitLit)
        }),
    );
    m.insert(
        "assert_true".into(),
        native("std/test.assert_true", &[], |args, _| {
            let cond = args
                .first()
                .ok_or_else(|| BsError::new("R-101", "assert_true expects 1 argument"))?;
            if !cond.is_truthy()? {
                return Err(BsError::new(
                    "TEST-FAIL",
                    "assert_true failed: condition was false",
                ));
            }
            Ok(Value::UnitLit)
        }),
    );
    m.insert(
        "assert_false".into(),
        native("std/test.assert_false", &[], |args, _| {
            let cond = args
                .first()
                .ok_or_else(|| BsError::new("R-101", "assert_false expects 1 argument"))?;
            if cond.is_truthy()? {
                return Err(BsError::new(
                    "TEST-FAIL",
                    "assert_false failed: condition was true",
                ));
            }
            Ok(Value::UnitLit)
        }),
    );
    Value::Module(Rc::new(m))
}

fn build_product_module() -> Value {
    let mut m = HashMap::new();
    m.insert("canon_version".into(), Value::Int(3));
    Value::Module(Rc::new(m))
}

fn build_deploy_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "publish".into(),
        native("std/deploy.publish", &["Deploy"], |_, _| {
            Ok(Value::Result(Ok(Box::new(Value::Str("published".into())))))
        }),
    );
    Value::Module(Rc::new(m))
}
