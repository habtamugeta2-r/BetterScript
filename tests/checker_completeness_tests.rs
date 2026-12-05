//! Regression tests for the semantic checks added to bring the static checker
//! closer to LANGUAGE-REFERENCE.md: structural type compatibility, closed
//! capabilities, information flow through every value form, validator cost
//! budgets, and real borrow/mutable-path conflicts.

use betterscript::{check_source, parser::Parser};

fn diagnostics(src: &str) -> Vec<String> {
    let res = check_source(src, None).expect("source should parse");
    res.diagnostics
        .items
        .iter()
        .map(|d| format!("{}: {}", d.code, d.message))
        .collect()
}

fn codes(src: &str) -> Vec<String> {
    let res = check_source(src, None).expect("source should parse");
    res.diagnostics
        .items
        .iter()
        .map(|d| d.code.to_string())
        .collect()
}

#[test]
fn structural_assignability_rejects_mismatched_records_and_containers() {
    let src = r#"
struct A:
    x: i64
struct B:
    x: i64

fn f(a: A, xs: [i64]):
    let wrong_record: A = B(x: 1)
    let wrong_elem: str = xs[0]
    let wrong_tuple: (i64, i64) = (1, 2, 3)
"#;
    let d = diagnostics(src);
    let mismatches = d
        .iter()
        .filter(|m| m.starts_with("T-214: type mismatch"))
        .count();
    assert!(
        mismatches >= 3,
        "expected >=3 structural mismatches, got {:?}",
        d
    );
}

#[test]
fn call_sites_check_arity_and_parameter_types() {
    let src = r#"
fn takes(a: i64, b: str) -> i64:
    a

fn caller():
    takes(1)
    takes(1, 2)
"#;
    let d = diagnostics(src);
    assert!(
        d.iter()
            .any(|m| m.contains("call expects 2 argument(s), found 1")),
        "{:?}",
        d
    );
    assert!(
        d.iter().any(|m| m.starts_with("T-214: type mismatch")),
        "{:?}",
        d
    );
}

#[test]
fn effect_rows_participate_in_subtyping() {
    let src = r#"
fn wide() -> i64 uses { Random, Net }:
    2

fn wants_pure(f: fn() -> i64 uses {}) -> i64:
    f()

fn use_it():
    wants_pure(wide)
"#;
    let d = diagnostics(src);
    assert!(
        d.iter()
            .any(|m| m.starts_with("T-214:") && m.contains("effect row")),
        "{:?}",
        d
    );
}

#[test]
fn undefined_variables_are_reported() {
    let src = "fn f():\n    let x = not_defined_anywhere\n";
    assert!(codes(src).iter().any(|c| c == "N-201"));
}

#[test]
fn capability_vocabulary_is_closed() {
    let src = "fn f() uses { Random, TotallyMadeUp }:\n    1\n";
    let d = diagnostics(src);
    assert!(d
        .iter()
        .any(|m| m.starts_with("E-405:") && m.contains("TotallyMadeUp")));
    // The 16 nominal capabilities are still accepted.
    let ok = "fn f() uses { Clock, Random, Net, Storage, Clipboard, Camera, Microphone, SpatialSensor, Haptics, Gpu, Npu, Identity, Audit, Files, Process, Deploy }:\n    1\n";
    assert!(!codes(ok).iter().any(|c| c == "E-405"));
}

#[test]
fn flow_is_tracked_through_collections_and_assignment() {
    let src = r#"
fn leak(s: Secret<i64>) uses { Console, Audit }:
    println([s])

fn bad_assign(s: Secret<i64>):
    let mut out = 0
    out = s
"#;
    let d = diagnostics(src);
    assert!(
        d.iter().filter(|m| m.starts_with("F-501:")).count() >= 2,
        "{:?}",
        d
    );
}

#[test]
fn declassification_requires_why_and_attestation_requires_integrity_label() {
    let src = r#"
fn d(s: Secret<i64>) uses { Audit }:
    declassify at tier(origin) s

fn a(x: i64):
    attest(x, as: Secret)
"#;
    let d = diagnostics(src);
    assert!(d.iter().any(|m| m.starts_with("C-511:")));
    assert!(d.iter().any(|m| m.starts_with("F-504:")));
}

#[test]
fn validator_cost_bounds_are_verified_and_unbounded_validators_warn() {
    let src = r#"
struct P:
    x: i64

validator P.check(p: P) -> bool cost: <= 1:
    let a = len("x")
    let b = len("y")
    a == b
"#;
    let d = diagnostics(src);
    assert!(
        d.iter()
            .any(|m| m.starts_with("T-617:") && m.contains("static steps")),
        "{:?}",
        d
    );

    let unbounded = "struct P:\n    x: i64\n\nvalidator P.check(p: P) -> bool:\n    true\n";
    let res = check_source(unbounded, None).unwrap();
    assert!(res
        .diagnostics
        .warnings()
        .iter()
        .any(|d| d.code == "T-617" && d.message.contains("unbounded")));
}

#[test]
fn refinement_witness_names_the_inconsistent_cycle() {
    let src = "type BadWindow = i64 where end <= start and start + 10 <= end\n";
    let res = check_source(src, None).unwrap();
    let msg = res
        .diagnostics
        .errors()
        .iter()
        .find(|d| d.code == "T-472")
        .expect("T-472 should be emitted")
        .message
        .clone();
    assert!(msg.contains("negative cycle:"), "{}", msg);
    assert!(msg.contains(" -> "), "witness should name a path: {}", msg);
}

#[test]
fn overlapping_borrows_and_mutable_paths_are_rejected() {
    let borrow_src = r#"
fn f():
    let x = 1
    use_two(&x, &mut x)
"#;
    assert!(codes(borrow_src).iter().any(|c| c == "O-320"));

    let get_mut_src = r#"
fn f():
    use_two(blocks.get_mut(1), blocks.get_mut(2))
"#;
    assert!(codes(get_mut_src).iter().any(|c| c == "O-320"));
}

#[test]
fn conditions_are_required_to_be_boolean() {
    let src = r#"
fn w():
    while 1:
        break

fn m(x: i64):
    match x:
        case 1 when 2: 3
        default: 0
"#;
    let d = diagnostics(src);
    assert!(d.iter().any(|m| m.starts_with("T-214: while condition")));
    assert!(d.iter().any(|m| m.starts_with("T-214: match guard")));
}

#[test]
fn all_derived_operation_rules_are_enforced() {
    let src = r#"
@derive(Hash, Serialize, Default, Ord, Eqq)
struct S:
    price: f64
    token: Secret<str>
    bond: Linear<str>
"#;
    let codes = codes(src);
    for expected in ["O-313", "O-314", "O-315", "O-311", "O-316"] {
        assert!(
            codes.iter().any(|c| c == expected),
            "missing {}: {:?}",
            expected,
            codes
        );
    }
}

#[test]
fn display_derive_rejects_secret_bearing_fields() {
    let src = r#"
@derive(Display)
struct S:
    token: Secret<str>
"#;
    let codes = codes(src);
    assert!(
        codes.iter().any(|c| c == "O-312"),
        "missing O-312: {:?}",
        codes
    );
}

#[test]
fn known_programs_still_parse_with_no_new_errors() {
    let src = std::fs::read_to_string("examples/spatial_studio.bs").unwrap();
    let prog = Parser::parse_source(&src).unwrap();
    assert!(prog.items.len() > 5);
    let res = betterscript::checker::check_program(&prog);
    assert!(
        !res.diagnostics.has_errors(),
        "examples/spatial_studio.bs regressed: {:?}",
        res.diagnostics.errors()
    );
}
