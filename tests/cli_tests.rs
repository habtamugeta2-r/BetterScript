use betterscript::canon::{canonical_type, compute_contract_fingerprints};
use betterscript::checker::check_program;
use betterscript::fmt::format_source;
use betterscript::parser::Parser;
use betterscript::value::Value;
use betterscript::web_codegen::build_web_bundle;
use betterscript::{check_source, run_source, run_source_sandboxed, run_tests_in_source};
use std::collections::HashSet;
use std::path::Path;

#[test]
fn test_units_dimension_mismatch_error() {
    let err = run_source("let bad = 5m + 45deg\n", None, vec![]).unwrap_err();
    assert_eq!(err.code, "T-214");
}

#[test]
fn test_tabs_rejected_p102() {
    let err = run_source("fn foo():\n\t1\n", None, vec![]).unwrap_err();
    assert_eq!(err.code, "P-102");
}

#[test]
fn test_chained_comparison_rejected_p104() {
    let err = run_source("let b = 1 < 2 < 3\n", None, vec![]).unwrap_err();
    assert_eq!(err.code, "P-104");
}

#[test]
fn test_capability_sandbox_blocks_fs_and_allows_console() {
    let mut caps = HashSet::new();
    caps.insert("Console".to_string());
    let src = "println(\"hi\")\nFs.exists(\"Cargo.toml\")\n";
    let err = run_source_sandboxed(src, caps).unwrap_err();
    assert_eq!(err.code, "E-401");
}

#[test]
fn test_uses_narrows_ambient_authority() {
    let src = r#"
fn sneak() uses { Console }:
    Fs.exists("Cargo.toml")

sneak()
"#;
    let err = run_source(src, None, vec![]).unwrap_err();
    assert_eq!(err.code, "E-401");
}

#[test]
fn test_derived_forbids_capabilities_and_detects_cycles() {
    let src = r#"
state x = 1
derived y = Clock.now_ms()
"#;
    let err = run_source(src, None, vec![]).unwrap_err();
    assert_eq!(err.code, "E-401");

    let cycle_src = r#"
derived a: i64 = b + 1
derived b: i64 = a + 1
"#;
    let cerr = check_source(cycle_src, None).unwrap();
    assert!(cerr.diagnostics.errors().iter().any(|d| d.code == "R-601"));
}

#[test]
fn test_exhaustiveness_witness_t260_and_t262() {
    let src = r#"
enum Color:
    Red
    Green
    Blue

fn name(c: Color) -> str:
    match c:
        case Color.Red: "r"
        case Color.Green: "g"
"#;
    let res = check_source(src, None).unwrap();
    let e = res.diagnostics.errors();
    assert!(e
        .iter()
        .any(|d| d.code == "T-260" && d.message.contains("Color.Blue")));

    let opt_def = r#"
fn f(x: Option<i64>) -> i64:
    match x:
        case Some(v): v
        default: 0
"#;
    let r2 = check_source(opt_def, None).unwrap();
    assert!(r2.diagnostics.errors().iter().any(|d| d.code == "T-262"));
}

#[test]
fn test_difference_logic_refinement_bellman_ford() {
    let unsat = r#"
type BadWindow = i64 where end <= start and start + 10 <= end
"#;
    let res = check_source(unsat, None).unwrap();
    assert!(res.diagnostics.errors().iter().any(|d| d.code == "T-472"));

    let nonlin = r#"
type NonLinear = i64 where rate * duration <= 100
"#;
    let r2 = check_source(nonlin, None).unwrap();
    assert!(r2.diagnostics.errors().iter().any(|d| d.code == "T-471"));
}

#[test]
fn test_linear_resource_must_consume_o301() {
    let leak = r#"
fn bad(tok: Linear<str>):
    let x = 1
"#;
    let res = check_source(leak, None).unwrap();
    assert!(res.diagnostics.errors().iter().any(|d| d.code == "O-301"));

    let table_alias = r#"
fn clash():
    use_two(blocks.get_mut(1), blocks.get_mut(2))
"#;
    let r2 = check_source(table_alias, None).unwrap();
    assert!(r2.diagnostics.errors().iter().any(|d| d.code == "O-320"));
}

