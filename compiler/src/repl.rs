use crate::checker::check_program;
use crate::eval::Runtime;
use crate::parser::Parser;
use crate::value::Value;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const BANNER: &str = "\
\x1b[1;34m╔══════════════════════════════════════════════════════╗\x1b[0m
\x1b[1;34m║  \x1b[1;36mBetterScript\x1b[1;34m v{ver} — REPL                        ║\x1b[0m
\x1b[1;34m╚══════════════════════════════════════════════════════╝\x1b[0m
Type an expression or statement and press Enter.
Block mode: lines ending with \x1b[33m:\x1b[0m — finish with an empty line.
Type \x1b[33m:help\x1b[0m for REPL commands or \x1b[33m:quit\x1b[0m to exit.
";

pub fn run_repl() {
    // Print banner with version substituted
    println!("{}", BANNER.replace("{ver}", VERSION));

    let mut rt = Runtime::new(std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();
    let mut buffer = String::new();
    let mut in_block = false;
    let mut history: Vec<String> = Vec::new();

    loop {
        let prompt = if in_block {
            "\x1b[1;33m... \x1b[0m"
        } else {
            "\x1b[1;32mbs>\x1b[0m "
        };
        print!("{}", prompt);
        let _ = io::stdout().flush();

        let Some(Ok(line)) = lines.next() else {
            println!();
            break;
        };

        let trimmed = line.trim();

        // ── REPL commands ──────────────────────────────────────────────────
        if !in_block && trimmed.starts_with(':') {
            match trimmed {
                ":q" | ":quit" | ":exit" => {
                    println!("\x1b[1;34mGoodbye.\x1b[0m");
                    break;
                }
                ":help" | ":h" => print_repl_help(),
                ":reset" | ":r" => {
                    rt = Runtime::new(
                        std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
                    );
                    history.clear();
                    println!("\x1b[1;33m↺\x1b[0m  environment reset.");
                }
                ":env" => print_env(&rt),
                ":state" => print_state(&rt),
                ":audit" => print_audit(&rt),
                ":history" => {
                    for (i, h) in history.iter().enumerate() {
                        println!("  {:>3}: {}", i + 1, h.trim());
                    }
                }
                cmd if cmd.starts_with(":check ") => {
                    let src = cmd.trim_start_matches(":check ").trim();
                    run_check(src);
                }
                cmd if cmd.starts_with(":type ") => {
                    let expr_src = cmd.trim_start_matches(":type ").trim();
                    run_type_query(&mut rt, expr_src);
                }
                cmd if cmd.starts_with(":load ") => {
                    let path = cmd.trim_start_matches(":load ").trim();
                    load_file(&mut rt, path);
                }
                other => {
                    eprintln!(
                        "\x1b[1;31mUnknown REPL command\x1b[0m '{}' — try \x1b[33m:help\x1b[0m",
                        other
                    );
                }
            }
            continue;
        }

        // ── Block accumulation ─────────────────────────────────────────────
        if in_block {
            if trimmed.is_empty() {
                // Empty line ends the block
                in_block = false;
                let src = buffer.clone();
                buffer.clear();
                if !src.trim().is_empty() {
                    history.push(src.trim().to_string());
                    eval_repl_buf(&mut rt, &src);
                }
                continue;
            }
            buffer.push_str(&line);
            buffer.push('\n');
            continue;
        }

        if trimmed.is_empty() {
            continue;
        }

        buffer.push_str(&line);
        buffer.push('\n');

        // Check if we should enter block mode
        if trimmed.ends_with(':') || has_unclosed_delims(&buffer) {
            in_block = true;
            continue;
        }

        // Single-line evaluate
        let src = buffer.clone();
        buffer.clear();
        if !src.trim().is_empty() {
            history.push(src.trim().to_string());
        }
        eval_repl_buf(&mut rt, &src);
    }
}

fn print_repl_help() {
    println!(
        "\
\x1b[1mREPL Commands\x1b[0m
  \x1b[33m:help\x1b[0m               Show this help
  \x1b[33m:env\x1b[0m                List all defined user bindings
  \x1b[33m:state\x1b[0m              Show reactive state and derived values
  \x1b[33m:audit\x1b[0m              Print the runtime audit log
  \x1b[33m:history\x1b[0m            Show input history for this session
  \x1b[33m:check <expr>\x1b[0m       Run the static checker on a snippet
  \x1b[33m:type <expr>\x1b[0m        Show the runtime type of an expression
  \x1b[33m:load <file.bs>\x1b[0m     Load and execute a .bs file into this session
  \x1b[33m:reset\x1b[0m              Reset the environment (clears all bindings)
  \x1b[33m:quit\x1b[0m               Exit the REPL

\x1b[1mBlock mode\x1b[0m
  Lines ending with \x1b[33m:\x1b[0m (or with unclosed parentheses/brackets) enter block
  mode. The continuation prompt changes to \x1b[33m...\x1b[0m. Submit the block with an
  empty line.

\x1b[1mExamples\x1b[0m
  bs> 1 + 2
  3
  bs> let xs = (1..=5).map(|x| x * x)
  bs> println(xs)
  [1, 4, 9, 16, 25]
  bs> :type xs
  List
"
    );
}

fn print_env(rt: &Runtime) {
    let env = rt.global.borrow();
    let mut entries: Vec<(&String, &crate::value::Binding)> = env
        .bindings
        .iter()
        .filter(|(_, b)| !matches!(b.val, Value::NativeFn { .. } | Value::Module(_)))
        .collect();
    entries.sort_by_key(|(k, _)| *k);
    if entries.is_empty() {
        println!("  (no user bindings)");
    } else {
        for (name, b) in entries {
            let mut_marker = if b.mutable { "mut " } else { "" };
            let state_marker = if b.is_state { "state " } else { "" };
            println!(
                "  \x1b[1;36m{}{}{}\x1b[0m : {} = {}",
                state_marker,
                mut_marker,
                name,
                b.val.type_name(),
                truncate(&b.val.display_repr(), 60)
            );
        }
    }
}

fn print_state(rt: &Runtime) {
    let env = rt.global.borrow();
    let mut any = false;
    for (k, b) in &env.bindings {
        if b.is_state {
            println!(
                "  \x1b[1;35mstate\x1b[0m \x1b[1m{}\x1b[0m = {}",
                k,
                b.val.display_repr()
            );
            any = true;
        }
    }
    for (k, d) in &rt.deriveds {
        let v = d
            .cached
            .as_ref()
            .map(|x| x.display_repr())
            .unwrap_or_else(|| "\x1b[2m<dirty>\x1b[0m".into());
        println!("  \x1b[1;34mderived\x1b[0m \x1b[1m{}\x1b[0m = {}", k, v);
        any = true;
    }
    if !any {
        println!("  (no reactive state)");
    }
}

fn print_audit(rt: &Runtime) {
    if rt.audit_log.is_empty() {
        println!("  (empty audit log)");
    } else {
        for rec in &rt.audit_log {
            println!("  \x1b[2m[{}]\x1b[0m {}", rec.kind, rec.detail);
        }
    }
}

fn run_check(src: &str) {
    match Parser::parse_source(src) {
        Ok(prog) => {
            let res = check_program(&prog);
            if res.diagnostics.items.is_empty() {
                println!("  \x1b[1;32m✓\x1b[0m  0 diagnostics");
            } else {
                for d in &res.diagnostics.items {
                    eprint!("{}", d.render(Some(src), true));
                }
                println!("  {}", res.diagnostics.summary());
            }
        }
        Err(e) => eprint!("{}", e.render(Some(src), true)),
    }
}

fn run_type_query(_rt: &mut Runtime, expr_src: &str) {
    let wrapped = format!("let __type_query = {expr_src}\n");
    match Parser::parse_source(&wrapped) {
        Ok(prog) => {
            let check = check_program(&prog);
            if let Some(ty) = check.types.expr_types.values().last() {
                println!("  \x1b[1;36m{}\x1b[0m", ty);
            } else if let Some(err) = check.diagnostics.errors().first() {
                eprint!("{}", err.render(Some(&wrapped), true));
            } else {
                println!("  \x1b[1;36m()\x1b[0m");
            }
        }
        Err(e) => eprint!("{}", e.render(Some(expr_src), true)),
    }
}

fn load_file(rt: &mut Runtime, path: &str) {
    match std::fs::read_to_string(path) {
        Err(e) => eprintln!("\x1b[1;31merror:\x1b[0m cannot read '{}': {}", path, e),
        Ok(src) => match Parser::parse_source(&src) {
            Err(e) => eprint!("{}", e.render(Some(&src), true)),
            Ok(prog) => match rt.eval_program(&prog, false) {
                Ok(_) => println!("  \x1b[1;32m✓\x1b[0m  loaded '{}'", path),
                Err(e) => eprint!("{}", e.render(Some(&src), true)),
            },
        },
    }
}

fn eval_repl_buf(rt: &mut Runtime, src: &str) {
    match Parser::parse_source(src) {
        Ok(prog) => match rt.eval_program(&prog, false) {
            Ok(Value::UnitLit) => {}
            Ok(v) => println!("\x1b[1;32m=\x1b[0m {}", v.display_repr()),
            Err(e) => eprint!("{}", e.render(Some(src), true)),
        },
        Err(e) => eprint!("{}", e.render(Some(src), true)),
    }
}

fn has_unclosed_delims(s: &str) -> bool {
    let mut parens = 0i32;
    let mut brackets = 0i32;
    let mut braces = 0i32;
    let mut in_str = false;
    let mut esc = false;
    for ch in s.chars() {
        if in_str {
            if esc {
                esc = false;
            } else if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '(' => parens += 1,
            ')' => parens -= 1,
            '[' => brackets += 1,
            ']' => brackets -= 1,
            '{' => braces += 1,
            '}' => braces -= 1,
            _ => {}
        }
    }
    parens > 0 || brackets > 0 || braces > 0
}

/// Truncate a string to `max_len` chars, appending "…" if clipped.
fn truncate(s: &str, max_len: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_len {
        s.to_string()
    } else {
        let clipped: String = chars[..max_len.saturating_sub(1)].iter().collect();
        format!("{}…", clipped)
    }
}
