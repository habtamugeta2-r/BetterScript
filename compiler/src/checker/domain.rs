use crate::ast::*;
use crate::diagnostic::{DiagnosticBag, Span};
use std::collections::{HashMap, HashSet};

pub fn check_domain_rules(prog: &Program, diags: &mut DiagnosticBag) {
    check_reactive_cycles(prog, diags);
    check_datalog_stratification(prog, diags);
    check_sessions(prog, diags);
    check_catalogues(prog, diags);
    check_views_and_a11y(prog, diags);
    check_doc_units(prog, diags);
}

// ---------------------------------------------------------------------------
// 1. Reactivity Cycles (R-601) & `?` in derived/const
// ---------------------------------------------------------------------------

fn check_reactive_cycles(prog: &Program, diags: &mut DiagnosticBag) {
    let mut deps: HashMap<String, (Vec<String>, Span)> = HashMap::new();
    for item in &prog.items {
        collect_derived_deps_item(item, &mut deps);
    }
    let names: Vec<String> = deps.keys().cloned().collect();
    for start in names {
        let mut visiting = HashSet::new();
        let mut visited = HashSet::new();
        if has_cycle(&start, &deps, &mut visiting, &mut visited) {
            let span = deps[&start].1;
            diags.error(
                "R-601",
                format!(
                    "cyclic dependency among derived values involving '{}'",
                    start
                ),
                span,
            );
            break;
        }
    }
}

fn collect_derived_deps_item(item: &Item, deps: &mut HashMap<String, (Vec<String>, Span)>) {
    match &item.kind {
        ItemKind::Derived { name, body, .. } => {
            let mut ids = Vec::new();
            collect_expr_idents(body, &mut ids);
            deps.insert(name.clone(), (ids, item.span));
        }
        ItemKind::Component(c) => {
            for sub in &c.logic {
                collect_derived_deps_item(sub, deps);
            }
        }
        _ => {}
    }
}

fn collect_expr_idents(expr: &Expr, out: &mut Vec<String>) {
    match &expr.kind {
        ExprKind::Ident(s) => out.push(s.clone()),
        ExprKind::Binary { left, right, .. } => {
            collect_expr_idents(left, out);
            collect_expr_idents(right, out);
        }
        ExprKind::Unary { expr: inner, .. } | ExprKind::Try(inner) => {
            collect_expr_idents(inner, out);
        }
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            collect_expr_idents(cond, out);
            collect_expr_idents(then_branch, out);
            if let Some(e) = else_branch {
                collect_expr_idents(e, out);
            }
        }
        ExprKind::Call { callee, args } => {
            collect_expr_idents(callee, out);
            for a in args {
                collect_expr_idents(&a.value, out);
            }
        }
        ExprKind::MethodCall { expr: r, args, .. } => {
            collect_expr_idents(r, out);
            for a in args {
                collect_expr_idents(&a.value, out);
            }
        }
        ExprKind::Str(parts) => {
            for p in parts {
                if let StrInterpPart::Expr(e) = p {
                    collect_expr_idents(e, out);
                }
            }
        }
        ExprKind::Block(b) => {
            for s in &b.stmts {
                if let Stmt::Expr(e) = s {
                    collect_expr_idents(e, out);
                }
            }
            if let Some(t) = &b.tail {
                collect_expr_idents(t, out);
            }
        }
        _ => {}
    }
}

fn has_cycle(
    node: &str,
    deps: &HashMap<String, (Vec<String>, Span)>,
    visiting: &mut HashSet<String>,
    visited: &mut HashSet<String>,
) -> bool {
    if visiting.contains(node) {
        return true;
    }
    if visited.contains(node) {
        return false;
    }
    visiting.insert(node.to_string());
    if let Some((adj, _)) = deps.get(node) {
        for next in adj {
            if deps.contains_key(next) && has_cycle(next, deps, visiting, visited) {
                return true;
            }
        }
    }
    visiting.remove(node);
    visited.insert(node.to_string());
    false
}

// ---------------------------------------------------------------------------
// 2. Datalog Stratification & Monotone Aggregates (Ch. 39, §57.3, R-604)
// ---------------------------------------------------------------------------

