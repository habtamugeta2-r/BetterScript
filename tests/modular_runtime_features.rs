//! Comprehensive feature tests for the modular `bs-runtime`.

#![allow(clippy::result_large_err)]
use bs_runtime::runtime::Runtime;
use bs_runtime::Value;
use std::path::PathBuf;

fn run(src: &str) -> Result<Value, bs_diagnostics::BsError> {
    let prog = bs_syntax::parser::Parser::parse_source(src)?;
    let mut caps = std::collections::HashSet::new();
    caps.insert("Console".to_string());
    caps.insert("Audit".to_string());
    let mut rt = Runtime::new(PathBuf::from("."));
    rt.set_sandbox_caps(caps);
    rt.capture_output = Some(String::new());
    rt.eval_program(&prog, true)
}

fn output(src: &str) -> String {
    let prog = bs_syntax::parser::Parser::parse_source(src).unwrap();
    let mut caps = std::collections::HashSet::new();
    caps.insert("Console".to_string());
    caps.insert("Audit".to_string());
    let mut rt = Runtime::new(PathBuf::from("."));
    rt.set_sandbox_caps(caps);
    rt.capture_output = Some(String::new());
    rt.eval_program(&prog, true).unwrap();
    rt.capture_output.take().unwrap_or_default()
}

#[test]
fn reactivity_derived_and_transaction() {
    let out = output(
        r#"
state width: m = 2m
state height: m = 3m
derived area: m^2 = width * height
effect (width, height):
    println("commit area={area}")
println("initial area={area}")
transaction:
    width = 5m
    height = 4m
println("final area={area}")
"#,
    );
    // `effect` fires once after the atomic transaction commits.
    assert!(out.contains("initial area=6m"), "got: {out}");
    assert!(out.contains("final area=20m"), "got: {out}");
    assert_eq!(
        out.matches("commit area=").count(),
        1,
        "effect should fire once, got: {out}"
    );
    assert!(out.contains("commit area=20m"), "got: {out}");
}

#[test]
fn transactional_store_insert_and_query() {
    let src = r#"
store rows: [str] = []
rows.insert("a")
rows.insert("b")
let n = rows.len
"#;
    let prog = bs_syntax::parser::Parser::parse_source(src).unwrap();
    let mut rt = Runtime::new(PathBuf::from("."));
    rt.eval_program(&prog, true).unwrap();
    let n = rt.global.borrow().get_val("n").unwrap();
    assert_eq!(n, Value::Int(2));
}

#[test]
fn store_history_undo_redo() {
    let src = r#"
store items: [i64] = [1]
items.insert(2)
"#;
    // Just verify store with history attribute parses + runs.
    let src2 = r#"
@history(limit: 10)
store items: [i64] = [1]
items.insert(2)
"#;
    let _ = run(src).unwrap();
    let _ = run(src2).unwrap();
}

#[test]
fn capability_denied_when_not_granted() {
    // `Net` not in sandbox grant set -> E-401 (or no Net handler).
    let prog = bs_syntax::parser::Parser::parse_source("println(\"x\")").unwrap();
    let mut rt = Runtime::new(PathBuf::from("."));
    rt.set_sandbox_caps(std::collections::HashSet::new()); // deny everything
    let res = rt.eval_program(&prog, true);
    assert!(res.is_err(), "expected capability denial without Console");
}

#[test]
fn handle_substitution_mocks_capability() {
    let out = output(
        r#"
handle Net with ["get": |url: str| Ok("mocked")]:
    println(Net.get("http://x").unwrap())
"#,
    );
    assert!(out.contains("mocked"), "got: {out}");
}

