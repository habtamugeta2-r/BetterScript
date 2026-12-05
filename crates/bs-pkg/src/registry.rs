//! Local package registry & cache for dependency-free BetterScript distribution.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use bs_diagnostics::{BsError, BsResult};
use bs_util::hash::{collect_package_files, hash_package_dir};
use bs_util::json::{self, JsonValue};

use crate::manifest::Package;
use crate::semver::{SemVer, VersionReq};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryIndexEntry {
    pub name: String,
    pub version: String,
    pub checksum: String,
    pub entry: String,
    pub source_dir: String,
    pub dependencies: BTreeMap<String, String>,
    pub capabilities: Vec<String>,
}

impl RegistryIndexEntry {
    pub fn to_json(&self) -> JsonValue {
        let mut deps = BTreeMap::new();
        for (k, v) in &self.dependencies {
            deps.insert(k.clone(), JsonValue::Str(v.clone()));
        }
        let mut obj = BTreeMap::new();
        obj.insert("name".into(), JsonValue::Str(self.name.clone()));
        obj.insert("version".into(), JsonValue::Str(self.version.clone()));
        obj.insert("checksum".into(), JsonValue::Str(self.checksum.clone()));
        obj.insert("entry".into(), JsonValue::Str(self.entry.clone()));
        obj.insert("source_dir".into(), JsonValue::Str(self.source_dir.clone()));
        obj.insert("dependencies".into(), JsonValue::Object(deps));
        obj.insert(
            "capabilities".into(),
            JsonValue::Array(
                self.capabilities
                    .iter()
                    .map(|c| JsonValue::Str(c.clone()))
                    .collect(),
            ),
        );
        JsonValue::Object(obj)
    }

    pub fn from_json(val: &JsonValue) -> BsResult<Self> {
        let obj = val
            .as_object()
            .ok_or_else(|| BsError::new("PKG-003", "registry index entry must be a JSON object"))?;
        let get_str = |k: &str| {
            obj.get(k)
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .ok_or_else(|| {
                    BsError::new("PKG-003", format!("missing field '{k}' in registry entry"))
                })
        };
        let mut dependencies = BTreeMap::new();
        if let Some(dmap) = obj.get("dependencies").and_then(|v| v.as_object()) {
            for (k, v) in dmap {
                if let Some(vs) = v.as_str() {
                    dependencies.insert(k.clone(), vs.to_string());
                }
            }
        }
        let mut capabilities = Vec::new();
        if let Some(carr) = obj.get("capabilities").and_then(|v| v.as_array()) {
            for item in carr {
                if let Some(s) = item.as_str() {
                    capabilities.push(s.to_string());
                }
            }
        }
        Ok(Self {
            name: get_str("name")?,
            version: get_str("version")?,
            checksum: get_str("checksum")?,
            entry: obj
                .get("entry")
                .and_then(|v| v.as_str())
                .unwrap_or("lib.bs")
                .to_string(),
            source_dir: obj
                .get("source_dir")
                .and_then(|v| v.as_str())
                .unwrap_or("src")
                .to_string(),
            dependencies,
            capabilities,
        })
    }
}

#[derive(Debug, Clone)]
pub struct Registry {
    pub root: PathBuf,
}

impl Registry {
    pub fn at(root: impl AsRef<Path>) -> Self {
        Self {
            root: root.as_ref().to_path_buf(),
        }
    }

