//! Reactive DAG, Session Endpoint Projection, and Placement Partition IRs.

use std::collections::{BTreeMap, BTreeSet};

use bs_diagnostics::Span;
use bs_syntax::ast::{
    Attribute, Block, Expr, ExprKind, ItemKind, Program, Stmt, TypeExpr, ViewNode, ViewPropVal,
};

use crate::tir::{ProvenanceClass, TierLocus};

/// Topologically ordered reactive graph eliminating diamond glitches (`S9'` / `T6`).
#[derive(Debug, Clone, Default)]
pub struct ReactiveGraph {
    pub states: BTreeSet<String>,
    pub stores: BTreeSet<String>,
    /// `derived_name -> dependencies`
    pub dependencies: BTreeMap<String, BTreeSet<String>>,
    /// Topological strata levels: each stratum only depends on earlier strata.
    pub strata: Vec<Vec<String>>,
}

/// Projected local protocol automaton per session role (`S6'` / `regular-tree-v1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocalStep {
    Send {
        to: String,
        msg: String,
    },
    Recv {
        from: String,
        msg: String,
    },
    Choose {
        branches: Vec<(String, Vec<LocalStep>)>,
    },
    Offer {
        from: String,
        branches: Vec<(String, Vec<LocalStep>)>,
    },
    Loop {
        body: Vec<LocalStep>,
    },
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalProtocol {
    pub session: String,
    pub role: String,
    pub steps: Vec<LocalStep>,
    pub fragment: &'static str, // "regular-tree-v1"
    pub conforming: bool,
}

/// Optional author/compiler rendering strategy preference via `@render(...)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenderHint {
    Static = 0,
    Client = 1,
    Server = 2,
    Split = 3,
    Adaptive = 4,
}

impl RenderHint {
    pub fn from_name(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "static" | "snapshot" => Some(RenderHint::Static),
            "client" | "local" => Some(RenderHint::Client),
            "server" | "stream" | "remote" => Some(RenderHint::Server),
            "split" | "zero_hydration" | "hybrid" => Some(RenderHint::Split),
            "adaptive" | "auto" => Some(RenderHint::Adaptive),
            _ => None,
        }
    }

    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(RenderHint::Static),
            1 => Some(RenderHint::Client),
            2 => Some(RenderHint::Server),
            3 => Some(RenderHint::Split),
            4 => Some(RenderHint::Adaptive),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            RenderHint::Static => "static",
            RenderHint::Client => "client",
            RenderHint::Server => "server",
            RenderHint::Split => "split",
            RenderHint::Adaptive => "adaptive",
        }
    }
}

/// Static component renderability and placement profile carried inside `.bsc` v4.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentRenderProfile {
    pub name: String,
    pub is_pure_static: bool,
    pub has_events: bool,
    pub state_count: usize,
    pub derived_count: usize,
    pub view_node_count: usize,
    pub requires_server_state: bool,
    pub uses_secret: bool,
    pub declared_caps: Vec<String>,
    pub render_hint: Option<RenderHint>,
    pub tier: TierLocus,
}

impl Default for ComponentRenderProfile {
    fn default() -> Self {
        Self {
            name: String::new(),
            is_pure_static: false,
            has_events: false,
            state_count: 0,
            derived_count: 0,
            view_node_count: 0,
            requires_server_state: false,
            uses_secret: false,
            declared_caps: Vec::new(),
            render_hint: None,
            tier: TierLocus::Client,
        }
    }
}

/// Compiled `service` endpoint contract carried inside `.bsc` v4.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceMethodContract {
    pub name: String,
    pub required_caps: Vec<String>,
    pub is_async: bool,
}

/// Compiled `service` declaration contract for unified client-server execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceContract {
    pub name: String,
    pub tier: TierLocus,
    pub methods: Vec<ServiceMethodContract>,
    pub routes: Vec<(String, String)>,
}

/// Cross-tier boundary violation emitted by partition analysis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartitionViolation {
    pub code: &'static str,
    pub message: String,
    pub span: Span,
}

