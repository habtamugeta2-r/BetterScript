//! `bs.toml` package manifest parsing, serialization, and workspace discovery.

use std::path::{Path, PathBuf};

use bs_diagnostics::{BsError, BsResult};

use crate::semver::{SemVer, VersionReq};

pub const STD_PREFIX: &str = "std/";
pub const SRC_EXT: &str = "bs";
pub const TOKEN_EXT: &str = "bst";
pub const MANIFEST_FILE: &str = "bs.toml";
pub const DEFAULT_SRC_DIR: &str = "src";
pub const PACKAGES_DIR: &str = "packages";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageKind {
    Bin,
    Lib,
    App,
}

impl PackageKind {
    pub fn as_str(self) -> &'static str {
        match self {
            PackageKind::Bin => "bin",
            PackageKind::Lib => "lib",
            PackageKind::App => "app",
        }
    }

    pub fn parse_kind(s: &str) -> Option<Self> {
        match s.trim() {
            "bin" => Some(PackageKind::Bin),
            "lib" => Some(PackageKind::Lib),
            "app" => Some(PackageKind::App),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageDependency {
    pub name: String,
    pub path: Option<PathBuf>,
    pub version: Option<String>,
    pub registry: Option<String>,
    pub optional: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorkspaceConfig {
    pub members: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CapabilitiesConfig {
    pub required: Vec<String>,
    pub optional: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageManifest {
    pub name: String,
    pub version: String,
    pub kind: PackageKind,
    pub entry: String,
    pub source_dir: String,
    pub edition: String,
    pub dependencies: Vec<PackageDependency>,
    pub dev_dependencies: Vec<PackageDependency>,
    pub license: Option<String>,
    pub description: Option<String>,
    pub authors: Vec<String>,
    pub repository: Option<String>,
    pub workspace: WorkspaceConfig,
    pub capabilities: CapabilitiesConfig,
}

impl Default for PackageManifest {
    fn default() -> Self {
        Self {
            name: "unnamed".to_string(),
            version: "0.1.0".to_string(),
            kind: PackageKind::Bin,
            entry: "main.bs".to_string(),
            source_dir: DEFAULT_SRC_DIR.to_string(),
            edition: "2026".to_string(),
            dependencies: Vec::new(),
            dev_dependencies: Vec::new(),
            license: None,
            description: None,
            authors: Vec::new(),
            repository: None,
            workspace: WorkspaceConfig::default(),
            capabilities: CapabilitiesConfig::default(),
        }
    }
}

impl PackageManifest {
    /// Render the manifest deterministically as `bs.toml`.
    pub fn to_toml(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("name = {:?}\n", self.name));
        out.push_str(&format!("version = {:?}\n", self.version));
        out.push_str(&format!("kind = {:?}\n", self.kind.as_str()));
        out.push_str(&format!("entry = {:?}\n", self.entry));
        out.push_str(&format!("source_dir = {:?}\n", self.source_dir));
        out.push_str(&format!("edition = {:?}\n", self.edition));
        if let Some(lic) = &self.license {
            out.push_str(&format!("license = {:?}\n", lic));
        }
        if let Some(desc) = &self.description {
            out.push_str(&format!("description = {:?}\n", desc));
        }
        if let Some(repo) = &self.repository {
            out.push_str(&format!("repository = {:?}\n", repo));
        }
        if !self.authors.is_empty() {
            let quoted: Vec<String> = self.authors.iter().map(|a| format!("{a:?}")).collect();
            out.push_str(&format!("authors = [{}]\n", quoted.join(", ")));
        }

        if !self.capabilities.required.is_empty() || !self.capabilities.optional.is_empty() {
            out.push_str("\n[capabilities]\n");
            if !self.capabilities.required.is_empty() {
                let q: Vec<String> = self
                    .capabilities
                    .required
                    .iter()
                    .map(|c| format!("{c:?}"))
                    .collect();
                out.push_str(&format!("required = [{}]\n", q.join(", ")));
            }
            if !self.capabilities.optional.is_empty() {
                let q: Vec<String> = self
                    .capabilities
                    .optional
                    .iter()
                    .map(|c| format!("{c:?}"))
                    .collect();
                out.push_str(&format!("optional = [{}]\n", q.join(", ")));
            }
        }

        if !self.workspace.members.is_empty() {
            out.push_str("\n[workspace]\n");
            let q: Vec<String> = self
                .workspace
                .members
                .iter()
                .map(|m| format!("{m:?}"))
                .collect();
            out.push_str(&format!("members = [{}]\n", q.join(", ")));
        }

        if !self.dependencies.is_empty() {
            out.push_str("\n[dependencies]\n");
            for dep in &self.dependencies {
                out.push_str(&format_dep_line(dep));
            }
        }
        if !self.dev_dependencies.is_empty() {
            out.push_str("\n[dev-dependencies]\n");
            for dep in &self.dev_dependencies {
                out.push_str(&format_dep_line(dep));
            }
        }
        out
    }
}

fn format_dep_line(dep: &PackageDependency) -> String {
    let mut fields = Vec::new();
    if let Some(v) = &dep.version {
        if dep.path.is_none() && dep.registry.is_none() && !dep.optional {
            return format!("{} = {:?}\n", dep.name, v);
        }
        fields.push(format!("version = {:?}", v));
    }
    if let Some(p) = &dep.path {
        fields.push(format!("path = {:?}", p.to_string_lossy()));
    }
    if let Some(r) = &dep.registry {
        fields.push(format!("registry = {:?}", r));
    }
    if dep.optional {
        fields.push("optional = true".to_string());
    }
    format!("{} = {{ {} }}\n", dep.name, fields.join(", "))
}

#[derive(Debug, Clone)]
pub struct Package {
    pub name: String,
    pub root: PathBuf,
    pub manifest: PackageManifest,
}

impl Package {
    /// Load a package from `root`. Reads `bs.toml` if present, otherwise synthesizes a default manifest.
    pub fn load(root: impl AsRef<Path>) -> BsResult<Self> {
        let root = root.as_ref().to_path_buf();
        let fallback = root
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("unnamed");
        let manifest_path = root.join(MANIFEST_FILE);
        let mut manifest = if manifest_path.is_file() {
            let text = std::fs::read_to_string(&manifest_path).map_err(|e| {
                BsError::new(
                    "N-201",
                    format!("cannot read manifest '{}': {e}", manifest_path.display()),
                )
            })?;
            parse_manifest(&text, fallback)
        } else {
            PackageManifest {
                name: fallback.to_string(),
                ..PackageManifest::default()
            }
        };
        if manifest.name.is_empty() {
            manifest.name = fallback.to_string();
        }
        let name = manifest.name.clone();
        Ok(Self {
            name,
            root,
            manifest,
        })
    }

    pub fn load_strict(root: impl AsRef<Path>) -> BsResult<Self> {
        let root = root.as_ref().to_path_buf();
        let manifest_path = root.join(MANIFEST_FILE);
        if !manifest_path.is_file() {
            return Err(BsError::new(
                "PKG-001",
                format!("no {} found in '{}'", MANIFEST_FILE, root.display()),
            ));
        }
        let text = std::fs::read_to_string(&manifest_path).map_err(|e| {
            BsError::new(
                "N-201",
                format!("cannot read manifest '{}': {e}", manifest_path.display()),
            )
        })?;
        let fallback = root
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("unnamed");
        let manifest = parse_manifest_strict(&text, fallback)?;
        let name = manifest.name.clone();
        Ok(Self {
            name,
            root,
            manifest,
        })
    }

    pub fn save_manifest(&self) -> BsResult<()> {
        let p = self.root.join(MANIFEST_FILE);
        std::fs::write(&p, self.manifest.to_toml())
            .map_err(|e| BsError::new("IO-001", format!("cannot write '{}': {e}", p.display())))
    }

    /// Walk up from `start` looking for `bs.toml`. Falls back to `start`.
    pub fn find_root(start: impl AsRef<Path>) -> PathBuf {
        let mut cur = start.as_ref().to_path_buf();
        if cur.is_file() {
            cur.pop();
        }
        loop {
            if cur.join(MANIFEST_FILE).is_file() {
                return cur;
            }
            if !cur.pop() {
                break;
            }
        }
        start.as_ref().to_path_buf()
    }

    pub fn source_dir(&self) -> PathBuf {
        if self.manifest.source_dir.is_empty() || self.manifest.source_dir == "." {
            self.root.clone()
        } else {
            self.root.join(&self.manifest.source_dir)
        }
    }

    pub fn entry_path(&self) -> PathBuf {
        let src = self.source_dir();
        let entry = &self.manifest.entry;
        if Path::new(entry).is_absolute() {
            return PathBuf::from(entry);
        }
        let with_src = src.join(entry);
        if with_src.exists() {
            return with_src;
        }
        let at_root = self.root.join(entry);
        if at_root.exists() {
            return at_root;
        }
        // Library fallback
        if self.manifest.kind == PackageKind::Lib {
            let lib_src = src.join("lib.bs");
            if lib_src.exists() {
                return lib_src;
            }
            let lib_root = self.root.join("lib.bs");
            if lib_root.exists() {
                return lib_root;
            }
        }
        with_src
    }

    /// Expand `[workspace] members` paths into resolved directories.
    pub fn workspace_member_roots(&self) -> Vec<PathBuf> {
        let mut out = Vec::new();
        for pat in &self.manifest.workspace.members {
            if let Some(prefix) = pat.strip_suffix("/*") {
                let dir = self.root.join(prefix);
                if let Ok(entries) = std::fs::read_dir(dir) {
                    let mut paths: Vec<_> = entries
                        .flatten()
                        .map(|e| e.path())
                        .filter(|p| p.join(MANIFEST_FILE).is_file())
                        .collect();
                    paths.sort();
                    out.extend(paths);
                }
            } else {
                let dir = self.root.join(pat);
                if dir.join(MANIFEST_FILE).is_file() {
                    out.push(dir);
                }
            }
        }
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    Root,
    Package,
    Dependencies,
    DevDependencies,
    Workspace,
    Capabilities,
    Other,
}

/// Parse a `bs.toml` manifest with lenient fallback behavior.
pub fn parse_manifest(text: &str, fallback_name: &str) -> PackageManifest {
    let mut m = PackageManifest {
        name: fallback_name.to_string(),
        ..PackageManifest::default()
    };
    let mut section = Section::Root;
    let mut explicit_entry = false;

    for raw_line in text.lines() {
        let line = strip_toml_comment(raw_line).trim().to_string();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = match line.as_str() {
                "[package]" => Section::Package,
                "[dependencies]" => Section::Dependencies,
                "[dev-dependencies]" => Section::DevDependencies,
                "[workspace]" => Section::Workspace,
                "[capabilities]" => Section::Capabilities,
                _ => Section::Other,
            };
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();

        match section {
            Section::Dependencies => {
                m.dependencies.push(parse_dep_entry(key, value));
            }
            Section::DevDependencies => {
                m.dev_dependencies.push(parse_dep_entry(key, value));
            }
            Section::Workspace => {
                if key == "members" {
                    m.workspace.members = parse_toml_string_array(value);
                }
            }
            Section::Capabilities => match key {
                "required" => m.capabilities.required = parse_toml_string_array(value),
                "optional" => m.capabilities.optional = parse_toml_string_array(value),
                _ => {}
            },
            Section::Root | Section::Package => {
                let val = unquote(value);
                match key {
                    "name" => m.name = val,
                    "version" => m.version = val,
                    "kind" => {
                        if let Some(k) = PackageKind::parse_kind(&val) {
                            m.kind = k;
                            if k == PackageKind::Lib && !explicit_entry {
                                m.entry = "lib.bs".to_string();
                            }
                        }
                    }
                    "entry" => {
                        m.entry = val;
                        explicit_entry = true;
                    }
                    "source_dir" | "src_dir" => m.source_dir = val,
                    "edition" => m.edition = val,
                    "license" => m.license = Some(val),
                    "description" => m.description = Some(val),
                    "repository" => m.repository = Some(val),
                    "authors" => m.authors = parse_toml_string_array(value),
                    _ => {}
                }
            }
            Section::Other => {}
        }
    }
    m
}

/// Strictly parse and validate a `bs.toml` manifest (validating SemVer & dependency requirements).
pub fn parse_manifest_strict(text: &str, fallback_name: &str) -> BsResult<PackageManifest> {
    let m = parse_manifest(text, fallback_name);
    if m.name.trim().is_empty() {
        return Err(BsError::new(
            "PKG-001",
            "package name in bs.toml cannot be empty",
        ));
    }
    SemVer::parse(&m.version)?;
    for dep in m.dependencies.iter().chain(m.dev_dependencies.iter()) {
        if let Some(v) = &dep.version {
            VersionReq::parse(v)?;
        }
    }
    Ok(m)
}

fn parse_dep_entry(raw_key: &str, value: &str) -> PackageDependency {
    let dep_name = unquote(raw_key);
    let mut dep = PackageDependency {
        name: dep_name,
        path: None,
        version: None,
        registry: None,
        optional: false,
    };
    if let Some(inner) = value.strip_prefix('{').and_then(|v| v.strip_suffix('}')) {
        for part in split_top_level_commas(inner) {
            if let Some((pk, pv)) = part.split_once('=') {
                let pk = pk.trim();
                let pv_trim = pv.trim();
                let pv_str = unquote(pv_trim);
                match pk {
                    "path" => dep.path = Some(PathBuf::from(pv_str)),
                    "version" => dep.version = Some(pv_str),
                    "registry" => dep.registry = Some(pv_str),
                    "optional" => dep.optional = pv_trim == "true",
                    _ => {}
                }
            }
        }
    } else {
        dep.version = Some(unquote(value));
    }
    dep
}

fn strip_toml_comment(line: &str) -> &str {
    let mut in_quotes = false;
    let mut esc = false;
    for (idx, c) in line.char_indices() {
        if esc {
            esc = false;
            continue;
        }
        if c == '\\' && in_quotes {
            esc = true;
            continue;
        }
        if c == '"' {
            in_quotes = !in_quotes;
        } else if c == '#' && !in_quotes {
            return &line[..idx];
        }
    }
    line
}

fn unquote(s: &str) -> String {
    let t = s.trim();
    if t.len() >= 2
        && ((t.starts_with('"') && t.ends_with('"')) || (t.starts_with('\'') && t.ends_with('\'')))
    {
        t[1..t.len() - 1].to_string()
    } else {
        t.to_string()
    }
}

fn parse_toml_string_array(s: &str) -> Vec<String> {
    let t = s.trim();
    let Some(inner) = t.strip_prefix('[').and_then(|v| v.strip_suffix(']')) else {
        return Vec::new();
    };
    split_top_level_commas(inner)
        .into_iter()
        .map(|item| unquote(&item))
        .filter(|s| !s.is_empty())
        .collect()
}

fn split_top_level_commas(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut esc = false;
    for c in s.chars() {
        if esc {
            cur.push(c);
            esc = false;
            continue;
        }
        if c == '\\' && in_quotes {
            cur.push(c);
            esc = true;
            continue;
        }
        if c == '"' {
            in_quotes = !in_quotes;
            cur.push(c);
        } else if c == ',' && !in_quotes {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}
