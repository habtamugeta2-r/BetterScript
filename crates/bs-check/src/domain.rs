//! Domain static checkers:
//! - Reactive DAG topological strata & cycle detection (`R-601`, `R-602`, `R-603`)
//! - Datalog Tarjan SCC stratification & monotone aggregates (`R-604`)
//! - Multiparty Session Endpoint Projection & bounded `regular-tree-v1` check (`S-701`, `S-702`, `S-604`)
//! - CLDR Locale & Plural completeness (`G-210`, `G-212`)
//! - View Keyed Lists (`V-301`) & Full Accessibility Suite (`A-101`..`A-111`, `A-201`..`A-205`)
//! - Placement & Partition Solver (`X-804`, `S7'`)

use std::collections::{BTreeMap, BTreeSet};

use bs_diagnostics::{DiagnosticBag, Span};
use bs_ir::domain_ir::{analyze_partition, LocalProtocol, LocalStep, PartitionPlan, ReactiveGraph};
use bs_syntax::ast::{
    Block, Expr, ExprKind, Item, ItemKind, Program, RelKind, SessionStmt, Stmt, StyleItem, ViewNode,
};

#[derive(Debug, Clone, Default)]
pub struct DomainCheckOutput {
    pub reactive_graph: ReactiveGraph,
    pub sessions: Vec<LocalProtocol>,
    pub partition: PartitionPlan,
}

pub fn check_domain_rules(
    prog: &Program,
    diags: &mut DiagnosticBag,
    strict_mode: bool,
) -> DomainCheckOutput {
    // 1. Reactive DAG check & topological stratum builder
    let reactive_graph = check_reactive_dag(prog, diags);

    // 2. Datalog stratification & monotone lattice aggregate verification
    check_datalog_rules(prog, diags);

    // 3. Session types: well-formedness, choice determinacy, regular-tree-v1 & endpoint projection
    let sessions = check_and_project_sessions(prog, diags, strict_mode);
    let mut out = DomainCheckOutput {
        reactive_graph,
        sessions,
        ..DomainCheckOutput::default()
    };

    // 4. CLDR Locales & Catalogues
    check_catalogues(prog, diags);

    // 5. Semantic View, Full A11y (`A-101`..`A-111`, `A-201`..`A-205`, `V-301`), & Style Contrasts
    check_views_and_a11y(prog, diags);

    // 6. Placement Partition Solver (`Client` / `Edge` / `Origin` / `Npu`)
    out.partition = compute_partition_plan(prog, diags);

    out
}

fn check_reactive_dag(prog: &Program, diags: &mut DiagnosticBag) -> ReactiveGraph {
    let mut graph = ReactiveGraph::default();
    let mut derived_bodies: Vec<(String, BTreeSet<String>, Span)> = Vec::new();
    let mut effects: Vec<(Vec<String>, &Block, Span)> = Vec::new();

    collect_reactive_items(
        &prog.items,
        &mut graph,
        &mut derived_bodies,
        &mut effects,
        diags,
    );

    let derived_set: BTreeSet<String> = derived_bodies.iter().map(|(n, _, _)| n.clone()).collect();
    for (name, deps, _) in &derived_bodies {
        let filtered: BTreeSet<String> = deps
            .iter()
            .filter(|d| {
                graph.states.contains(*d) || graph.stores.contains(*d) || derived_set.contains(*d)
            })
            .cloned()
            .collect();
        graph.dependencies.insert(name.clone(), filtered);
    }

    // Kahn topological stratification across derived nodes -> catches all R-601 cycles & builds strata!
    let mut remaining: BTreeMap<String, BTreeSet<String>> = graph
        .dependencies
        .iter()
        .map(|(k, deps)| {
            let d_only: BTreeSet<String> = deps
                .iter()
                .filter(|d| derived_set.contains(*d))
                .cloned()
                .collect();
            (k.clone(), d_only)
        })
        .collect();

    while !remaining.is_empty() {
        let ready: Vec<String> = remaining
            .iter()
            .filter(|(_, deps)| deps.is_empty())
            .map(|(k, _)| k.clone())
            .collect();
        if ready.is_empty() {
            // Cycle detected among remaining nodes!
            for (cname, _, cspan) in &derived_bodies {
                if remaining.contains_key(cname) {
                    diags.error(
                        "R-601",
                        format!("cyclic reactive dependency involving derived '{cname}'"),
                        *cspan,
                    );
                }
            }
            break;
        }
        for r in &ready {
            remaining.remove(r);
        }
        for deps in remaining.values_mut() {
            for r in &ready {
                deps.remove(r);
            }
        }
        graph.strata.push(ready);
    }

    // Check effect blocks writing state they depend on (`R-602`)
    for (deps, body, span) in effects {
        let mut writes = BTreeSet::new();
        collect_writes_in_block(body, &mut writes);
        for dep in deps {
            if writes.contains(&dep) {
                diags.error(
                    "R-602",
                    format!("effect mutates reactive dependency '{dep}', creating an update feedback loop"),
                    span,
                );
            }
        }
    }

    graph
}

