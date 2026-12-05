//! Modular BetterScript pipeline built on the `bs-*` workspace crates.
//!
//! This module exposes a clean, dependency-ordered API on top of the modular
//! crates: `bs-diagnostics`, `bs-units`, `bs-syntax`, `bs-ir`, `bs-check`,
//! `bs-codegen`, and `bs-runtime`. The classic monolithic entry points
//! (`check_source`, `run_source`, …) remain available; these functions provide
//! access to the modular pipeline and the modular runtime.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

// Re-export the modular crates for consumers of `betterscript`.
pub use bs_check;
pub use bs_codegen;
pub use bs_diagnostics;
pub use bs_ir;
pub use bs_runtime;
pub use bs_syntax;
pub use bs_units;

pub use bs_diagnostics::{BsError, BsResult, Span};

/// The full 13-module BetterScript standard library (`std/...`) used by the
/// classic monolithic runtime. Re-exported for consumers of the modular API.
pub use crate::stdlib;
pub use bs_runtime::module::{
    ModuleGraph, ModuleResolver, Package, PackageManifest, ResolvedModule,
};
pub use bs_runtime::runtime::{Runtime as ModularRuntime, TestReport as ModularTestReport};
pub use bs_runtime::Value as ModularValue;
pub use bs_syntax::ast::Program as ModularProgram;

/// Result of running the modular static checker.
pub use bs_check::CheckResult as ModularCheckResult;

/// Parse BetterScript source into a modular AST.
pub fn parse_source_modular(src: &str) -> BsResult<ModularProgram> {
    bs_syntax::parser::Parser::parse_source(src)
}

/// Run the full modular static-check pipeline (L1–L4 + domain engines).
pub fn check_source_modular(src: &str) -> BsResult<ModularCheckResult> {
    crate::check_source(src, None)
}

/// Run the full modular static-check pipeline with an optional file path for
/// relative/package import resolution.
pub fn check_source_with_file_modular(
    src: &str,
    file: Option<&Path>,
) -> BsResult<ModularCheckResult> {
    crate::check_source(src, file)
}

/// Statically check and then execute BetterScript source on the modular runtime.
///
/// Returns the value of the last evaluated top-level expression or `main()`.
pub fn run_source_modular(
    src: &str,
    file: Option<&Path>,
    args: Vec<String>,
) -> BsResult<ModularValue> {
    crate::run_source(src, file, args)
}

/// Run `test`/`property` blocks on the modular runtime.
pub fn run_tests_modular(src: &str, file: Option<&Path>) -> BsResult<Vec<ModularTestReport>> {
    crate::run_tests_in_source(src, file)
}

/// Statically check + execute on the modular runtime in sandbox mode with an
/// explicit capability grant set.
pub fn run_source_modular_sandboxed(
    src: &str,
    caps: HashSet<String>,
) -> BsResult<(ModularValue, String)> {
    crate::run_source_sandboxed(src, caps)
}

/// Compute K1–K7 contract fingerprints via the modular canonicalizer.
pub fn fingerprints_modular(src: &str) -> BsResult<Vec<bs_codegen::canon::ContractFingerprint>> {
    let prog = parse_source_modular(src)?;
    Ok(bs_codegen::canon::compute_contract_fingerprints(&prog))
}

/// Load a BetterScript package from a directory (reads `bs.toml` if present).
pub fn load_package(root: impl AsRef<Path>) -> BsResult<Package> {
    Package::load(root)
}

/// Find a package root by walking up from `start`.
pub fn find_package_root(start: impl AsRef<Path>) -> PathBuf {
    Package::find_root(start)
}

/// Create a module resolver for `package`.
pub fn module_resolver(package: Package) -> ModuleResolver {
    ModuleResolver::new(package)
}

/// Helper matching `ModuleResolver`'s expected `parse_imports` signature,
/// extracting import edges from BetterScript source using `bs-syntax`.
pub fn parse_import_edges(
    src: &str,
) -> Vec<(String, Vec<String>, bs_runtime::module::ImportEdgeKind)> {
    use bs_runtime::module::ImportEdgeKind;
    let Ok(prog) = bs_syntax::parser::Parser::parse_source(src) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for imp in &prog.imports {
        let (kind, bindings) = match &imp.kind {
            bs_syntax::ast::ImportKind::Named(items) => (
                ImportEdgeKind::Named,
                items
                    .iter()
                    .map(|i| i.alias.clone().unwrap_or_else(|| i.name.clone()))
                    .collect(),
            ),
            bs_syntax::ast::ImportKind::Default(name) => {
                (ImportEdgeKind::Default, vec![name.clone()])
            }
            bs_syntax::ast::ImportKind::Namespace(name) => {
                (ImportEdgeKind::Namespace, vec![name.clone()])
            }
        };
        out.push((imp.from.clone(), bindings, kind));
    }
    out
}

/// Build a resolved [`ModuleGraph`] rooted at `root_module`.
pub fn build_module_graph(package: &Package, root_module: &Path) -> BsResult<ModuleGraph> {
    let resolver = ModuleResolver::new(package.clone());
    bs_runtime::module::build_module_graph(&resolver, root_module, &parse_import_edges)
}

/// Load a package, resolve its module graph, and execute its entry module on the
/// modular runtime with a `ModuleResolver` attached and CLI arguments/sandbox caps.
pub fn run_package_with_caps(
    root: impl AsRef<Path>,
    args: Vec<String>,
    sandbox: bool,
    allowed: HashSet<String>,
) -> BsResult<ModularValue> {
    let package = Package::load(root.as_ref())?;
    let entry = package.entry_path();
    let src = std::fs::read_to_string(&entry)
        .map_err(|e| BsError::new("N-201", format!("cannot read '{}': {}", entry.display(), e)))?;
    let (prog, _check, _) = crate::parse_and_check(&src, Some(&entry))?;

    let resolver = ModuleResolver::new(package.clone());
    let dir = entry
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| package.source_dir());
    let mut rt = ModularRuntime::new(dir).with_resolver(resolver);
    rt.script_args = args;
    if sandbox || !allowed.is_empty() {
        rt.set_sandbox_caps(allowed);
    }
    rt.eval_program(&prog, true)
        .map_err(|e| e.with_file(entry.display().to_string()))
}

/// Load a package, resolve its module graph, and execute its entry module on the
/// modular runtime with a `ModuleResolver` attached for package-aware imports.
pub fn run_package_modular(root: impl AsRef<Path>) -> BsResult<ModularValue> {
    run_package_with_caps(root, Vec::new(), false, HashSet::new())
}
