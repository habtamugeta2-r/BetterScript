#![allow(clippy::result_large_err)]

use betterscript::canon::compute_contract_fingerprints;
use betterscript::checker::{check_program, extract_docs};
use betterscript::diagnostic::BsError;
use betterscript::eval::Runtime;
use betterscript::fmt::format_source;
use betterscript::ir::executable::ExecutableUnit;
use betterscript::lexer::Lexer;
use betterscript::parser::Parser;
use betterscript::render::{Color, Viewport};
use betterscript::repl::run_repl;
use betterscript::web_codegen::build_web_bundle;
use betterscript::{run_source, run_tests_in_source};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::process;

fn print_help() {
    println!(
        "BetterScript (bs) — Unified Compiler, Type Checker & Runtime\n\n\
         USAGE:\n\
         \x20 bs                         Start interactive REPL\n\
         \x20 bs run <file.bs> [args]    Check and execute a BetterScript file\n\
         \x20 bs <file.bs> [args]        Shorthand for 'bs run <file.bs>'\n\
         \x20 bs check <file.bs>         Run full static checker (types, units, refinements, ownership, flow, a11y, sessions, Datalog)\n\
         \x20 bs build <file.bs> [-o d]  Compile components/tokens/product to HTML5 + CSS + JS + manifest\n\
         \x20 bs test [path]             Run 'test' and 'property' blocks\n\
         \x20 bs fmt [--check] <file.bs> Format canonically (zero-config, idempotent)\n\
         \x20 bs fingerprint <file.bs>   Compute K1–K7 canonical forms & SHA-256 fingerprints\n\
         \x20 bs audit <file.bs>         Print Authority Map, Sink Inventory & Boundary Validators\n\
         \x20 bs doc <file.bs>           Extract ### documentation and verify unit annotations\n\
         \x20 bs eval <expr>             Evaluate an expression\n\
         \x20 bs tokens <file.bs>        Print layout-resolved tokens\n\
         \x20 bs repl                    Start interactive REPL\n\
         \x20 bs --version               Show version\n\
         \x20 bs --help                  Show this help\n\n\
         OPTIONS (for run / eval):\n\
         \x20 --sandbox                  Deny ambient capabilities unless granted via --allow\n\
         \x20 --allow <Cap1,Cap2>        Grant specific capabilities (e.g. Console,Clock)"
    );
}