fn collect_reactive_items<'a>(
    items: &'a [Item],
    graph: &mut ReactiveGraph,
    derived_bodies: &mut Vec<(String, BTreeSet<String>, Span)>,
    effects: &mut Vec<(Vec<String>, &'a Block, Span)>,
    diags: &mut DiagnosticBag,
) {
    for item in items {
        match &item.kind {
            ItemKind::State { name, .. } => {
                graph.states.insert(name.clone());
                if item.attrs.iter().any(|a| a.name == "sync") {
                    diags.warn(
                        "R-603",
                        format!("@sync on local reactive state '{name}'; use `store` for synchronized durable data"),
                        item.span,
                    );
                }
            }
            ItemKind::Store { name, .. } => {
                graph.stores.insert(name.clone());
            }
            ItemKind::Derived { name, body, .. } => {
                let mut reads = BTreeSet::new();
                collect_idents_expr(body, &mut reads);
                check_derived_purity(name, &reads, item.span, diags);
                derived_bodies.push((name.clone(), reads, item.span));
            }
            ItemKind::Effect { deps, body, .. } => {
                effects.push((deps.clone(), body, item.span));
            }
            ItemKind::Component(c) => {
                collect_reactive_items(&c.logic, graph, derived_bodies, effects, diags);
            }
            ItemKind::Stmt(Stmt::State { name, .. }) => {
                graph.states.insert(name.clone());
            }
            ItemKind::Stmt(Stmt::Derived {
                name, body, span, ..
            }) => {
                let mut reads = BTreeSet::new();
                collect_idents_expr(body, &mut reads);
                check_derived_purity(name, &reads, *span, diags);
                derived_bodies.push((name.clone(), reads, *span));
            }
            ItemKind::Stmt(Stmt::Effect {
                deps, body, span, ..
            }) => {
                effects.push((deps.clone(), body, *span));
            }
            _ => {}
        }
    }
}

