//! High-level Package & Library Manager operations (`bs new`, `init`, `add`,
//! `remove`, `install`, `update`, `lock`, `tree`, `vendor`, `publish`, `info`, `clean`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use bs_diagnostics::{BsError, BsResult};
use bs_syntax::ast::ItemKind;
use bs_syntax::parser::Parser;
use bs_util::hash::hash_package_dir;

use crate::lockfile::{LockedPackage, Lockfile};
use crate::manifest::{
    Package, PackageDependency, PackageKind, PackageManifest, MANIFEST_FILE, PACKAGES_DIR,
};
use crate::registry::{Registry, RegistryIndexEntry};
use crate::resolver::{build_module_graph, parse_import_edges, ModuleResolver};
use crate::semver::{SemVer, VersionReq};

#[derive(Debug, Clone)]
pub struct AddSpec {
    pub name: String,
    pub version: Option<String>,
    pub path: Option<PathBuf>,
    pub dev: bool,
}

#[derive(Debug, Clone)]
pub struct InstallReport {
    pub lockfile: Lockfile,
    pub installed: Vec<String>,
    pub verified: usize,
}

#[derive(Debug, Clone)]
pub struct PackageInfoReport {
    pub name: String,
    pub version: String,
    pub kind: PackageKind,
    pub entry: PathBuf,
    pub exports: Vec<String>,
    pub required_caps: Vec<String>,
    pub dependency_count: usize,
    pub content_checksum: String,
}

#[derive(Debug, Clone)]
struct ResolvedNode {
    name: String,
    version: String,
    source: String,
    checksum: String,
    root_on_disk: Option<PathBuf>,
    registry_entry: Option<RegistryIndexEntry>,
    dependencies: Vec<String>,
}

pub struct PackageManager;

impl PackageManager {
    /// Scaffold a new BetterScript project (`bs new <name> [--lib | --app]`).
    pub fn create_project(
        parent_or_dir: &Path,
        name: &str,
        kind: PackageKind,
    ) -> BsResult<Package> {
        let dir = if parent_or_dir.file_name().and_then(|s| s.to_str()) == Some(name) {
            parent_or_dir.to_path_buf()
        } else {
            parent_or_dir.join(name)
        };
        if dir.join(MANIFEST_FILE).exists() {
            return Err(BsError::new(
                "PKG-001",
                format!("package already exists at '{}'", dir.display()),
            ));
        }
        std::fs::create_dir_all(&dir).map_err(|e| {
            BsError::new("IO-001", format!("cannot create '{}': {e}", dir.display()))
        })?;
        Self::scaffold_in(&dir, name, kind)
    }

    /// Initialize a BetterScript project in an existing directory (`bs init`).
    pub fn init_project(dir: &Path, kind: PackageKind) -> BsResult<Package> {
        if dir.join(MANIFEST_FILE).exists() {
            return Err(BsError::new(
                "PKG-001",
                format!("{} already exists in '{}'", MANIFEST_FILE, dir.display()),
            ));
        }
        let name = dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("my_pkg")
            .to_string();
        Self::scaffold_in(dir, &name, kind)
    }