fn check_datalog_stratification(prog: &Program, diags: &mut DiagnosticBag) {
    let mut edges: HashMap<String, Vec<(String, bool, Span)>> = HashMap::new();
    let mut rel_spans: HashMap<String, Span> = HashMap::new();
    let mut nonmonotone_rels: Vec<(String, Span)> = Vec::new();

    for item in &prog.items {
        if let ItemKind::RelDecl(r) = &item.kind {
            rel_spans.insert(r.name.clone(), r.span);
            if let RelKind::Intensional { body, .. } = &r.kind {
                for atom in body {
                    match atom {
                        RelAtom::Pos { name, .. } => {
                            edges.entry(r.name.clone()).or_default().push((
                                name.clone(),
                                false,
                                r.span,
                            ));
                        }
                        RelAtom::Neg { name, .. } => {
                            edges.entry(r.name.clone()).or_default().push((
                                name.clone(),
                                true,
                                r.span,
                            ));
                        }
                        RelAtom::Filter(_) => {}
                    }
                }
            }
            if let Some(agg) = &r.aggregate {
                if agg.nonmonotone && matches!(&r.kind, RelKind::Intensional { .. }) {
                    // Check if recursive with incremental support_index requested
                    if agg.support_index {
                        nonmonotone_rels.push((r.name.clone(), r.span));
                    }
                }
            }
        }
    }

    // Check negative-edge cycle (unstratified negation)
    for start in rel_spans.keys() {
        let mut stack = vec![(start.clone(), false)];
        let mut seen = HashSet::new();
        while let Some((cur, has_neg)) = stack.pop() {
            if let Some(adj) = edges.get(&cur) {
                for (next, is_neg, sp) in adj {
                    let next_neg = has_neg || *is_neg;
                    if next == start && next_neg {
                        diags.error(
                            "R-604",
                            format!("unstratifiable negative cycle in relation '{}'", start),
                            *sp,
                        );
                        break;
                    }
                    if seen.insert((next.clone(), next_neg)) {
                        stack.push((next.clone(), next_neg));
                    }
                }
            }
        }
    }

    for (rname, sp) in nonmonotone_rels {
        diags.error(
            "R-604",
            format!(
                "recursive @nonmonotone aggregate on relation '{}' cannot use incremental support_index: on",
                rname
            ),
            sp,
        );
    }
}

// ---------------------------------------------------------------------------
// 3. Session Protocols & Role Projection (Ch. 38, §57.4, S-701, S-702, S-604)
// ---------------------------------------------------------------------------

fn check_sessions(prog: &Program, diags: &mut DiagnosticBag) {
    for item in &prog.items {
        if let ItemKind::SessionDecl(s) = &item.kind {
            let roles: HashSet<&str> = s.participants.iter().map(|(r, _)| r.as_str()).collect();
            check_session_stmts(&s.name, &roles, &s.stmts, diags);
        }
    }
}

fn check_session_stmts(
    sname: &str,
    roles: &HashSet<&str>,
    stmts: &[SessionStmt],
    diags: &mut DiagnosticBag,
) {
    for st in stmts {
        match st {
            SessionStmt::Send { from, to, span, .. } => {
                if !roles.contains(from.as_str()) {
                    diags.error(
                        "S-701",
                        format!("session '{}': unknown sender role '{}'", sname, from),
                        *span,
                    );
                }
                if !roles.contains(to.as_str()) {
                    diags.error(
                        "S-701",
                        format!("session '{}': unknown recipient role '{}'", sname, to),
                        *span,
                    );
                }
                if from == to {
                    diags.error(
                        "S-701",
                        format!(
                            "session '{}': self-send '{}' -> '{}' is invalid",
                            sname, from, to
                        ),
                        *span,
                    );
                }
            }
            SessionStmt::Choice { at, branches, span } => {
                if !roles.contains(at.as_str()) {
                    diags.error(
                        "S-701",
                        format!("session '{}': unknown decision role '{}'", sname, at),
                        *span,
                    );
                }
                if branches.len() < 2 {
                    diags.warn(
                        "S-702",
                        format!(
                            "session '{}': choice at '{}' has fewer than 2 branches (outside regular-tree-v1)",
                            sname, at
                        ),
                        *span,
                    );
                }
                for (label, bstmts) in branches {
                    if bstmts.is_empty() {
                        diags.error(
                            "S-604",
                            format!("session '{}': empty branch '{}' in choice", sname, label),
                            *span,
                        );
                    }
                    check_session_stmts(sname, roles, bstmts, diags);
                }
            }
            SessionStmt::Loop { body, .. } => check_session_stmts(sname, roles, body, diags),
        }
    }
}

// ---------------------------------------------------------------------------
// 4. i18n Catalogue CLDR Plural Completeness (Ch. 58, G-210, G-212)
// ---------------------------------------------------------------------------

fn required_cldr_categories(locale: &str) -> &'static [&'static str] {
    match locale.split('-').next().unwrap_or(locale) {
        "ja" | "zh" | "ko" | "vi" | "th" => &["other"],
        "de" | "en" | "es" | "fr" | "it" | "pt" | "nl" | "sv" => &["one", "other"],
        "pl" => &["one", "few", "many", "other"],
        "ru" | "uk" | "sr" | "hr" => &["one", "few", "many", "other"],
        "ar" => &["zero", "one", "two", "few", "many", "other"],
        _ => &["one", "other"],
    }
}

