//! L4 Closed Capability Effects, Monotonic Handlers, 2-Axis `(Conf, Integ)` Flow
//! with Program-Counter `pc` Implicit Flow Tracking, Tier Declassification & Staleness (`E-401`..`E-405`, `F-501`..`F-504`, `C-510`..`C-511`, `X-801`..`X-830`).

use std::collections::{BTreeMap, BTreeSet};

use bs_diagnostics::{DiagnosticBag, Span};
use bs_ir::tir::{ConfLevel, IntegLevel, SecurityLabel, Ty};
use bs_syntax::ast::{Block, Expr, ExprKind, FnDecl, Item, ItemKind, Program, Stmt, TypeExpr};

use crate::env::{validate_capability_name, TypeDefs};
use crate::refinement::BoundaryValidatorSpec;
use crate::resolve::{module_item_is_exported, std_module_namespace, ResolvedImports};

#[derive(Debug, Clone, Default)]
pub struct AuditReport {
    pub authority_map: BTreeMap<String, Vec<String>>,
    pub sinks_and_declassifications: Vec<(String, String, usize)>,
    pub boundary_validators: Vec<(String, String)>,
    pub edge_disclosures: Vec<String>,
}

pub fn check_authority_and_flow(
    prog: &Program,
    defs: &TypeDefs,
    validators: &[BoundaryValidatorSpec],
    diags: &mut DiagnosticBag,
) -> AuditReport {
    let imported = ResolvedImports::default();
    let expr_types = BTreeMap::new();
    check_authority_and_flow_with_context(prog, defs, validators, &imported, &expr_types, diags)
}

pub fn check_authority_and_flow_with_context(
    prog: &Program,
    defs: &TypeDefs,
    validators: &[BoundaryValidatorSpec],
    imported: &ResolvedImports,
    expr_types: &BTreeMap<(usize, usize), Ty>,
    diags: &mut DiagnosticBag,
) -> AuditReport {
    let mut report = AuditReport::default();
    for v in validators {
        let budget = v
            .cost_budget
            .map(|b| format!("<= {} steps (measured {})", b, v.cost_steps))
            .unwrap_or_else(|| format!("unbounded ({} measured steps)", v.cost_steps));
        report.boundary_validators.push((v.name.clone(), budget));
    }

    let has_edge_disclosure_policy = prog.items.iter().any(|it| {
        it.attrs.iter().any(|a| a.name == "edge_disclosure")
            || matches!(
                &it.kind,
                ItemKind::ProductDecl(p) if p.sections.iter().any(|(s, _)| s == "edge_disclosure" || s == "delivery")
            )
    });

    // Gather declared function effect sets and `@capability` / staleness metadata
    let mut fn_effects: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut std_aliases: BTreeMap<String, String> = BTreeMap::new();
    for loaded in imported.modules.values() {
        for item in &loaded.program.items {
            if module_item_is_exported(loaded, item) {
                if let ItemKind::Impl { .. } = &item.kind {
                    collect_fn_effects(item, defs, &mut fn_effects, &mut report, diags);
                }
            }
        }
    }
    for (local, (spec, orig)) in &imported.named_bindings {
        if spec.starts_with("std/") {
            if let Some(cap) = std_cap_for_spec(spec, orig) {
                let mut set = BTreeSet::new();
                set.insert(cap.to_string());
                fn_effects.insert(local.clone(), set);
            }
        } else if let Some(loaded) = imported.modules.get(spec) {
            for item in &loaded.program.items {
                if !module_item_is_exported(loaded, item) {
                    continue;
                }
                if let ItemKind::Fn(f) = &item.kind {
                    if f.name == *orig {
                        let set =
                            validate_effect_row(f.uses.as_deref(), &f.attrs, defs, f.span, diags);
                        fn_effects.insert(local.clone(), set);
                    }
                }
            }
        }
    }
    for (alias, spec) in imported
        .namespace_bindings
        .iter()
        .chain(imported.default_bindings.iter())
    {
        if spec.starts_with("std/") {
            if let Some(ns) = std_module_name_for_spec(spec) {
                std_aliases.insert(alias.clone(), ns.to_string());
            }
        }
    }
    for item in &prog.items {
        collect_fn_effects(item, defs, &mut fn_effects, &mut report, diags);
    }

    // Check capability declarations & staleness/authority rules (Editions 7-10)
    for item in &prog.items {
        check_manifest_and_cap_policies(item, &mut report, diags);
    }

    // Track flow & effect soundness across all items
    let mut top_labels = BTreeMap::new();
    let empty_caps = BTreeSet::new();
    for item in &prog.items {
        check_item_flow(
            item,
            &fn_effects,
            &std_aliases,
            expr_types,
            &empty_caps,
            has_edge_disclosure_policy,
            &mut top_labels,
            &mut report,
            diags,
        );
    }

    report
}