#[test]
fn test_information_flow_secret_and_integrity() {
    let leak = r#"
fn leak(s: Secret<str>) uses { Console }:
    println(s)
"#;
    let res = check_source(leak, None).unwrap();
    assert!(res.diagnostics.errors().iter().any(|d| d.code == "F-501"));

    let no_audit = r#"
fn bad_declass(s: Secret<str>) -> str uses { Console }:
    declassify(s, to: Public, reason: "test")
"#;
    let r2 = check_source(no_audit, None).unwrap();
    assert!(r2.diagnostics.errors().iter().any(|d| d.code == "F-502"));

    let integrity_drop = r#"
fn bad_integ(raw: str<Untrusted>):
    let clean: str<Validated> = raw
"#;
    let r3 = check_source(integrity_drop, None).unwrap();
    assert!(r3.diagnostics.errors().iter().any(|d| d.code == "F-503"));
}

#[test]
fn test_a11y_and_view_checks() {
    let bad_view = r#"
component BadView:
    view:
        main:
            h1 "Title"
            h3 "Skipped heading"
            image src="logo.png"
            button:
                button "Nested"
"#;
    let res = check_source(bad_view, None).unwrap();
    let codes: Vec<&str> = res.diagnostics.errors().iter().map(|d| d.code).collect();
    assert!(codes.contains(&"A-104")); // skipped heading
    assert!(codes.contains(&"A-103")); // image without alt
    assert!(codes.contains(&"A-101")); // button without accessible name
    assert!(codes.contains(&"A-105")); // nested button
}

#[test]
fn test_datalog_stratification_and_sessions_and_catalogues() {
    let unstrat = r#"
rel p(x) :- not q(x)
rel q(x) :- p(x)
"#;
    let r1 = check_source(unstrat, None).unwrap();
    assert!(r1.diagnostics.errors().iter().any(|d| d.code == "R-604"));

    let bad_sess = r#"
session S(a: did, b: did):
    a -> ghost:
        Ping()
"#;
    let r2 = check_source(bad_sess, None).unwrap();
    assert!(r2.diagnostics.errors().iter().any(|d| d.code == "S-701"));

    let bad_cat = r#"
catalogue Cart @locales: [ar]:
    items(n: Nat): plural:
        other -> "{n}"
"#;
    let r3 = check_source(bad_cat, None).unwrap();
    assert!(r3.diagnostics.errors().iter().any(|d| d.code == "G-210"));
}

#[test]
fn test_k1_k7_canonical_fingerprint_order_invariant() {
    let a = Parser::parse_source("struct User:\n    name: str\n    age: i64\n").unwrap();
    let b = Parser::parse_source("struct User:\n    age: i64\n    name: str\n").unwrap();
    let fa = compute_contract_fingerprints(&a);
    let fb = compute_contract_fingerprints(&b);
    assert_eq!(fa[0].canonical, fb[0].canonical);
    assert_eq!(fa[0].sha256_full, fb[0].sha256_full);

    let ty_src = "fn f(d: m/s): ()\n";
    let p = Parser::parse_source(ty_src).unwrap();
    if let betterscript::ast::ItemKind::Fn(f) = &p.items[0].kind {
        let c = canonical_type(f.params[0].ty.as_ref().unwrap());
        assert_eq!(c, "quantity(length/time;1;scalar)");
    }
}

#[test]
fn test_cap_revocation_e403_and_store_history() {
    let rev_src = r#"
let root = Storage.cap.scoped("/a")
let child = root.attenuate(60s)
let leaf = child.delegate("did:bs:bob")
root.revoke(child)
leaf.use_scoped()
"#;
    let err = run_source(rev_src, None, vec![]).unwrap_err();
    assert_eq!(err.code, "E-403");

    let hist_src = r#"
@history(limit: 10)
store items: table<i64 by id> = []
items.insert(10)
items.insert(20)
let n1 = items.len
items.undo()
let n2 = items.len
items.redo()
let n3 = items.len
(n1, n2, n3)
"#;
    let v = run_source(hist_src, None, vec![]).unwrap();
    assert_eq!(
        v,
        Value::Tuple(vec![Value::Int(2), Value::Int(1), Value::Int(2)])
    );
}