    pub fn default_local(project_root: Option<&Path>) -> Self {
        if let Ok(env_reg) = std::env::var("BS_REGISTRY") {
            if !env_reg.trim().is_empty() {
                return Self::at(env_reg);
            }
        }
        if let Some(proj) = project_root {
            let local = proj.join(".bs").join("registry");
            if local.is_dir() {
                return Self::at(local);
            }
        }
        if let Ok(home) = std::env::var("BS_HOME") {
            if !home.trim().is_empty() {
                return Self::at(PathBuf::from(home).join("registry"));
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            return Self::at(PathBuf::from(home).join(".betterscript").join("registry"));
        }
        Self::at(std::env::temp_dir().join("betterscript-registry"))
    }

    fn index_dir(&self, name: &str) -> PathBuf {
        self.root.join("index").join(name)
    }

    fn archive_dir(&self, name: &str, version: &str) -> PathBuf {
        self.root.join("src").join(name).join(version)
    }

    /// Publish a package directory into this registry.
    pub fn publish_package(&self, pkg_root: &Path) -> BsResult<RegistryIndexEntry> {
        let pkg = Package::load_strict(pkg_root)?;
        let _ver = SemVer::parse(&pkg.manifest.version)?;
        let checksum = hash_package_dir(&pkg.root).map_err(|e| {
            BsError::new(
                "PKG-003",
                format!("failed hashing package '{}': {e}", pkg.name),
            )
        })?;

        let mut deps = BTreeMap::new();
        for d in &pkg.manifest.dependencies {
            let req = d.version.clone().unwrap_or_else(|| "*".to_string());
            deps.insert(d.name.clone(), req);
        }

        let entry = RegistryIndexEntry {
            name: pkg.manifest.name.clone(),
            version: pkg.manifest.version.clone(),
            checksum,
            entry: pkg.manifest.entry.clone(),
            source_dir: pkg.manifest.source_dir.clone(),
            dependencies: deps,
            capabilities: pkg.manifest.capabilities.required.clone(),
        };

        let idx_dir = self.index_dir(&entry.name);
        let src_dst = self.archive_dir(&entry.name, &entry.version);
        std::fs::create_dir_all(&idx_dir).map_err(|e| {
            BsError::new("IO-001", format!("cannot create registry index dir: {e}"))
        })?;
        if src_dst.exists() {
            let _ = std::fs::remove_dir_all(&src_dst);
        }
        std::fs::create_dir_all(&src_dst)
            .map_err(|e| BsError::new("IO-001", format!("cannot create registry src dir: {e}")))?;

        let files = collect_package_files(&pkg.root)
            .map_err(|e| BsError::new("IO-001", format!("cannot collect package files: {e}")))?;
        for (rel, src_file) in files {
            let dst_file = src_dst.join(&rel);
            if let Some(parent) = dst_file.parent() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    BsError::new("IO-001", format!("cannot create parent dir: {e}"))
                })?;
            }
            std::fs::copy(&src_file, &dst_file).map_err(|e| {
                BsError::new(
                    "IO-001",
                    format!("cannot copy '{}' to registry: {e}", src_file.display()),
                )
            })?;
        }

        let idx_file = idx_dir.join(format!("{}.json", entry.version));
        std::fs::write(&idx_file, entry.to_json().to_json_pretty())
            .map_err(|e| BsError::new("IO-001", format!("cannot write registry index: {e}")))?;

        Ok(entry)
    }

    pub fn find_versions(&self, name: &str) -> BsResult<Vec<RegistryIndexEntry>> {
        let dir = self.index_dir(name);
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut entries = Vec::new();
        let read = std::fs::read_dir(&dir)
            .map_err(|e| BsError::new("IO-001", format!("cannot read registry index: {e}")))?;
        for ent in read.flatten() {
            let p = ent.path();
            if p.extension().and_then(|e| e.to_str()) == Some("json") {
                let text = std::fs::read_to_string(&p).map_err(|e| {
                    BsError::new("PKG-003", format!("cannot read '{}': {e}", p.display()))
                })?;
                let val = json::parse(&text).map_err(|e| {
                    BsError::new("PKG-003", format!("corrupt index '{}': {e}", p.display()))
                })?;
                entries.push(RegistryIndexEntry::from_json(&val)?);
            }
        }
        entries.sort_by(|a, b| {
            let va = SemVer::parse(&a.version).ok();
            let vb = SemVer::parse(&b.version).ok();
            va.cmp(&vb)
        });
        Ok(entries)
    }

    pub fn find_best_match(
        &self,
        name: &str,
        req: &VersionReq,
    ) -> BsResult<Option<RegistryIndexEntry>> {
        let versions = self.find_versions(name)?;
        let mut best: Option<(SemVer, RegistryIndexEntry)> = None;
        for entry in versions {
            let Ok(sv) = SemVer::parse(&entry.version) else {
                continue;
            };
            if req.matches(&sv) && best.as_ref().is_none_or(|(b, _)| &sv > b) {
                best = Some((sv, entry));
            }
        }
        Ok(best.map(|(_, e)| e))
    }

    /// Materialize a package version into `dest` and verify its SHA-256 checksum.
    pub fn materialize_into(&self, entry: &RegistryIndexEntry, dest: &Path) -> BsResult<()> {
        let src = self.archive_dir(&entry.name, &entry.version);
        if !src.is_dir() {
            return Err(BsError::new(
                "PKG-003",
                format!(
                    "registry archive missing for {}@{} at '{}'",
                    entry.name,
                    entry.version,
                    src.display()
                ),
            ));
        }
        if dest.exists() {
            let _ = std::fs::remove_dir_all(dest);
        }
        std::fs::create_dir_all(dest).map_err(|e| {
            BsError::new("IO-001", format!("cannot create '{}': {e}", dest.display()))
        })?;
        let files = collect_package_files(&src)
            .map_err(|e| BsError::new("IO-001", format!("cannot read registry archive: {e}")))?;
        for (rel, src_file) in files {
            let dst_file = dest.join(&rel);
            if let Some(parent) = dst_file.parent() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    BsError::new("IO-001", format!("cannot create parent dir: {e}"))
                })?;
            }
            std::fs::copy(&src_file, &dst_file)
                .map_err(|e| BsError::new("IO-001", format!("cannot copy package file: {e}")))?;
        }
        let actual = hash_package_dir(dest)
            .map_err(|e| BsError::new("PKG-002", format!("checksum check failed: {e}")))?;
        if actual != entry.checksum {
            return Err(BsError::new(
                "PKG-002",
                format!(
                    "registry checksum mismatch for {}@{}: expected {}, got {}",
                    entry.name, entry.version, entry.checksum, actual
                ),
            ));
        }
        Ok(())
    }
}