/// Placement assignment & partition plan across Client / Edge / Origin / Worker / GPU / NPU (`S7'`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PartitionPlan {
    pub assignments: BTreeMap<String, TierLocus>,
    pub rpc_stubs: Vec<String>,
    pub export_evidence: BTreeMap<String, ProvenanceClass>,
    pub component_profiles: BTreeMap<String, ComponentRenderProfile>,
    pub services: Vec<ServiceContract>,
}

/// Shared placement & component renderability analysis consumed by both `bs-check` and `.bsc` lowering.
pub fn analyze_partition(prog: &Program) -> (PartitionPlan, Vec<PartitionViolation>) {
    let mut plan = PartitionPlan::default();
    let mut violations = Vec::new();
    let mut explicit_server_symbols: BTreeSet<String> = BTreeSet::new();
    let mut service_names: BTreeSet<String> = BTreeSet::new();
    let mut store_names: BTreeSet<String> = BTreeSet::new();

    // First pass: collect explicit placements, services, and server-bound symbols.
    for item in &prog.items {
        let explicit_tier = tier_from_attrs(&item.attrs);
        match &item.kind {
            ItemKind::ServiceDecl(s) => {
                let tier = explicit_tier.unwrap_or(TierLocus::Origin);
                plan.assignments.insert(s.name.clone(), tier);
                plan.export_evidence
                    .insert(s.name.clone(), ProvenanceClass::Validated);
                service_names.insert(s.name.clone());
                let mut methods = Vec::with_capacity(s.methods.len());
                for m in &s.methods {
                    plan.rpc_stubs.push(format!("{}.{}", s.name, m.name));
                    methods.push(ServiceMethodContract {
                        name: m.name.clone(),
                        required_caps: m.uses.clone().unwrap_or_default(),
                        is_async: m.is_async,
                    });
                }
                plan.services.push(ServiceContract {
                    name: s.name.clone(),
                    tier,
                    methods,
                    routes: s.routes.clone(),
                });
            }
            ItemKind::State { name, tier, .. } => {
                let resolved = tier
                    .as_deref()
                    .and_then(TierLocus::from_name)
                    .or(explicit_tier)
                    .unwrap_or(TierLocus::Client);
                plan.assignments.insert(name.clone(), resolved);
                if matches!(resolved, TierLocus::Origin)
                    && (tier.is_some() || explicit_tier.is_some())
                {
                    explicit_server_symbols.insert(name.clone());
                }
            }
            ItemKind::Store { name, .. } => {
                store_names.insert(name.clone());
                let resolved = explicit_tier.unwrap_or(TierLocus::Origin);
                plan.assignments.insert(name.clone(), resolved);
                if explicit_tier == Some(TierLocus::Origin) {
                    explicit_server_symbols.insert(name.clone());
                }
            }
            ItemKind::Fn(f) => {
                let is_npu = f.attrs.iter().any(|a| a.name == "npu");
                let has_server_cap = f.uses.iter().flatten().any(|u| is_server_only_cap(u));
                let fn_explicit = explicit_tier.or_else(|| tier_from_attrs(&f.attrs));
                let tier = if let Some(t) = fn_explicit {
                    t
                } else if is_npu {
                    TierLocus::Npu
                } else if has_server_cap {
                    TierLocus::Origin
                } else {
                    TierLocus::Client
                };
                plan.assignments.insert(f.name.clone(), tier);
                plan.export_evidence
                    .insert(f.name.clone(), ProvenanceClass::Proven);
                if fn_explicit == Some(TierLocus::Origin) {
                    explicit_server_symbols.insert(f.name.clone());
                }
            }
            _ => {}
        }
    }

    // Second pass: analyze components, compute render profiles, and check cross-tier boundaries.
    for item in &prog.items {
        if let ItemKind::Component(c) = &item.kind {
            let explicit_tier = tier_from_attrs(&item.attrs);
            let comp_tier = explicit_tier.unwrap_or(TierLocus::Client);
            let render_hint = render_hint_from_attrs(&item.attrs);

            plan.assignments.insert(c.name.clone(), comp_tier);
            plan.export_evidence
                .insert(c.name.clone(), ProvenanceClass::Validated);

            let mut uses_secret = false;
            for p in &c.params {
                if type_has_secret(p.ty.as_ref()) {
                    uses_secret = true;
                    if comp_tier == TierLocus::Client {
                        violations.push(PartitionViolation {
                            code: "X-804",
                            message: format!(
                                "client component '{}' cannot accept Secret parameter '{}' across placement boundary",
                                c.name, p.name
                            ),
                            span: item.span,
                        });
                    }
                }
            }

            let mut state_count = 0usize;
            let mut derived_count = 0usize;
            let mut comp_uses_server_cap = c.uses.iter().any(|u| is_server_only_cap(u));
            let mut comp_refs_symbols = BTreeSet::new();
            let mut comp_calls_service = false;

            for logic_item in &c.logic {
                if tier_from_attrs(&logic_item.attrs) == Some(TierLocus::Origin) {
                    comp_uses_server_cap = true;
                }
                match &logic_item.kind {
                    ItemKind::State {
                        ty, tier, value, ..
                    } => {
                        state_count += 1;
                        if type_has_secret(ty.as_ref()) {
                            uses_secret = true;
                        }
                        if tier
                            .as_deref()
                            .and_then(TierLocus::from_name)
                            .is_some_and(|t| t == TierLocus::Origin)
                        {
                            comp_uses_server_cap = true;
                        }
                        collect_expr_refs(value, &mut comp_refs_symbols);
                    }
                    ItemKind::Store { value, .. } => {
                        state_count += 1;
                        collect_expr_refs(value, &mut comp_refs_symbols);
                    }
                    ItemKind::Derived { body, .. } => {
                        derived_count += 1;
                        collect_expr_refs(body, &mut comp_refs_symbols);
                    }
                    ItemKind::Fn(f) => {
                        if f.uses.iter().flatten().any(|u| is_server_only_cap(u)) {
                            comp_uses_server_cap = true;
                        }
                        collect_expr_refs(&f.body, &mut comp_refs_symbols);
                    }
                    ItemKind::Effect { body, .. } => {
                        collect_block_refs(body, &mut comp_refs_symbols)
                    }
                    ItemKind::Stmt(st) => collect_stmt_refs(st, &mut comp_refs_symbols),
                    _ => {}
                }
            }

            let mut has_events = false;
            let mut view_node_count = 0usize;
            inspect_view_nodes(
                &c.view,
                &mut view_node_count,
                &mut has_events,
                &mut comp_refs_symbols,
            );

            for sym in &comp_refs_symbols {
                if service_names.contains(sym) {
                    comp_calls_service = true;
                } else if comp_tier == TierLocus::Client && explicit_server_symbols.contains(sym) {
                    violations.push(PartitionViolation {
                        code: "X-804",
                        message: format!(
                            "client component '{}' cannot access server-tier symbol '{}' directly; expose it via a `service` boundary",
                            c.name, sym
                        ),
                        span: item.span,
                    });
                }
            }

            let refs_store = comp_refs_symbols.iter().any(|s| store_names.contains(s));
            let requires_server_state = comp_tier == TierLocus::Origin
                || comp_uses_server_cap
                || comp_calls_service
                || uses_secret
                || render_hint == Some(RenderHint::Server);
            let is_pure_static = state_count == 0
                && !has_events
                && !requires_server_state
                && !refs_store
                && c.uses.is_empty();

            plan.component_profiles.insert(
                c.name.clone(),
                ComponentRenderProfile {
                    name: c.name.clone(),
                    is_pure_static,
                    has_events,
                    state_count,
                    derived_count,
                    view_node_count,
                    requires_server_state,
                    uses_secret,
                    declared_caps: c.uses.clone(),
                    render_hint,
                    tier: comp_tier,
                },
            );
        }
    }

    // Check explicit @client functions against explicit @server/@origin symbols.
    for item in &prog.items {
        if let ItemKind::Fn(f) = &item.kind {
            if tier_from_attrs(&item.attrs) == Some(TierLocus::Client) {
                let mut refs = BTreeSet::new();
                collect_expr_refs(&f.body, &mut refs);
                for sym in refs {
                    if !service_names.contains(&sym) && explicit_server_symbols.contains(&sym) {
                        violations.push(PartitionViolation {
                            code: "X-804",
                            message: format!(
                                "client function '{}' cannot directly access server-tier symbol '{}'; route through a `service`",
                                f.name, sym
                            ),
                            span: f.span,
                        });
                    }
                }
            }
        }
    }

    (plan, violations)
}

