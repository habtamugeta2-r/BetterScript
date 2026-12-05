//! Unified module resolution and module dependency graph (`N-201`, `N-202`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use bs_diagnostics::{BsError, BsResult};
use bs_syntax::ast::ImportKind;
use bs_syntax::parser::Parser;

use crate::manifest::{Package, PackageManifest, PACKAGES_DIR, SRC_EXT, STD_PREFIX, TOKEN_EXT};

#[derive(Debug, Clone)]
pub struct ModuleResolver {
    pub package: Package,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolvedModule {
    Std(String),
    File(PathBuf),
}

impl ModuleResolver {
    pub fn new(package: Package) -> Self {
        Self { package }
    }

    /// Resolve `specifier` imported from `from_module`.
    pub fn resolve(&self, specifier: &str, from_module: Option<&Path>) -> BsResult<ResolvedModule> {
        // `std/` is reserved for the standard library and cannot be shadowed.
        if let Some(std_name) = specifier.strip_prefix(STD_PREFIX) {
            return Ok(ResolvedModule::Std(format!("{STD_PREFIX}{std_name}")));
        }

        let base_dir = from_module
            .and_then(|m| m.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| self.package.source_dir());

        // Relative / absolute path specifiers.
        if specifier.starts_with("./") || specifier.starts_with("../") || specifier.starts_with('/')
        {
            let joined = if Path::new(specifier).is_absolute() {
                PathBuf::from(specifier)
            } else {
                base_dir.join(specifier)
            };
            return self
                .resolve_file(joined)
                .ok_or_else(|| module_not_found(specifier));
        }

        // Within current package source directory.
        let in_pkg = self.package.source_dir().join(specifier);
        if let Some(found) = self.resolve_file(in_pkg) {
            return Ok(found);
        }

        // Declared or vendored or cached dependency package (`pkg` or `pkg/subpath`).
        let mut parts = specifier.splitn(2, '/');
        let pkg_name = parts.next().unwrap_or("");
        let rest = parts.next().unwrap_or("");
        if let Some(dep_root) = self.resolve_dependency_root(pkg_name) {
            let dep = Package::load(&dep_root).unwrap_or_else(|_| Package {
                name: pkg_name.to_string(),
                root: dep_root.clone(),
                manifest: PackageManifest::default(),
            });
            let target = if rest.is_empty() {
                dep.entry_path()
            } else {
                dep.source_dir().join(rest)
            };
            if let Some(found) = self.resolve_file(target) {
                return Ok(found);
            }
            if !rest.is_empty() {
                if let Some(found) = self.resolve_file(dep.root.join(rest)) {
                    return Ok(found);
                }
            }
            if rest.is_empty() {
                if let Some(found) = self.resolve_file(dep.entry_path()) {
                    return Ok(found);
                }
            }
        }

        // Fallback relative to importer directory.
        if let Some(found) = self.resolve_file(base_dir.join(specifier)) {
            return Ok(found);
        }

        Err(module_not_found(specifier))
    }

    pub fn resolve_dependency_root(&self, name: &str) -> Option<PathBuf> {
        // 1. Declared dependencies (`path` or installed `.bs/deps/<name>`).
        for dep in self
            .package
            .manifest
            .dependencies
            .iter()
            .chain(self.package.manifest.dev_dependencies.iter())
        {
            if dep.name == name {
                if let Some(p) = &dep.path {
                    let candidate = self.package.root.join(p);
                    if candidate.is_dir() {
                        return Some(candidate);
                    }
                }
                let cached = self.package.root.join(".bs").join("deps").join(name);
                if cached.is_dir() {
                    return Some(cached);
                }
            }
        }
        // 2. Installed `.bs/deps/<name>` even for transitive imports from inside deps.
        let direct_cached = self.package.root.join(".bs").join("deps").join(name);
        if direct_cached.is_dir() {
            return Some(direct_cached);
        }
        // 3. Vendored `<root>/packages/<name>`.
        let vendored = self.package.root.join(PACKAGES_DIR).join(name);
        if vendored.is_dir() {
            return Some(vendored);
        }
        // 4. Workspace-level `packages/<name>` or workspace members.
        for member in self.package.workspace_member_roots() {
            if let Ok(mpkg) = Package::load(&member) {
                if mpkg.name == name {
                    return Some(member);
                }
            }
        }
        if let Some(parent) = self.package.root.parent() {
            let ws = parent.join(PACKAGES_DIR).join(name);
            if ws.is_dir() {
                return Some(ws);
            }
            // Also check parent `.bs/deps/<name>` (workspace cache)
            let ws_cached = parent.join(".bs").join("deps").join(name);
            if ws_cached.is_dir() {
                return Some(ws_cached);
            }
            // Check parent's declared workspace members
            let parent_pkg_toml = parent.join("bs.toml");
            if parent_pkg_toml.is_file() {
                if let Ok(ws_pkg) = Package::load(parent) {
                    for member in ws_pkg.workspace_member_roots() {
                        if let Ok(mpkg) = Package::load(&member) {
                            if mpkg.name == name {
                                return Some(member);
                            }
                        }
                    }
                }
            }
        }
        None
    }