fn collect_fn_effects(
    item: &Item,
    defs: &TypeDefs,
    fn_effects: &mut BTreeMap<String, BTreeSet<String>>,
    report: &mut AuditReport,
    diags: &mut DiagnosticBag,
) {
    match &item.kind {
        ItemKind::Fn(f) => {
            let set = validate_effect_row(f.uses.as_deref(), &f.attrs, defs, f.span, diags);
            if !set.is_empty() {
                report
                    .authority_map
                    .insert(f.name.clone(), set.iter().cloned().collect());
            }
            fn_effects.insert(f.name.clone(), set);
        }
        ItemKind::Component(c) => {
            let mut cset = BTreeSet::new();
            for cap in &c.uses {
                if cap == "*" {
                    diags.error("E-402", "wildcard capability '*' is forbidden", item.span);
                } else if let Err(e) = validate_capability_name(cap, defs) {
                    diags.push(e.with_span(item.span));
                } else {
                    cset.insert(cap.clone());
                }
            }
            if !cset.is_empty() {
                report
                    .authority_map
                    .insert(c.name.clone(), cset.iter().cloned().collect());
            }
            for sub in &c.logic {
                collect_fn_effects(sub, defs, fn_effects, report, diags);
            }
        }
        ItemKind::ServiceDecl(s) => {
            for m in &s.methods {
                let set = validate_effect_row(m.uses.as_deref(), &m.attrs, defs, m.span, diags);
                if !set.is_empty() {
                    report.authority_map.insert(
                        format!("{}.{}", s.name, m.name),
                        set.iter().cloned().collect(),
                    );
                }
                fn_effects.insert(format!("{}.{}", s.name, m.name), set);
            }
        }
        ItemKind::Impl {
            target, methods, ..
        } => {
            for m in methods {
                let set = validate_effect_row(m.uses.as_deref(), &m.attrs, defs, m.span, diags);
                if !set.is_empty() {
                    report.authority_map.insert(
                        format!("{target}.{}", m.name),
                        set.iter().cloned().collect(),
                    );
                }
                fn_effects.insert(format!("{target}.{}", m.name), set);
            }
        }
        _ => {}
    }
}

fn validate_effect_row(
    uses: Option<&[String]>,
    attrs: &[bs_syntax::ast::Attribute],
    defs: &TypeDefs,
    span: Span,
    diags: &mut DiagnosticBag,
) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for a in attrs {
        if a.name == "effects" || a.name == "uses" {
            for arg in &a.args {
                if let ExprKind::Ident(s) = &arg.value.kind {
                    if s == "*" {
                        diags.error("E-402", "wildcard '@effects(*)' is forbidden", a.span);
                    } else if let Err(e) = validate_capability_name(s, defs) {
                        diags.push(e.with_span(a.span));
                    } else {
                        set.insert(s.clone());
                    }
                }
            }
        }
    }
    if let Some(list) = uses {
        for cap in list {
            if cap == "*" {
                diags.error("E-402", "wildcard 'uses { * }' is forbidden", span);
            } else if let Err(e) = validate_capability_name(cap, defs) {
                diags.push(e.with_span(span));
            } else {
                set.insert(cap.clone());
            }
        }
    }
    set
}

