use super::core::*;
use bs_diagnostics::BsError;
use bs_ir::value::Value;
use bs_units::parse_unit;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub(crate) fn build_console_module() -> Value {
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
                Ok(_) => Ok(ok_value(Value::Str(
                    line.trim_end_matches(&['\r', '\n'][..]).to_string(),
                ))),
                Err(e) => Ok(err_value(e.to_string())),
            }
        }),
    );
    attach_cap_handlers(&mut m, "Console", &["log", "read_line"]);
    Value::Module(Rc::new(m))
}

pub(crate) fn build_fs_module(cap: &'static str) -> Value {
    let mut m = HashMap::new();
    m.insert(
        "read_text".into(),
        native(&format!("{}.read_text", cap), &[cap], |args, _| {
            let path = str_at(&args, 0, "read_text")?;
            match std::fs::read_to_string(path) {
                Ok(s) => Ok(ok_value(Value::Str(s))),
                Err(e) => Ok(err_value(e.to_string())),
            }
        }),
    );
    m.insert(
        "read".into(),
        native(&format!("{}.read", cap), &[cap], |args, _| {
            let path = str_at(&args, 0, "Files.read")?;
            match std::fs::read(path) {
                Ok(b) => Ok(ok_value(Value::Bytes(b))),
                Err(e) => Ok(err_value(e.to_string())),
            }
        }),
    );
    m.insert(
        "write_text".into(),
        native(&format!("{}.write_text", cap), &[cap], |args, _| {
            let path = str_at(&args, 0, "write_text")?;
            let content = str_at(&args, 1, "write_text")?;
            match std::fs::write(path, content) {
                Ok(()) => Ok(ok_value(Value::UnitLit)),
                Err(e) => Ok(err_value(e.to_string())),
            }
        }),
    );
    m.insert(
        "write".into(),
        native(&format!("{}.write", cap), &[cap], |args, _| {
            let path = str_at(&args, 0, "Files.write")?;
            let data = arg_at(&args, 1, "Files.write")?;
            let res = match data {
                Value::Bytes(b) => std::fs::write(path, b),
                Value::Str(s) => std::fs::write(path, s),
                other => std::fs::write(path, other.display_str()),
            };
            match res {
                Ok(()) => Ok(ok_value(Value::UnitLit)),
                Err(e) => Ok(err_value(e.to_string())),
            }
        }),
    );
    m.insert(
        "exists".into(),
        native(&format!("{}.exists", cap), &[cap], |args, _| {
            let path = str_at(&args, 0, "exists")?;
            Ok(Value::Bool(std::path::Path::new(path).exists()))
        }),
    );
    let list_fn = native(&format!("{}.list_dir", cap), &[cap], |args, _| {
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
                out.sort_by_key(|a| a.display_str());
                Ok(ok_value(list_value(out)))
            }
            Err(e) => Ok(err_value(e.to_string())),
        }
    });
    m.insert("list_dir".into(), list_fn.clone());
    m.insert("list".into(), list_fn);
    m.insert(
        "mkdir".into(),
        native(&format!("{}.mkdir", cap), &[cap], |args, _| {
            let path = str_at(&args, 0, "mkdir")?;
            match std::fs::create_dir_all(path) {
                Ok(()) => Ok(ok_value(Value::UnitLit)),
                Err(e) => Ok(err_value(e.to_string())),
            }
        }),
    );
    m.insert(
        "remove".into(),
        native(&format!("{}.remove", cap), &[cap], |args, _| {
            let path = str_at(&args, 0, "remove")?;
            let p = std::path::Path::new(path);
            let res = if p.is_dir() {
                std::fs::remove_dir_all(p)
            } else {
                std::fs::remove_file(p)
            };
            match res {
                Ok(()) => Ok(ok_value(Value::UnitLit)),
                Err(e) => Ok(err_value(e.to_string())),
            }
        }),
    );
    m.insert(
        "read_lines".into(),
        native(&format!("{}.read_lines", cap), &[cap], |args, _| {
            let path = str_at(&args, 0, "read_lines")?;
            match std::fs::read_to_string(path) {
                Ok(s) => {
                    let lines = s
                        .split('\n')
                        .map(|l| Value::Str(l.trim_end_matches('\r').to_string()))
                        .collect();
                    Ok(ok_value(list_value(lines)))
                }
                Err(e) => Ok(err_value(e.to_string())),
            }
        }),
    );
    m.insert(
        "copy".into(),
        native(&format!("{}.copy", cap), &[cap], |args, _| {
            let src = str_at(&args, 0, "copy")?;
            let dst = str_at(&args, 1, "copy")?;
            match std::fs::copy(src, dst) {
                Ok(_) => Ok(ok_value(Value::UnitLit)),
                Err(e) => Ok(err_value(e.to_string())),
            }
        }),
    );
    m.insert(
        "rename".into(),
        native(&format!("{}.rename", cap), &[cap], |args, _| {
            let src = str_at(&args, 0, "rename")?;
            let dst = str_at(&args, 1, "rename")?;
            match std::fs::rename(src, dst) {
                Ok(()) => Ok(ok_value(Value::UnitLit)),
                Err(e) => Ok(err_value(e.to_string())),
            }
        }),
    );
    m.insert(
        "watch".into(),
        native(&format!("{}.watch", cap), &[cap], |args, _| {
            let path = str_at(&args, 0, "Files.watch")?;
            Ok(Value::Stream(vec![Value::Str(path.to_string())]))
        }),
    );
    attach_cap_handlers(
        &mut m,
        cap,
        &[
            "read_text",
            "read",
            "write_text",
            "write",
            "exists",
            "list_dir",
            "list",
            "mkdir",
            "remove",
            "read_lines",
            "copy",
            "rename",
            "watch",
        ],
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_env_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "get".into(),
        native("Env.get", &["Env"], |args, _| {
            let key = str_at(&args, 0, "Env.get")?;
            match std::env::var(key) {
                Ok(v) => Ok(Value::Option(Some(Box::new(Value::Str(v))))),
                Err(_) => Ok(Value::Option(None)),
            }
        }),
    );
    m.insert(
        "args".into(),
        native("Env.args", &["Env"], |_, rt| {
            let items: Vec<Value> = rt.script_args().iter().cloned().map(Value::Str).collect();
            Ok(list_value(items))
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
            let key = str_at(&args, 0, "Env.has")?;
            Ok(Value::Bool(std::env::var(key).is_ok()))
        }),
    );
    attach_cap_handlers(&mut m, "Env", &["get", "args", "cwd", "has"]);
    Value::Module(Rc::new(m))
}

