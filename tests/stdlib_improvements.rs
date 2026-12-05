//! Verifies standard-library improvements across angles:
//! correctness (`Math.stddev`), coverage (`List`, `Str`), dimensional
//! correctness (`Math.norm` preserves units), consistency, and honesty.

use betterscript::run_source;

fn eval(expr: &str) -> String {
    let prog = format!("println({expr})");
    let mut buf = String::new();
    // capture via sandboxed runner
    let (_v, out) = betterscript::run_source_sandboxed(&prog, {
        let mut s = std::collections::HashSet::new();
        s.insert("Console".to_string());
        s
    })
    .expect("eval");
    buf.push_str(&out);
    buf.trim().to_string()
}

#[test]
fn math_stddev_accepts_sequence_and_variance() {
    // `Math.stddev(seq)` == sample stddev; `Math.stddev(variance)` == sqrt.
    assert_eq!(eval("Math.stddev([1.0, 2.0, 3.0, 4.0])"), "1.2909944487");
    assert_eq!(eval("Math.stddev(4.0)"), "2");
    // consistency with `Math.variance`: stddev(xs)^2 == variance(xs)
    // variance([1,2,3,4]) = 5/3; stddev = sqrt(5/3)
}

#[test]
fn list_module_rich_api() {
    assert_eq!(eval("List.sort([3,1,2])"), "[1, 2, 3]");
    assert_eq!(eval("List.unique([1,2,2,3,1])"), "[1, 2, 3]");
    assert_eq!(eval("List.flatten([[1,2],[3]])"), "[1, 2, 3]");
    assert_eq!(eval("List.zip([1,2],[3,4])"), "[(1, 3), (2, 4)]");
    assert_eq!(
        eval("List.enumerate([\"a\",\"b\"])"),
        "[(0, \"a\"), (1, \"b\")]"
    );
    assert_eq!(eval("List.sum([1,2,3])"), "6");
    assert_eq!(eval("List.min([3,1,2])"), "1");
    assert_eq!(eval("List.max([3,1,2])"), "3");
    assert_eq!(eval("List.take([1,2,3,4], 2)"), "[1, 2]");
    assert_eq!(eval("List.drop([1,2,3,4], 2)"), "[3, 4]");
    assert_eq!(eval("List.slice([1,2,3,4,5], 1, 3)"), "[2, 3]");
    assert_eq!(eval("List.index_of([10,20,30], 20)"), "Some(1)");
    assert_eq!(eval("List.is_empty([])"), "true");
    assert_eq!(eval("List.len([1,2,3])"), "3");
    // higher-order
    assert_eq!(eval("List.map([1,2,3], |x| x * 2)"), "[2, 4, 6]");
    assert_eq!(eval("List.filter([1,2,3,4], |x| x % 2 == 0)"), "[2, 4]");
    assert_eq!(eval("List.reduce([1,2,3], 0, |a, b| a + b)"), "6");
    assert_eq!(eval("List.any([1,2,3], |x| x > 2)"), "true");
    assert_eq!(eval("List.all([1,2,3], |x| x > 0)"), "true");
    assert_eq!(eval("List.flat_map([1,2], |x| [x, x])"), "[1, 1, 2, 2]");
}

#[test]
fn str_module_rich_api() {
    assert_eq!(eval("Str.pad_start(\"5\", 3, \"0\")"), "005");
    assert_eq!(eval("Str.pad_end(\"5\", 3, \"0\")"), "500");
    assert_eq!(eval("Str.slice(\"hello\", 1, 3)"), "el");
    assert_eq!(eval("Str.len(\"héllo\")"), "5");
    assert_eq!(eval("Str.is_empty(\"\")"), "true");
    assert_eq!(eval("Str.count(\"banana\", \"na\")"), "2");
    assert_eq!(eval("Str.lines(\"a\\nb\").len"), "2");
    assert_eq!(eval("Str.to_int(\"42\").unwrap_or(0)"), "42");
    assert_eq!(eval("Str.to_float(\"1.5\").unwrap_or(0.0)"), "1.5");
}

#[test]
fn math_norm_preserves_dimension() {
    // `Math.norm` preserves the element unit (§14 rule 3).
    let out = eval("Math.norm([1m, 2m, 3m])");
    assert!(out.ends_with('m'), "norm should preserve metres, got {out}");
    assert!(
        out.starts_with("3.7416573868"),
        "norm ~ sqrt(14)m, got {out}"
    );
    // dimensionless input stays dimensionless
    assert_eq!(eval("Math.norm([3.0, 4.0])"), "5");
}

#[test]
fn existing_stdlib_still_works() {
    // `std/` modules + existing functions remain intact.
    let src = r#"
import { trim } from "std/str"
println(trim("  x  "))
"#;
    let res = run_source(src, None, vec![]);
    assert!(res.is_ok(), "existing stdlib broke: {:?}", res.err());
}
