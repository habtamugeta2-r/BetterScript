//! Semantic equivalence of `bs_ir::optimize::optimize_module`.
//!
//! For a corpus of programs, we compile to bytecode, run it on the VM
//! (unoptimized), then run an optimized clone, and require identical
//! observable results (return value + captured output + error presence).

use std::path::PathBuf;

use bs_ir::bytecode::BytecodeCompiler;
use bs_ir::optimize::optimize_module_cloned;
use bs_ir::value::Value;
use bs_runtime::runtime::Runtime;
use bs_runtime::vm;
use bs_syntax::parser::Parser;

fn run(src: &str, optimized: bool) -> (String, Vec<String>) {
    let prog = Parser::parse_source(src).expect("parse");
    let bc = BytecodeCompiler::compile_program(&prog).expect("compile");
    let bc = if optimized {
        optimize_module_cloned(&bc).0
    } else {
        bc
    };

    let mut rt = Runtime::new(PathBuf::from("."));
    rt.capture_output = Some(String::new());
    let (mod_rc, base) = rt.register_bytecode(bc);
    let entry = base + mod_rc.entry_chunk;
    let env = rt.global.clone();
    let res = vm::run_chunk(&mut rt, entry, env, Vec::new(), Vec::new());

    let out = rt.capture_output.clone().unwrap_or_default();
    let rendered = match res {
        Ok(v) => format!("OK {}", render(&v)),
        Err(e) => format!("ERR {} {}", e.code, e.message),
    };
    (rendered, out.lines().map(|s| s.to_string()).collect())
}

fn render(v: &Value) -> String {
    v.display_repr()
}

const CORPUS: &[&str] = &[
    // arithmetic + constant folding
    "let a = 1 + 2 * 3\nlet b = (4 + 5) - 6\na + b",
    "let x = 10\nlet y = 3\nx * y + x - y",
    "1 + 2 + 3 + 4 + 5",
    "let s = \"a\" + \"b\" + \"c\"\ns",
    "true && false || true",
    "let n = 5\nif n > 3: \"big\" else: \"small\"",
    // loops + control flow
    "let total = 0\nfor i in 1..10:\n    total = total + i\ntotal",
    "let mut s = 0\nlet mut i = 0\nwhile i < 100:\n    s = s + i\n    i = i + 1\ns",
    "let xs = [1, 2, 3, 4]\nlet acc = 0\nfor x in xs:\n    acc = acc + x\nacc",
    // functions + closures
    "fn add(a: int, b: int) -> int:\n    a + b\nadd(2, 3)",
    "fn fact(n: int) -> int:\n    if n <= 1: 1 else: n * fact(n - 1)\nfact(5)",
    // match
    "let v = 2\nmatch v:\n    case 1: \"one\"\n    case 2: \"two\"\n    case _: \"many\"",
    // structs
    "struct P:\n    x: int\n    y: int\nlet p = P(x: 1, y: 2)\np.x + p.y",
    // strings/format
    "let name = \"world\"\n\"hello {name}!\"",
    // short-circuit + nullish
    "let a = false\nlet b = true\nif a && b: 1 else: 2",
    // nested blocks + env guards
    "let x = 1\nlet y = 2\ny + x",
    // equality folding scalars
    "let p = 1 == 1\nlet q = \"a\" == \"a\"\nlet r = true == false\n(p, q, r)",
];

#[test]
fn optimized_matches_unoptimized() {
    for (i, src) in CORPUS.iter().enumerate() {
        let base = run(src, false);
        let opt = run(src, true);
        assert_eq!(
            base, opt,
            "program #{i} diverged after optimization\n--- source ---\n{src}"
        );
    }
}

#[test]
fn optimization_reduces_instruction_count() {
    // A constant-heavy program should shrink.
    let src = "let a = 1 + 2 + 3 + 4 + 5 + 6 + 7 + 8 + 9 + 10\na";
    let prog = Parser::parse_source(src).unwrap();
    let bc = BytecodeCompiler::compile_program(&prog).unwrap();
    let before = bc.chunks.iter().map(|c| c.code.len()).sum::<usize>();
    let (opt, stats) = optimize_module_cloned(&bc);
    let after = opt.chunks.iter().map(|c| c.code.len()).sum::<usize>();
    assert!(
        after < before,
        "expected reduction, before={before} after={after}"
    );
    assert!(stats.constants_folded > 0 || stats.reduction() > 0);
}
