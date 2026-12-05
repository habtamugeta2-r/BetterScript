//! Proof-Carrying Package Manifest & Evidence Ledger Builder (Edition 11 + P16 SLSA Provenance).

use std::collections::BTreeMap;

use bs_check::CheckResult;
use bs_ir::tir::ProvenanceClass;
use bs_syntax::ast::{ItemKind, Program};

use crate::canon::{aggregate_evidence, compute_contract_fingerprints, sha256_hex, CANON_VERSION};

#[derive(Debug, Clone)]
pub struct PackageManifest {
    pub json: String,
    pub package_digest: String,
    pub overall_evidence: ProvenanceClass,
}

pub fn build_package_manifest(
    prog: &Program,
    check: &CheckResult,
    source_digest: &str,
) -> PackageManifest {
    let package_name = prog
        .items
        .iter()
        .find_map(|i| match &i.kind {
            ItemKind::ProductDecl(p) => Some(p.name.clone()),
            ItemKind::Component(c) => Some(c.name.clone()),
            _ => None,
        })
        .unwrap_or_else(|| "BetterScriptApp".to_string());

    let fps = compute_contract_fingerprints(prog);
    let mut caps: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (k, v) in &check.audit.authority_map {
        caps.insert(k.clone(), v.clone());
    }

    let evidence_classes: Vec<ProvenanceClass> = check.evidence_ledger.values().copied().collect();
    let overall = aggregate_evidence(&evidence_classes);

    let contracts_json: Vec<String> = fps
        .iter()
        .map(|f| {
            format!(
                "    {{\"name\":\"{}\",\"canonical\":\"{}\",\"sha256\":\"{}\"}}",
                esc(&f.name),
                esc(&f.canonical),
                f.sha256_short
            )
        })
        .collect();

    let partition_json: Vec<String> = check
        .partition
        .assignments
        .iter()
        .map(|(k, v)| format!("    \"{}\":\"{:?}\"", esc(k), v))
        .collect();

    let evidence_json: Vec<String> = check
        .evidence_ledger
        .iter()
        .map(|(k, v)| format!("    \"{}\":\"{}\"", esc(k), v.as_str()))
        .collect();

    let sessions_json: Vec<String> = check
        .sessions
        .iter()
        .map(|s| {
            format!(
                "    {{\"session\":\"{}\",\"role\":\"{}\",\"fragment\":\"{}\",\"conforming\":{}}}",
                esc(&s.session),
                esc(&s.role),
                s.fragment,
                s.conforming
            )
        })
        .collect();

    let pkg_body = format!(
        "{package_name}:{CANON_VERSION}:{source_digest}:{}",
        contracts_json.join("|")
    );
    let package_digest = sha256_hex(pkg_body.as_bytes());

    let json = format!(
        "{{\n  \"package\": \"{}\",\n  \"canon_version\": {},\n  \"overall_evidence\": \"{}\",\n  \"package_digest\": \"{}\",\n  \"provenance\": {{\n    \"predicate_type\": \"https://slsa.dev/provenance/v1\",\n    \"builder\": \"{}\",\n    \"source_digest\": \"{}\"\n  }},\n  \"contracts\": [\n{}\n  ],\n  \"partition\": {{\n{}\n  }},\n  \"evidence\": {{\n{}\n  }},\n  \"sessions\": [\n{}\n  ]\n}}\n",
        esc(&package_name),
        CANON_VERSION,
        overall.as_str(),
        package_digest,
        concat!("betterscript-rustc-", env!("CARGO_PKG_VERSION")),
        source_digest,
        contracts_json.join(",\n"),
        partition_json.join(",\n"),
        evidence_json.join(",\n"),
        sessions_json.join(",\n"),
    );

    PackageManifest {
        json,
        package_digest,
        overall_evidence: overall,
    }
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