#[test]
fn test_autodiff_dimensional_grad() {
    let src = r#"
@diff
fn f(x: m) -> f64:
    (x * x) / 1m^2 + (3.0 * x) / 1m

let g = grad(f)
g(4m)
"#;
    let v = run_source(src, None, vec![]).unwrap();
    if let Value::Quantity { val, unit } = v {
        assert!((val - 11.0).abs() < 1e-9);
        assert_eq!(unit.to_string(), "1/m");
    } else {
        panic!("expected quantity with 1/m unit, got {:?}", v);
    }
}

#[test]
fn test_datalog_query_output_correctness() {
    let src = r#"
rel anchored(parent: str, child: str):
    false
rel supports(a, b) :- anchored(a, b)
rel supports(a, c) :- supports(a, b), anchored(b, c)
anchored.assert("base", "pillar")
anchored.assert("pillar", "beam")
anchored.assert("beam", "roof")
let xs = query(|x| supports("base", x))
xs
"#;
    let v = run_source(src, None, vec![]).unwrap();
    let got = v.display_repr();
    // transitive closure: every node reachable from "base"
    assert!(got.contains("pillar"), "got {got}");
    assert!(got.contains("beam"), "got {got}");
    assert!(got.contains("roof"), "got {got}");
    assert!(
        !got.contains("base"),
        "base is not reachable from itself: {got}"
    );
}

#[test]
fn test_web_build_from_spatial_studio() {
    let src = std::fs::read_to_string("examples/spatial_studio.bs").unwrap();
    let prog = Parser::parse_source(&src).unwrap();
    let res = check_program(&prog);
    assert!(
        !res.diagnostics.has_errors(),
        "unexpected errors: {:?}",
        res.diagnostics.errors()
    );

    let out_dir = std::env::temp_dir().join("bs_test_build_spatial");
    let _ = std::fs::remove_dir_all(&out_dir);
    let written = build_web_bundle(&prog, &res, &src)
        .write_to_dir(&out_dir)
        .unwrap();
    assert_eq!(written.len(), 4);
    let html = std::fs::read_to_string(out_dir.join("index.html")).unwrap();
    assert!(html.contains("Orbital Studio"));
    let css = std::fs::read_to_string(out_dir.join("styles.css")).unwrap();
    assert!(css.contains("--bs-color-accent"));
    let _ = std::fs::remove_dir_all(&out_dir);
}

#[test]
fn test_formatter_is_idempotent() {
    let messy = "import { a } from \"./local\"\nimport { b } from \"std/fs\"\n\n\nfn hi():  \n  println(\"ok\")   \n";
    let f1 = format_source(messy).unwrap();
    let f2 = format_source(&f1).unwrap();
    assert_eq!(f1, f2);
    assert!(f1.starts_with("import { b } from \"std/fs\"\nimport { a } from \"./local\""));
    assert!(f1.contains("    println(\"ok\")"));
}

#[test]
fn test_run_language_bs_suite() {
    let path = Path::new("tests/scripts/language_tests.bs");
    let src = std::fs::read_to_string(path).unwrap();
    let reports = run_tests_in_source(&src, Some(path)).unwrap();
    assert!(reports.len() >= 6);
    for r in reports {
        assert!(r.passed, "test '{}' failed: {:?}", r.name, r.error);
    }
}

#[test]
fn test_all_examples_execute_cleanly() {
    for entry in std::fs::read_dir("examples").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "bs") {
            let src = std::fs::read_to_string(&path).unwrap();
            let res = run_source(&src, Some(&path), vec![]);
            assert!(
                res.is_ok(),
                "example {} failed: {:?}",
                path.display(),
                res.err()
            );
        }
    }
}