    fn resolve_file(&self, candidate: PathBuf) -> Option<ResolvedModule> {
        if candidate.is_file() {
            return Some(ResolvedModule::File(canonicalize(&candidate)));
        }
        for ext in [SRC_EXT, TOKEN_EXT] {
            let with_ext = candidate.with_extension(ext);
            if with_ext.is_file() {
                return Some(ResolvedModule::File(canonicalize(&with_ext)));
            }
            let appended = PathBuf::from(format!("{}.{ext}", candidate.display()));
            if appended.is_file() {
                return Some(ResolvedModule::File(canonicalize(&appended)));
            }
        }
        if candidate.is_dir() {
            for ext in [SRC_EXT, TOKEN_EXT] {
                let modfile = candidate.join(format!("mod.{ext}"));
                if modfile.is_file() {
                    return Some(ResolvedModule::File(canonicalize(&modfile)));
                }
            }
            for ext in [SRC_EXT, TOKEN_EXT] {
                let beside = candidate.with_extension(ext);
                if beside.is_file() {
                    return Some(ResolvedModule::File(canonicalize(&beside)));
                }
            }
        }
        None
    }
}

fn canonicalize(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

fn module_not_found(specifier: &str) -> BsError {
    BsError::new(
        "N-201",
        format!("cannot resolve module '{specifier}': not found"),
    )
}

#[derive(Debug, Clone)]
pub struct ModuleInfo {
    pub id: String,
    pub is_std: bool,
    pub path: Option<PathBuf>,
    pub source: String,
    pub imports: Vec<ModuleEdge>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleEdge {
    pub specifier: String,
    pub target: String,
    pub kind: ImportEdgeKind,
    pub bindings: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportEdgeKind {
    Named,
    Default,
    Namespace,
}

#[derive(Debug, Clone, Default)]
pub struct ModuleGraph {
    pub modules: BTreeMap<String, ModuleInfo>,
    pub order: Vec<String>,
    pub root: Option<String>,
}

impl ModuleGraph {
    pub fn is_empty(&self) -> bool {
        self.modules.is_empty()
    }
}

pub fn parse_import_edges(src: &str) -> Vec<(String, Vec<String>, ImportEdgeKind)> {
    let Ok(prog) = Parser::parse_source(src) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for imp in &prog.imports {
        let (kind, bindings) = match &imp.kind {
            ImportKind::Named(items) => (
                ImportEdgeKind::Named,
                items
                    .iter()
                    .map(|i| i.alias.clone().unwrap_or_else(|| i.name.clone()))
                    .collect(),
            ),
            ImportKind::Default(name) => (ImportEdgeKind::Default, vec![name.clone()]),
            ImportKind::Namespace(name) => (ImportEdgeKind::Namespace, vec![name.clone()]),
        };
        out.push((imp.from.clone(), bindings, kind));
    }
    out
}

pub type ImportEdgeFn<'a> = &'a dyn Fn(&str) -> Vec<(String, Vec<String>, ImportEdgeKind)>;

pub fn build_module_graph(
    resolver: &ModuleResolver,
    root_module: &Path,
    parse_imports: ImportEdgeFn<'_>,
) -> BsResult<ModuleGraph> {
    let mut graph = ModuleGraph::default();
    let root_canon = canonicalize(root_module);
    let root_id = root_canon.display().to_string();
    graph.root = Some(root_id.clone());

    let mut visiting: Vec<String> = Vec::new();
    let mut visited: Vec<String> = Vec::new();
    let mut order: Vec<String> = Vec::new();

    fn visit(
        id: &str,
        resolver: &ModuleResolver,
        parse_imports: ImportEdgeFn<'_>,
        graph: &mut ModuleGraph,
        visiting: &mut Vec<String>,
        visited: &mut Vec<String>,
        order: &mut Vec<String>,
    ) -> BsResult<()> {
        if visited.iter().any(|v| v == id) {
            return Ok(());
        }
        if visiting.iter().any(|v| v == id) {
            return Err(BsError::new(
                "N-202",
                format!("circular module import detected for '{id}'"),
            ));
        }

        let path = PathBuf::from(id);
        let source = std::fs::read_to_string(&path)
            .map_err(|e| BsError::new("N-201", format!("cannot read '{}': {e}", path.display())))?;
        let specifiers = parse_imports(&source);

        visiting.push(id.to_string());

        let mut edges = Vec::new();
        for (specifier, bindings, kind) in specifiers {
            let resolved = resolver.resolve(&specifier, Some(&path))?;
            match resolved {
                ResolvedModule::Std(std_name) => {
                    edges.push(ModuleEdge {
                        specifier,
                        target: std_name.clone(),
                        kind,
                        bindings,
                    });
                    graph
                        .modules
                        .entry(std_name.clone())
                        .or_insert_with(|| ModuleInfo {
                            id: std_name,
                            is_std: true,
                            path: None,
                            source: String::new(),
                            imports: Vec::new(),
                        });
                }
                ResolvedModule::File(file_path) => {
                    let target_id = canonicalize(&file_path).display().to_string();
                    edges.push(ModuleEdge {
                        specifier,
                        target: target_id.clone(),
                        kind,
                        bindings,
                    });
                    visit(
                        &target_id,
                        resolver,
                        parse_imports,
                        graph,
                        visiting,
                        visited,
                        order,
                    )?;
                }
            }
        }

        visiting.pop();
        visited.push(id.to_string());

        graph.modules.insert(
            id.to_string(),
            ModuleInfo {
                id: id.to_string(),
                is_std: false,
                path: Some(path),
                source,
                imports: edges,
            },
        );
        order.push(id.to_string());
        Ok(())
    }

    visit(
        &root_id,
        resolver,
        parse_imports,
        &mut graph,
        &mut visiting,
        &mut visited,
        &mut order,
    )?;
    graph.order = order;
    Ok(graph)
}
