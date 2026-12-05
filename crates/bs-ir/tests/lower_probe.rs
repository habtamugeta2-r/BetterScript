use bs_ir::executable::{read_unit, write_unit};
use bs_ir::lower::lower_source;
use bs_syntax::parser::Parser;

#[test]
fn probe_simple_module() {
    let src = "fn main():\n    println(\"hi\")\n    let x = 1 + 2\n    println(\"x\")\n";
    let prog = Parser::parse_source(src).unwrap();
    let unit = lower_source(&prog).expect("lower simple module");
    let bytes = write_unit(&unit).expect("write .bsc");
    let rt = read_unit(&bytes).expect("read .bsc");
    assert_eq!(rt.functions.len(), unit.functions.len());
    assert_eq!(rt.strings, unit.strings);
}

#[test]
fn lowers_and_roundtrips_all_examples_and_language_suite() {
    let mut paths = Vec::new();
    for entry in std::fs::read_dir("../../examples").unwrap() {
        let p = entry.unwrap().path();
        if p.extension().is_some_and(|e| e == "bs") {
            paths.push(p);
        }
    }
    paths.push(std::path::PathBuf::from(
        "../../tests/scripts/language_tests.bs",
    ));
    paths.sort();
    assert!(!paths.is_empty());

    for path in &paths {
        let src = std::fs::read_to_string(path).unwrap();
        let prog = Parser::parse_source(&src)
            .unwrap_or_else(|e| panic!("parse failed for {}: {:?}", path.display(), e));
        let unit = lower_source(&prog)
            .unwrap_or_else(|e| panic!("lower failed for {}: {:?}", path.display(), e));
        let bytes = write_unit(&unit)
            .unwrap_or_else(|e| panic!("write_unit failed for {}: {:?}", path.display(), e));
        let parsed = read_unit(&bytes)
            .unwrap_or_else(|e| panic!("read_unit failed for {}: {:?}", path.display(), e));
        assert_eq!(parsed.functions.len(), unit.functions.len());
        assert_eq!(parsed.bundle.components.len(), unit.bundle.components.len());
        assert_eq!(parsed.bundle.decls.len(), unit.bundle.decls.len());
        assert_eq!(parsed.bundle.tests.len(), unit.bundle.tests.len());
        assert_eq!(
            parsed.bundle.match_sites.len(),
            unit.bundle.match_sites.len()
        );
    }
}