fn main() {
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    if raw_args.is_empty() {
        run_repl();
        return;
    }

    let mut sandbox = false;
    let mut allowed: HashSet<String> = HashSet::new();
    let mut args = Vec::new();
    let mut i = 0;
    while i < raw_args.len() {
        match raw_args[i].as_str() {
            "--sandbox" => {
                sandbox = true;
                i += 1;
            }
            "--allow" => {
                if let Some(val) = raw_args.get(i + 1) {
                    for c in val.split(',') {
                        let c = c.trim();
                        if !c.is_empty() {
                            allowed.insert(c.to_string());
                        }
                    }
                    i += 2;
                } else {
                    eprintln!("error: --allow requires a capability list");
                    process::exit(2);
                }
            }
            _ => {
                args.push(raw_args[i].clone());
                i += 1;
            }
        }
    }

    if args.is_empty() {
        run_repl();
        return;
    }

    match args[0].as_str() {
        "-h" | "--help" | "help" => print_help(),
        "-V" | "--version" | "version" => println!(
            "bs {} (BetterScript unified compiler & runtime)",
            env!("CARGO_PKG_VERSION")
        ),
        "repl" => run_repl(),
        "eval" | "-e" => {
            if args.len() < 2 {
                eprintln!("usage: bs eval <expression>");
                process::exit(2);
            }
            let code = args[1..].join(" ");
            match run_with_caps(&code, None, Vec::new(), sandbox, allowed) {
                Ok(v) => {
                    if !matches!(v, betterscript::value::Value::UnitLit) {
                        println!("{}", v.display_repr());
                    }
                }
                Err(e) => {
                    eprintln!("{}", e.render(Some(&code), false));
                    process::exit(1);
                }
            }
        }
        "run" => {
            if args.len() < 2 {
                eprintln!("usage: bs run <file.bs|.bsc> [args...]");
                process::exit(2);
            }
            let path = resolve_source_file(&PathBuf::from(&args[1]));
            let script_args = args[2..].to_vec();
            if path.extension().and_then(|e| e.to_str()) == Some("bsc") {
                run_unit(&path, script_args, sandbox, allowed);
            } else {
                run_file(&path, script_args, sandbox, allowed);
            }
        }
        "check" => {
            if args.len() < 2 {
                eprintln!("usage: bs check <file.bs>");
                process::exit(2);
            }
            let mut any_err = false;
            for f in &args[1..] {
                let p = resolve_source_file(Path::new(f));
                let src = read_or_exit(&p);
                match Parser::parse_source(&src) {
                    Ok(prog) => {
                        let res = check_program(&prog);
                        for d in &res.diagnostics.items {
                            eprintln!(
                                "{}",
                                d.clone()
                                    .with_file(p.display().to_string())
                                    .render(Some(&src), false)
                            );
                        }
                        if res.diagnostics.has_errors() {
                            any_err = true;
                        } else {
                            println!(
                                "ok: {} ({} items, {} warnings)",
                                p.display(),
                                prog.items.len(),
                                res.diagnostics.warnings().len()
                            );
                        }
                    }
                    Err(e) => {
                        any_err = true;
                        eprintln!(
                            "{}",
                            e.with_file(p.display().to_string())
                                .render(Some(&src), false)
                        );
                    }
                }
            }
            if any_err {
                process::exit(1);
            }
        }
        "build" => {
            if args.len() < 2 {
                eprintln!("usage: bs build <file.bs> [--emit bsc|web|both|native] [-o out_dir]");
                process::exit(2);
            }
            let mut emit = String::from("both");
            let mut out_dir = PathBuf::from("build");
            let mut extra: Vec<String> = Vec::new();
            let mut i = 2usize;
            while i < args.len() {
                let a = args[i].as_str();
                if a == "--emit" {
                    if let Some(v) = args.get(i + 1) {
                        emit = v.clone();
                    }
                    i += 2;
                } else if a == "-o" {
                    if let Some(v) = args.get(i + 1) {
                        out_dir = PathBuf::from(v);
                    }
                    i += 2;
                } else {
                    extra.push(args[i].clone());
                    i += 1;
                }
            }
            if !extra.is_empty() {
                eprintln!(
                    "error: unexpected argument(s) for build: {}",
                    extra.join(" ")
                );
                process::exit(2);
            }
            let p = PathBuf::from(&args[1]);
            let src = read_or_exit(&p);
            match Parser::parse_source(&src) {
                Ok(prog) => {
                    let res = check_program(&prog);
                    for d in &res.diagnostics.items {
                        eprintln!(
                            "{}",
                            d.clone()
                                .with_file(p.display().to_string())
                                .render(Some(&src), false)
                        );
                    }
                    if res.diagnostics.has_errors() {
                        process::exit(1);
                    }
                    match emit.as_str() {
                        "bsc" | "native" => {
                            // Post-browser primary artifact: portable `.bsc` v4 unit + proof manifest.
                            let unit =
                                betterscript::ir::lower::lower_source(&prog).unwrap_or_else(|e| {
                                    eprintln!("{}", e.render(Some(&src), false));
                                    process::exit(1);
                                });
                            let bytes = betterscript::ir::executable::write_unit(&unit)
                                .unwrap_or_else(|e| {
                                    eprintln!("{}", e.render(Some(&src), false));
                                    process::exit(1);
                                });
                            let stem = p
                                .file_stem()
                                .and_then(|s| s.to_str())
                                .unwrap_or("app")
                                .to_string();
                            std::fs::create_dir_all(&out_dir).unwrap_or_else(|e| {
                                eprintln!("error creating {}: {}", out_dir.display(), e);
                                process::exit(1);
                            });
                            let bsc_path = out_dir.join(format!("{stem}.bsc"));
                            std::fs::write(&bsc_path, &bytes).unwrap_or_else(|e| {
                                eprintln!("error writing {}: {}", bsc_path.display(), e);
                                process::exit(1);
                            });
                            let src_digest = betterscript::canon::sha256_hex(src.as_bytes());
                            let manifest = betterscript::package::build_package_manifest(
                                &prog,
                                &res,
                                &src_digest,
                            );
                            std::fs::write(out_dir.join("manifest.json"), &manifest.json)
                                .unwrap_or_else(|e| {
                                    eprintln!("error writing manifest.json: {}", e);
                                    process::exit(1);
                                });
                            println!("built {stem}.bsc + manifest.json in {}", out_dir.display());
                        }
                        _ => match build_web_bundle(&prog, &res, &src).write_to_dir(&out_dir) {
                            Ok(written) => {
                                println!(
                                    "built {} artifacts in {}:",
                                    written.len(),
                                    out_dir.display()
                                );
                                for w in written {
                                    println!("  {}", w);
                                }
                            }
                            Err(e) => {
                                eprintln!("{}", e.render(Some(&src), false));
                                process::exit(1);
                            }
                        },
                    }
                }
                Err(e) => {
                    eprintln!(
                        "{}",
                        e.with_file(p.display().to_string())
                            .render(Some(&src), false)
                    );
                    process::exit(1);
                }
            }
        }
        "render" => {
            if args.len() < 2 {
                eprintln!("usage: bs render <file.bs|.bsc> [-o out_dir]");
                process::exit(2);
            }
            let path = PathBuf::from(&args[1]);
            let out_dir = if args.get(2).is_some_and(|a| a == "-o") {
                PathBuf::from(args.get(3).expect("expected output dir after -o"))
            } else {
                PathBuf::from("build")
            };
            if path.extension().and_then(|e| e.to_str()) == Some("bsc") {
                render_unit(&path, &out_dir);
            } else {
                let src = read_or_exit(&path);
                let prog = match Parser::parse_source(&src) {
                    Ok(p) => p,
                    Err(e) => {
                        eprintln!(
                            "{}",
                            e.with_file(path.display().to_string())
                                .render(Some(&src), false)
                        );
                        process::exit(1);
                    }
                };
                let res = check_program(&prog);
                if let Some(first_err) = res.diagnostics.errors().first() {
                    let err = (*first_err).clone();
                    eprintln!(
                        "{}",
                        err.with_file(path.display().to_string())
                            .render(Some(&src), false)
                    );
                    process::exit(1);
                }
                let unit = betterscript::ir::lower::lower_source(&prog).unwrap_or_else(|e| {
                    eprintln!("{}", e.render(Some(&src), false));
                    process::exit(1);
                });
                render_unit_from_source(&prog, &unit, &out_dir);
            }
        }
        "host" => {
            if args.len() < 2 {
                eprintln!("usage: bs host <file.bs|.bsc> [-o out_dir]");
                process::exit(2);
            }
            let path = resolve_source_file(&PathBuf::from(&args[1]));
            let out_dir = if args.get(2).is_some_and(|a| a == "-o") {
                PathBuf::from(args.get(3).expect("expected output dir after -o"))
            } else {
                PathBuf::from("build")
            };
            let bytes: Vec<u8> = if path.extension().and_then(|e| e.to_str()) == Some("bsc") {
                std::fs::read(&path).unwrap_or_else(|e| {
                    eprintln!("error reading '{}': {}", path.display(), e);
                    process::exit(1);
                })
            } else {
                let src = read_or_exit(&path);
                let prog = match Parser::parse_source(&src) {
                    Ok(p) => p,
                    Err(e) => {
                        eprintln!("{}", e.with_file(path.display().to_string()).render(Some(&src), false));
                        process::exit(1);
                    }
                };
                let res = check_program(&prog);
                if let Some(first_err) = res.diagnostics.errors().first() {
                    let err = (*first_err).clone();
                    eprintln!("{}", err.with_file(path.display().to_string()).render(Some(&src), false));
                    process::exit(1);
                }
                let unit = betterscript::ir::lower::lower_source(&prog).unwrap_or_else(|e| {
                    eprintln!("{}", e.render(Some(&src), false));
                    process::exit(1);
                });
                betterscript::ir::executable::write_unit(&unit).unwrap_or_else(|e| {
                    eprintln!("{}", e.render(Some(&src), false));
                    process::exit(1);
                })
            };
            let mut ws = betterscript::platform::PlatformWorkspace::new();
            let hash = ws
                .install_bytes(&bytes)
                .unwrap_or_else(|e| {
                    eprintln!("{}", e.render(Some(""), false));
                    process::exit(1);
                });
            let capsule_id = ws
                .spawn(
                    betterscript::platform::CapsuleSpec::new("host", hash.clone())
                        .with_viewport(800.0, 600.0)
                        .with_caps([
                            "Console", "Clock", "Random", "Net", "Storage", "Files", "Fs", "Env", "Audit",
                            "Camera", "Microphone", "Clipboard", "SpatialSensor", "Haptics", "Gpu", "Npu",
                            "Identity", "Pedersen",
                        ]),
                )
                .unwrap_or_else(|e| {
                    eprintln!("{}", e.render(Some(""), false));
                    process::exit(1);
                });
            let img = ws
                .composite_surface(capsule_id, betterscript::render::Color::WHITE)
                .unwrap_or_else(|e| {
                    eprintln!("{}", e.render(Some(""), false));
                    process::exit(1);
                });
            std::fs::create_dir_all(&out_dir).unwrap_or_else(|e| {
                eprintln!("error creating {}: {}", out_dir.display(), e);
                process::exit(1);
            });
            std::fs::write(out_dir.join("frame.ppm"), img.to_ppm(betterscript::render::Color::WHITE))
                .unwrap_or_else(|e| {
                    eprintln!("error writing frame.ppm: {}", e);
                    process::exit(1);
                });
            let interaction = ws
                .dispatch_pointer_click(capsule_id, 100.0, 100.0)
                .unwrap_or_else(|e| {
                    eprintln!("{}", e.render(Some(""), false));
                    process::exit(1);
                });
            let _ = ws.hibernate_capsule(capsule_id).and_then(|_| ws.wake_capsule(capsule_id));
            let stats = ws.memory_stats();
            println!(
                "host: capsule {} mounted, interaction handled={} hit={:?} dirty={}",
                capsule_id, interaction.handled, interaction.hit_path, interaction.dirty_pixels_touched
            );
            println!(
                "host: active={} hibernated={} terminated={} unique_units={} dedup_hits={} avoided_dup_bytes={}",
                stats.active_capsules,
                stats.hibernated_capsules,
                stats.terminated_capsules,
                stats.unique_units,
                stats.shared_unit_dedup_hits,
                stats.avoided_duplicate_bytes
            );
        }
        "fingerprint" => {
            if args.len() < 2 {
                eprintln!("usage: bs fingerprint <file.bs>");
                process::exit(2);
            }
            let p = Path::new(&args[1]);
            let src = read_or_exit(p);
            match Parser::parse_source(&src) {
                Ok(prog) => {
                    for fp in compute_contract_fingerprints(&prog) {
                        println!(
                            "{}\n  sha256:    {}\n  canonical: {}",
                            fp.name, fp.sha256_full, fp.canonical
                        );
                    }
                }
                Err(e) => {
                    eprintln!(
                        "{}",
                        e.with_file(p.display().to_string())
                            .render(Some(&src), false)
                    );
                    process::exit(1);
                }
            }
        }
        "audit" => {
            if args.len() < 2 {
                eprintln!("usage: bs audit <file.bs>");
                process::exit(2);
            }
            let p = Path::new(&args[1]);
            let src = read_or_exit(p);
            match Parser::parse_source(&src) {
                Ok(prog) => {
                    let res = check_program(&prog);
                    println!("=== Authority Map ===");
                    for (name, caps) in &res.audit.authority_map {
                        println!("  {} : uses {{ {} }}", name, caps.join(", "));
                    }
                    println!("\n=== Sink & Declassification Inventory ===");
                    for (site, target, line) in &res.audit.sinks_and_declassifications {
                        println!("  line {}: {} -> {}", line, site, target);
                    }
                    println!("\n=== Boundary Validator Cost Inventory ===");
                    for (name, cost) in &res.audit.boundary_validators {
                        println!("  {} : {}", name, cost);
                    }
                }
                Err(e) => {
                    eprintln!(
                        "{}",
                        e.with_file(p.display().to_string())
                            .render(Some(&src), false)
                    );
                    process::exit(1);
                }
            }
        }
        "doc" => {
            if args.len() < 2 {
                eprintln!("usage: bs doc <file.bs>");
                process::exit(2);
            }
            let p = Path::new(&args[1]);
            let src = read_or_exit(p);
            match Parser::parse_source(&src) {
                Ok(prog) => {
                    for entry in extract_docs(&prog) {
                        println!("[{}] {}\n  {}\n", entry.kind, entry.signature, entry.doc);
                    }
                }
                Err(e) => {
                    eprintln!(
                        "{}",
                        e.with_file(p.display().to_string())
                            .render(Some(&src), false)
                    );
                    process::exit(1);
                }
            }
        }
        "fmt" => {
            let check_only = args.get(1).is_some_and(|a| a == "--check");
            let files = if check_only { &args[2..] } else { &args[1..] };
            if files.is_empty() {
                eprintln!("usage: bs fmt [--check] <file.bs>");
                process::exit(2);
            }
            let mut dirty = false;
            let mut paths: Vec<PathBuf> = Vec::new();
            for f in files {
                let p = PathBuf::from(f);
                if p.is_dir() {
                    paths.extend(collect_fmt_files(&p));
                } else {
                    paths.push(p);
                }
            }
            for p in paths {
                let src = read_or_exit(&p);
                match format_source(&src) {
                    Ok(formatted) => {
                        if check_only {
                            if formatted != src {
                                println!("would reformat: {}", p.display());
                                dirty = true;
                            }
                        } else if formatted != src {
                            if let Err(e) = std::fs::write(&p, &formatted) {
                                eprintln!("error writing {}: {}", p.display(), e);
                                process::exit(1);
                            }
                            println!("formatted: {}", p.display());
                        }
                    }
                    Err(e) => {
                        eprintln!(
                            "{}",
                            e.with_file(p.display().to_string())
                                .render(Some(&src), false)
                        );
                        process::exit(1);
                    }
                }
            }
            if check_only && dirty {
                process::exit(1);
            }
        }
        "tokens" => {
            if args.len() < 2 {
                eprintln!("usage: bs tokens <file.bs>");
                process::exit(2);
            }
            let p = Path::new(&args[1]);
            let src = read_or_exit(p);
            match Lexer::lex(&src) {
                Ok(toks) => {
                    for t in toks {
                        println!("{:>4}:{:<3} {:?}", t.span.line, t.span.col, t.kind);
                    }
                }
                Err(e) => {
                    eprintln!(
                        "{}",
                        e.with_file(p.display().to_string())
                            .render(Some(&src), false)
                    );
                    process::exit(1);
                }
            }
        }
        "test" => {
            let target = args
                .get(1)
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."));
            if target.extension().and_then(|e| e.to_str()) == Some("bsc") {
                run_unit_tests_cmd(&target);
                process::exit(0);
            }
            let files = collect_bs_files(&target);
            if files.is_empty() {
                eprintln!("no .bs files found in {}", target.display());
                process::exit(1);
            }
            let mut total = 0usize;
            let mut failed = 0usize;
            for f in files {
                let src = read_or_exit(&f);
                match run_tests_in_source(&src, Some(&f)) {
                    Ok(reports) => {
                        for r in reports {
                            total += 1;
                            if r.passed {
                                println!("  PASS  {} :: {}", f.display(), r.name);
                            } else {
                                failed += 1;
                                println!(
                                    "  FAIL  {} :: {} — {}",
                                    f.display(),
                                    r.name,
                                    r.error.unwrap_or_default()
                                );
                            }
                        }
                    }
                    Err(e) => {
                        failed += 1;
                        eprintln!(
                            "{}",
                            e.with_file(f.display().to_string())
                                .render(Some(&src), false)
                        );
                    }
                }
            }
            println!(
                "\ntests: {} total, {} passed, {} failed",
                total,
                total - failed,
                failed
            );
            if failed > 0 {
                process::exit(1);
            }
        }
        other => {
            let p = PathBuf::from(other);
            if p.exists() {
                run_file(&p, args[1..].to_vec(), sandbox, allowed);
            } else {
                eprintln!("unknown command or missing script '{}'\n", other);
                print_help();
                process::exit(2);
            }
        }
    }
}

