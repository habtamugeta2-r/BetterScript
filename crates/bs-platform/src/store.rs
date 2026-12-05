//! Content-addressed `.bsc` code unit store.
//!
//! Replaces redundant browser HTTP fetches and duplicated per-tab JS parse/JIT
//! allocations with SHA-256 deduplicated immutable [`Arc<ExecutableUnit>`]s.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use bs_check::check_program_with_file;
use bs_diagnostics::{BsError, BsResult};
use bs_ir::executable::{read_unit, write_unit, ExecutableUnit};
use bs_ir::lower::lower_source;
use bs_syntax::parser::Parser;
use bs_util::hash::sha256_hex;

/// Immutable metadata and handle for a stored `.bsc` unit.
#[derive(Debug, Clone)]
pub struct StoredUnit {
    pub sha256: String,
    pub unit: Arc<ExecutableUnit>,
    pub raw_bytes_len: usize,
    pub declared_caps: BTreeSet<String>,
    pub loads: u64,
    pub dedup_hits: u64,
}

/// Summary counters for deduplication and avoided bytecode work.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ContentStoreStats {
    pub unique_units: usize,
    pub total_requests: u64,
    pub dedup_hits: u64,
    pub unique_bytecode_bytes: usize,
    pub avoided_duplicate_bytes: usize,
}

/// Content-addressed code cache mapping SHA-256 digests to immutable decoded [`ExecutableUnit`]s.
#[derive(Debug, Default)]
pub struct ContentStore {
    units: BTreeMap<String, StoredUnit>,
    total_requests: u64,
    dedup_hits: u64,
    avoided_duplicate_bytes: usize,
}

impl ContentStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Install a serialized `.bsc` unit by content hash, deduplicating identical units.
    pub fn install_bytes(&mut self, bytes: &[u8]) -> BsResult<(String, Arc<ExecutableUnit>)> {
        let digest = sha256_hex(bytes);
        self.total_requests += 1;
        if let Some(existing) = self.units.get_mut(&digest) {
            existing.loads += 1;
            existing.dedup_hits += 1;
            self.dedup_hits += 1;
            self.avoided_duplicate_bytes += existing.raw_bytes_len;
            return Ok((digest, Arc::clone(&existing.unit)));
        }

        let unit = Arc::new(read_unit(bytes)?);
        let declared_caps = collect_unit_caps(&unit);
        let stored = StoredUnit {
            sha256: digest.clone(),
            unit: Arc::clone(&unit),
            raw_bytes_len: bytes.len(),
            declared_caps,
            loads: 1,
            dedup_hits: 0,
        };
        self.units.insert(digest.clone(), stored);
        Ok((digest, unit))
    }

    /// Install an already-decoded unit by serializing canonically to `.bsc` bytes first.
    pub fn install_unit(
        &mut self,
        unit: &ExecutableUnit,
    ) -> BsResult<(String, Arc<ExecutableUnit>, usize)> {
        let bytes = write_unit(unit)?;
        let len = bytes.len();
        let (hash, arc) = self.install_bytes(&bytes)?;
        Ok((hash, arc, len))
    }

    /// Parse, check, lower, serialize to `.bsc`, and install BetterScript source.
    pub fn install_source(
        &mut self,
        src: &str,
        file: Option<&Path>,
    ) -> BsResult<(String, Arc<ExecutableUnit>, usize)> {
        let prog = Parser::parse_source(src)?;
        let check = check_program_with_file(&prog, file);
        if let Some(first) = check.diagnostics.errors().first() {
            return Err((*first).clone());
        }
        let unit = lower_source(&prog)?;
        self.install_unit(&unit)
    }

    /// Look up a cached unit without decoding or copying bytecode.
    pub fn get(&self, sha256: &str) -> Option<Arc<ExecutableUnit>> {
        self.units.get(sha256).map(|s| Arc::clone(&s.unit))
    }

    /// Fetch immutable unit metadata.
    pub fn get_meta(&self, sha256: &str) -> Option<&StoredUnit> {
        self.units.get(sha256)
    }

    /// Look up a unit or fail with `PLAT-STORE-001`.
    pub fn require(&self, sha256: &str) -> BsResult<Arc<ExecutableUnit>> {
        self.get(sha256)
            .ok_or_else(|| BsError::new("PLAT-STORE-001", format!("unit '{sha256}' not in store")))
    }

    pub fn stats(&self) -> ContentStoreStats {
        let unique_bytecode_bytes = self.units.values().map(|u| u.raw_bytes_len).sum();
        ContentStoreStats {
            unique_units: self.units.len(),
            total_requests: self.total_requests,
            dedup_hits: self.dedup_hits,
            unique_bytecode_bytes,
            avoided_duplicate_bytes: self.avoided_duplicate_bytes,
        }
    }
}

fn collect_unit_caps(unit: &ExecutableUnit) -> BTreeSet<String> {
    let mut caps = BTreeSet::new();
    for g in &unit.capabilities {
        if let Some(name) = unit.strings.get(g.name as usize) {
            caps.insert(name.clone());
        }
    }
    for f in &unit.functions {
        for cid in &f.meta.uses_capabilities {
            if let Some(name) = unit.strings.get(*cid as usize) {
                caps.insert(name.clone());
            }
        }
    }
    caps
}