fn is_server_only_cap(cap: &str) -> bool {
    matches!(
        cap,
        "Storage" | "Identity" | "Deploy" | "Files" | "Fs" | "Process"
    )
}

fn type_has_secret(ty: Option<&TypeExpr>) -> bool {
    let Some(t) = ty else {
        return false;
    };
    match t {
        TypeExpr::Named(n, args) => n == "Secret" || args.iter().any(|a| type_has_secret(Some(a))),
        TypeExpr::List(a) | TypeExpr::Optional(a) | TypeExpr::Streamed(a) => {
            type_has_secret(Some(a))
        }
        TypeExpr::Tuple(ts) => ts.iter().any(|a| type_has_secret(Some(a))),
        _ => false,
    }
}

pub fn tier_from_attrs(attrs: &[Attribute]) -> Option<TierLocus> {
    for a in attrs {
        if let Some(t) = TierLocus::from_name(&a.name) {
            return Some(t);
        }
        if a.name == "tier" {
            if let Some(arg) = a.args.first() {
                if let ExprKind::Ident(name) = &arg.value.kind {
                    if let Some(t) = TierLocus::from_name(name) {
                        return Some(t);
                    }
                }
            }
        }
    }
    None
}

pub fn render_hint_from_attrs(attrs: &[Attribute]) -> Option<RenderHint> {
    for a in attrs {
        if a.name == "render" {
            if let Some(arg) = a.args.first() {
                if let ExprKind::Ident(name) = &arg.value.kind {
                    if let Some(h) = RenderHint::from_name(name) {
                        return Some(h);
                    }
                }
            }
        }
    }
    None
}