pub(crate) fn build_process_module() -> Value {
    let mut m = HashMap::new();
    let run_fn = native("Process.run", &["Process"], |args, _| {
        let cmd = str_at(&args, 0, "Process.run")?;
        let mut command = std::process::Command::new(cmd);
        if let Some(Value::List(arg_list)) = args.get(1) {
            for a in arg_list.borrow().iter() {
                command.arg(a.display_str());
            }
        }
        match command.output() {
            Ok(out) => Ok(ok_value(struct_value(
                "ProcessOutput",
                vec![
                    ("status", Value::Int(out.status.code().unwrap_or(-1) as i64)),
                    ("ok", Value::Bool(out.status.success())),
                    (
                        "stdout",
                        Value::Str(String::from_utf8_lossy(&out.stdout).to_string()),
                    ),
                    (
                        "stderr",
                        Value::Str(String::from_utf8_lossy(&out.stderr).to_string()),
                    ),
                ],
            ))),
            Err(e) => Ok(err_value(e.to_string())),
        }
    });
    m.insert("run".into(), run_fn.clone());
    m.insert("exec".into(), run_fn.clone());
    m.insert("spawn".into(), run_fn);
    m.insert(
        "env".into(),
        native("Process.env", &["Process"], |args, _| {
            let key = str_at(&args, 0, "Process.env")?;
            Ok(match std::env::var(key) {
                Ok(v) => Value::Option(Some(Box::new(Value::Str(v)))),
                Err(_) => Value::Option(None),
            })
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
    attach_cap_handlers(&mut m, "Process", &["run", "exec", "spawn", "env", "exit"]);
    Value::Module(Rc::new(m))
}

pub(crate) fn build_clock_module() -> Value {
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
    let now_s_fn = native("Clock.now_s", &["Clock"], |_, _| {
        let s = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0);
        Ok(Value::Quantity {
            val: s,
            unit: parse_unit("s")?,
        })
    });
    m.insert("now_s".into(), now_s_fn.clone());
    m.insert("now".into(), now_s_fn.clone());
    m.insert("wall".into(), now_s_fn.clone());
    m.insert("monotonic".into(), now_s_fn.clone());
    m.insert("trusted".into(), now_s_fn);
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
        "after".into(),
        native("Clock.after", &["Clock"], |args, _| {
            let d = arg_at(&args, 0, "Clock.after")?.clone();
            Ok(Value::Task(Box::new(d)))
        }),
    );
    m.insert(
        "timer".into(),
        native("Clock.timer", &["Clock"], |args, _| {
            let d = arg_at(&args, 0, "Clock.timer")?.clone();
            Ok(Value::Stream(vec![d]))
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
            if let (Value::Quantity { val: tv, unit: tu }, Value::Quantity { val: dv, unit: du }) =
                (t, d)
            {
                if !tu.is_time() || !du.is_time() {
                    return Err(BsError::new("T-214", "Clock.add expects durations"));
                }
                let dv_in_tu = dv * (du.scale / tu.scale);
                return Ok(Value::Quantity {
                    val: tv + dv_in_tu,
                    unit: tu.clone(),
                });
            }
            Err(BsError::new("T-214", "Clock.add expects durations"))
        }),
    );
    attach_cap_handlers(
        &mut m,
        "Clock",
        &[
            "now_ms",
            "now_s",
            "now",
            "wall",
            "monotonic",
            "trusted",
            "sleep",
            "after",
            "timer",
            "now_ns",
            "add",
        ],
    );
    Value::Module(Rc::new(m))
}

fn next_u64(state: &Rc<RefCell<u64>>) -> u64 {
    let mut x = *state.borrow();
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state.borrow_mut() = x;
    x
}

pub(crate) fn build_random_module() -> Value {
    let seed = Rc::new(RefCell::new(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64 ^ 0x9E3779B97F4A7C15)
            .unwrap_or(0xCAFEBABEDEADBEEF),
    ));
    let mut m = HashMap::new();
    let s1 = seed.clone();
    let seed_fn = native("Random.seed", &["Random"], move |args, _| {
        let v = int_at(&args, 0, "Random.seed")? as u64;
        *s1.borrow_mut() = if v == 0 { 1 } else { v };
        Ok(Value::UnitLit)
    });
    m.insert("seed".into(), seed_fn.clone());
    m.insert("seeded".into(), seed_fn);

    let s2 = seed.clone();
    m.insert(
        "float".into(),
        native("Random.float", &["Random"], move |_, _| {
            let x = next_u64(&s2);
            Ok(Value::Float((x as f64) / (u64::MAX as f64)))
        }),
    );
    let s_bytes = seed.clone();
    m.insert(
        "bytes".into(),
        native("Random.bytes", &["Random"], move |args, _| {
            let n = int_at(&args, 0, "Random.bytes")?.max(0) as usize;
            let mut out = Vec::with_capacity(n);
            for _ in 0..n {
                out.push((next_u64(&s_bytes) & 0xFF) as u8);
            }
            Ok(Value::Bytes(out))
        }),
    );
    let s_int = seed.clone();
    m.insert(
        "int".into(),
        native("Random.int", &["Random"], move |args, _| {
            let a = int_at(&args, 0, "Random.int")?;
            let b = int_at(&args, 1, "Random.int")?;
            let x = next_u64(&s_int);
            let t = (x as f64) / (u64::MAX as f64);
            let span = (b - a).max(1);
            Ok(Value::Int(a + ((t * (span as f64)) as i64).min(span - 1)))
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
            let x = next_u64(&s3);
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
    let pick_fn = native("Random.choice", &["Random"], move |args, _| {
        let xs = arg_at(&args, 0, "Random.choice")?;
        if let Value::List(ll) = xs {
            let items = ll.borrow();
            if items.is_empty() {
                return Err(BsError::new(
                    "R-101",
                    "Random.choice expects a non-empty List",
                ));
            }
            let x = next_u64(&s_choice);
            let idx = ((x as f64) / (u64::MAX as f64) * (items.len() as f64)) as usize;
            return Ok(items[idx.min(items.len() - 1)].clone());
        }
        Err(BsError::new("T-214", "Random.choice expects a List"))
    });
    m.insert("choice".into(), pick_fn.clone());
    m.insert("pick".into(), pick_fn);

    let s_shuffle = seed;
    m.insert(
        "shuffle".into(),
        native("Random.shuffle", &["Random"], move |args, _| {
            let xs = arg_at(&args, 0, "Random.shuffle")?;
            if let Value::List(ll) = xs {
                let mut items = ll.borrow().clone();
                for i in (1..items.len()).rev() {
                    let x = next_u64(&s_shuffle);
                    let j = ((x as f64) / (u64::MAX as f64) * ((i + 1) as f64)) as usize;
                    items.swap(i, j.min(i));
                }
                return Ok(list_value(items));
            }
            Err(BsError::new("T-214", "Random.shuffle expects a List"))
        }),
    );
    attach_cap_handlers(
        &mut m,
        "Random",
        &[
            "seed", "seeded", "float", "int", "bytes", "range", "choice", "pick", "shuffle",
        ],
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_path_module() -> Value {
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