    fn scaffold_in(dir: &Path, name: &str, kind: PackageKind) -> BsResult<Package> {
        let src_dir = dir.join("src");
        let tests_dir = dir.join("tests");
        std::fs::create_dir_all(&src_dir)
            .map_err(|e| BsError::new("IO-001", format!("cannot create src/: {e}")))?;
        std::fs::create_dir_all(&tests_dir)
            .map_err(|e| BsError::new("IO-001", format!("cannot create tests/: {e}")))?;

        let entry = match kind {
            PackageKind::Lib => "lib.bs",
            PackageKind::Bin | PackageKind::App => "main.bs",
        };
        let manifest = PackageManifest {
            name: name.to_string(),
            version: "0.1.0".to_string(),
            kind,
            entry: entry.to_string(),
            source_dir: "src".to_string(),
            edition: "2026".to_string(),
            license: Some("Apache-2.0".to_string()),
            description: Some(format!("BetterScript {} package '{name}'", kind.as_str())),
            ..PackageManifest::default()
        };
        let pkg = Package {
            name: name.to_string(),
            root: dir.to_path_buf(),
            manifest,
        };
        pkg.save_manifest()?;

        let entry_file = src_dir.join(entry);
        if !entry_file.exists() {
            let content = match kind {
                PackageKind::Lib => format!(
                    "module {name}\n\nexport fn greet(who: str) -> str:\n    \"Hello, {{who}}!\"\n"
                ),
                PackageKind::Bin => format!(
                    "module {name}\n\nfn main() uses {{ Console }}:\n    println(\"Hello from {name}!\")\n"
                ),
                PackageKind::App => format!(
                    "module {name}\n\nexport component App:\n    logic:\n        state count: i64 = 0\n        fn inc():\n            count += 1\n    view:\n        main label=\"{name}\":\n            h1 \"{name}\"\n            button.primary \"Increment\" on:click=inc\n"
                ),
            };
            std::fs::write(&entry_file, content)
                .map_err(|e| BsError::new("IO-001", format!("cannot write entry file: {e}")))?;
        }

        let test_file = tests_dir.join("basic.bs");
        if !test_file.exists() {
            let test_content = match kind {
                PackageKind::Lib => "import { greet } from \"../src/lib\"\n\ntest \"greet works\":\n    expect_eq(greet(\"world\"), \"Hello, world!\")\n".to_string(),
                _ => "test \"smoke\":\n    expect_eq(1 + 1, 2)\n".to_string(),
            };
            std::fs::write(&test_file, test_content)
                .map_err(|e| BsError::new("IO-001", format!("cannot write test file: {e}")))?;
        }

        let gitignore = dir.join(".gitignore");
        if !gitignore.exists() {
            let _ = std::fs::write(&gitignore, ".bs/\nbuild/\n");
        }
        Ok(pkg)
    }

    /// Add or update a dependency in `bs.toml` and update `bs.lock`.
    pub fn add_dependency(root: &Path, spec: AddSpec) -> BsResult<Lockfile> {
        Self::add_dependency_with_registry(root, spec, &Registry::default_local(Some(root)))
    }

    pub fn add_dependency_with_registry(
        root: &Path,
        spec: AddSpec,
        registry: &Registry,
    ) -> BsResult<Lockfile> {
        let mut pkg = Package::load_strict(root)?;
        let dep_entry = if let Some(path) = spec.path {
            let abs = if path.is_absolute() {
                path.clone()
            } else {
                pkg.root.join(&path)
            };
            if !abs.is_dir() {
                return Err(BsError::new(
                    "N-201",
                    format!("dependency path '{}' does not exist", abs.display()),
                ));
            }
            PackageDependency {
                name: spec.name.clone(),
                path: Some(path),
                version: spec.version,
                registry: None,
                optional: false,
            }
        } else {
            let req_str = spec.version.clone().unwrap_or_else(|| "*".to_string());
            let req = VersionReq::parse(&req_str)?;
            // If not in local vendored/workspace dirs, verify registry has a match or store requested version.
            let mut resolved_ver = spec.version;
            if let Some(found) = registry.find_best_match(&spec.name, &req)? {
                if resolved_ver.is_none() {
                    resolved_ver = Some(format!("^{}", found.version));
                }
            } else if !pkg.root.join(PACKAGES_DIR).join(&spec.name).is_dir() {
                return Err(BsError::new(
                    "PKG-003",
                    format!(
                        "package '{}' matching '{}' not found in local registry '{}' or packages/",
                        spec.name,
                        req_str,
                        registry.root.display()
                    ),
                ));
            }
            PackageDependency {
                name: spec.name.clone(),
                path: None,
                version: resolved_ver,
                registry: Some("local".to_string()),
                optional: false,
            }
        };

        let target_list = if spec.dev {
            &mut pkg.manifest.dev_dependencies
        } else {
            &mut pkg.manifest.dependencies
        };
        target_list.retain(|d| d.name != spec.name);
        target_list.push(dep_entry);
        pkg.save_manifest()?;

        let report = Self::install_with_registry(root, false, registry)?;
        Ok(report.lockfile)
    }