fn inspect_view_nodes(
    nodes: &[ViewNode],
    count: &mut usize,
    has_events: &mut bool,
    refs: &mut BTreeSet<String>,
) {
    for node in nodes {
        *count += 1;
        match node {
            ViewNode::Element {
                inline_props,
                text,
                props,
                children,
                ..
            } => {
                for (k, v) in inline_props {
                    if k.starts_with("on:") {
                        *has_events = true;
                    }
                    collect_expr_refs(v, refs);
                }
                if let Some(t) = text {
                    collect_expr_refs(t, refs);
                }
                for p in props {
                    match &p.value {
                        ViewPropVal::Expr(e) => collect_expr_refs(e, refs),
                        ViewPropVal::Bind(e) => {
                            *has_events = true;
                            collect_expr_refs(e, refs);
                        }
                        ViewPropVal::Event { handler, .. } => {
                            *has_events = true;
                            collect_expr_refs(handler, refs);
                        }
                    }
                }
                inspect_view_nodes(children, count, has_events, refs);
            }
            ViewNode::For {
                iter, key, body, ..
            } => {
                collect_expr_refs(iter, refs);
                if let Some(k) = key {
                    collect_expr_refs(k, refs);
                }
                inspect_view_nodes(body, count, has_events, refs);
            }
            ViewNode::If {
                cond,
                then_nodes,
                else_nodes,
                ..
            } => {
                collect_expr_refs(cond, refs);
                inspect_view_nodes(then_nodes, count, has_events, refs);
                inspect_view_nodes(else_nodes, count, has_events, refs);
            }
            ViewNode::Match { expr, arms, .. } => {
                collect_expr_refs(expr, refs);
                for (_, body) in arms {
                    inspect_view_nodes(body, count, has_events, refs);
                }
            }
            ViewNode::Use { args, children, .. } => {
                for a in args {
                    collect_expr_refs(&a.value, refs);
                }
                inspect_view_nodes(children, count, has_events, refs);
            }
            ViewNode::Text { expr, .. } => collect_expr_refs(expr, refs),
            ViewNode::Let { value, .. } => collect_expr_refs(value, refs),
            ViewNode::Slot { fallback, .. } => {
                inspect_view_nodes(fallback, count, has_events, refs);
            }
        }
    }
}

