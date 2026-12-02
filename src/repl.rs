use crate::checker::check_program;
use crate::eval::Runtime;
use crate::parser::Parser;
use crate::value::Value;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

pub fn run_repl() {
    println!("BetterScript — interactive compiler & runtime REPL");
    println!("Type ':help' for commands, ':quit' to exit.\n");

    let mut rt = Runtime::new(std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();
    let mut buffer = String::new();
    let mut in_block = false;

    loop {
        if in_block {
            print!("... ");
        } else {
            print!("bs> ");
        }
        let _ = io::stdout().flush();

        let Some(Ok(line)) = lines.next() else {
            println!();
            break;
        };

        let trimmed = line.trim();
        if !in_block && trimmed.starts_with(':') {
            match trimmed {
                ":q" | ":quit" | ":exit" => break,
                ":help" | ":h" => {
                    println!("Commands:");
                    println!("  :help          Show this help");
                    println!("  :env           List defined bindings");
                    println!("  :state         List reactive state & derived values");
                    println!("  :audit         Show runtime Audit log records");
                    println!("  :check <expr>  Run static checker on snippet");
                    println!("  :type <expr>   Show runtime type of expression");
                    println!("  :reset         Reset REPL environment");
                    println!("  :quit          Exit the REPL");
                    continue;
                }
                ":reset" => {
                    rt = Runtime::new(
                        std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
                    );
                    println!("environment reset");
                    continue;
                }
                ":env" => {
                    let env = rt.global.borrow();
                    let mut names: Vec<_> = env.vars.keys().cloned().collect();
                    names.sort();
                    for name in names {
                        let b = &env.vars[&name];
                        if !matches!(b.value, Value::NativeFn { .. } | Value::Module(_)) {
                            println!(
                                "  {} = {} : {}",
                                name,
                                b.value.display_repr(),
                                b.value.type_name()
                            );
                        }
                    }
                    continue;
                }
                ":state" => {
                    let env = rt.global.borrow();
                    for (k, b) in &env.vars {
                        if b.is_state {
                            println!("  state {} = {}", k, b.value.display_repr());
                        }
                    }
                    for (k, d) in &rt.deriveds {
                        let v = d
                            .cached
                            .as_ref()
                            .map(|x| x.display_repr())
                            .unwrap_or_else(|| "<dirty>".into());
                        println!("  derived {} = {}", k, v);
                    }
                    continue;
                }
                ":audit" => {
                    for rec in &rt.audit_log {
                        println!("  [{}] {}", rec.kind, rec.detail);
                    }
                    continue;
                }
                cmd if cmd.starts_with(":check ") => {
                    let src = cmd.trim_start_matches(":check ").trim();
                    match Parser::parse_source(src) {
                        Ok(prog) => {
                            let res = check_program(&prog);
                            if res.diagnostics.items.is_empty() {
                                println!("ok: 0 diagnostics");
                            } else {
                                for d in &res.diagnostics.items {
                                    println!("{}", d.render(Some(src)));
                                }
                            }
                        }
                        Err(e) => eprintln!("{}", e.render(Some(src))),
                    }
                    continue;
                }
                cmd if cmd.starts_with(":type ") => {
                    let expr_src = cmd.trim_start_matches(":type ").trim();
                    match Parser::parse_source(expr_src).and_then(|p| rt.eval_program(&p, false)) {
                        Ok(v) => println!("{}", v.type_name()),
                        Err(e) => eprintln!("{}", e.render(Some(expr_src))),
                    }
                    continue;
                }
                other => {
                    eprintln!("unknown REPL command '{}' (try :help)", other);
                    continue;
                }
            }
        }

        if in_block {
            if trimmed.is_empty() {
                in_block = false;
                eval_repl_buf(&mut rt, &buffer);
                buffer.clear();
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

        if trimmed.ends_with(':') || has_unclosed_delims(&buffer) {
            in_block = true;
            continue;
        }

        eval_repl_buf(&mut rt, &buffer);
        buffer.clear();
    }
}

fn eval_repl_buf(rt: &mut Runtime, src: &str) {
    match Parser::parse_source(src) {
        Ok(prog) => match rt.eval_program(&prog, false) {
            Ok(Value::UnitLit) => {}
            Ok(v) => println!("{}", v.display_repr()),
            Err(e) => eprintln!("{}", e.render(Some(src))),
        },
        Err(e) => eprintln!("{}", e.render(Some(src))),
    }
}

fn has_unclosed_delims(s: &str) -> bool {
    let mut parens = 0i32;
    let mut brackets = 0i32;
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
            _ => {}
        }
    }
    parens > 0 || brackets > 0
}