    /// Remove a dependency from `bs.toml` and regenerate `bs.lock`.
    pub fn remove_dependency(root: &Path, name: &str) -> BsResult<Lockfile> {
        let mut pkg = Package::load_strict(root)?;
        let before = pkg.manifest.dependencies.len() + pkg.manifest.dev_dependencies.len();
        pkg.manifest.dependencies.retain(|d| d.name != name);
        pkg.manifest.dev_dependencies.retain(|d| d.name != name);
        let after = pkg.manifest.dependencies.len() + pkg.manifest.dev_dependencies.len();
        if before == after {
            return Err(BsError::new(
                "PKG-001",
                format!("dependency '{name}' is not declared in {}", MANIFEST_FILE),
            ));
        }
        let cached = pkg.root.join(".bs").join("deps").join(name);
        if cached.exists() {
            let _ = std::fs::remove_dir_all(&cached);
        }
        pkg.save_manifest()?;
        Self::generate_lockfile(root)
    }

    /// Resolve and install dependencies for `root`.
    pub fn install(root: &Path, locked: bool) -> BsResult<InstallReport> {
        Self::install_with_registry(root, locked, &Registry::default_local(Some(root)))
    }

    pub fn install_with_registry(
        root: &Path,
        locked: bool,
        registry: &Registry,
    ) -> BsResult<InstallReport> {
        let pkg = Package::load_strict(root)?;
        let existing_lock = Lockfile::load(root)?;

        if locked && existing_lock.is_none() {
            return Err(BsError::new(
                "PKG-002",
                format!(
                    "--locked requires an existing {} in '{}'",
                    crate::LOCK_FILE,
                    root.display()
                ),
            ));
        }

        let resolved = resolve_graph(
            &pkg,
            registry,
            if locked { existing_lock.as_ref() } else { None },
        )?;

        let deps_dir = pkg.root.join(".bs").join("deps");
        std::fs::create_dir_all(&deps_dir)
            .map_err(|e| BsError::new("IO-001", format!("cannot create .bs/deps: {e}")))?;

        let mut installed = Vec::new();
        let mut locked_pkgs = Vec::new();
        let mut roots_for_verify = BTreeMap::new();

        for node in resolved.values() {
            if let Some(entry) = &node.registry_entry {
                let dst = deps_dir.join(&node.name);
                registry.materialize_into(entry, &dst)?;
                installed.push(format!("{}@{}", node.name, node.version));
                roots_for_verify.insert(node.name.clone(), dst);
            } else if let Some(dir) = &node.root_on_disk {
                roots_for_verify.insert(node.name.clone(), dir.clone());
            }
            locked_pkgs.push(LockedPackage {
                name: node.name.clone(),
                version: node.version.clone(),
                source: node.source.clone(),
                checksum: node.checksum.clone(),
                dependencies: node.dependencies.clone(),
            });
        }

        let new_lock = Lockfile {
            version: 1,
            packages: locked_pkgs,
        };

        if locked {
            let old = existing_lock.expect("checked above");
            old.verify_roots(&roots_for_verify)?;
            if old.to_toml() != new_lock.to_toml() {
                return Err(BsError::new(
                    "PKG-002",
                    "bs.lock is out of date with bs.toml under --locked",
                ));
            }
        } else {
            new_lock.save(root)?;
        }

        Ok(InstallReport {
            lockfile: new_lock,
            installed,
            verified: roots_for_verify.len(),
        })
    }

    pub fn update(root: &Path, target: Option<&str>) -> BsResult<Lockfile> {
        Self::update_with_registry(root, target, &Registry::default_local(Some(root)))
    }

    pub fn update_with_registry(
        root: &Path,
        target: Option<&str>,
        registry: &Registry,
    ) -> BsResult<Lockfile> {
        let pkg = Package::load_strict(root)?;
        if let Some(t) = target {
            let exists = pkg
                .manifest
                .dependencies
                .iter()
                .chain(pkg.manifest.dev_dependencies.iter())
                .any(|d| d.name == t);
            if !exists {
                return Err(BsError::new(
                    "PKG-001",
                    format!("package '{t}' is not a declared dependency"),
                ));
            }
        }
        let report = Self::install_with_registry(root, false, registry)?;
        Ok(report.lockfile)
    }