fn read_or_exit(path: &Path) -> String {
    match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error reading '{}': {}", path.display(), e);
            process::exit(1);
        }
    }
}

fn resolve_source_file(p: &Path) -> PathBuf {
    if p.is_dir() {
        if let Ok(pkg) = betterscript::modular::Package::load(p) {
            return pkg.entry_path();
        }
    }
    p.to_path_buf()
}

fn run_file(path: &Path, script_args: Vec<String>, sandbox: bool, allowed: HashSet<String>) {
    let src = read_or_exit(path);
    if let Err(e) = run_with_caps(&src, Some(path), script_args, sandbox, allowed) {
        eprintln!("{}", e.render(Some(&src), false));
        process::exit(1);
    }
}

fn runtime_for_cli(sandbox: bool, allowed: &HashSet<String>) -> Runtime {
    let dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut rt = Runtime::new(dir);
    if sandbox || !allowed.is_empty() {
        rt.set_sandbox_caps(allowed.clone());
    }
    rt
}

fn read_unit_or_exit(path: &Path) -> ExecutableUnit {
    let bytes = std::fs::read(path).unwrap_or_else(|e| {
        eprintln!("error reading '{}': {}", path.display(), e);
        process::exit(1);
    });
    betterscript::ir::executable::read_unit(&bytes).unwrap_or_else(|e| {
        eprintln!("{}", e.render(Some(""), false));
        process::exit(1);
    })
}