#[test]
fn test_named_import_respects_exports_and_reports_missing_member() {
    let dir = std::env::temp_dir().join(format!("bs_import_exports_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("math.bs"),
        "export fn add(a: i64, b: i64) -> i64:\n    a + b\n\nfn hidden() -> i64:\n    99\n",
    )
    .unwrap();

    let main = dir.join("main.bs");
    let src = "import { add } from \"./math\"\nadd(2, 3)\n";
    let result = run_source(src, Some(&main), vec![]);
    assert_eq!(result.unwrap(), Value::Int(5));

    let missing = "import { hidden } from \"./math\"\nhidden()\n";
    let err = run_source(missing, Some(&main), vec![]).unwrap_err();
    assert_eq!(err.code, "N-201");
    assert!(err.message.contains("has no export"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_circular_import_is_rejected() {
    let dir = std::env::temp_dir().join(format!("bs_import_cycle_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.bs"), "import { b } from \"./b\"\n").unwrap();
    std::fs::write(dir.join("b.bs"), "import { a } from \"./a\"\n").unwrap();

    let main = dir.join("a.bs");
    let err = run_source("import { b } from \"./b\"\n", Some(&main), vec![]).unwrap_err();
    assert_eq!(err.code, "N-202");
    assert!(err.message.contains("circular module import"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_duplicate_import_bindings_are_diagnostics() {
    let src = "import { a as value } from \"./one\"\nimport { b as value } from \"./two\"\n";
    let res = check_source(src, None).unwrap();
    assert!(res
        .diagnostics
        .errors()
        .iter()
        .any(|d| d.code == "N-202" && d.message.contains("value")));
}

#[test]
fn test_validator_purity_rejects_mutation_and_test_suite_checks_source() {
    // The validator source must start at column 0 — leading indent confuses the layout parser.
    let src = "validator Text.check(x: str) -> bool cost: <= 1000 * len(x):\n    let mut changed = false\n    changed = true\n    changed\n";
    let res = check_source(src, None).unwrap();
    assert!(res.diagnostics.errors().iter().any(|d| d.code == "E-404"));

    let bad_test = "test \"unit mismatch\":\n    let bad = 5m + 45deg\n";
    let err = run_tests_in_source(bad_test, None).unwrap_err();
    assert_eq!(err.code, "T-214");
}

#[test]
fn test_reactive_transaction_commits_once() {
    let src = r#"
state a = 1
state b = 2
derived sum = a + b
let mut commits = 0
effect on a, b:
    commits += 1

transaction:
    a = 10
    b = 20

(sum, commits)
"#;
    let val = run_source(src, None, vec![]).unwrap();
    assert_eq!(val, Value::Tuple(vec![Value::Int(30), Value::Int(1)]));
}

#[test]
fn test_std_named_and_namespace_imports_typecheck_and_run() {
    let ok_src = r#"import { trim, to_upper as up } from "std/str"
import m from "std/math"

let s = up(trim("  hello  "))
let pi_val: f64 = m.pi
let root: m = m.sqrt(4m^2)
(s, pi_val > 3.1, root)
"#;
    let val = run_source(ok_src, None, vec![]).unwrap();
    assert_eq!(
        val,
        Value::Tuple(vec![
            Value::Str("HELLO".to_string()),
            Value::Bool(true),
            Value::Quantity {
                val: 2.0,
                unit: betterscript::units::Unit::base(0, 1.0, "m"),
            }
        ])
    );

    let bad_arg = r#"import { trim } from "std/str"
let bad = trim(123)
bad
"#;
    let res = check_source(bad_arg, None).unwrap();
    assert!(
        res.diagnostics.errors().iter().any(|d| d.code == "T-214"),
        "expected T-214 on bad std named import arg, got {:?}",
        res.diagnostics.errors()
    );

    let bad_cap = r#"import clk from "std/clock"
fn pure_bad() -> i64:
    clk.now_ms()
"#;
    let res = check_source(bad_cap, None).unwrap();
    assert!(
        res.diagnostics.errors().iter().any(|d| d.code == "E-401"),
        "expected E-401 on aliased std/clock call inside pure fn, got {:?}",
        res.diagnostics.errors()
    );
}

#[test]
fn test_enum_impl_trait_method_and_effects() {
    let ok_src = r#"trait Describe:
    fn tag(self: &Self) -> str

enum Mode:
    Fast
    Safe

impl Describe for Mode:
    fn tag(self: &Self) -> str:
        "trait"

impl Mode:
    fn tag(self: &Self) -> str:
        "inherent"
    fn add_tag(self: &Self, suffix: str) -> str:
        "mode:{suffix}"

let m = Mode.Fast
(m.tag(), m.add_tag("ok"))
"#;
    let val = run_source(ok_src, None, vec![]).unwrap();
    assert_eq!(
        val,
        Value::Tuple(vec![
            Value::Str("inherent".to_string()),
            Value::Str("mode:ok".to_string())
        ])
    );

    let bad_arity = r#"enum Mode:
    Fast

impl Mode:
    fn add_tag(self: &Self, suffix: str) -> str:
        suffix

let m = Mode.Fast
m.add_tag()
"#;
    let res = check_source(bad_arity, None).unwrap();
    assert!(
        res.diagnostics.errors().iter().any(|d| d.code == "T-214"),
        "expected T-214 on enum method arity mismatch, got {:?}",
        res.diagnostics.errors()
    );

    let bad_cap = r#"struct Client:
    host: str

impl Client:
    fn ping(self: &Self) uses { Net } -> str:
        self.host

fn pure_fn(c: &Client) -> str:
    c.ping()
"#;
    let res = check_source(bad_cap, None).unwrap();
    assert!(
        res.diagnostics.errors().iter().any(|d| d.code == "E-401"),
        "expected E-401 on impl method needing Net, got {:?}",
        res.diagnostics.errors()
    );
}

#[test]
fn test_rational_quantity_pow_unit_checking() {
    let ok_src = r#"
let cube: m^3 = (2m)^3 + 1m^3
let inv = (2s)^(-1) + (1.0 / 2s)
let root: m = (27m^3)^(1.0 / 3.0) + 1m
(cube == 9m^3, inv == (1 / 1s), root == 4m)
"#;
    let val = run_source(ok_src, None, vec![]).unwrap();
    assert_eq!(
        val,
        Value::Tuple(vec![
            Value::Bool(true),
            Value::Bool(true),
            Value::Bool(true)
        ])
    );

    let bad_dim = r#"
let x: m^2 = (2m)^3
x
"#;
    let res = check_source(bad_dim, None).unwrap();
    assert!(
        res.diagnostics.errors().iter().any(|d| d.code == "T-214"),
        "expected T-214 on (2m)^3 assigned to m^2, got {:?}",
        res.diagnostics.errors()
    );

    let non_const = r#"
let n = 2
let bad = (2m)^n
bad
"#;
    let res = check_source(non_const, None).unwrap();
    assert!(
        res.diagnostics.errors().iter().any(|d| d.code == "T-214"),
        "expected T-214 on non-constant quantity exponent, got {:?}",
        res.diagnostics.errors()
    );
}

#[test]
fn test_datalog_query_empty_args_returns_all() {
    let src = r#"
rel edge(a: str, b: str)
edge.assert("a", "b")
edge.assert("c", "d")
edge.query([])
"#;
    let val = run_source(src, None, vec![]).unwrap();
    match val {
        Value::List(rows) => assert_eq!(rows.borrow().len(), 2),
        other => panic!("expected List, got {}", other.display_repr()),
    }
}

#[test]
fn test_cli_package_run_check_and_bst_fmt() {
    let bin = env!("CARGO_BIN_EXE_bs");
    let pkg = std::path::Path::new("examples/packages/hello_app");

    let check_out = std::process::Command::new(bin)
        .args(["check"])
        .arg(pkg)
        .output()
        .expect("run bs check hello_app");
    assert!(
        check_out.status.success(),
        "bs check failed: {}",
        String::from_utf8_lossy(&check_out.stderr)
    );

    let run_out = std::process::Command::new(bin)
        .args(["run"])
        .arg(pkg)
        .output()
        .expect("run bs run hello_app");
    assert!(
        run_out.status.success(),
        "bs run failed: {}",
        String::from_utf8_lossy(&run_out.stderr)
    );
    let stdout = String::from_utf8_lossy(&run_out.stdout);
    assert!(
        stdout.contains("MODULAR BETTERSCRIPT!"),
        "expected package greeting in stdout, got: {stdout}"
    );

    let tmp_dir = std::env::temp_dir().join("bs_cli_bst_fmt_test");
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let bst = tmp_dir.join("tokens.bst");
    std::fs::write(
        &bst,
        "tokens Theme:\n    color:\n        accent: \"#2563eb\"\n",
    )
    .unwrap();
    let fmt_out = std::process::Command::new(bin)
        .args(["fmt", "--check"])
        .arg(&tmp_dir)
        .output()
        .expect("run bs fmt --check dir");
    assert!(
        fmt_out.status.success(),
        "bs fmt --check .bst failed: {}",
        String::from_utf8_lossy(&fmt_out.stderr)
    );
}

#[test]
fn test_cli_bsc_build_run_test_render_and_bench() {
    let bin = env!("CARGO_BIN_EXE_bs");
    let out_dir = std::env::temp_dir().join("bs_cli_post_browser_bsc_test");
    let _ = std::fs::remove_dir_all(&out_dir);
    std::fs::create_dir_all(&out_dir).unwrap();

    // 1. Pure post-browser build (--emit bsc) emits .bsc + manifest only (zero HTML/CSS/JS).
    let build_out = std::process::Command::new(bin)
        .args([
            "build",
            "examples/post_browser_workspace.bs",
            "--emit",
            "bsc",
            "-o",
        ])
        .arg(&out_dir)
        .output()
        .expect("run bs build --emit bsc");
    assert!(
        build_out.status.success(),
        "bs build --emit bsc failed: {}",
        String::from_utf8_lossy(&build_out.stderr)
    );
    let bsc_path = out_dir.join("post_browser_workspace.bsc");
    assert!(bsc_path.is_file(), "expected .bsc artifact");
    assert!(out_dir.join("manifest.json").is_file());
    assert!(!out_dir.join("index.html").exists());
    assert!(!out_dir.join("styles.css").exists());
    assert!(!out_dir.join("app.js").exists());

    // 2. Direct execution from serialized .bsc binary unit.
    let run_out = std::process::Command::new(bin)
        .args(["run"])
        .arg(&bsc_path)
        .output()
        .expect("run bs run .bsc");
    assert!(
        run_out.status.success(),
        "bs run .bsc failed: {}",
        String::from_utf8_lossy(&run_out.stderr)
    );
    let run_stdout = String::from_utf8_lossy(&run_out.stdout);
    assert!(
        run_stdout.contains("audit[capsule-telemetry]=1930kb"),
        "unexpected .bsc run stdout: {run_stdout}"
    );

    // 3. Direct test execution from .bsc binary unit.
    let test_out = std::process::Command::new(bin)
        .args(["test"])
        .arg(&bsc_path)
        .output()
        .expect("run bs test .bsc");
    assert!(
        test_out.status.success(),
        "bs test .bsc failed: {}\n{}",
        String::from_utf8_lossy(&test_out.stdout),
        String::from_utf8_lossy(&test_out.stderr)
    );
    assert!(String::from_utf8_lossy(&test_out.stdout).contains("1 passed, 0 failed"));

    // 4. Live VM-driven native render directly from .bsc unit.
    let render_dir = out_dir.join("render");
    let render_out = std::process::Command::new(bin)
        .args(["render"])
        .arg(&bsc_path)
        .args(["-o"])
        .arg(&render_dir)
        .output()
        .expect("run bs render .bsc");
    assert!(
        render_out.status.success(),
        "bs render .bsc failed: {}",
        String::from_utf8_lossy(&render_out.stderr)
    );
    let txt = std::fs::read_to_string(render_dir.join("frame.txt")).unwrap();
    assert!(
        txt.contains("80%"),
        "expected derived reactive percentage rendered from .bsc VM, got:\n{txt}"
    );
    assert!(render_dir.join("frame.ppm").is_file());

    let _ = std::fs::remove_dir_all(&out_dir);
}
