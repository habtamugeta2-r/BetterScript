pub mod ast;
pub mod autodiff;
pub mod canon;
pub mod checker;
pub mod datalog;
pub mod diagnostic;
pub mod eval;
pub mod fmt;
pub mod lexer;
pub mod parser;
pub mod repl;
/// The recreated standard library. Its sources live in `stdlib/`,
/// outside the compiler, but are compiled into the `betterscript` crate
/// as `crate::stdlib`.
#[path = "../../stdlib/src/lib.rs"]
pub mod stdlib;
pub mod token;
pub mod units;
pub mod value;
pub mod web_codegen;

use crate::checker::check_program;
use crate::diagnostic::{BsError, BsResult};
use crate::eval::{Runtime, TestReport};
use crate::parser::Parser;
use crate::value::Value;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub fn check_source(src: &str, file: Option<&Path>) -> BsResult<checker::CheckResult> {
    let prog = Parser::parse_source(src).map_err(|e| maybe_file(e, file))?;
    Ok(check_program(&prog))
}

pub fn run_source(src: &str, file: Option<&Path>, args: Vec<String>) -> BsResult<Value> {
    let dir = file
        .and_then(|p| p.parent())
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();
    let prog = Parser::parse_source(src).map_err(|e| maybe_file(e, file))?;
    let check = check_program(&prog);
    if let Some(first_err) = check.diagnostics.errors().first() {
        return Err(maybe_file((*first_err).clone(), file));
    }
    let mut rt = Runtime::new(dir);
    rt.script_args = args;
    rt.eval_program(&prog, true)
        .map_err(|e| maybe_file(e, file))
}

pub fn run_source_sandboxed(src: &str, caps: HashSet<String>) -> BsResult<(Value, String)> {
    let prog = Parser::parse_source(src)?;
    let check = check_program(&prog);
    if let Some(first_err) = check.diagnostics.errors().first() {
        return Err((*first_err).clone());
    }
    let mut rt = Runtime::new(PathBuf::from("."));
    rt.set_sandbox_caps(caps);
    rt.capture_output = Some(String::new());
    let val = rt.eval_program(&prog, true)?;
    let out = rt.capture_output.take().unwrap_or_default();
    Ok((val, out))
}

pub fn run_tests_in_source(src: &str, file: Option<&Path>) -> BsResult<Vec<TestReport>> {
    let dir = file
        .and_then(|p| p.parent())
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();
    let prog = Parser::parse_source(src).map_err(|e| maybe_file(e, file))?;
    let check = check_program(&prog);
    if let Some(first_err) = check.diagnostics.errors().first() {
        return Err(maybe_file((*first_err).clone(), file));
    }
    let mut rt = Runtime::new(dir);
    rt.run_tests(&prog).map_err(|e| maybe_file(e, file))
}

fn maybe_file(err: BsError, file: Option<&Path>) -> BsError {
    match file {
        Some(p) => err.with_file(p.display().to_string()),
        None => err,
    }
}