#[test]
fn secret_cannot_be_printed() {
    let res = run(r#"
let s = Secret("hunter2")
println(s)
"#);
    assert!(res.is_err(), "printing a Secret should be denied (F-501)");
}

#[test]
fn linear_resource_consumed_once() {
    let res = run(r#"
let res = Linear(42)
let a = res.consume()
"#);
    assert!(res.is_ok(), "consuming a linear resource once should work");
}

#[test]
fn refinement_boundary_validation() {
    // Refinement `type` alias validated at runtime boundary.
    let res = run(r#"
type Positive = i64 where self > 0
let x: Positive = -5
"#);
    // Runtime refinement check should reject negative.
    assert!(
        res.is_err(),
        "negative value should fail refinement 'Positive'"
    );
}

#[test]
fn datalog_facts_and_query() {
    // Verify the Datalog engine directly (parser-independent).
    let mut eng = bs_runtime::datalog::DatalogEngine::new();
    eng.add_fact(
        "parent",
        vec![Value::Str("alice".into()), Value::Str("bob".into())],
    );
    eng.add_fact(
        "parent",
        vec![Value::Str("alice".into()), Value::Str("carol".into())],
    );
    eng.add_fact(
        "parent",
        vec![Value::Str("bob".into()), Value::Str("dave".into())],
    );
    let rows = eng
        .query("parent", &[Some(Value::Str("alice".into())), None])
        .unwrap();
    assert_eq!(rows.len(), 2, "alice should have 2 children, got {rows:?}");
}

#[test]
fn autodiff_gradient() {
    let out = output(
        r#"
fn f(x: f64) -> f64 = x * x
let g = grad(f)
println(g(3.0))
"#,
    );
    // df/dx = 2x => 6 at x=3
    assert!(out.contains("6"), "expected gradient 6, got: {out}");
}

#[test]
fn module_test_blocks() {
    let src = r#"
fn inc(n: i64) -> i64 = n + 1

test "increments":
    expect inc(1) == 2
"#;
    let prog = bs_syntax::parser::Parser::parse_source(src).unwrap();
    let mut rt = Runtime::new(PathBuf::from("."));
    let reports = rt.run_tests(&prog).unwrap();
    assert_eq!(reports.len(), 1);
    assert!(reports[0].passed);
}

#[test]
fn reactivity_value_equality_cut_off() {
    // `derived mirror = width` recomputes, but value unchanged -> effect NOT re-run.
    let out = output(
        r#"
state width: i64 = 2
derived mirror: i64 = width
derived double: i64 = width * 2
effect (mirror):
    println("mirror changed")
effect (double):
    println("double changed = {double}")
println("init width={width} mirror={mirror} double={double}")
transaction:
    width = 2
println("set same value width=2")
"#,
    );
    // Setting width to its current value (2) must not fire effects (value-equality cut-off).
    // Only the initial reads + "set same value" line should appear; no "mirror changed" after init.
    let after_init = out.split("set same value").last().unwrap_or("");
    assert!(
        !after_init.contains("mirror changed") && !after_init.contains("double changed"),
        "effects should not re-run when value is unchanged, got: {out}"
    );
}

#[test]
fn value_equality_cut_off_when_real_change() {
    let out = output(
        r#"
state width: i64 = 2
derived double: i64 = width * 2
effect (double):
    println("double={double}")
transaction:
    width = 5
println("after width=5")
"#,
    );
    assert!(
        out.contains("double=10"),
        "real change should propagate, got: {out}"
    );
}

#[test]
fn export_filtering_blocks_private_imports() {
    let dir = std::env::temp_dir().join("bs_export_filter");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("lib.bs"),
        "export fn pub() -> i64 = 1\nfn priv() -> i64 = 2\n",
    )
    .unwrap();
    std::fs::write(dir.join("main.bs"), "import { priv } from \"./lib\"\n").unwrap();

    let resolver = bs_runtime::module::ModuleResolver::new(bs_runtime::module::Package {
        name: "app".into(),
        root: dir.clone(),
        manifest: bs_runtime::module::PackageManifest::default(),
    });
    let src = std::fs::read_to_string(dir.join("main.bs")).unwrap();
    let prog = bs_syntax::parser::Parser::parse_source(&src).unwrap();
    let mut rt = Runtime::new(dir.clone()).with_resolver(resolver);
    let res = rt.eval_program(&prog, true);
    // `priv` is not exported -> not bound -> failure.
    assert!(res.is_err(), "non-exported member should not be importable");
}