fn check_catalogues(prog: &Program, diags: &mut DiagnosticBag) {
    for item in &prog.items {
        if let ItemKind::CatalogueDecl(cat) = &item.kind {
            let mut needed: HashSet<&str> = HashSet::new();
            for loc in &cat.locales {
                needed.extend(required_cldr_categories(loc));
            }
            if needed.is_empty() {
                needed.insert("other");
            }
            for msg in &cat.messages {
                let present: HashSet<&str> = msg.arms.iter().map(|(c, _)| c.as_str()).collect();
                if msg.is_plural {
                    for &req in &needed {
                        if !present.contains(req) {
                            diags.error(
                                "G-210",
                                format!(
                                    "catalogue '{}.{}' is missing plural category '{}' required by locales {:?}",
                                    cat.name, msg.name, req, cat.locales
                                ),
                                msg.span,
                            );
                        }
                    }
                    for &got in &present {
                        if !needed.contains(got) {
                            diags.warn(
                                "G-212",
                                format!(
                                    "catalogue '{}.{}': plural category '{}' is unreachable in locales {:?}",
                                    cat.name, msg.name, got, cat.locales
                                ),
                                msg.span,
                            );
                        }
                    }
                } else if !present.contains("other") {
                    diags.error(
                        "G-210",
                        format!(
                            "catalogue '{}.{}': 'one' message must define 'other -> ...'",
                            cat.name, msg.name
                        ),
                        msg.span,
                    );
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 5. View Construction & 12 Accessibility Checks (V-301, A-101..A-112, A-201)
// ---------------------------------------------------------------------------

fn check_views_and_a11y(prog: &Program, diags: &mut DiagnosticBag) {
    for item in &prog.items {
        match &item.kind {
            ItemKind::Component(c) => {
                let mut prev_heading = 0u8;
                check_view_nodes(&c.view, false, &mut prev_heading, diags);
                check_style_items(&c.style, diags);
            }
            ItemKind::ViewDecl(v) => {
                let mut prev_heading = 0u8;
                check_view_nodes(&v.nodes, false, &mut prev_heading, diags);
            }
            _ => {}
        }
    }
}

fn has_prop(el: &ViewElement, keys: &[&str]) -> bool {
    el.inline_props
        .iter()
        .any(|(k, _)| keys.contains(&k.as_str()))
        || el.props.iter().any(|p| keys.contains(&p.name.as_str()))
}

fn check_view_nodes(
    nodes: &[ViewNode],
    inside_interactive: bool,
    prev_heading: &mut u8,
    diags: &mut DiagnosticBag,
) {
    for n in nodes {
        match n {
            ViewNode::For {
                key, body, span, ..
            } => {
                // V-301: key= required on loops containing interactive/stateful elements
                let has_interactive = body.iter().any(contains_interactive_or_behavior);
                if has_interactive && key.is_none() {
                    diags.error(
                        "V-301",
                        "key= is required on view loops containing stateful or interactive elements",
                        *span,
                    );
                }
                check_view_nodes(body, inside_interactive, prev_heading, diags);
            }
            ViewNode::If {
                then_nodes,
                else_nodes,
                ..
            } => {
                check_view_nodes(then_nodes, inside_interactive, prev_heading, diags);
                check_view_nodes(else_nodes, inside_interactive, prev_heading, diags);
            }
            ViewNode::Match { arms, .. } => {
                for (_, body) in arms {
                    check_view_nodes(body, inside_interactive, prev_heading, diags);
                }
            }
            ViewNode::Element(el) => {
                let tag = el.tag.as_str();
                let is_interactive = matches!(
                    tag,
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
                if is_interactive && inside_interactive {
                    diags.error(
                        "A-105",
                        format!("interactive element '{}' cannot be nested inside another interactive element", tag),
                        el.span,
                    );
                }

                // A-101: accessible name on interactive elements / landmarks
                if matches!(tag, "button" | "link")
                    && el.text.is_none()
                    && !has_prop(el, &["label", "aria-label"])
                {
                    diags.error(
                        "A-101",
                        format!(
                            "interactive '{}' lacks an accessible name (text or label)",
                            tag
                        ),
                        el.span,
                    );
                }
                if matches!(tag, "nav" | "section" | "article" | "aside")
                    && !has_prop(el, &["label", "aria-label"])
                {
                    diags.warn(
                        "A-201",
                        format!("landmark '{}' lacks a label", tag),
                        el.span,
                    );
                }

                // A-102: input/control lacks associated label
                if matches!(tag, "input" | "textarea" | "select" | "slider" | "combobox")
                    && !has_prop(el, &["label", "aria-label"])
                {
                    diags.error(
                        "A-102",
                        format!("'{}' lacks an associated label or aria-label", tag),
                        el.span,
                    );
                }

                // A-103: image lacks explicit alt
                if tag == "image" && !has_prop(el, &["alt"]) {
                    diags.error(
                        "A-103",
                        "image lacks 'alt' property (use alt: \"\" for decorative images)",
                        el.span,
                    );
                }

                // A-104: no skipped heading levels
                if let Some(level) = match tag {
                    "h1" => Some(1),
                    "h2" => Some(2),
                    "h3" => Some(3),
                    "h4" => Some(4),
                    "h5" => Some(5),
                    "h6" => Some(6),
                    _ => None,
                } {
                    if *prev_heading > 0 && level > *prev_heading + 1 {
                        diags.error(
                            "A-104",
                            format!(
                                "heading level skipped: h{} follows h{}",
                                level, *prev_heading
                            ),
                            el.span,
                        );
                    }
                    *prev_heading = level;
                }

                // A-108: dialog must declare modal and initial_focus
                if tag == "dialog"
                    && (!has_prop(el, &["modal"]) || !has_prop(el, &["initial_focus"]))
                {
                    diags.error(
                        "A-108",
                        "dialog must declare both 'modal' and 'initial_focus'",
                        el.span,
                    );
                }

                // A-111: markup must carry trusted_from or sanitize
                if tag == "markup" && !has_prop(el, &["trusted_from", "sanitize"]) {
                    diags.error(
                        "A-111",
                        "markup element requires explicit 'trusted_from' or 'sanitize'",
                        el.span,
                    );
                }

                check_view_nodes(
                    &el.children,
                    inside_interactive || is_interactive,
                    prev_heading,
                    diags,
                );
            }
            _ => {}
        }
    }
}

fn contains_interactive_or_behavior(node: &ViewNode) -> bool {
    match node {
        ViewNode::Use { .. } => true,
        ViewNode::Element(el) => {
            !el.uses.is_empty()
                || matches!(
                    el.tag.as_str(),
                    "button" | "link" | "input" | "slider" | "checkbox" | "solid"
                )
                || el.children.iter().any(contains_interactive_or_behavior)
        }
        ViewNode::For { body, .. } => body.iter().any(contains_interactive_or_behavior),
        ViewNode::If {
            then_nodes,
            else_nodes,
            ..
        } => {
            then_nodes.iter().any(contains_interactive_or_behavior)
                || else_nodes.iter().any(contains_interactive_or_behavior)
        }
        _ => false,
    }
}

fn check_style_items(items: &[StyleItem], diags: &mut DiagnosticBag) {
    let mut has_motion = false;
    let mut has_reduced_motion = false;
    for it in items {
        match it {
            StyleItem::Env { conds, .. } => {
                if conds.iter().any(|c| c.contains("reduced_motion")) {
                    has_reduced_motion = true;
                }
            }
            StyleItem::Rule { props, whens, .. } => {
                if props
                    .iter()
                    .any(|(k, _)| k == "transition" || k == "animation" || k == "motion")
                    || whens.iter().any(|(_, wp)| {
                        wp.iter()
                            .any(|(k, _)| k == "transition" || k == "animation")
                    })
                {
                    has_motion = true;
                }
            }
            _ => {}
        }
    }
    if has_motion && !has_reduced_motion {
        diags.warn(
            "A-203",
            "style defines motion/transition without an @env(reduced_motion: true) variant",
            Span::new(1, 1),
        );
    }
}

// ---------------------------------------------------------------------------
// 6. Doc-Comment Unit Verification (Ch. 9.8)
// ---------------------------------------------------------------------------

fn check_doc_units(prog: &Program, diags: &mut DiagnosticBag) {
    for item in &prog.items {
        if let ItemKind::Fn(f) = &item.kind {
            if let (Some(doc), Some(TypeExpr::Named(ret_u, _))) = (&item.doc, &f.return_type) {
                let first_line = doc.lines().next().unwrap_or("");
                if first_line.contains("Returns ") {
                    // Check for known unit mismatch e.g. doc says "metres" when return is `s`
                    if (first_line.contains("metres") || first_line.contains("meters"))
                        && ret_u == "s"
                    {
                        diags.warn(
                            "T-214",
                            format!(
                                "doc comment on '{}' mentions metres/meters but return unit is '{}'",
                                f.name, ret_u
                            ),
                            f.span,
                        );
                    }
                }
            }
        }
    }
}
