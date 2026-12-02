pub mod authority;
pub mod domain;
pub mod ownership;
pub mod refinement;
pub mod types;

use crate::ast::{ItemKind, Program};
use crate::diagnostic::DiagnosticBag;
use authority::AuditReport;

#[derive(Debug, Clone)]
pub struct CheckResult {
    pub diagnostics: DiagnosticBag,
    pub audit: AuditReport,
}

pub fn check_program(prog: &Program) -> CheckResult {
    let mut diags = DiagnosticBag::default();
    types::check_types(prog, &mut diags);
    refinement::check_refinements(prog, &mut diags);
    ownership::check_ownership(prog, &mut diags);
    let audit = authority::check_authority_and_flow(prog, &mut diags);
    domain::check_domain_rules(prog, &mut diags);
    CheckResult {
        diagnostics: diags,
        audit,
    }
}

#[derive(Debug, Clone)]
pub struct DocEntry {
    pub name: String,
    pub kind: &'static str,
    pub signature: String,
    pub doc: String,
}

pub fn extract_docs(prog: &Program) -> Vec<DocEntry> {
    let mut out = Vec::new();
    for item in &prog.items {
        let Some(doc) = &item.doc else { continue };
        match &item.kind {
            ItemKind::Fn(f) => {
                let params: Vec<String> = f
                    .params
                    .iter()
                    .map(|p| format!("{}: {:?}", p.name, p.ty))
                    .collect();
                let uses = f
                    .uses
                    .as_ref()
                    .map(|u| format!(" uses {{ {} }}", u.join(", ")))
                    .unwrap_or_default();
                out.push(DocEntry {
                    name: f.name.clone(),
                    kind: "fn",
                    signature: format!("fn {}({}){}", f.name, params.join(", "), uses),
                    doc: doc.clone(),
                });
            }
            ItemKind::Struct { name, fields, .. } => {
                out.push(DocEntry {
                    name: name.clone(),
                    kind: "struct",
                    signature: format!("struct {} ({} fields)", name, fields.len()),
                    doc: doc.clone(),
                });
            }
            ItemKind::Enum { name, variants, .. } => {
                out.push(DocEntry {
                    name: name.clone(),
                    kind: "enum",
                    signature: format!("enum {} ({} variants)", name, variants.len()),
                    doc: doc.clone(),
                });
            }
            ItemKind::Component(c) => {
                out.push(DocEntry {
                    name: c.name.clone(),
                    kind: "component",
                    signature: format!("component {} ({} params)", c.name, c.params.len()),
                    doc: doc.clone(),
                });
            }
            _ => {}
        }
    }
    out
}
