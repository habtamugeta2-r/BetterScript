//! Integration tests for the modular BetterScript pipeline (`betterscript::modular`)
//! and the `bs-runtime` modular crate.

use betterscript::modular::*;

#[test]
fn modular_check_hello() {
    let src = r#"
let language = "BetterScript"

fn greet(target: str) -> str:
    "Hello {target} from {language}"

let msg = greet("world")
"#;
    let res = check_source_modular(src).expect("check");
    // No hard errors on a simple program.
    assert!(
        !res.diagnostics.has_errors(),
        "unexpected errors: {:?}",
        res.diagnostics.items
    );
}

#[test]
fn modular_runtime_arithmetic_and_let() {
    let src = r#"
let x = 120m / 12s
let y = 5m + 20cm
"#;
    // Should parse + run without error on the modular runtime.
    let val = run_source_modular(src, None, vec![]);
    // `run_source_modular` runs through the modular checker first.
    assert!(val.is_ok(), "modular run failed: {:?}", val.err());
}

#[test]
fn modular_runtime_captures_output_via_sandbox() {
    let src = r#"
println("hello from bs-runtime")
"#;
    // `println` is a Console capability; allow Console in sandbox mode.
    let mut caps = std::collections::HashSet::new();
    caps.insert("Console".to_string());
    let res = run_source_modular_sandboxed(src, caps);
    assert!(res.is_ok(), "sandboxed run failed: {:?}", res.err());
    let (_val, out) = res.unwrap();
    assert!(
        out.contains("hello from bs-runtime"),
        "expected captured output, got: {out:?}"
    );
}

#[test]
fn modular_tests_run_test_blocks() {
    let src = r#"
fn add(a: i64, b: i64) -> i64:
    a + b

test "addition works":
    expect add(2, 3) == 5
"#;
    let reports = run_tests_modular(src, None).expect("run tests");
    assert_eq!(reports.len(), 1);
    assert!(reports[0].passed, "test failed: {:?}", reports[0].error);
}

// -----------------------------------------------------------------------
// Module system
// -----------------------------------------------------------------------

#[test]
fn manifest_parsing_reads_name_version_deps() {
    let toml = r#"
name = "myapp"
version = "1.2.3"
entry = "main.bs"
source_dir = "src"
license = "Apache-2.0"
description = "A test package"

[dependencies]
helper = { path = "../helper" }
utils = "0.4.0"
"#;
    let m = bs_runtime::module::parse_manifest(toml, "fallback");
    assert_eq!(m.name, "myapp");
    assert_eq!(m.version, "1.2.3");
    assert_eq!(m.entry, "main.bs");
    assert_eq!(m.source_dir, "src");
    assert_eq!(m.license.as_deref(), Some("Apache-2.0"));
    assert_eq!(m.dependencies.len(), 2);
    assert_eq!(m.dependencies[0].name, "helper");
    assert_eq!(
        m.dependencies[0].path.as_ref().unwrap().to_str().unwrap(),
        "../helper"
    );
    assert_eq!(m.dependencies[1].name, "utils");
    assert_eq!(m.dependencies[1].version.as_deref(), Some("0.4.0"));
}

#[test]
fn package_find_root_walks_up() {
    let dir = std::env::temp_dir().join("bs_pkg_test_root");
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(dir.join("bs.toml"), "name = \"rootpkg\"\n").unwrap();
    std::fs::write(src.join("main.bs"), "let x = 1\n").unwrap();

    let found = find_package_root(src.join("main.bs"));
    assert_eq!(found, dir);

    let pkg = load_package(&found).unwrap();
    assert_eq!(pkg.name, "rootpkg");
    assert!(pkg.entry_path().ends_with("main.bs"));
}

#[test]
fn module_resolver_std_prefix_is_reserved() {
    let pkg = Package {
        name: "app".into(),
        root: std::env::temp_dir(),
        manifest: PackageManifest::default(),
    };
    let resolver = module_resolver(pkg);
    let resolved = resolver.resolve("std/collections", None).unwrap();
    match resolved {
        ResolvedModule::Std(name) => assert_eq!(name, "std/collections"),
        other => panic!("expected std module, got {other:?}"),
    }
}

#[test]
fn module_graph_resolves_local_imports_and_detects_cycles() {
    let dir = std::env::temp_dir().join("bs_modgraph_test");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.bs"), "import { foo } from \"./b\"\nlet x = 1\n").unwrap();
    std::fs::write(dir.join("b.bs"), "export fn foo() -> i64 = 2\n").unwrap();

    let pkg = Package {
        name: "app".into(),
        root: dir.clone(),
        manifest: PackageManifest::default(),
    };

    let graph = build_module_graph(&pkg, &dir.join("a.bs")).expect("build graph");
    assert!(
        graph.modules.len() >= 2,
        "expected >=2 modules, got {}",
        graph.modules.len()
    );
    // b must come before a in topological order (dependency first).
    let pos_a = graph
        .order
        .iter()
        .position(|m| m.ends_with("a.bs"))
        .unwrap();
    let pos_b = graph
        .order
        .iter()
        .position(|m| m.ends_with("b.bs"))
        .unwrap();
    assert!(pos_b < pos_a, "dependency order wrong: {:?}", graph.order);
}

#[test]
fn module_graph_detects_circular_imports() {
    let dir = std::env::temp_dir().join("bs_modcycle_test");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("a.bs"),
        "import { y } from \"./b\"\nexport let x = 1\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("b.bs"),
        "import { x } from \"./a\"\nexport let y = 2\n",
    )
    .unwrap();

    let pkg = Package {
        name: "app".into(),
        root: dir.clone(),
        manifest: PackageManifest::default(),
    };

    let res = build_module_graph(&pkg, &dir.join("a.bs"));
    assert!(res.is_err(), "expected circular import error");
    let err = res.err().unwrap();
    assert_eq!(err.code, "N-202");
}
