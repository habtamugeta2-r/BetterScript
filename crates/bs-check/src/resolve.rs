//! Module import resolution, package dependency lookup, and cross-module symbol checks (`N-201`, `N-202`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use bs_diagnostics::DiagnosticBag;
use bs_pkg::{ModuleResolver, Package, ResolvedModule};
use bs_syntax::ast::{ImportKind, Item, ItemKind, Program};
use bs_syntax::parser::Parser;

pub use bs_stdlib::ALIAS_STD_MODULES as BUILTIN_STD_MODULES;

pub(crate) fn std_module_namespace(spec: &str) -> Option<&'static str> {
    match spec {
        "std/str" => Some("Str"),
        "std/math" => Some("Math"),
        "std/list" => Some("List"),
        "std/collections" => Some("Collections"),
        "std/json" => Some("Json"),
        "std/fs" | "std/files" => Some("Fs"),
        "std/io" | "std/console" => Some("Console"),
        "std/time" | "std/clock" => Some("Clock"),
        "std/random" => Some("Random"),
        "std/net" | "std/http" => Some("Net"),
        "std/env" => Some("Env"),
        "std/process" => Some("Process"),
        "std/path" => Some("Path"),
        "std/storage" => Some("Storage"),
        "std/security" => Some("Security"),
        "std/spatial" => Some("Spatial"),
        "std/web" => Some("Web"),
        "std/ui" => Some("UI"),
        "std/ai" => Some("Ai"),
        "std/test" => Some("Test"),
        "std/product" => Some("Product"),
        "std/deploy" => Some("Deploy"),
        _ => None,
    }
}

#[derive(Debug, Clone)]
pub struct LoadedModule {
    pub path: PathBuf,
    pub is_token_file: bool,
    pub program: Program,
}

#[derive(Debug, Clone, Default)]
pub struct ResolvedImports {
    pub bindings: BTreeMap<String, String>,
    pub modules: BTreeMap<String, LoadedModule>,
    pub named_bindings: BTreeMap<String, (String, String)>,
    pub namespace_bindings: BTreeMap<String, String>,
    pub default_bindings: BTreeMap<String, String>,
}

pub fn check_imports(
    prog: &Program,
    file: Option<&Path>,
    diags: &mut DiagnosticBag,
) -> BTreeMap<String, String> {
    check_imports_detailed(prog, file, diags).bindings
}