fn run_unit(path: &Path, script_args: Vec<String>, sandbox: bool, allowed: HashSet<String>) {
    let unit = read_unit_or_exit(path);
    let mut rt = runtime_for_cli(sandbox, &allowed);
    rt.script_args = script_args;
    let val = rt
        .eval_unit(std::sync::Arc::new(unit), true)
        .unwrap_or_else(|e| {
            eprintln!("{}", e.render(Some(""), false));
            process::exit(1);
        });
    let _ = val;
}

fn run_unit_tests_cmd(path: &Path) {
    let unit = read_unit_or_exit(path);
    let mut rt = runtime_for_cli(false, &HashSet::new());
    let reports = rt
        .run_unit_tests(std::sync::Arc::new(unit))
        .unwrap_or_else(|e| {
            eprintln!("{}", e.render(Some(""), false));
            process::exit(1);
        });
    let mut failed = 0usize;
    for r in &reports {
        if r.passed {
            println!("  PASS  {} :: {}", path.display(), r.name);
        } else {
            failed += 1;
            println!(
                "  FAIL  {} :: {} \u{2014} {}",
                path.display(),
                r.name,
                r.error.clone().unwrap_or_default()
            );
        }
    }
    println!(
        "\ntests: {} total, {} passed, {} failed",
        reports.len(),
        reports.len() - failed,
        failed
    );
    if failed > 0 {
        process::exit(1);
    }
}

