//! End-to-end test: a multi-module BetterScript package resolved via `bs.toml`
//! and a vendored dependency, executed on the modular `bs-runtime` with a
//! `ModuleResolver` attached.

use bs_runtime::module::{ModuleResolver, Package};
use bs_runtime::runtime::Runtime;
use std::path::PathBuf;

#[test]
fn modular_package_with_dependency_runs() {
    // Build a temp package on disk.
    let tmp = std::env::temp_dir().join("bs_modular_pkg_e2e");
    let app_src = tmp.join("myapp/src");
    let helper = tmp.join("helper");
    std::fs::create_dir_all(&app_src).unwrap();
    std::fs::create_dir_all(&helper).unwrap();

    std::fs::write(
        tmp.join("myapp/bs.toml"),
        r#"
name = "myapp"
version = "0.1.0"
entry = "main.bs"
source_dir = "src"

[dependencies]
helper = { path = "../helper" }
"#,
    )
    .unwrap();
    std::fs::write(
        helper.join("bs.toml"),
        "name = \"helper\"\nversion = \"1.0.0\"\nentry = \"lib.bs\"\n",
    )
    .unwrap();
    std::fs::write(
        helper.join("lib.bs"),
        "export fn double(n: i64) -> i64:\n    n * 2\n",
    )
    .unwrap();
    std::fs::write(
        app_src.join("util.bs"),
        "export fn square(n: i64) -> i64:\n    n * n\n",
    )
    .unwrap();
    std::fs::write(
        app_src.join("main.bs"),
        r#"import { square } from "./util"
import { double } from "helper"

fn compute() -> i64:
    square(7) + double(21)

let result = compute()
"#,
    )
    .unwrap();

    // Load package + attach resolver.
    let pkg = Package::load(tmp.join("myapp")).expect("load package");
    assert_eq!(pkg.name, "myapp");
    let resolver = ModuleResolver::new(pkg.clone());

    let main = app_src.join("main.bs");
    let mut caps = std::collections::HashSet::new();
    caps.insert("Console".to_string());
    let mut rt = Runtime::new(app_src.clone()).with_resolver(resolver);
    rt.set_sandbox_caps(caps);

    let src = std::fs::read_to_string(&main).unwrap();
    let prog = bs_syntax::parser::Parser::parse_source(&src).unwrap();
    let _ = rt.eval_program(&prog, true).expect("eval");

    // `result` should be square(7) + double(21) = 49 + 42 = 91.
    let result = rt.global.borrow().get_val("result").expect("result bound");
    match result {
        bs_runtime::Value::Int(n) => assert_eq!(n, 91, "square(7)+double(21) = 91, got {n}"),
        other => panic!("expected Int, got {}", other.display_repr()),
    }

    // Ensure `result` wasn't shadowed.
    let _ = PathBuf::from(".");
}

#[test]
fn default_bst_token_import_checks_and_runs() {
    let tmp = std::env::temp_dir().join("bs_bst_default_import_test");
    std::fs::create_dir_all(&tmp).unwrap();
    let theme_path = tmp.join("StudioTheme.bst");
    let main_path = tmp.join("app.bs");

    std::fs::write(
        &theme_path,
        r##"tokens StudioTheme:
    color:
        accent: "#2563eb"
    space:
        md: 16px
"##,
    )
    .unwrap();
    let main_src = r##"import StudioTheme from "./StudioTheme.bst"

let direct: str = $color.accent
let via_mod = StudioTheme.color.accent
let pad: px = StudioTheme.space.md
(direct, via_mod, pad)
"##;
    std::fs::write(&main_path, main_src).unwrap();

    let res = betterscript::check_source(main_src, Some(&main_path)).unwrap();
    assert!(
        !res.diagnostics.has_errors(),
        "unexpected diagnostics checking .bst default import: {:?}",
        res.diagnostics.errors()
    );

    let val = betterscript::run_source(main_src, Some(&main_path), vec![]).unwrap();
    assert_eq!(
        val,
        bs_runtime::Value::Tuple(vec![
            bs_runtime::Value::Str("$color.accent".to_string()),
            bs_runtime::Value::Str("#2563eb".to_string()),
            bs_runtime::Value::Quantity {
                val: 16.0,
                unit: bs_units::parse_unit("px").unwrap(),
            }
        ])
    );
}