pub fn check_imports_detailed(
    prog: &Program,
    file: Option<&Path>,
    diags: &mut DiagnosticBag,
) -> ResolvedImports {
    let mut resolved = ResolvedImports::default();
    let pkg_ctx = file.map(PackageContext::from_file);
    let mut cyclic_root_specs = BTreeSet::new();

    // Detect cyclic relative module imports first so cycle errors take precedence over
    // secondary missing-export noise on cyclically linked modules.
    if let Some(entry_path) = file {
        let mut visiting = Vec::new();
        let mut visited = BTreeSet::new();
        detect_cycle(
            prog,
            entry_path,
            &mut visiting,
            &mut visited,
            &mut cyclic_root_specs,
            diags,
        );
    }

    for imp in &prog.imports {
        let mut target_path: Option<PathBuf> = None;
        let valid_spec = if imp.from.starts_with("std/") {
            BUILTIN_STD_MODULES.contains(&imp.from.as_str())
        } else if imp.from.starts_with("./") || imp.from.starts_with("../") {
            match file.and_then(|f| f.parent()) {
                Some(dir) => {
                    target_path = resolve_local_module(dir, &imp.from);
                    target_path.is_some()
                }
                None => true,
            }
        } else if let Some(ctx) = &pkg_ctx {
            target_path = ctx.resolve_spec(&imp.from);
            target_path.is_some() || !ctx.has_manifest
        } else {
            true
        };

        if !valid_spec {
            diags.error(
                "N-201",
                format!("cannot resolve module '{}'", imp.from),
                imp.span,
            );
        }

        if let Some(ref path) = target_path {
            if !resolved.modules.contains_key(&imp.from) {
                match std::fs::read_to_string(path) {
                    Ok(src) => match Parser::parse_source(&src) {
                        Ok(sub_prog) => {
                            let is_token_file = path
                                .extension()
                                .and_then(|e| e.to_str())
                                .is_some_and(|e| e == "bst");
                            resolved.modules.insert(
                                imp.from.clone(),
                                LoadedModule {
                                    path: path.clone(),
                                    is_token_file,
                                    program: sub_prog,
                                },
                            );
                        }
                        Err(e) => {
                            diags.push(e.with_file(path.display().to_string()));
                        }
                    },
                    Err(e) => {
                        diags.error(
                            "N-201",
                            format!("cannot read module '{}': {}", path.display(), e),
                            imp.span,
                        );
                    }
                }
            }
        }

        match &imp.kind {
            ImportKind::Named(items) => {
                for it in items {
                    let local = it.alias.as_ref().unwrap_or(&it.name).clone();
                    if let Some(prev_src) =
                        resolved.bindings.insert(local.clone(), imp.from.clone())
                    {
                        diags.error(
                            "N-202",
                            format!(
                                "duplicate import binding '{}' (already imported from '{}')",
                                local, prev_src
                            ),
                            imp.span,
                        );
                    } else {
                        resolved
                            .named_bindings
                            .insert(local, (imp.from.clone(), it.name.clone()));
                    }
                    if !cyclic_root_specs.contains(&imp.from) {
                        if let Some(loaded) = resolved.modules.get(&imp.from) {
                            if !module_exports_symbol(loaded, &it.name) {
                                diags.error(
                                    "N-201",
                                    format!("module '{}' has no export '{}'", imp.from, it.name),
                                    imp.span,
                                );
                            }
                        }
                    }
                }
            }
            ImportKind::Namespace(name) => {
                if let Some(prev_src) = resolved.bindings.insert(name.clone(), imp.from.clone()) {
                    diags.error(
                        "N-202",
                        format!(
                            "duplicate import binding '{}' (already imported from '{}')",
                            name, prev_src
                        ),
                        imp.span,
                    );
                } else {
                    resolved
                        .namespace_bindings
                        .insert(name.clone(), imp.from.clone());
                }
            }
            ImportKind::Default(name) => {
                if let Some(prev_src) = resolved.bindings.insert(name.clone(), imp.from.clone()) {
                    diags.error(
                        "N-202",
                        format!(
                            "duplicate import binding '{}' (already imported from '{}')",
                            name, prev_src
                        ),
                        imp.span,
                    );
                } else {
                    resolved
                        .default_bindings
                        .insert(name.clone(), imp.from.clone());
                }
            }
        }
    }

    resolved
}

pub fn item_export_names(item: &Item) -> Vec<String> {
    match &item.kind {
        ItemKind::Fn(f) => vec![f.name.clone()],
        ItemKind::Const { name, .. }
        | ItemKind::Let { name, .. }
        | ItemKind::State { name, .. }
        | ItemKind::Store { name, .. }
        | ItemKind::Derived { name, .. }
        | ItemKind::Lens { name, .. }
        | ItemKind::UnitDecl { name, .. }
        | ItemKind::TypeAlias { name, .. }
        | ItemKind::Struct { name, .. }
        | ItemKind::Enum { name, .. }
        | ItemKind::Trait { name, .. } => vec![name.clone()],
        ItemKind::Component(c) => vec![c.name.clone()],
        ItemKind::Behavior(b) => vec![b.name.clone()],
        ItemKind::Mixin(m) => vec![m.name.clone()],
        ItemKind::ViewDecl(v) => v.name.iter().cloned().collect(),
        ItemKind::TokensDecl(t) => vec![t.name.clone()],
        ItemKind::ServiceDecl(s) => vec![s.name.clone()],
        ItemKind::CapabilityDecl(c) => vec![c.name.clone()],
        ItemKind::RelDecl(r) => vec![r.name.clone()],
        ItemKind::Stmt(
            bs_syntax::ast::Stmt::Let { name, .. }
            | bs_syntax::ast::Stmt::State { name, .. }
            | bs_syntax::ast::Stmt::Derived { name, .. },
        ) => vec![name.clone()],
        _ => Vec::new(),
    }
}

