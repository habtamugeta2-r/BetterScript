//! BetterScript Package & Library Manager (`bs-pkg`).
//!
//! Unifies `bs.toml` manifests, `bs.lock` lockfiles, SemVer 2.0.0 version
//! resolution, local registry publishing/caching, dependency vendoring,
//! workspace discovery, and module graph resolution (`N-201`, `N-202`).

#![allow(clippy::result_large_err)]
pub mod lockfile;
pub mod manager;
pub mod manifest;
pub mod registry;
pub mod resolver;
pub mod semver;

pub use lockfile::{LockedPackage, Lockfile, LOCK_FILE};
pub use manager::{AddSpec, InstallReport, PackageInfoReport, PackageManager};
pub use manifest::{
    parse_manifest, parse_manifest_strict, CapabilitiesConfig, Package, PackageDependency,
    PackageKind, PackageManifest, WorkspaceConfig, DEFAULT_SRC_DIR, MANIFEST_FILE, PACKAGES_DIR,
    SRC_EXT, STD_PREFIX, TOKEN_EXT,
};
pub use registry::{Registry, RegistryIndexEntry};
pub use resolver::{
    build_module_graph, parse_import_edges, ImportEdgeKind, ModuleEdge, ModuleGraph, ModuleInfo,
    ModuleResolver, ResolvedModule,
};
pub use semver::{SemVer, VersionReq};