fn collect_expr_refs(expr: &Expr, out: &mut BTreeSet<String>) {
    match &expr.kind {
        ExprKind::Ident(s) => {
            out.insert(s.clone());
        }
        ExprKind::Field { expr: inner, .. }
        | ExprKind::Unary { expr: inner, .. }
        | ExprKind::Try(inner)
        | ExprKind::Start(inner)
        | ExprKind::Await(inner)
        | ExprKind::Panic(inner) => collect_expr_refs(inner, out),
        ExprKind::Index { expr: a, index: b }
        | ExprKind::Binary {
            left: a, right: b, ..
        }
        | ExprKind::Range {
            start: a, end: b, ..
        }
        | ExprKind::Assign {
            target: a,
            value: b,
            ..
        } => {
            collect_expr_refs(a, out);
            collect_expr_refs(b, out);
        }
        ExprKind::Call { callee, args, .. } => {
            collect_expr_refs(callee, out);
            for a in args {
                collect_expr_refs(&a.value, out);
            }
        }
        ExprKind::MethodCall {
            expr: recv, args, ..
        } => {
            collect_expr_refs(recv, out);
            for a in args {
                collect_expr_refs(&a.value, out);
            }
        }
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            collect_expr_refs(cond, out);
            collect_expr_refs(then_branch, out);
            if let Some(eb) = else_branch {
                collect_expr_refs(eb, out);
            }
        }
        ExprKind::Ternary {
            cond,
            then_expr,
            else_expr,
        } => {
            collect_expr_refs(cond, out);
            collect_expr_refs(then_expr, out);
            collect_expr_refs(else_expr, out);
        }
        ExprKind::Match { expr: scrut, arms } => {
            collect_expr_refs(scrut, out);
            for arm in arms {
                if let Some(g) = &arm.guard {
                    collect_expr_refs(g, out);
                }
                collect_expr_refs(&arm.body, out);
            }
        }
        ExprKind::Closure { body, .. } => collect_expr_refs(body, out),
        ExprKind::Block(b) | ExprKind::Transaction(b) => collect_block_refs(b, out),
        ExprKind::Handle { handler, body, .. } => {
            collect_expr_refs(handler, out);
            collect_block_refs(body, out);
        }
        ExprKind::Declassify { expr: inner, .. } => collect_expr_refs(inner, out),
        ExprKind::List(xs) | ExprKind::Tuple(xs) => {
            for x in xs {
                collect_expr_refs(x, out);
            }
        }
        ExprKind::Map(ps) => {
            for (k, v) in ps {
                collect_expr_refs(k, out);
                collect_expr_refs(v, out);
            }
        }
        ExprKind::StructLit { fields, .. } => {
            for (_, v) in fields {
                collect_expr_refs(v, out);
            }
        }
        ExprKind::Str(parts) => {
            for p in parts {
                if let bs_syntax::ast::StrInterpPart::Expr(e) = p {
                    collect_expr_refs(e, out);
                }
            }
        }
        _ => {}
    }
}

fn collect_block_refs(b: &Block, out: &mut BTreeSet<String>) {
    for s in &b.stmts {
        collect_stmt_refs(s, out);
    }
    if let Some(t) = &b.tail {
        collect_expr_refs(t, out);
    }
}

fn collect_stmt_refs(st: &Stmt, out: &mut BTreeSet<String>) {
    match st {
        Stmt::Let { value, .. } | Stmt::State { value, .. } => collect_expr_refs(value, out),
        Stmt::Derived { body, .. } => collect_expr_refs(body, out),
        Stmt::Effect {
            when_cond, body, ..
        } => {
            if let Some(w) = when_cond {
                collect_expr_refs(w, out);
            }
            collect_block_refs(body, out);
        }
        Stmt::Return(Some(e), _) | Stmt::Expr(e) => collect_expr_refs(e, out),
        Stmt::For { iter, body, .. } => {
            collect_expr_refs(iter, out);
            collect_block_refs(body, out);
        }
        Stmt::While { cond, body, .. } => {
            collect_expr_refs(cond, out);
            collect_block_refs(body, out);
        }
        Stmt::Loop { body, .. } | Stmt::Transaction { body, .. } => collect_block_refs(body, out),
        Stmt::Handle { handler, body, .. } => {
            collect_expr_refs(handler, out);
            collect_block_refs(body, out);
        }
        _ => {}
    }
}