pub fn module_item_is_exported(loaded: &LoadedModule, item: &Item) -> bool {
    item.exported || (loaded.is_token_file && matches!(item.kind, ItemKind::TokensDecl(_)))
}

fn module_exports_symbol(loaded: &LoadedModule, sym: &str) -> bool {
    loaded.program.items.iter().any(|it| {
        module_item_is_exported(loaded, it) && item_export_names(it).iter().any(|n| n == sym)
    })
}

#[derive(Debug, Clone)]
struct PackageContext {
    has_manifest: bool,
    from_file: PathBuf,
    resolver: ModuleResolver,
}

impl PackageContext {
    fn from_file(file: &Path) -> Self {
        let start_dir = file
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let root = Package::find_root(start_dir);
        let has_manifest = root.join("bs.toml").is_file();
        let package = if has_manifest {
            Package::load(&root).unwrap_or_else(|_| Package {
                name: root
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("app")
                    .to_string(),
                root: root.clone(),
                manifest: bs_pkg::PackageManifest::default(),
            })
        } else {
            Package {
                name: "script".to_string(),
                root: start_dir.to_path_buf(),
                manifest: bs_pkg::PackageManifest::default(),
            }
        };
        Self {
            has_manifest,
            from_file: file.to_path_buf(),
            resolver: ModuleResolver::new(package),
        }
    }

    fn resolve_spec(&self, spec: &str) -> Option<PathBuf> {
        match self.resolver.resolve(spec, Some(&self.from_file)).ok()? {
            ResolvedModule::File(p) => Some(p),
            ResolvedModule::Std(_) => None,
        }
    }
}

fn resolve_local_module(dir: &Path, spec: &str) -> Option<PathBuf> {
    let base = dir.join(spec);
    if base.is_file() {
        return Some(base);
    }
    for ext in ["bs", "bst"] {
        let appended = PathBuf::from(format!("{}.{ext}", base.display()));
        if appended.is_file() {
            return Some(appended);
        }
        let with_ext = base.with_extension(ext);
        if with_ext.is_file() {
            return Some(with_ext);
        }
    }
    if base.is_dir() {
        for ext in ["bs", "bst"] {
            let m = base.join(format!("mod.{ext}"));
            if m.is_file() {
                return Some(m);
            }
        }
    }
    None
}

fn detect_cycle(
    prog: &Program,
    cur_file: &Path,
    visiting: &mut Vec<PathBuf>,
    visited: &mut BTreeSet<PathBuf>,
    cyclic_root_specs: &mut BTreeSet<String>,
    diags: &mut DiagnosticBag,
) -> bool {
    let canon = std::fs::canonicalize(cur_file).unwrap_or_else(|_| cur_file.to_path_buf());
    if visited.contains(&canon) {
        return false;
    }
    let is_root = visiting.is_empty();
    visiting.push(canon.clone());
    let mut any_cycle = false;
    if let Some(dir) = cur_file.parent() {
        for imp in &prog.imports {
            if imp.from.starts_with("./") || imp.from.starts_with("../") {
                if let Some(target) = resolve_local_module(dir, &imp.from) {
                    let target_canon =
                        std::fs::canonicalize(&target).unwrap_or_else(|_| target.clone());
                    if visiting.contains(&target_canon) {
                        diags.error(
                            "N-202",
                            format!("circular module import detected involving '{}'", imp.from),
                            imp.span,
                        );
                        any_cycle = true;
                        if is_root {
                            cyclic_root_specs.insert(imp.from.clone());
                        }
                        continue;
                    }
                    if let Ok(src) = std::fs::read_to_string(&target) {
                        if let Ok(sub) = Parser::parse_source(&src) {
                            if detect_cycle(
                                &sub,
                                &target,
                                visiting,
                                visited,
                                cyclic_root_specs,
                                diags,
                            ) {
                                any_cycle = true;
                                if is_root {
                                    cyclic_root_specs.insert(imp.from.clone());
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    visiting.pop();
    visited.insert(canon);
    any_cycle
}
