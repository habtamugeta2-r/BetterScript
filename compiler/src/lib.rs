#![allow(clippy::result_large_err)]

pub use bs_check as checker;
pub use bs_codegen::canon;
pub use bs_codegen::package;
pub use bs_codegen::web as web_codegen;
pub use bs_diagnostics as diagnostic;
pub use bs_ir as ir;
pub use bs_platform as platform;
pub use bs_render as render;
pub use bs_runtime::autodiff;
pub use bs_runtime::datalog;
pub use bs_runtime::eval_unit;
pub use bs_runtime::run_unit_tests;
pub use bs_runtime::runtime as eval;
pub use bs_runtime::scene;
pub use bs_runtime::stdlib;
pub use bs_runtime::value;
pub use bs_runtime::LiveComponent;
pub use bs_runtime::RefreshStats;
pub use bs_syntax::{ast, fmt, lexer, parser, token};
pub use bs_units as units;

pub mod modular;
pub mod repl;

use crate::checker::check_program_with_file;
use crate::diagnostic::{BsError, BsResult};
use crate::eval::{Runtime, TestReport};
use crate::parser::Parser;
use crate::value::Value;
use bs_runtime::module::{ModuleResolver, Package};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Build a `Runtime` for `dir`, automatically attaching a `ModuleResolver`
/// when `file` lies inside a package containing `bs.toml`.
pub fn runtime_for_file(dir: PathBuf, file: Option<&Path>) -> Runtime {
    let mut rt = Runtime::new(dir);
    if let Some(f) = file {
        let root = Package::find_root(f);
        if root.join("bs.toml").is_file() {
            if let Ok(pkg) = Package::load(&root) {
                rt = rt.with_resolver(ModuleResolver::new(pkg));
            }
        }
    }
    rt
}

pub fn parse_and_check(
    src: &str,
    file: Option<&Path>,
) -> BsResult<(ast::Program, checker::CheckResult, PathBuf)> {
    let dir = file
        .and_then(|p| p.parent())
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();
    let prog = Parser::parse_source(src).map_err(|e| maybe_file(e, file))?;
    let check = check_program_with_file(&prog, file);
    if let Some(first_err) = check.diagnostics.errors().first() {
        return Err(maybe_file((*first_err).clone(), file));
    }
    Ok((prog, check, dir))
}

pub fn check_source(src: &str, file: Option<&Path>) -> BsResult<checker::CheckResult> {
    let prog = Parser::parse_source(src).map_err(|e| maybe_file(e, file))?;
    Ok(check_program_with_file(&prog, file))
}

pub fn run_source(src: &str, file: Option<&Path>, args: Vec<String>) -> BsResult<Value> {
    let (prog, _check, dir) = parse_and_check(src, file)?;
    let mut rt = runtime_for_file(dir, file);
    rt.script_args = args;
    rt.eval_program(&prog, true)
        .map_err(|e| maybe_file(e, file))
}

pub fn run_source_sandboxed(src: &str, caps: HashSet<String>) -> BsResult<(Value, String)> {
    let (prog, _check, dir) = parse_and_check(src, None)?;
    let mut rt = Runtime::new(dir);
    rt.set_sandbox_caps(caps);
    rt.capture_output = Some(String::new());
    let val = rt.eval_program(&prog, true)?;
    let out = rt.capture_output.take().unwrap_or_default();
    Ok((val, out))
}

pub fn run_tests_in_source(src: &str, file: Option<&Path>) -> BsResult<Vec<TestReport>> {
    let (prog, _check, dir) = parse_and_check(src, file)?;
    let mut rt = runtime_for_file(dir, file);
    rt.run_tests(&prog).map_err(|e| maybe_file(e, file))
}

fn maybe_file(err: BsError, file: Option<&Path>) -> BsError {
    match file {
        Some(p) => err.with_file(p.display().to_string()),
        None => err,
    }
}