    pub fn generate_lockfile(root: &Path) -> BsResult<Lockfile> {
        Self::generate_lockfile_with_registry(root, &Registry::default_local(Some(root)))
    }

    pub fn generate_lockfile_with_registry(root: &Path, registry: &Registry) -> BsResult<Lockfile> {
        let pkg = Package::load_strict(root)?;
        let resolved = resolve_graph(&pkg, registry, None)?;
        let packages = resolved
            .into_values()
            .map(|n| LockedPackage {
                name: n.name,
                version: n.version,
                source: n.source,
                checksum: n.checksum,
                dependencies: n.dependencies,
            })
            .collect();
        let lock = Lockfile {
            version: 1,
            packages,
        };
        lock.save(root)?;
        Ok(lock)
    }

    /// Vendor all resolved dependencies into `<root>/packages/<name>` (or `out_dir`).
    pub fn vendor(root: &Path, out_dir: Option<&Path>) -> BsResult<Vec<PathBuf>> {
        Self::vendor_with_registry(root, out_dir, &Registry::default_local(Some(root)))
    }

    pub fn vendor_with_registry(
        root: &Path,
        out_dir: Option<&Path>,
        registry: &Registry,
    ) -> BsResult<Vec<PathBuf>> {
        let pkg = Package::load_strict(root)?;
        let vendor_base = out_dir
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| pkg.root.join(PACKAGES_DIR));
        std::fs::create_dir_all(&vendor_base)
            .map_err(|e| BsError::new("IO-001", format!("cannot create vendor dir: {e}")))?;