fn render_live_scene(comp: &mut betterscript::LiveComponent, out_dir: &Path) -> String {
    let text = bs_runtime::scene::render_scene_text(&comp.scene);
    std::fs::create_dir_all(out_dir).unwrap_or_else(|e| {
        eprintln!("error creating {}: {}", out_dir.display(), e);
        process::exit(1);
    });
    std::fs::write(out_dir.join("frame.txt"), &text).unwrap_or_else(|e| {
        eprintln!("error writing frame.txt: {}", e);
        process::exit(1);
    });
    let roots = betterscript::platform::bridge_scene(&comp.scene);
    let rendered = betterscript::render::render_scene(
        &roots,
        Viewport {
            width: 800.0,
            height: 600.0,
        },
    );
    let img = rendered.rasterize(Color::WHITE);
    let ppm = img.to_ppm(Color::WHITE);
    std::fs::write(out_dir.join("frame.ppm"), ppm).unwrap_or_else(|e| {
        eprintln!("error writing frame.ppm: {}", e);
        process::exit(1);
    });
    text
}

fn render_unit(path: &Path, out_dir: &Path) {
    let unit = read_unit_or_exit(path);
    let mut rt = runtime_for_cli(false, &HashSet::new());
    let mut comp = betterscript::LiveComponent::mount(
        &mut rt,
        std::sync::Arc::new(unit),
        None,
        BTreeMap::new(),
    )
    .unwrap_or_else(|e| {
        eprintln!("{}", e.render(Some(""), false));
        process::exit(1);
    });
    render_live_scene(&mut comp, out_dir);
}

