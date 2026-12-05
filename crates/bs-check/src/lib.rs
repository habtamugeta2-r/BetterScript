//! Orchestrated L1-L4 + Domain Static Checking Pipeline for BetterScript.

#![allow(clippy::result_large_err)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::collapsible_if,
    clippy::collapsible_match
)]
pub mod authority;
pub mod domain;
pub mod env;
pub mod ownership;
pub mod refinement;
pub mod resolve;
pub mod types;

use std::collections::BTreeMap;
use std::path::Path;

use bs_diagnostics::DiagnosticBag;
use bs_ir::desugar::desugar_program;
use bs_ir::domain_ir::{LocalProtocol, PartitionPlan, ReactiveGraph};
use bs_ir::tir::ProvenanceClass;
use bs_syntax::ast::{ItemKind, Program};

pub use authority::AuditReport;

#[derive(Debug, Clone)]
pub struct CheckResult {
    pub diagnostics: DiagnosticBag,
    pub audit: AuditReport,
    pub reactive_graph: ReactiveGraph,
    pub sessions: Vec<LocalProtocol>,
    pub partition: PartitionPlan,
    pub evidence_ledger: BTreeMap<String, ProvenanceClass>,
    pub types: types::TypeCheckOutput,
}

#[derive(Debug, Clone)]
pub struct DocEntry {
    pub kind: String,
    pub name: String,
    pub signature: String,
    pub doc: String,
}

pub fn check_program(prog: &Program) -> CheckResult {
    check_program_with_options(prog, None, false)
}

pub fn check_program_with_file(prog: &Program, file: Option<&Path>) -> CheckResult {
    check_program_with_options(prog, file, false)
}

pub fn check_program_with_options(
    prog: &Program,
    file: Option<&Path>,
    strict_mode: bool,
) -> CheckResult {
    let mut diags = DiagnosticBag::new();

    // Stage 1: Module resolution & import conflict checks
    let imported = resolve::check_imports_detailed(prog, file, &mut diags);

    // Stage 2: Desugar & normalize AST
    let desugared = desugar_program(prog);

    // Stage 3-4: L1 Hindley-Milner + Bidirectional Type Inference & L2 Unit Algebra
    let type_out = types::check_types_with_imports(&desugared, &imported, &mut diags);

    // Stage 5: L3 Refinements, Bounds, Size Finity & Validator Synthesis
    let ref_out =
        refinement::check_refinements(&desugared, &type_out.defs, &mut diags, strict_mode);

    // Stage 6: L3+ Polonius NLL Ownership, Linearity & Static Typestate
    ownership::check_ownership(&desugared, &mut diags);

    // Stage 7: L4 Closed Capabilities, Monotonic Handlers & 2-Axis Flow (with pc context)
    let audit = authority::check_authority_and_flow_with_context(
        &desugared,
        &type_out.defs,
        &ref_out.validators,
        &imported,
        &type_out.expr_types,
        &mut diags,
    );

    // Stage 8: Domain Engines (Reactive DAG, Datalog Stratification, Session Projection, A11y, Partition)
    let dom = domain::check_domain_rules(&desugared, &mut diags, strict_mode);

    let evidence_ledger = dom.partition.export_evidence.clone();
    diags.sort_deterministic();

    CheckResult {
        diagnostics: diags,
        audit,
        reactive_graph: dom.reactive_graph,
        sessions: dom.sessions,
        partition: dom.partition,
        evidence_ledger,
        types: type_out,
    }
}

pub fn extract_docs(prog: &Program) -> Vec<DocEntry> {
    let mut out = Vec::new();
    for item in &prog.items {
        let Some(doc) = &item.doc else {
            continue;
        };
        match &item.kind {
            ItemKind::Fn(f) => {
                let ps: Vec<String> = f.params.iter().map(|p| p.name.clone()).collect();
                let eff = f
                    .uses
                    .as_ref()
                    .map(|u| format!(" uses {{{}}}", u.join(", ")))
                    .unwrap_or_default();
                out.push(DocEntry {
                    kind: "fn".to_string(),
                    name: f.name.clone(),
                    signature: format!("fn {}({}){eff}", f.name, ps.join(", ")),
                    doc: doc.clone(),
                });
            }
            ItemKind::Struct { name, .. } => {
                out.push(DocEntry {
                    kind: "struct".to_string(),
                    name: name.clone(),
                    signature: format!("struct {name}"),
                    doc: doc.clone(),
                });
            }
            ItemKind::Component(c) => {
                out.push(DocEntry {
                    kind: "component".to_string(),
                    name: c.name.clone(),
                    signature: format!("component {}", c.name),
                    doc: doc.clone(),
                });
            }
            ItemKind::ServiceDecl(s) => {
                out.push(DocEntry {
                    kind: "service".to_string(),
                    name: s.name.clone(),
                    signature: format!("service {}", s.name),
                    doc: doc.clone(),
                });
            }
            _ => {}
        }
    }
    out
}