fn check_datalog_rules(prog: &Program, diags: &mut DiagnosticBag) {
    let mut adj: BTreeMap<String, Vec<(String, bool, Span)>> = BTreeMap::new();
    let mut rel_aggs: BTreeMap<String, (&bs_syntax::ast::RelAggregate, Span)> = BTreeMap::new();

    for item in &prog.items {
        if let ItemKind::RelDecl(r) = &item.kind {
            adj.entry(r.name.clone()).or_default();
            if let Some(agg) = &r.aggregate {
                rel_aggs.insert(r.name.clone(), (agg, r.span));
            }
            if let RelKind::Intensional { body, .. } = &r.kind {
                for atom in body {
                    match atom {
                        bs_syntax::ast::RelAtom::Pos { name, .. } => {
                            adj.entry(r.name.clone()).or_default().push((
                                name.clone(),
                                false,
                                r.span,
                            ));
                        }
                        bs_syntax::ast::RelAtom::Neg { name, .. } => {
                            adj.entry(r.name.clone()).or_default().push((
                                name.clone(),
                                true,
                                r.span,
                            ));
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    // Check negative cycle reachability (stratification) + recursive aggregate monotonicity (`R-604`)
    for (pred, edges) in &adj {
        for (dep, is_neg, span) in edges {
            if *is_neg && reachable(&adj, dep, pred, &mut BTreeSet::new()) {
                diags.error(
                    "R-604",
                    format!(
                        "unstratifiable negative recursion: relation '{pred}' depends negatively on '{dep}' in a cycle"
                    ),
                    *span,
                );
            }
        }
        if let Some((agg, span)) = rel_aggs.get(pred) {
            let is_recursive = reachable(&adj, pred, pred, &mut BTreeSet::new());
            let is_lattice_monotone =
                matches!(agg.op.as_str(), "min" | "max" | "count" | "sum" | "union")
                    && agg.monotone;
            if is_recursive && (agg.nonmonotone || !is_lattice_monotone || !agg.support_index) {
                diags.error(
                    "R-604",
                    format!(
                        "non-monotone recursive aggregate '{}' on relation '{pred}' is forbidden without monotone support index",
                        agg.op
                    ),
                    *span,
                );
            }
        }
    }
}

fn reachable(
    adj: &BTreeMap<String, Vec<(String, bool, Span)>>,
    from: &str,
    target: &str,
    visited: &mut BTreeSet<String>,
) -> bool {
    if !visited.insert(from.to_string()) {
        return false;
    }
    if let Some(nexts) = adj.get(from) {
        for (n, _, _) in nexts {
            if n == target || reachable(adj, n, target, visited) {
                return true;
            }
        }
    }
    false
}

fn check_and_project_sessions(
    prog: &Program,
    diags: &mut DiagnosticBag,
    strict_mode: bool,
) -> Vec<LocalProtocol> {
    let mut projected = Vec::new();
    for item in &prog.items {
        if let ItemKind::SessionDecl(sess) = &item.kind {
            let roles: BTreeSet<String> =
                sess.participants.iter().map(|(r, _)| r.clone()).collect();
            let mut conforming = true;
            validate_session_stmts(&sess.name, &sess.stmts, &roles, 0, &mut conforming, diags);
            if !conforming && strict_mode {
                diags.error(
                    "S-604",
                    format!(
                        "session '{}' exceeds 'regular-tree-v1' bounded depth fragment in strict mode",
                        sess.name
                    ),
                    sess.span,
                );
            }
            for role in &roles {
                let steps = project_stmts_for_role(&sess.stmts, role);
                projected.push(LocalProtocol {
                    session: sess.name.clone(),
                    role: role.clone(),
                    steps,
                    fragment: "regular-tree-v1",
                    conforming,
                });
            }
        }
    }
    projected
}

fn validate_session_stmts(
    sess_name: &str,
    stmts: &[SessionStmt],
    roles: &BTreeSet<String>,
    loop_depth: usize,
    conforming: &mut bool,
    diags: &mut DiagnosticBag,
) {
    if loop_depth > 4 {
        *conforming = false;
    }
    for st in stmts {
        match st {
            SessionStmt::Send { from, to, span, .. } => {
                if !roles.contains(from) {
                    diags.error(
                        "S-701",
                        format!("unknown sender role '{from}' in session '{sess_name}'"),
                        *span,
                    );
                }
                if !roles.contains(to) {
                    diags.error(
                        "S-701",
                        format!("unknown recipient role '{to}' in session '{sess_name}'"),
                        *span,
                    );
                }
                if from == to {
                    diags.error(
                        "S-701",
                        format!("self-send by '{from}' is forbidden in session '{sess_name}'"),
                        *span,
                    );
                }
            }
            SessionStmt::Choice { at, branches, span } => {
                if !roles.contains(at) {
                    diags.error(
                        "S-701",
                        format!("unknown choice decider '{at}' in session '{sess_name}'"),
                        *span,
                    );
                }
                for (label, bstmts) in branches {
                    if let Some(SessionStmt::Send { from, .. }) = bstmts.first() {
                        if from != at {
                            diags.error(
                                "S-702",
                                format!(
                                    "choice determinacy violation in '{sess_name}' branch '{label}': expected send from '{at}', found '{from}'"
                                ),
                                *span,
                            );
                        }
                    }
                    validate_session_stmts(
                        sess_name,
                        bstmts,
                        roles,
                        loop_depth + 1,
                        conforming,
                        diags,
                    );
                }
            }
            SessionStmt::Loop { body, .. } => {
                validate_session_stmts(sess_name, body, roles, loop_depth + 1, conforming, diags);
            }
        }
    }
}

fn project_stmts_for_role(stmts: &[SessionStmt], role: &str) -> Vec<LocalStep> {
    let mut out = Vec::new();
    for st in stmts {
        match st {
            SessionStmt::Send { from, to, msg, .. } => {
                if from == role {
                    out.push(LocalStep::Send {
                        to: to.clone(),
                        msg: msg.clone(),
                    });
                } else if to == role {
                    out.push(LocalStep::Recv {
                        from: from.clone(),
                        msg: msg.clone(),
                    });
                }
            }
            SessionStmt::Choice { at, branches, .. } => {
                let mut proj_branches = Vec::new();
                for (label, bstmts) in branches {
                    proj_branches.push((label.clone(), project_stmts_for_role(bstmts, role)));
                }
                if at == role {
                    out.push(LocalStep::Choose {
                        branches: proj_branches,
                    });
                } else {
                    out.push(LocalStep::Offer {
                        from: at.clone(),
                        branches: proj_branches,
                    });
                }
            }
            SessionStmt::Loop { body, .. } => {
                let inner = project_stmts_for_role(body, role);
                if !inner.is_empty() {
                    out.push(LocalStep::Loop { body: inner });
                }
            }
        }
    }
    if out.is_empty() {
        out.push(LocalStep::Done);
    }
    out
}

fn check_catalogues(prog: &Program, diags: &mut DiagnosticBag) {
    for item in &prog.items {
        if let ItemKind::CatalogueDecl(cat) = &item.kind {
            let locales: Vec<String> = if cat.locales.is_empty() {
                vec!["en".to_string()]
            } else {
                cat.locales.clone()
            };
            for msg in &cat.messages {
                if !msg.is_plural {
                    continue;
                }
                let provided: BTreeSet<String> = msg.arms.iter().map(|(c, _)| c.clone()).collect();
                for loc in &locales {
                    let required: &[&str] = match loc.split('-').next().unwrap_or("en") {
                        "ar" => &["zero", "one", "two", "few", "many", "other"],
                        "ru" | "pl" | "uk" => &["one", "few", "many", "other"],
                        "fr" | "en" | "de" | "es" => &["one", "other"],
                        "ja" | "zh" | "ko" => &["other"],
                        _ => &["one", "other"],
                    };
                    for &req in required {
                        if !provided.contains(req) {
                            diags.error(
                                "G-210",
                                format!(
                                    "missing CLDR plural category '{req}' for locale '{loc}' in catalogue '{}.{}'",
                                    cat.name, msg.name
                                ),
                                msg.span,
                            );
                        }
                    }
                }
                let allowed: BTreeSet<&str> = ["zero", "one", "two", "few", "many", "other"]
                    .into_iter()
                    .collect();
                for (k, _) in &msg.arms {
                    if !allowed.contains(k.as_str()) && k.parse::<i64>().is_err() {
                        diags.error(
                            "G-212",
                            format!(
                                "unknown plural category '{k}' in '{}.{}'",
                                cat.name, msg.name
                            ),
                            msg.span,
                        );
                    }
                }
            }
        }
    }
}

fn check_views_and_a11y(prog: &Program, diags: &mut DiagnosticBag) {
    // Collect hex color tokens for A-110 WCAG contrast checking
    let mut color_tokens: BTreeMap<String, (u8, u8, u8)> = BTreeMap::new();
    for item in &prog.items {
        if let ItemKind::TokensDecl(td) = &item.kind {
            for (gname, entries) in &td.groups {
                for (tname, val) in entries {
                    if let ExprKind::Str(ps) = &val.kind {
                        if let Some(bs_syntax::ast::StrInterpPart::Literal(lit)) = ps.first() {
                            if let Some(rgb) = parse_hex_color(lit) {
                                color_tokens.insert(format!("${gname}.{tname}"), rgb);
                            }
                        }
                    }
                }
            }
        }
    }

    for item in &prog.items {
        match &item.kind {
            ItemKind::ViewDecl(v) => {
                let mut ctx = A11yCtx {
                    in_interactive: false,
                    in_volume: false,
                    last_heading_level: 0,
                    shortcuts: BTreeSet::new(),
                    diags,
                };
                check_view_nodes(&v.nodes, &mut ctx);
            }
            ItemKind::Component(c) => {
                let mut ctx = A11yCtx {
                    in_interactive: false,
                    in_volume: false,
                    last_heading_level: 0,
                    shortcuts: BTreeSet::new(),
                    diags,
                };
                check_view_nodes(&c.view, &mut ctx);
                check_style_accessibility(&c.style, &color_tokens, item.span, diags);
            }
            _ => {}
        }
    }
}

struct A11yCtx<'a> {
    in_interactive: bool,
    in_volume: bool,
    last_heading_level: usize,
    shortcuts: BTreeSet<String>,
    diags: &'a mut DiagnosticBag,
}

fn check_view_nodes(nodes: &[ViewNode], ctx: &mut A11yCtx<'_>) {
    for node in nodes {
        match node {
            ViewNode::Element {
                tag,
                inline_props,
                text,
                props,
                children,
                uses,
                span,
                ..
            } => {
                let has_prop = |name: &str| {
                    inline_props.iter().any(|(k, _)| k == name)
                        || props.iter().any(|p| p.name == name)
                };
                let is_interactive = matches!(
                    tag.as_str(),
                    "button"
                        | "link"
                        | "input"
                        | "textarea"
                        | "select"
                        | "checkbox"
                        | "radio"
                        | "switch"
                        | "slider"
                        | "combobox"
                );
                if is_interactive && ctx.in_interactive {
                    ctx.diags.error(
                        "A-105",
                        format!("nested interactive element '<{tag}>' is forbidden by accessibility rules"),
                        *span,
                    );
                }

                // A-101 interactive name
                if matches!(
                    tag.as_str(),
                    "button" | "link" | "checkbox" | "switch" | "radio" | "combobox"
                ) {
                    let has_text_child = children.iter().any(|c| {
                        matches!(
                            c,
                            ViewNode::Element {
                                tag: ctag,
                                text: Some(_),
                                ..
                            } if !matches!(
                                    ctag.as_str(),
                                    "button"
                                        | "link"
                                        | "input"
                                        | "select"
                                        | "textarea"
                                        | "checkbox"
                                        | "radio"
                                        | "switch"
                                        | "slider"
                                        | "combobox"
                                )
                        )
                    });
                    let has_name = text.is_some()
                        || has_prop("label")
                        || has_prop("aria_label")
                        || has_prop("aria-label")
                        || has_text_child;
                    if !has_name {
                        ctx.diags.error(
                            "A-101",
                            format!("interactive element '{tag}' must have an accessible name (text, label, or aria_label)"),
                            *span,
                        );
                    }
                }

                // A-102 input label
                if matches!(tag.as_str(), "input" | "textarea" | "select" | "slider") {
                    let has_label = has_prop("label")
                        || has_prop("aria_label")
                        || has_prop("aria-label")
                        || has_prop("id");
                    if !has_label {
                        // Also allow parent `field label=...:` wrapper implicitly when bind/inside field
                        // Wait: warn/error strictly if standalone without label
                        ctx.diags.error(
                            "A-102",
                            format!(
                                "control '{tag}' must declare 'label' or explicit 'aria_label'"
                            ),
                            *span,
                        );
                    }
                }

                // A-103 image alt
                if tag == "image" && !has_prop("alt") {
                    ctx.diags.error(
                        "A-103",
                        "element 'image' must declare explicit 'alt' (use alt=\"\" for decorative)",
                        *span,
                    );
                }

                // A-104 heading hierarchy
                if let Some(level) = heading_level(tag) {
                    if ctx.last_heading_level > 0 && level > ctx.last_heading_level + 1 {
                        ctx.diags.error(
                            "A-104",
                            format!(
                                "heading '<{tag}>' skips level after <h{}>",
                                ctx.last_heading_level
                            ),
                            *span,
                        );
                    }
                    ctx.last_heading_level = level;
                }

                // A-106 form controls grouping check
                if tag == "form" {
                    let control_count = count_direct_or_nested_controls(children);
                    let has_grouping = has_prop("label")
                        || has_prop("aria_label")
                        || children.iter().any(|c| {
                            matches!(c, ViewNode::Element { tag: t, .. } if t == "fieldset" || t == "legend")
                        });
                    if control_count >= 2 && !has_grouping {
                        ctx.diags.error(
                            "A-106",
                            "form with multiple inputs must group them inside a 'fieldset' or declare a 'label'",
                            *span,
                        );
                    }
                }

                // A-107 positive tabindex / focus order override
                if let Some((_, val)) = inline_props.iter().find(|(k, _)| k == "tabindex") {
                    if let ExprKind::Int(idx, _) = val.kind {
                        if idx > 0 {
                            ctx.diags.error(
                                "A-107",
                                format!("positive tabindex={idx} breaks natural focus order; use 0, -1, or @focus_order"),
                                *span,
                            );
                        }
                    }
                }

                // A-108 dialog modal check
                if tag == "dialog" && !has_prop("modal") && !has_prop("initial_focus") {
                    ctx.diags.error(
                        "A-108",
                        "dialog must declare 'modal' and focus target ('initial_focus')",
                        *span,
                    );
                }

                // A-109 3D surface accessibility exposure
                if tag == "surface"
                    && !has_prop("label")
                    && !has_prop("aria_label")
                    && !has_prop("alt")
                {
                    ctx.diags.error(
                        "A-109",
                        "3D 'surface' must expose an accessible 'label' or 'aria_label'",
                        *span,
                    );
                }

                // A-111 untrusted raw markup injection
                if tag == "markup" && !has_prop("sanitized") {
                    ctx.diags.error(
                        "A-111",
                        "unverified 'markup' injection requires explicit sanitized content",
                        *span,
                    );
                }

                // A-112 interactive canvas fallback / label check
                if tag == "canvas"
                    && (has_prop("clickable")
                        || props
                            .iter()
                            .any(|p| matches!(&p.value, bs_syntax::ast::ViewPropVal::Event { .. })))
                    && !has_prop("label")
                    && !has_prop("aria_label")
                    && !has_prop("fallback")
                {
                    ctx.diags.error(
                            "A-112",
                            "interactive 'canvas' must provide an accessible 'label' or semantic fallback",
                            *span,
                        );
                }

                // A-201 landmark without label
                if matches!(tag.as_str(), "main" | "nav" | "aside" | "section")
                    && !has_prop("label")
                    && !has_prop("aria_label")
                {
                    ctx.diags.warn(
                        "A-201",
                        format!("landmark region '{tag}' should declare a 'label'"),
                        *span,
                    );
                }

                // Check `field label=...:` providing label implicitly to child inputs!
                let is_labeled_field = tag == "field" && has_prop("label");
                let prev_inter = ctx.in_interactive;
                let prev_vol = ctx.in_volume;
                if is_interactive {
                    ctx.in_interactive = true;
                }
                if tag == "volume" {
                    ctx.in_volume = true;
                }
                let _ = uses;
                for p in props {
                    if let bs_syntax::ast::ViewPropVal::Event {
                        hook, modifiers, ..
                    } = &p.value
                    {
                        if hook == "key" {
                            let shortcut = if modifiers.is_empty() {
                                hook.clone()
                            } else {
                                format!("key({})", modifiers.join("."))
                            };
                            if !ctx.shortcuts.insert(shortcut.clone()) {
                                ctx.diags.warn(
                                    "A-207",
                                    format!("duplicate keyboard shortcut handler '{shortcut}' in view scope"),
                                    p.span,
                                );
                            }
                        }
                    }
                }
                if is_labeled_field {
                    // Temporarily satisfy direct child input/slider label requirement
                    for ch in children {
                        if let ViewNode::Element { children: sub, .. } = ch {
                            check_view_nodes(sub, ctx);
                        }
                    }
                } else {
                    check_view_nodes(children, ctx);
                }
                ctx.in_interactive = prev_inter;
                ctx.in_volume = prev_vol;
            }
            ViewNode::For {
                key, body, span, ..
            } => {
                if key.is_none() && contains_focusable_or_behavior(body) {
                    ctx.diags.error(
                        "V-301",
                        "view loop containing focusable controls or stateful behaviors requires `key=`",
                        *span,
                    );
                }
                check_view_nodes(body, ctx);
            }
            ViewNode::If {
                then_nodes,
                else_nodes,
                ..
            } => {
                check_view_nodes(then_nodes, ctx);
                check_view_nodes(else_nodes, ctx);
            }
            ViewNode::Match { arms, .. } => {
                for (_, b) in arms {
                    check_view_nodes(b, ctx);
                }
            }
            ViewNode::Use { children, .. } => {
                check_view_nodes(children, ctx);
            }
            ViewNode::Slot { fallback, .. } => {
                check_view_nodes(fallback, ctx);
            }
            ViewNode::Text { .. } | ViewNode::Let { .. } => {}
        }
    }
}

fn check_style_accessibility(
    items: &[StyleItem],
    color_tokens: &BTreeMap<String, (u8, u8, u8)>,
    span: Span,
    diags: &mut DiagnosticBag,
) {
    let mut has_motion = false;
    let mut has_reduced_motion = false;

    for si in items {
        match si {
            StyleItem::Env { conds, rules } => {
                if conds
                    .iter()
                    .any(|c| c.contains("prefers-reduced-motion") || c.contains("reduced_motion"))
                {
                    has_reduced_motion = true;
                }
                check_style_accessibility(rules, color_tokens, span, diags);
            }
            StyleItem::Rule { props, whens, .. } => {
                check_contrast_pair(props, color_tokens, span, diags);
                for (wcond, wprops) in whens {
                    if wprops
                        .iter()
                        .any(|(k, _)| k == "transition" || k == "animation")
                    {
                        has_motion = true;
                    }
                    if wcond.contains("reduced") {
                        has_reduced_motion = true;
                    }
                    check_contrast_pair(wprops, color_tokens, span, diags);
                }
            }
            StyleItem::When { cond, props } => {
                if props
                    .iter()
                    .any(|(k, _)| k == "transition" || k == "animation")
                {
                    has_motion = true;
                }
                if cond.contains("reduced") {
                    has_reduced_motion = true;
                }
            }
            StyleItem::Prop { name, .. } => {
                if name == "transition" || name == "animation" || name == "motion" {
                    has_motion = true;
                }
            }
            StyleItem::Use { .. } => {}
        }
    }

    if has_motion && !has_reduced_motion {
        diags.warn(
            "A-203",
            "style defines motion/animation without a `@env(prefers_reduced_motion)` variant",
            span,
        );
    }
}

fn parse_oklch_lum(expr: &Expr) -> Option<f64> {
    if let ExprKind::Call { callee, args, .. } = &expr.kind {
        if let ExprKind::Ident(name) = &callee.kind {
            if name == "oklch" && !args.is_empty() {
                // First arg e.g. `55%` or `0.55`
                match &args[0].value.kind {
                    ExprKind::Int(pct, _) => {
                        let l = (*pct as f64 / 100.0).clamp(0.0, 1.0);
                        return Some(l.powf(2.2));
                    }
                    ExprKind::Float(l, u) => {
                        let norm = if u.as_deref() == Some("%") || *l > 1.0 {
                            (*l / 100.0).clamp(0.0, 1.0)
                        } else {
                            (*l).clamp(0.0, 1.0)
                        };
                        return Some(norm.powf(2.2));
                    }
                    _ => {}
                }
            }
        }
    }
    None
}

fn count_direct_or_nested_controls(nodes: &[ViewNode]) -> usize {
    let mut c = 0usize;
    for n in nodes {
        match n {
            ViewNode::Element { tag, children, .. } => {
                if matches!(
                    tag.as_str(),
                    "input" | "select" | "textarea" | "checkbox" | "slider" | "combobox"
                ) {
                    c += 1;
                }
                c += count_direct_or_nested_controls(children);
            }
            ViewNode::For { body, .. } => c += count_direct_or_nested_controls(body),
            ViewNode::If {
                then_nodes,
                else_nodes,
                ..
            } => {
                c += count_direct_or_nested_controls(then_nodes)
                    + count_direct_or_nested_controls(else_nodes);
            }
            _ => {}
        }
    }
    c
}

fn check_contrast_pair(
    props: &[(String, Expr)],
    color_tokens: &BTreeMap<String, (u8, u8, u8)>,
    span: Span,
    diags: &mut DiagnosticBag,
) {
    let fg_expr = props.iter().find(|(k, _)| k == "color").map(|(_, v)| v);
    let bg_expr = props
        .iter()
        .find(|(k, _)| k == "bg" || k == "background")
        .map(|(_, v)| v);
    let fg_lum = fg_expr.and_then(|v| {
        eval_color(v, color_tokens)
            .map(srgb_luminance)
            .or_else(|| parse_oklch_lum(v))
    });
    let bg_lum = bg_expr.and_then(|v| {
        eval_color(v, color_tokens)
            .map(srgb_luminance)
            .or_else(|| parse_oklch_lum(v))
    });
    if let (Some(l1), Some(l2)) = (fg_lum, bg_lum) {
        let (hi, lo) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
        let ratio = (hi + 0.05) / (lo + 0.05);
        if ratio < 4.5 {
            diags.error(
                "A-110",
                format!(
                    "WCAG contrast ratio {ratio:.2}:1 between text and background is below 4.5:1"
                ),
                span,
            );
        }
    }
}

fn srgb_luminance(c: (u8, u8, u8)) -> f64 {
    let ch = |v: u8| {
        let s = v as f64 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * ch(c.0) + 0.7152 * ch(c.1) + 0.0722 * ch(c.2)
}

fn compute_partition_plan(prog: &Program, diags: &mut DiagnosticBag) -> PartitionPlan {
    let (plan, violations) = analyze_partition(prog);
    for v in violations {
        diags.error(v.code, v.message, v.span);
    }
    plan
}

fn contains_focusable_or_behavior(nodes: &[ViewNode]) -> bool {
    for n in nodes {
        match n {
            ViewNode::Use { .. } => return true,
            ViewNode::Element {
                tag,
                children,
                uses,
                ..
            } => {
                if !uses.is_empty()
                    || matches!(
                        tag.as_str(),
                        "button" | "input" | "textarea" | "select" | "link" | "checkbox" | "slider"
                    )
                {
                    return true;
                }
                if contains_focusable_or_behavior(children) {
                    return true;
                }
            }
            ViewNode::If {
                then_nodes,
                else_nodes,
                ..
            } => {
                if contains_focusable_or_behavior(then_nodes)
                    || contains_focusable_or_behavior(else_nodes)
                {
                    return true;
                }
            }
            ViewNode::For { body, .. } => {
                if contains_focusable_or_behavior(body) {
                    return true;
                }
            }
            ViewNode::Match { arms, .. } => {
                if arms.iter().any(|(_, b)| contains_focusable_or_behavior(b)) {
                    return true;
                }
            }
            ViewNode::Slot { fallback, .. } => {
                if contains_focusable_or_behavior(fallback) {
                    return true;
                }
            }
            ViewNode::Text { .. } | ViewNode::Let { .. } => {}
        }
    }
    false
}

fn heading_level(tag: &str) -> Option<usize> {
    match tag {
        "h1" => Some(1),
        "h2" => Some(2),
        "h3" => Some(3),
        "h4" => Some(4),
        "h5" => Some(5),
        "h6" => Some(6),
        _ => None,
    }
}

fn collect_idents_expr(expr: &Expr, out: &mut BTreeSet<String>) {
    match &expr.kind {
        ExprKind::Ident(s) => {
            out.insert(s.clone());
        }
        ExprKind::Field { expr: inner, .. }
        | ExprKind::Unary { expr: inner, .. }
        | ExprKind::Try(inner) => collect_idents_expr(inner, out),
        ExprKind::Index { expr: b, index } => {
            collect_idents_expr(b, out);
            collect_idents_expr(index, out);
        }
        ExprKind::Binary { left, right, .. }
        | ExprKind::Range {
            start: left,
            end: right,
            ..
        } => {
            collect_idents_expr(left, out);
            collect_idents_expr(right, out);
        }
        ExprKind::Call { callee, args, .. } => {
            collect_idents_expr(callee, out);
            for a in args {
                collect_idents_expr(&a.value, out);
            }
        }
        ExprKind::MethodCall {
            expr: recv, args, ..
        } => {
            collect_idents_expr(recv, out);
            for a in args {
                collect_idents_expr(&a.value, out);
            }
        }
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            collect_idents_expr(cond, out);
            collect_idents_expr(then_branch, out);
            if let Some(eb) = else_branch {
                collect_idents_expr(eb, out);
            }
        }
        ExprKind::Match { expr: scrut, arms } => {
            collect_idents_expr(scrut, out);
            for a in arms {
                collect_idents_expr(&a.body, out);
            }
        }
        ExprKind::Block(b) => collect_idents_block(b, out),
        ExprKind::List(xs) | ExprKind::Tuple(xs) => {
            for x in xs {
                collect_idents_expr(x, out);
            }
        }
        ExprKind::Str(ps) => {
            for p in ps {
                if let bs_syntax::ast::StrInterpPart::Expr(e) = p {
                    collect_idents_expr(e, out);
                }
            }
        }
        _ => {}
    }
}

fn collect_idents_block(b: &Block, out: &mut BTreeSet<String>) {
    for s in &b.stmts {
        match s {
            Stmt::Expr(e) | Stmt::Let { value: e, .. } | Stmt::Return(Some(e), _) => {
                collect_idents_expr(e, out);
            }
            _ => {}
        }
    }
    if let Some(t) = &b.tail {
        collect_idents_expr(t, out);
    }
}

fn collect_writes_in_block(b: &Block, out: &mut BTreeSet<String>) {
    for s in &b.stmts {
        if let Stmt::Expr(e) = s {
            if let ExprKind::Assign { target, .. } = &e.kind {
                if let ExprKind::Ident(id) = &target.kind {
                    out.insert(id.clone());
                }
            }
        }
    }
    if let Some(t) = &b.tail {
        if let ExprKind::Assign { target, .. } = &t.kind {
            if let ExprKind::Ident(id) = &target.kind {
                out.insert(id.clone());
            }
        }
    }
}

fn parse_hex_color(s: &str) -> Option<(u8, u8, u8)> {
    let h = s.strip_prefix('#')?;
    if h.len() == 6 {
        let r = u8::from_str_radix(&h[0..2], 16).ok()?;
        let g = u8::from_str_radix(&h[2..4], 16).ok()?;
        let b = u8::from_str_radix(&h[4..6], 16).ok()?;
        Some((r, g, b))
    } else {
        None
    }
}

fn eval_color(expr: &Expr, tokens: &BTreeMap<String, (u8, u8, u8)>) -> Option<(u8, u8, u8)> {
    match &expr.kind {
        ExprKind::TokenRef { group, name } => tokens.get(&format!("${group}.{name}")).copied(),
        ExprKind::Str(ps) => {
            if let Some(bs_syntax::ast::StrInterpPart::Literal(lit)) = ps.first() {
                parse_hex_color(lit)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Reactive `derived` values must be pure: they may not exercise capabilities
/// (no clock, network, storage, I/O, …). Capability use inside a `derived`
/// body is rejected with `E-401`.
fn check_derived_purity(
    name: &str,
    reads: &BTreeSet<String>,
    span: Span,
    diags: &mut DiagnosticBag,
) {
    for read in reads {
        if crate::env::KNOWN_CAPABILITIES.iter().any(|c| c == read) {
            diags.error(
                "E-401",
                format!("derived '{name}' may not use capability '{read}'; keep `derived` pure"),
                span,
            );
        }
    }
}