fn render_unit_from_source(
    _prog: &betterscript::ast::Program,
    unit: &ExecutableUnit,
    out_dir: &Path,
) {
    let mut rt = runtime_for_cli(false, &HashSet::new());
    let mut comp = betterscript::LiveComponent::mount(
        &mut rt,
        std::sync::Arc::new(unit.clone()),
        None,
        BTreeMap::new(),
    )
    .unwrap_or_else(|e| {
        eprintln!("{}", e.render(Some(""), false));
        process::exit(1);
    });
    render_live_scene(&mut comp, out_dir);
}

fn run_with_caps(
    src: &str,
    file: Option<&Path>,
    script_args: Vec<String>,
    sandbox: bool,
    allowed: HashSet<String>,
) -> Result<betterscript::value::Value, BsError> {
    if !sandbox && allowed.is_empty() {
        return run_source(src, file, script_args);
    }
    let dir = file
        .and_then(|p| p.parent())
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();
    let prog = Parser::parse_source(src).map_err(|e| match file {
        Some(p) => e.with_file(p.display().to_string()),
        None => e,
    })?;
    let res = check_program(&prog);
    if let Some(first_err) = res.diagnostics.errors().first() {
        let err = (*first_err).clone();
        return Err(match file {
            Some(p) => err.with_file(p.display().to_string()),
            None => err,
        });
    }
    let mut rt = Runtime::new(dir);
    rt.script_args = script_args;
    rt.set_sandbox_caps(allowed);
    rt.eval_program(&prog, true).map_err(|e| match file {
        Some(p) => e.with_file(p.display().to_string()),
        None => e,
    })
}

fn collect_bs_files(path: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if path.is_file() {
        if path.extension().is_some_and(|e| e == "bs") {
            out.push(path.to_path_buf());
        }
        return out;
    }
    if let Ok(entries) = std::fs::read_dir(path) {
        for ent in entries.flatten() {
            let p = ent.path();
            if p.is_dir() {
                let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
                if !matches!(name, "target" | "node_modules" | ".git" | "build") {
                    out.extend(collect_bs_files(&p));
                }
            } else if p.extension().is_some_and(|e| e == "bs") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

fn collect_fmt_files(path: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if path.is_file() {
        if path.extension().is_some_and(|e| e == "bs" || e == "bst") {
            out.push(path.to_path_buf());
        }
        return out;
    }
    if let Ok(entries) = std::fs::read_dir(path) {
        for ent in entries.flatten() {
            let p = ent.path();
            if p.is_dir() {
                let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
                if !matches!(name, "target" | "node_modules" | ".git" | "build") {
                    out.extend(collect_fmt_files(&p));
                }
            } else if p.extension().is_some_and(|e| e == "bs" || e == "bst") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}