        let resolved = resolve_graph(&pkg, registry, None)?;
        let mut vendored = Vec::new();
        for node in resolved.values() {
            if node.name == pkg.name {
                continue;
            }
            let dst = vendor_base.join(&node.name);
            if let Some(entry) = &node.registry_entry {
                registry.materialize_into(entry, &dst)?;
                vendored.push(dst);
            } else if let Some(src_dir) = &node.root_on_disk {
                let src_canon = std::fs::canonicalize(src_dir).unwrap_or_else(|_| src_dir.clone());
                let dst_canon = std::fs::canonicalize(&dst).unwrap_or_else(|_| dst.clone());
                if src_canon != dst_canon {
                    copy_package_dir(src_dir, &dst)?;
                    vendored.push(dst);
                }
            }
        }
        Ok(vendored)
    }

    pub fn publish(root: &Path, registry: Option<&Path>) -> BsResult<RegistryIndexEntry> {
        let reg = match registry {
            Some(p) => Registry::at(p),
            None => Registry::default_local(Some(root)),
        };
        reg.publish_package(root)
    }

    pub fn dependency_tree(root: &Path) -> BsResult<String> {
        Self::dependency_tree_with_registry(root, &Registry::default_local(Some(root)))
    }

    pub fn dependency_tree_with_registry(root: &Path, registry: &Registry) -> BsResult<String> {
        let pkg = Package::load(root)?;
        let resolved = resolve_graph(&pkg, registry, None)?;
        let mut out = format!(
            "{} v{} ({})\n",
            pkg.name,
            pkg.manifest.version,
            pkg.root.display()
        );

        fn render_children(
            name: &str,
            prefix: &str,
            resolved: &BTreeMap<String, ResolvedNode>,
            seen: &mut BTreeSet<String>,
            out: &mut String,
        ) {
            let Some(node) = resolved.get(name) else {
                return;
            };
            let len = node.dependencies.len();
            for (i, dep) in node.dependencies.iter().enumerate() {
                let is_last = i + 1 == len;
                let branch = if is_last { "└── " } else { "├── " };
                let child_prefix = if is_last { "    " } else { "│   " };
                if let Some(dn) = resolved.get(dep) {
                    let dedup = if seen.contains(dep) { " (*)" } else { "" };
                    out.push_str(&format!(
                        "{prefix}{branch}{} v{} ({}){dedup}\n",
                        dn.name, dn.version, dn.source
                    ));
                    if seen.insert(dep.clone()) {
                        render_children(
                            dep,
                            &format!("{prefix}{child_prefix}"),
                            resolved,
                            seen,
                            out,
                        );
                    }
                }
            }
        }

        let mut seen = BTreeSet::new();
        seen.insert(pkg.name.clone());
        render_children(&pkg.name, "", &resolved, &mut seen, &mut out);

        // Also show local module graph from entry point if it exists.
        let entry = pkg.entry_path();
        if entry.is_file() {
            let resolver = ModuleResolver::new(pkg.clone());
            if let Ok(graph) = build_module_graph(&resolver, &entry, &parse_import_edges) {
                if !graph.modules.is_empty() {
                    out.push_str("\nModule Graph:\n");
                    for id in &graph.order {
                        if let Some(info) = graph.modules.get(id) {
                            let disp = info
                                .path
                                .as_ref()
                                .and_then(|p| p.strip_prefix(&pkg.root).ok())
                                .map(|p| p.display().to_string())
                                .unwrap_or_else(|| info.id.clone());
                            out.push_str(&format!("  • {disp}\n"));
                            for edge in &info.imports {
                                out.push_str(&format!(
                                    "      -> {} ({})\n",
                                    edge.specifier, edge.target
                                ));
                            }
                        }
                    }
                }
            }
        }
        Ok(out)
    }

    pub fn package_info(root: &Path) -> BsResult<PackageInfoReport> {
        let pkg = Package::load(root)?;
        let entry = pkg.entry_path();
        let mut exports = Vec::new();
        if entry.is_file() {
            if let Ok(src) = std::fs::read_to_string(&entry) {
                if let Ok(prog) = Parser::parse_source(&src) {
                    for it in &prog.items {
                        if it.exported {
                            match &it.kind {
                                ItemKind::Fn(f) => exports.push(format!("fn {}", f.name)),
                                ItemKind::Struct { name, .. } => {
                                    exports.push(format!("struct {name}"))
                                }
                                ItemKind::Enum { name, .. } => exports.push(format!("enum {name}")),
                                ItemKind::Trait { name, .. } => {
                                    exports.push(format!("trait {name}"))
                                }
                                ItemKind::Component(c) => {
                                    exports.push(format!("component {c_name}", c_name = c.name))
                                }
                                ItemKind::Const { name, .. } => {
                                    exports.push(format!("const {name}"))
                                }
                                ItemKind::TypeAlias { name, .. } => {
                                    exports.push(format!("type {name}"))
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
        let checksum = hash_package_dir(&pkg.root).unwrap_or_else(|_| "sha256:unknown".into());
        Ok(PackageInfoReport {
            name: pkg.name,
            version: pkg.manifest.version,
            kind: pkg.manifest.kind,
            entry,
            exports,
            required_caps: pkg.manifest.capabilities.required,
            dependency_count: pkg.manifest.dependencies.len(),
            content_checksum: checksum,
        })
    }

    pub fn clean(root: &Path) -> BsResult<Vec<PathBuf>> {
        let mut removed = Vec::new();
        for sub in [".bs/deps", "build"] {
            let p = root.join(sub);
            if p.exists() {
                std::fs::remove_dir_all(&p).map_err(|e| {
                    BsError::new("IO-001", format!("cannot remove '{}': {e}", p.display()))
                })?;
                removed.push(p);
            }
        }
        Ok(removed)
    }
}

fn resolve_graph(
    root_pkg: &Package,
    registry: &Registry,
    pinned: Option<&Lockfile>,
) -> BsResult<BTreeMap<String, ResolvedNode>> {
    let mut resolved: BTreeMap<String, ResolvedNode> = BTreeMap::new();
    let mut visiting = Vec::new();
    visit_pkg(
        root_pkg,
        None,
        registry,
        pinned,
        &mut visiting,
        &mut resolved,
    )?;
    Ok(resolved)
}

fn visit_pkg(
    pkg: &Package,
    source_hint: Option<String>,
    registry: &Registry,
    pinned: Option<&Lockfile>,
    visiting: &mut Vec<String>,
    resolved: &mut BTreeMap<String, ResolvedNode>,
) -> BsResult<()> {
    if visiting.contains(&pkg.name) {
        return Err(BsError::new(
            "N-202",
            format!("circular package dependency involving '{}'", pkg.name),
        ));
    }
    if resolved.contains_key(&pkg.name) {
        return Ok(());
    }
    visiting.push(pkg.name.clone());

    let mut dep_names = Vec::new();

    for dep in &pkg.manifest.dependencies {
        dep_names.push(dep.name.clone());
        let req = match &dep.version {
            Some(v) => VersionReq::parse(v)?,
            None => VersionReq::any(),
        };

        // Prefer explicit local path / workspace / vendored (`packages/`) directory first;
        // `.bs/deps/` is only the registry download cache, not a vendored source.
        let explicit_local = if let Some(rel) = &dep.path {
            let cand = pkg.root.join(rel);
            cand.is_dir()
                .then(|| (cand, format!("path+{}", rel.display())))
        } else {
            let vend = pkg.root.join(PACKAGES_DIR).join(&dep.name);
            let ws_sib = pkg
                .root
                .parent()
                .map(|p| p.join(PACKAGES_DIR).join(&dep.name))
                .filter(|p| p.is_dir());
            if vend.is_dir() {
                Some((vend, format!("vendored+packages/{}", dep.name)))
            } else if let Some(sib) = ws_sib {
                Some((sib, format!("vendored+../packages/{}", dep.name)))
            } else {
                let mut ws_found = None;
                for member in pkg.workspace_member_roots() {
                    if let Ok(mpkg) = Package::load(&member) {
                        if mpkg.name == dep.name {
                            ws_found = Some((member, format!("workspace+{}", dep.name)));
                            break;
                        }
                    }
                }
                ws_found
            }
        };

        if let Some((dep_root, src_label)) = explicit_local {
            let sub = Package::load(&dep_root)?;
            let sv = SemVer::parse(&sub.manifest.version)?;
            if !req.matches(&sv) {
                return Err(BsError::new(
                    "PKG-001",
                    format!(
                        "version conflict for '{}': required {}, found {} at '{}'",
                        dep.name,
                        req,
                        sv,
                        dep_root.display()
                    ),
                ));
            }
            visit_pkg(&sub, Some(src_label), registry, pinned, visiting, resolved)?;
            continue;
        }

        // Fall back to pinned version or local registry.
        let entry = if let Some(lock) = pinned.and_then(|l| l.get(&dep.name)) {
            let versions = registry.find_versions(&dep.name)?;
            versions
                .into_iter()
                .find(|e| e.version == lock.version)
                .ok_or_else(|| {
                    BsError::new(
                        "PKG-003",
                        format!(
                            "locked package {}@{} not found in registry",
                            dep.name, lock.version
                        ),
                    )
                })?
        } else {
            registry
                .find_best_match(&dep.name, &req)?
                .ok_or_else(|| {
                    BsError::new(
                        "PKG-003",
                        format!(
                            "cannot resolve dependency '{}' ({}) from path, packages/, or registry '{}'",
                            dep.name,
                            req,
                            registry.root.display()
                        ),
                    )
                })?
        };

        if let Some(existing) = resolved.get(&dep.name) {
            let ev = SemVer::parse(&existing.version)?;
            if !req.matches(&ev) {
                return Err(BsError::new(
                    "PKG-001",
                    format!(
                        "incompatible versions for '{}': already resolved {} which does not satisfy {}",
                        dep.name, existing.version, req
                    ),
                ));
            }
            continue;
        }

        let mut sub_deps = Vec::new();
        for (sub_name, sub_req) in &entry.dependencies {
            sub_deps.push(sub_name.clone());
            let sr = VersionReq::parse(sub_req)?;
            if !resolved.contains_key(sub_name) {
                let sub_entry = registry.find_best_match(sub_name, &sr)?.ok_or_else(|| {
                    BsError::new(
                        "PKG-003",
                        format!("transitive dependency '{sub_name}' ({sr}) not found in registry"),
                    )
                })?;
                let sub_pkg = Package {
                    name: sub_entry.name.clone(),
                    root: pkg.root.join(".bs").join("deps").join(&sub_entry.name),
                    manifest: PackageManifest {
                        name: sub_entry.name.clone(),
                        version: sub_entry.version.clone(),
                        entry: sub_entry.entry.clone(),
                        source_dir: sub_entry.source_dir.clone(),
                        dependencies: sub_entry
                            .dependencies
                            .iter()
                            .map(|(k, v)| PackageDependency {
                                name: k.clone(),
                                path: None,
                                version: Some(v.clone()),
                                registry: Some("local".into()),
                                optional: false,
                            })
                            .collect(),
                        ..PackageManifest::default()
                    },
                };
                let _ = sub_pkg;
                resolved.insert(
                    sub_entry.name.clone(),
                    ResolvedNode {
                        name: sub_entry.name.clone(),
                        version: sub_entry.version.clone(),
                        source: "registry+local".to_string(),
                        checksum: sub_entry.checksum.clone(),
                        root_on_disk: None,
                        registry_entry: Some(sub_entry),
                        dependencies: Vec::new(),
                    },
                );
            }
        }

        resolved.insert(
            entry.name.clone(),
            ResolvedNode {
                name: entry.name.clone(),
                version: entry.version.clone(),
                source: "registry+local".to_string(),
                checksum: entry.checksum.clone(),
                root_on_disk: None,
                registry_entry: Some(entry),
                dependencies: sub_deps,
            },
        );
    }

    let checksum = hash_package_dir(&pkg.root).unwrap_or_else(|_| "sha256:empty".to_string());
    resolved.insert(
        pkg.name.clone(),
        ResolvedNode {
            name: pkg.name.clone(),
            version: pkg.manifest.version.clone(),
            source: source_hint.unwrap_or_else(|| "path+.".to_string()),
            checksum,
            root_on_disk: Some(pkg.root.clone()),
            registry_entry: None,
            dependencies: dep_names,
        },
    );

    visiting.pop();
    Ok(())
}

fn copy_package_dir(src: &Path, dst: &Path) -> BsResult<()> {
    if dst.exists() {
        let _ = std::fs::remove_dir_all(dst);
    }
    std::fs::create_dir_all(dst)
        .map_err(|e| BsError::new("IO-001", format!("cannot create '{}': {e}", dst.display())))?;
    let files = bs_util::hash::collect_package_files(src).map_err(|e| {
        BsError::new(
            "IO-001",
            format!("cannot enumerate '{}': {e}", src.display()),
        )
    })?;
    for (rel, src_file) in files {
        let dst_file = dst.join(&rel);
        if let Some(parent) = dst_file.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                BsError::new(
                    "IO-001",
                    format!("cannot create '{}': {e}", parent.display()),
                )
            })?;
        }
        std::fs::copy(&src_file, &dst_file).map_err(|e| {
            BsError::new(
                "IO-001",
                format!("cannot copy '{}': {e}", src_file.display()),
            )
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publish_add_install_lock_vendor_roundtrip() {
        let base = std::env::temp_dir().join(format!("bs_pkg_mgr_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let reg_dir = base.join("reg");
        let lib_dir = base.join("greeter");
        let app_dir = base.join("myapp");

        PackageManager::create_project(&lib_dir, "greeter", PackageKind::Lib).unwrap();
        let reg = Registry::at(&reg_dir);
        let pub_entry = reg.publish_package(&lib_dir).unwrap();
        assert_eq!(pub_entry.name, "greeter");
        assert_eq!(pub_entry.version, "0.1.0");

        PackageManager::create_project(&app_dir, "myapp", PackageKind::Bin).unwrap();
        let lock = PackageManager::add_dependency_with_registry(
            &app_dir,
            AddSpec {
                name: "greeter".into(),
                version: Some("^0.1.0".into()),
                path: None,
                dev: false,
            },
            &reg,
        )
        .unwrap();
        assert!(lock.get("greeter").is_some());
        assert!(app_dir.join(".bs/deps/greeter/bs.toml").is_file());

        let rep = PackageManager::install_with_registry(&app_dir, true, &reg).unwrap();
        assert!(rep.verified >= 2);

        let vend = PackageManager::vendor_with_registry(&app_dir, None, &reg).unwrap();
        assert_eq!(vend.len(), 1);
        assert!(app_dir.join("packages/greeter/src/lib.bs").is_file());

        let tree = PackageManager::dependency_tree_with_registry(&app_dir, &reg).unwrap();
        assert!(tree.contains("greeter v0.1.0"));

        let _ = std::fs::remove_dir_all(&base);
    }
}
