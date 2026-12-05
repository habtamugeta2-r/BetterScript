use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use bs_ir::executable::{read_unit, write_unit};
use bs_ir::lower::lower_source;
use bs_runtime::scene::RenderPatch;
use bs_runtime::{eval_unit, run_unit_tests, LiveComponent, Runtime, Value};
use bs_syntax::parser::Parser;

#[test]
fn portable_bsc_matches_source_semantics_across_all_examples_and_tests() {
    // 1. Run entire language_tests.bs suite via serialized & reloaded .bsc v4 binary
    let lang_src = std::fs::read_to_string("../../tests/scripts/language_tests.bs").unwrap();
    let prog = Parser::parse_source(&lang_src).unwrap();
    let unit = lower_source(&prog).unwrap();
    let bytes = write_unit(&unit).unwrap();
    let loaded = Arc::new(read_unit(&bytes).unwrap());

    let mut rt = Runtime::new(PathBuf::from("../../tests/scripts"));
    let reports = run_unit_tests(&mut rt, loaded).unwrap();
    assert!(reports.len() >= 6);
    for r in &reports {
        assert!(
            r.passed,
            "portable .bsc test '{}' failed: {:?}",
            r.name, r.error
        );
    }

    // 2. Execute every example `.bs` script solely from its serialized `.bsc` executable unit
    for entry in std::fs::read_dir("../../examples").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "bs") {
            let src = std::fs::read_to_string(&path).unwrap();
            let prog = Parser::parse_source(&src).unwrap();
            let unit = lower_source(&prog).unwrap();
            let bytes = write_unit(&unit).unwrap();
            let loaded = Arc::new(read_unit(&bytes).unwrap());

            let mut ex_rt = Runtime::new(PathBuf::from("../../examples"));
            ex_rt.capture_output = Some(String::new());
            let res = eval_unit(&mut ex_rt, loaded, true);
            assert!(
                res.is_ok(),
                "portable .bsc execution of {} failed: {:?}",
                path.display(),
                res.err()
            );
        }
    }
}

#[test]
fn live_component_from_bsc_mounts_evaluates_tokens_and_patches_on_click() {
    let src = r#"
tokens AppTheme:
    color:
        canvas: "oklch(0.98 0.01 250)"
        accent: "oklch(0.62 0.21 255)"
        ink: "oklch(0.18 0.02 250)"

component Counter(label: str = "Clicks"):
    logic:
        state count: i64 = 0
        derived doubled: i64 = count * 2

        fn inc():
            count = count + 1
    view:
        column.panel:
            text.heading "{label}: {count} (2x={doubled})"
            button.cta "Increment" on:click=inc
    style using AppTheme:
        .panel:
            bg: $color.canvas
            color: $color.ink
            padding: 16px
        .cta:
            bg: $color.accent
            when hover:
                bg: "oklch(0.55 0.22 255)"

let mut _unused = 0
"#;
    let prog = Parser::parse_source(src).unwrap();
    let unit = lower_source(&prog).unwrap();
    let bytes = write_unit(&unit).unwrap();
    let loaded = Arc::new(read_unit(&bytes).unwrap());

    let mut rt = Runtime::new(PathBuf::from("."));
    let mut comp = LiveComponent::mount(&mut rt, loaded, Some("Counter"), BTreeMap::new()).unwrap();

    // Verify theme tokens `$color.canvas` / `$color.accent` resolved dynamically into scene styles
    let scene_text = bs_runtime::scene::render_scene_text(&comp.scene);
    assert!(
        scene_text.contains("Clicks: 0 (2x=0)"),
        "got:\n{scene_text}"
    );
    let panel = &comp.scene.roots[0].children()[0];
    let bs_runtime::scene::SceneNode::Element { style, .. } = panel else {
        panic!("expected panel element");
    };
    assert_eq!(
        style.get("bg").map(String::as_str),
        Some("oklch(0.98 0.01 250)"),
        "expected resolved theme color in panel style: {style:?}"
    );

    // Click button and confirm reactive state + derived propagation + minimal SetText patch
    let btn_path = comp.first_event_path("click").expect("button click path");
    let (handled, patches) = comp
        .dispatch_event(&mut rt, &btn_path, "click", None)
        .unwrap();
    assert!(handled);
    assert!(
        patches
            .iter()
            .any(|p| matches!(p, RenderPatch::SetText { text, .. } if text == "Clicks: 1 (2x=2)")),
        "expected incremental SetText patch, got: {patches:?}"
    );
}

#[test]
fn fuel_and_memory_quotas_enforce_bounds_on_unit_vm() {
    let src = r#"
fn spin() -> i64:
    let mut i = 0
    while i < 10000:
        i = i + 1
    i
spin()
"#;
    let prog = Parser::parse_source(src).unwrap();
    let unit = Arc::new(read_unit(&write_unit(&lower_source(&prog).unwrap()).unwrap()).unwrap());

    let mut rt = Runtime::new(PathBuf::from("."));
    rt.set_fuel_limit(Some(200));
    let err = eval_unit(&mut rt, unit, true).unwrap_err();
    assert_eq!(err.code, "BSC-FUEL-001");

    let alloc_src = r#"
let a = [1, 2, 3]
let b = [4, 5, 6]
let c = [7, 8, 9]
a.len + b.len + c.len
"#;
    let prog2 = Parser::parse_source(alloc_src).unwrap();
    let unit2 = Arc::new(read_unit(&write_unit(&lower_source(&prog2).unwrap()).unwrap()).unwrap());
    let mut rt2 = Runtime::new(PathBuf::from("."));
    rt2.set_heap_limit(Some(2));
    let err2 = eval_unit(&mut rt2, unit2, true).unwrap_err();
    assert_eq!(err2.code, "BSC-MEM-001");
}

#[test]
fn autodiff_runs_directly_from_portable_bsc_bytecode() {
    let src = r#"
@diff
fn energy(x: m) -> m^2:
    0.5 * x * x + 2m * x

let d = grad(energy)
d(3m)
"#;
    let prog = Parser::parse_source(src).unwrap();
    let unit = Arc::new(read_unit(&write_unit(&lower_source(&prog).unwrap()).unwrap()).unwrap());
    let mut rt = Runtime::new(PathBuf::from("."));
    let out = eval_unit(&mut rt, unit, true).unwrap();
    match out {
        Value::Quantity { val, unit } => {
            assert!((val - 5.0).abs() < 1e-9);
            assert!(
                unit.same_dimension(&bs_units::parse_unit("m").unwrap()),
                "expected meter dimension, got {}",
                unit
            );
        }
        other => panic!("expected quantity 5m, got {:?}", other),
    }
}