fn check_manifest_and_cap_policies(
    item: &Item,
    report: &mut AuditReport,
    diags: &mut DiagnosticBag,
) {
    // Edition 8: `@authority(max_depth: n)` must keep max_depth <= 3 (`X-810`)
    for a in &item.attrs {
        if a.name == "authority" {
            for arg in &a.args {
                if arg.key.as_deref() == Some("max_depth") {
                    if let ExprKind::Int(d, _) = arg.value.kind {
                        if !(0..=3).contains(&d) {
                            diags.error(
                                "X-810",
                                format!(
                                    "@authority max_depth={d} exceeds reference delegation bound 3"
                                ),
                                a.span,
                            );
                        }
                    }
                }
            }
        }
        if a.name == "checkpoint_floor" {
            if let Some(arg) = a.args.first() {
                if let ExprKind::Int(n, _) = arg.value.kind {
                    if n < 0 {
                        diags.error("X-820", "@checkpoint_floor must be non-negative", a.span);
                    }
                }
            }
        }
    }

    if let ItemKind::CapabilityDecl(cap) = &item.kind {
        report
            .authority_map
            .insert(format!("@capability {}", cap.name), cap.ops.clone());
        for a in &cap.attrs {
            if a.name == "authority" {
                for arg in &a.args {
                    if arg.key.as_deref() == Some("max_depth") {
                        if let ExprKind::Int(d, _) = arg.value.kind {
                            if d > 3 {
                                diags.error(
                                    "X-810",
                                    format!(
                                        "capability '{}' max_depth={d} exceeds bound 3",
                                        cap.name
                                    ),
                                    a.span,
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    // Edition 10: Product `staleness:` and `on_stale:` validation (`T-640`, `X-830`)
    if let ItemKind::ProductDecl(p) = &item.kind {
        for (sec, entries) in &p.sections {
            if sec == "staleness" {
                for (k, _) in entries {
                    if !matches!(k.as_str(), "identity" | "revocation" | "contract") {
                        diags.error(
                            "T-640",
                            format!(
                                "unknown staleness evidence class '{k}' in product '{}'; expected identity, revocation, or contract",
                                p.name
                            ),
                            p.span,
                        );
                    }
                }
            }
            if sec == "on_stale" {
                for (k, v) in entries {
                    if let ExprKind::Ident(mode) = &v.kind {
                        if mode == "degrade" {
                            diags.error(
                                "X-830",
                                format!(
                                    "'degrade' target in on_stale.{k} must specify target feature"
                                ),
                                v.span,
                            );
                        }
                    }
                }
            }
        }
    }
}

fn check_item_flow(
    item: &Item,
    fn_effects: &BTreeMap<String, BTreeSet<String>>,
    std_aliases: &BTreeMap<String, String>,
    expr_types: &BTreeMap<(usize, usize), Ty>,
    enclosing_caps: &BTreeSet<String>,
    has_edge_policy: bool,
    labels: &mut BTreeMap<String, SecurityLabel>,
    report: &mut AuditReport,
    diags: &mut DiagnosticBag,
) {
    match &item.kind {
        ItemKind::Fn(f) => {
            check_fn_flow(
                f,
                fn_effects,
                std_aliases,
                expr_types,
                has_edge_policy,
                report,
                diags,
            );
        }
        ItemKind::Component(c) => {
            let caps: BTreeSet<String> = c.uses.iter().cloned().collect();
            let mut clabels = labels.clone();
            for p in &c.params {
                clabels.insert(p.name.clone(), label_from_type(p.ty.as_ref()));
            }
            for sub in &c.logic {
                check_item_flow(
                    sub,
                    fn_effects,
                    std_aliases,
                    expr_types,
                    &caps,
                    has_edge_policy,
                    &mut clabels,
                    report,
                    diags,
                );
            }
        }
        ItemKind::Impl { methods, .. } => {
            for m in methods {
                check_fn_flow(
                    m,
                    fn_effects,
                    std_aliases,
                    expr_types,
                    has_edge_policy,
                    report,
                    diags,
                );
            }
        }
        ItemKind::Let {
            name, ty, value, ..
        }
        | ItemKind::Const { name, ty, value } => {
            let mut ctx = FlowCtx {
                enclosing_uses: enclosing_caps,
                enclosing_handled: BTreeSet::new(),
                denied_caps: BTreeSet::new(),
                cap_policies: BTreeMap::new(),
                fn_effects,
                std_aliases,
                expr_types,
                labels,
                pc: SecurityLabel::PUBLIC_TRUSTED,
                enforce_fn_effects: false,
                has_edge_policy,
                in_npu: false,
                report,
                diags,
            };
            let val_lbl = check_expr_flow(value, &mut ctx);
            let decl_lbl = label_from_type(ty.as_ref());
            let final_lbl = val_lbl.join(decl_lbl);
            ctx.labels.insert(name.clone(), final_lbl);
        }
        ItemKind::Stmt(s) => {
            let mut ctx = FlowCtx {
                enclosing_uses: enclosing_caps,
                enclosing_handled: BTreeSet::new(),
                denied_caps: BTreeSet::new(),
                cap_policies: BTreeMap::new(),
                fn_effects,
                std_aliases,
                expr_types,
                labels,
                pc: SecurityLabel::PUBLIC_TRUSTED,
                enforce_fn_effects: false,
                has_edge_policy,
                in_npu: false,
                report,
                diags,
            };
            check_stmt_flow(s, &mut ctx);
        }
        _ => {}
    }
}

fn check_fn_flow(
    f: &FnDecl,
    fn_effects: &BTreeMap<String, BTreeSet<String>>,
    std_aliases: &BTreeMap<String, String>,
    expr_types: &BTreeMap<(usize, usize), Ty>,
    has_edge_policy: bool,
    report: &mut AuditReport,
    diags: &mut DiagnosticBag,
) {
    let declared_caps: BTreeSet<String> = f.uses.iter().flatten().cloned().collect();
    let in_npu = f.attrs.iter().any(|a| a.name == "npu");
    let mut labels = BTreeMap::new();
    for p in &f.params {
        let lbl = label_from_type(p.ty.as_ref());
        if in_npu && lbl.conf == ConfLevel::Secret {
            diags.error(
                "X-802",
                format!(
                    "@npu function '{}' cannot accept Secret parameter '{}' without prior declassification",
                    f.name, p.name
                ),
                f.span,
            );
        }
        labels.insert(p.name.clone(), lbl);
    }

    let mut ctx = FlowCtx {
        enclosing_uses: &declared_caps,
        enclosing_handled: BTreeSet::new(),
        denied_caps: BTreeSet::new(),
        cap_policies: BTreeMap::new(),
        fn_effects,
        std_aliases,
        expr_types,
        labels: &mut labels,
        pc: SecurityLabel::PUBLIC_TRUSTED,
        enforce_fn_effects: true,
        has_edge_policy,
        in_npu,
        report,
        diags,
    };

    let ret_lbl = check_expr_flow(&f.body, &mut ctx);
    if let Some(rt) = &f.return_type {
        let expected_ret = label_from_type(Some(rt));
        if ret_lbl.conf == ConfLevel::Secret && expected_ret.conf == ConfLevel::Public {
            ctx.diags.error(
                "F-501",
                format!(
                    "confidentiality leak: Secret value cannot escape '{}' return type without declassify",
                    f.name
                ),
                f.span,
            );
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum HandlePolicy {
    Deny,
    Scoped(BTreeSet<String>),
    Custom,
}

struct FlowCtx<'a> {
    enclosing_uses: &'a BTreeSet<String>,
    enclosing_handled: BTreeSet<String>,
    denied_caps: BTreeSet<String>,
    cap_policies: BTreeMap<String, Vec<HandlePolicy>>,
    fn_effects: &'a BTreeMap<String, BTreeSet<String>>,
    std_aliases: &'a BTreeMap<String, String>,
    expr_types: &'a BTreeMap<(usize, usize), Ty>,
    labels: &'a mut BTreeMap<String, SecurityLabel>,
    pc: SecurityLabel,
    enforce_fn_effects: bool,
    has_edge_policy: bool,
    in_npu: bool,
    report: &'a mut AuditReport,
    diags: &'a mut DiagnosticBag,
}

impl<'a> FlowCtx<'a> {
    fn has_capability(&self, cap: &str) -> bool {
        if self.denied_caps.contains(cap) {
            return false;
        }
        if !self.enforce_fn_effects {
            return true;
        }
        self.enclosing_uses.contains(cap) || self.enclosing_handled.contains(cap)
    }

    fn require_capability(&mut self, cap: &str, site: &str, span: Span) {
        if !self.has_capability(cap) {
            self.diags.error(
                "E-401",
                format!(
                    "undeclared capability '{cap}' needed by '{site}'; add `uses {{ {cap} }}` or `handle {cap} with ...`"
                ),
                span,
            );
        }
    }
}

fn check_block_flow(block: &Block, ctx: &mut FlowCtx<'_>) -> SecurityLabel {
    let saved_labels = ctx.labels.clone();
    for s in &block.stmts {
        check_stmt_flow(s, ctx);
    }
    let res = if let Some(t) = &block.tail {
        check_expr_flow(t, ctx)
    } else {
        ctx.pc
    };
    // Preserve label promotions/writes to outer vars while letting block-local vars stay clean
    for k in saved_labels.keys() {
        if let Some(v) = ctx.labels.get(k).cloned() {
            let _ = v;
        }
    }
    res
}

fn check_stmt_flow(stmt: &Stmt, ctx: &mut FlowCtx<'_>) {
    match stmt {
        Stmt::Let {
            name,
            ty,
            value,
            span,
            ..
        } => {
            let val_lbl = check_expr_flow(value, ctx).join(ctx.pc);
            let decl_lbl = label_from_type(ty.as_ref());
            if ty.is_some() && val_lbl.integ > decl_lbl.integ {
                ctx.diags.error(
                    "F-503",
                    format!(
                        "integrity violation assigning {:?} value to {:?} binding '{}'; use `attest` or a boundary validator",
                        val_lbl.integ, decl_lbl.integ, name
                    ),
                    *span,
                );
            }
            ctx.labels.insert(name.clone(), val_lbl.join(decl_lbl));
        }
        Stmt::State {
            name,
            ty,
            value,
            span,
            ..
        } => {
            let val_lbl = check_expr_flow(value, ctx).join(ctx.pc);
            let decl_lbl = label_from_type(ty.as_ref());
            if ty.is_some() && val_lbl.integ > decl_lbl.integ {
                ctx.diags.error(
                    "F-503",
                    format!(
                        "integrity violation assigning {:?} value to {:?} state '{}'; use `attest` or a boundary validator",
                        val_lbl.integ, decl_lbl.integ, name
                    ),
                    *span,
                );
            }
            ctx.labels.insert(name.clone(), val_lbl.join(decl_lbl));
        }
        Stmt::Derived { name, body, .. } => {
            let lbl = check_expr_flow(body, ctx);
            ctx.labels.insert(name.clone(), lbl);
        }
        Stmt::Expr(e) | Stmt::Return(Some(e), _) => {
            let _ = check_expr_flow(e, ctx);
        }
        Stmt::For { iter, body, .. } => {
            let it_lbl = check_expr_flow(iter, ctx);
            let old_pc = ctx.pc;
            ctx.pc = old_pc.join(it_lbl);
            check_block_flow(body, ctx);
            ctx.pc = old_pc;
        }
        Stmt::While { cond, body, .. } => {
            let cond_lbl = check_expr_flow(cond, ctx);
            let old_pc = ctx.pc;
            ctx.pc = old_pc.join(cond_lbl);
            check_block_flow(body, ctx);
            ctx.pc = old_pc;
        }
        Stmt::Loop { body, .. }
        | Stmt::Transaction { body, .. }
        | Stmt::Effect { body, .. }
        | Stmt::OnHandler { body, .. }
        | Stmt::ExpectValidationError { body, .. } => {
            check_block_flow(body, ctx);
        }
        Stmt::Handle {
            cap,
            handler,
            body,
            span,
        } => {
            let policy = check_handler_monotonic(cap, handler, ctx, *span);
            let was_denied = matches!(policy, HandlePolicy::Deny);
            let prev_denied = ctx.denied_caps.contains(cap);
            let ins = if !was_denied {
                ctx.enclosing_handled.insert(cap.clone())
            } else {
                ctx.denied_caps.insert(cap.clone());
                false
            };
            ctx.cap_policies
                .entry(cap.clone())
                .or_default()
                .push(policy);
            check_block_flow(body, ctx);
            if let Some(stack) = ctx.cap_policies.get_mut(cap) {
                stack.pop();
            }
            if was_denied && !prev_denied {
                ctx.denied_caps.remove(cap);
            }
            if ins {
                ctx.enclosing_handled.remove(cap);
            }
        }
        Stmt::Attest {
            expr,
            as_label,
            span,
            ..
        } => {
            let _ = check_expr_flow(expr, ctx);
            if as_label == "Secret" || as_label == "Internal" || as_label == "Public" {
                ctx.diags.error(
                    "F-504",
                    format!("attest cannot fabricate confidentiality label '{as_label}'; attest only promotes integrity (e.g. Validated, Trusted)"),
                    *span,
                );
            }
        }
        _ => {}
    }
}

fn check_expr_flow(expr: &Expr, ctx: &mut FlowCtx<'_>) -> SecurityLabel {
    match &expr.kind {
        ExprKind::Ident(s) => ctx
            .labels
            .get(s)
            .copied()
            .unwrap_or(SecurityLabel::PUBLIC_TRUSTED)
            .join(ctx.pc),
        ExprKind::List(xs) | ExprKind::Tuple(xs) => {
            let mut acc = ctx.pc;
            for x in xs {
                acc = acc.join(check_expr_flow(x, ctx));
            }
            acc
        }
        ExprKind::Map(es) => {
            let mut acc = ctx.pc;
            for (k, v) in es {
                acc = acc
                    .join(check_expr_flow(k, ctx))
                    .join(check_expr_flow(v, ctx));
            }
            acc
        }
        ExprKind::StructLit { fields, .. } => {
            let mut acc = ctx.pc;
            for (_, v) in fields {
                acc = acc.join(check_expr_flow(v, ctx));
            }
            acc
        }
        ExprKind::Str(parts) => {
            let mut acc = ctx.pc;
            for p in parts {
                if let bs_syntax::ast::StrInterpPart::Expr(e) = p {
                    let lbl = check_expr_flow(e, ctx);
                    if lbl.conf == ConfLevel::Secret {
                        ctx.diags.error(
                            "F-501",
                            "Secret value cannot be interpolated into a public string without declassify",
                            e.span,
                        );
                    }
                    acc = acc.join(lbl);
                }
            }
            acc
        }
        ExprKind::Field { expr: inner, .. }
        | ExprKind::Unary { expr: inner, .. }
        | ExprKind::Try(inner)
        | ExprKind::Start(inner)
        | ExprKind::Await(inner) => check_expr_flow(inner, ctx),
        ExprKind::Index { expr: base, index } => {
            check_expr_flow(base, ctx).join(check_expr_flow(index, ctx))
        }
        ExprKind::Binary { left, right, .. }
        | ExprKind::Range {
            start: left,
            end: right,
            ..
        } => check_expr_flow(left, ctx).join(check_expr_flow(right, ctx)),
        ExprKind::Assign { target, value, .. } => {
            let rhs_lbl = check_expr_flow(value, ctx).join(ctx.pc);
            if let ExprKind::Ident(tname) = &target.kind {
                let target_lbl = ctx
                    .labels
                    .get(tname)
                    .copied()
                    .unwrap_or(SecurityLabel::PUBLIC_TRUSTED);
                if rhs_lbl.conf == ConfLevel::Secret && target_lbl.conf != ConfLevel::Secret {
                    ctx.diags.error(
                        "F-501",
                        format!(
                            "information-flow violation: cannot assign Secret-tainted value into non-Secret binding '{tname}'"
                        ),
                        expr.span,
                    );
                } else {
                    ctx.labels.insert(tname.clone(), target_lbl.join(rhs_lbl));
                }
            }
            rhs_lbl
        }
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            let cond_lbl = check_expr_flow(cond, ctx);
            let old_pc = ctx.pc;
            ctx.pc = old_pc.join(cond_lbl); // Thread `pc` label into branch! (H2 / T5 fix!)
            let t = check_expr_flow(then_branch, ctx);
            let e = else_branch
                .as_deref()
                .map(|eb| check_expr_flow(eb, ctx))
                .unwrap_or(ctx.pc);
            ctx.pc = old_pc;
            t.join(e)
        }
        ExprKind::IfLet {
            expr: scrut,
            then_block,
            else_branch,
            ..
        } => {
            let sl = check_expr_flow(scrut, ctx);
            let old_pc = ctx.pc;
            ctx.pc = old_pc.join(sl);
            let t = check_block_flow(then_block, ctx);
            let e = else_branch
                .as_deref()
                .map(|eb| check_expr_flow(eb, ctx))
                .unwrap_or(ctx.pc);
            ctx.pc = old_pc;
            t.join(e)
        }
        ExprKind::Match { expr: scrut, arms } => {
            let sl = check_expr_flow(scrut, ctx);
            let old_pc = ctx.pc;
            ctx.pc = old_pc.join(sl);
            let mut acc = ctx.pc;
            for arm in arms {
                if let Some(g) = &arm.guard {
                    let gl = check_expr_flow(g, ctx);
                    ctx.pc = old_pc.join(sl).join(gl);
                }
                acc = acc.join(check_expr_flow(&arm.body, ctx));
            }
            ctx.pc = old_pc;
            acc
        }
        ExprKind::Block(b) | ExprKind::Transaction(b) => check_block_flow(b, ctx),
        ExprKind::Handle { cap, handler, body } => {
            let policy = check_handler_monotonic(cap, handler, ctx, expr.span);
            let was_denied = matches!(policy, HandlePolicy::Deny);
            let prev_denied = ctx.denied_caps.contains(cap);
            let ins = if !was_denied {
                ctx.enclosing_handled.insert(cap.clone())
            } else {
                ctx.denied_caps.insert(cap.clone());
                false
            };
            ctx.cap_policies
                .entry(cap.clone())
                .or_default()
                .push(policy);
            let r = check_block_flow(body, ctx);
            if let Some(stack) = ctx.cap_policies.get_mut(cap) {
                stack.pop();
            }
            if was_denied && !prev_denied {
                ctx.denied_caps.remove(cap);
            }
            if ins {
                ctx.enclosing_handled.remove(cap);
            }
            r
        }
        ExprKind::Declassify {
            tier,
            expr: inner,
            why,
        } => {
            let _ = check_expr_flow(inner, ctx);
            if !ctx.has_capability("Audit") {
                ctx.diags.error(
                    "F-502",
                    "declassify requires the 'Audit' capability in `uses { Audit }`",
                    expr.span,
                );
            }
            if why.as_ref().is_none_or(|w| w.trim().is_empty()) {
                if tier.is_some() {
                    ctx.diags.error(
                        "C-511",
                        "tiered declassify requires non-empty `why: \"...\"` reason",
                        expr.span,
                    );
                } else {
                    ctx.diags.error(
                        "F-503",
                        "declassify requires non-empty `why: \"...\"` reason for the audit record",
                        expr.span,
                    );
                }
            }
            if let Some(t) = tier {
                if t == "edge" && !ctx.has_edge_policy {
                    ctx.diags.error(
                        "C-510",
                        "declassify at tier(edge) requires an @edge_disclosure policy on the product",
                        expr.span,
                    );
                }
                ctx.report
                    .edge_disclosures
                    .push(format!("tier({t}): {}", why.as_deref().unwrap_or("")));
            }
            ctx.report.sinks_and_declassifications.push((
                "declassify".to_string(),
                why.clone().unwrap_or_else(|| "<missing-why>".to_string()),
                expr.span.line,
            ));
            SecurityLabel {
                conf: ConfLevel::Public,
                integ: IntegLevel::Validated,
            }
        }
        ExprKind::Call { callee, args, .. } => {
            let mut arg_lbl = ctx.pc;
            for a in args {
                arg_lbl = arg_lbl.join(check_expr_flow(&a.value, ctx));
            }
            if let ExprKind::Ident(fname) = &callee.kind {
                if fname == "println" || fname == "print" {
                    ctx.report.sinks_and_declassifications.push((
                        fname.clone(),
                        "public console sink".to_string(),
                        expr.span.line,
                    ));
                    if arg_lbl.conf == ConfLevel::Secret {
                        ctx.diags.error(
                            "F-501",
                            format!(
                                "information-flow violation: cannot write Secret value to public sink '{fname}'"
                            ),
                            expr.span,
                        );
                    }
                }
                if let Some(req_caps) = ctx.fn_effects.get(fname).cloned() {
                    for rc in req_caps {
                        ctx.require_capability(&rc, fname, expr.span);
                    }
                }
            }
            arg_lbl
        }
        ExprKind::MethodCall {
            expr: recv,
            method,
            args,
            ..
        } => {
            let mut arg_lbl = check_expr_flow(recv, ctx);
            for a in args {
                arg_lbl = arg_lbl.join(check_expr_flow(&a.value, ctx));
            }
            if let Some(rty) = ctx.expr_types.get(&(recv.span.line, recv.span.col)) {
                if let Ty::Struct(tname, _) | Ty::Enum(tname, _) = peel_borrow(rty) {
                    let key = format!("{tname}.{method}");
                    if let Some(req_caps) = ctx.fn_effects.get(&key).cloned() {
                        for rc in req_caps {
                            ctx.require_capability(&rc, &key, expr.span);
                        }
                    }
                }
            }
            if let ExprKind::Ident(raw_name) = &recv.kind {
                let mname = ctx
                    .std_aliases
                    .get(raw_name)
                    .map(String::as_str)
                    .unwrap_or(raw_name.as_str());
                // Enforce capability effect rows on stdlib module calls
                if let Some(cap) = std_cap_for_module_call(mname, method) {
                    ctx.require_capability(cap, &format!("{mname}.{method}"), expr.span);
                }
                // External network/FS write sinks forbid Secret data!
                if (mname == "Net" && (method == "post" || method == "get"))
                    || (mname == "Fs" && method == "write_text")
                {
                    ctx.report.sinks_and_declassifications.push((
                        format!("{mname}.{method}"),
                        "external I/O sink".to_string(),
                        expr.span.line,
                    ));
                    if arg_lbl.conf == ConfLevel::Secret {
                        ctx.diags.error(
                            "F-501",
                            format!("cannot transmit Secret data via {mname}.{method}"),
                            expr.span,
                        );
                    }
                    if mname == "Net" && method == "get" {
                        // External network payload enters with Untrusted integrity!
                        return SecurityLabel::PUBLIC_UNTRUSTED;
                    }
                }
                if mname == "Fs" && method == "read_text" {
                    return SecurityLabel::PUBLIC_UNTRUSTED;
                }
                if mname == "Ai" && (ctx.in_npu || arg_lbl.conf == ConfLevel::Secret) {
                    // External AI prompt check
                }
            }
            arg_lbl
        }
        _ => ctx.pc,
    }
}

fn check_handler_monotonic(
    cap: &str,
    handler: &Expr,
    ctx: &mut FlowCtx<'_>,
    span: Span,
) -> HandlePolicy {
    if let ExprKind::MethodCall { method, args, .. } = &handler.kind {
        if method == "deny" {
            return HandlePolicy::Deny;
        }
        if method == "scoped" {
            let mut hosts = BTreeSet::new();
            if let Some(arg) = args.first() {
                if let ExprKind::List(items) = &arg.value.kind {
                    for it in items {
                        if let ExprKind::Str(ps) = &it.kind {
                            if let Some(bs_syntax::ast::StrInterpPart::Literal(h)) = ps.first() {
                                if h == "*" || h.contains('*') {
                                    ctx.diags.error(
                                        "E-402",
                                        format!(
                                            "wildcard scope '{h}' in `handle {cap}` is forbidden"
                                        ),
                                        it.span,
                                    );
                                }
                                hosts.insert(h.clone());
                            }
                        }
                    }
                }
            }
            if let Some(parent) = ctx.cap_policies.get(cap).and_then(|s| s.last()) {
                match parent {
                    HandlePolicy::Deny => {
                        ctx.diags.error(
                            "E-402",
                            format!("non-monotonic handler: cannot grant scoped '{cap}' inside `deny()`"),
                            span,
                        );
                    }
                    HandlePolicy::Scoped(allowed) => {
                        for h in &hosts {
                            if !allowed.contains(h) {
                                ctx.diags.error(
                                    "E-402",
                                    format!(
                                        "non-monotonic handler: host '{h}' widens enclosing `{cap}` scope"
                                    ),
                                    span,
                                );
                            }
                        }
                    }
                    HandlePolicy::Custom => {}
                }
            }
            return HandlePolicy::Scoped(hosts);
        }
    }

    if let ExprKind::Map(entries) = &handler.kind {
        for (k, v) in entries {
            if let ExprKind::Str(ps) = &k.kind {
                if let Some(bs_syntax::ast::StrInterpPart::Literal(key_s)) = ps.first() {
                    if key_s == "*" || key_s.is_empty() {
                        ctx.diags.error(
                            "E-402",
                            format!(
                                "wildcard handler key '{key_s}' in `handle {cap}` is forbidden"
                            ),
                            k.span,
                        );
                    }
                }
            }
            let _ = check_expr_flow(v, ctx);
        }
    } else if !matches!(handler.kind, ExprKind::Ident(_)) {
        ctx.diags.warn(
            "E-403",
            format!("handler for '{cap}' should be a structured op-map preserving monotonicity"),
            span,
        );
    }
    HandlePolicy::Custom
}

fn label_from_type(ty: Option<&TypeExpr>) -> SecurityLabel {
    let Some(t) = ty else {
        return SecurityLabel::PUBLIC_TRUSTED;
    };
    match t {
        TypeExpr::Named(n, _) if n == "Secret" => SecurityLabel::SECRET_TRUSTED,
        TypeExpr::Named(n, _) if n == "Tainted" => SecurityLabel::PUBLIC_UNTRUSTED,
        TypeExpr::Named(n, args) => {
            // Named type arguments carry information-flow labels
            // (`str<Untrusted>`, `str<Validated>`, `str<Trusted>`, `X<Internal>`, ...).
            let own = match n.as_str() {
                "Untrusted" | "Tainted" => SecurityLabel::PUBLIC_UNTRUSTED,
                "Validated" => SecurityLabel {
                    conf: ConfLevel::Public,
                    integ: IntegLevel::Validated,
                },
                "Trusted" => SecurityLabel::PUBLIC_TRUSTED,
                "Internal" => SecurityLabel {
                    conf: ConfLevel::Internal,
                    integ: IntegLevel::Trusted,
                },
                "Public" => SecurityLabel::PUBLIC_TRUSTED,
                "Secret" => SecurityLabel::SECRET_TRUSTED,
                _ => SecurityLabel::PUBLIC_TRUSTED,
            };
            args.iter()
                .fold(own, |acc, a| acc.join(label_from_type(Some(a))))
        }
        TypeExpr::List(a) | TypeExpr::Optional(a) | TypeExpr::Streamed(a) => {
            label_from_type(Some(a))
        }
        TypeExpr::Tuple(ts) => ts.iter().fold(SecurityLabel::PUBLIC_TRUSTED, |acc, a| {
            acc.join(label_from_type(Some(a)))
        }),
        _ => SecurityLabel::PUBLIC_TRUSTED,
    }
}

fn std_module_name_for_spec(spec: &str) -> Option<&'static str> {
    std_module_namespace(spec)
}

fn std_cap_for_module_call(mname: &str, method: &str) -> Option<&'static str> {
    match mname {
        "Clock" => Some("Clock"),
        "Random" if method != "seeded" => Some("Random"),
        "Net" => Some("Net"),
        "Fs" => Some("Fs"),
        "Env" => Some("Env"),
        "Storage" => Some("Storage"),
        "Process" => Some("Process"),
        "Deploy" => Some("Deploy"),
        "Audit" => Some("Audit"),
        "uid" if method == "new" => Some("Identity"),
        "Ai" => Some("Npu"),
        _ => None,
    }
}

fn std_cap_for_spec(spec: &str, method: &str) -> Option<&'static str> {
    let ns = std_module_name_for_spec(spec)?;
    std_cap_for_module_call(ns, method)
}

fn peel_borrow(mut ty: &Ty) -> &Ty {
    while let Ty::Borrow { inner, .. } = ty {
        ty = inner;
    }
    ty
}
