use crate::ast::*;
use crate::diagnostic::{DiagnosticBag, Span};
use std::collections::{HashMap, HashSet};

/// 2-Axis Product Information-Flow Lattice (Ch. 17 & Edition 3 §55.3):
/// Confidentiality: Public < Internal < Secret (join = max)
/// Integrity:       Untrusted < Validated < Trusted (meet = min)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Conf {
    Public = 0,
    Internal = 1,
    Secret = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Integ {
    Untrusted = 0,
    Validated = 1,
    Trusted = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlowLabel {
    pub conf: Conf,
    pub integ: Integ,
}

impl FlowLabel {
    pub const PUBLIC_TRUSTED: Self = Self {
        conf: Conf::Public,
        integ: Integ::Trusted,
    };
    pub const PUBLIC_UNTRUSTED: Self = Self {
        conf: Conf::Public,
        integ: Integ::Untrusted,
    };

    pub fn join(self, other: Self) -> Self {
        Self {
            conf: self.conf.max(other.conf),
            integ: self.integ.min(other.integ),
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct AuditReport {
    pub authority_map: Vec<(String, Vec<String>)>,
    pub sinks_and_declassifications: Vec<(String, String, usize)>,
    pub boundary_validators: Vec<(String, String)>,
}

pub fn check_authority_and_flow(prog: &Program, diags: &mut DiagnosticBag) -> AuditReport {
    let mut audit = AuditReport::default();

    // Collect function capability rows, return flow annotations & product policies
    let mut fn_caps: HashMap<String, Vec<String>> = HashMap::new();
    let mut fn_ret_types: HashMap<String, Option<TypeExpr>> = HashMap::new();
    let mut has_edge_disclosure = false;
    let mut is_offline_full = false;
    let mut has_strong_store = false;

    for item in &prog.items {
        if item.attrs.iter().any(|a| a.name == "edge_disclosure") {
            has_edge_disclosure = true;
        }
        match &item.kind {
            ItemKind::Fn(f) => {
                let caps = f.uses.clone().unwrap_or_default();
                if !caps.is_empty() {
                    audit.authority_map.push((f.name.clone(), caps.clone()));
                }
                fn_caps.insert(f.name.clone(), caps);
                fn_ret_types.insert(f.name.clone(), f.return_type.clone());
            }
            ItemKind::Validator {
                type_name,
                fn_name,
                cost_bound,
                ..
            } => {
                let cost_str = if cost_bound.is_some() {
                    "bounded"
                } else {
                    "unbounded-warning"
                };
                audit
                    .boundary_validators
                    .push((format!("{}.{}", type_name, fn_name), cost_str.to_string()));
            }
            ItemKind::Store { name, .. } => {
                for a in &item.attrs {
                    if a.name == "sync" {
                        for arg in &a.args {
                            if arg.key.as_deref() == Some("consistency")
                                && matches!(&arg.value.kind, ExprKind::Ident(s) if s == "strong")
                            {
                                has_strong_store = true;
                            }
                            if arg.key.as_deref() == Some("mode") {
                                if let ExprKind::Call { callee, .. } = &arg.value.kind {
                                    if matches!(&callee.kind, ExprKind::Ident(s) if s == "presence")
                                    {
                                        audit.sinks_and_declassifications.push((
                                            format!("store {} (@sync presence)", name),
                                            "Public".to_string(),
                                            item.span.line,
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            ItemKind::ProductDecl(p) => {
                for (sec, entries) in &p.sections {
                    if sec == "client" {
                        for (k, v) in entries {
                            if k == "offline" && matches!(&v.kind, ExprKind::Ident(s) if s == "full") {
                                is_offline_full = true;
                            }
                        }
                    }
                    if sec == "on_stale" {
                        for (k, v) in entries {
                            if k == "identity" {
                                if let ExprKind::Call { callee, .. } = &v.kind {
                                    if matches!(&callee.kind, ExprKind::Ident(s) if s == "degrade") {
                                        diags.error(
                                            "T-641",
                                            "on_stale.identity: degrade is forbidden; use 'refuse' or 'read_only'",
                                            v.span,
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
            ItemKind::CapabilityDecl(c) => {
                if c.grant_source.is_none() {
                    diags.error(
                        "C-312",
                        format!("@capability {} must declare an explicit grant_source", c.name),
                        c.span,
                    );
                }
                if let Some(gs) = &c.grant_source {
                    if gs == "Ambient" {
                        diags.error(
                            "C-312",
                            format!("@capability {} cannot use ambient authority", c.name),
                            c.span,
                        );
                    }
                }
            }
            ItemKind::Component(c) => {
                if !c.uses.is_empty() {
                    audit
                        .authority_map
                        .push((format!("component {}", c.name), c.uses.clone()));
                }
            }
            _ => {}
        }
    }

    // X-802: offline: full with strong-consistency store
    if is_offline_full && has_strong_store {
        diags.error(
            "X-802",
            "product declares 'offline: full' which is incompatible with a 'strong'-consistency store",
            Span::new(1, 1),
        );
    }

    let mut checker = AuthFlowChecker {
        fn_caps,
        fn_ret_types,
        has_edge_disclosure,
        vars: vec![HashMap::new()],
        allowed_caps: None, // None = top-level script ambient
        in_component_client: false,
        audit: &mut audit,
    };

    for item in &prog.items {
        checker.check_item(item, diags);
    }

    audit
}

struct AuthFlowChecker<'a> {
    fn_caps: HashMap<String, Vec<String>>,
    fn_ret_types: HashMap<String, Option<TypeExpr>>,
    has_edge_disclosure: bool,
    vars: Vec<HashMap<String, FlowLabel>>,
    allowed_caps: Option<HashSet<String>>,
    in_component_client: bool,
    audit: &'a mut AuditReport,
}

impl<'a> AuthFlowChecker<'a> {
    fn push(&mut self) {
        self.vars.push(HashMap::new());
    }
    fn pop(&mut self) {
        self.vars.pop();
    }
    fn def(&mut self, name: &str, label: FlowLabel) {
        if let Some(top) = self.vars.last_mut() {
            top.insert(name.to_string(), label);
        }
    }
    fn lookup(&self, name: &str) -> FlowLabel {
        for s in self.vars.iter().rev() {
            if let Some(l) = s.get(name) {
                return *l;
            }
        }
        FlowLabel::PUBLIC_TRUSTED
    }

    fn label_from_type(&self, te: Option<&TypeExpr>) -> FlowLabel {
        let Some(t) = te else {
            return FlowLabel::PUBLIC_TRUSTED;
        };
        match t {
            TypeExpr::Named(n, args) => {
                if n == "Secret" {
                    return FlowLabel {
                        conf: Conf::Secret,
                        integ: Integ::Trusted,
                    };
                }
                let mut l = FlowLabel::PUBLIC_TRUSTED;
                for a in args {
                    if let TypeExpr::Named(an, _) = a {
                        match an.as_str() {
                            "Public" => l.conf = Conf::Public,
                            "Internal" => l.conf = Conf::Internal,
                            "Secret" => l.conf = Conf::Secret,
                            "Untrusted" => l.integ = Integ::Untrusted,
                            "Validated" => l.integ = Integ::Validated,
                            "Trusted" => l.integ = Integ::Trusted,
                            _ => {}
                        }
                    }
                }
                l
            }
            _ => FlowLabel::PUBLIC_TRUSTED,
        }
    }

    fn require_cap(&self, cap: &str, span: Span, diags: &mut DiagnosticBag) {
        if self.in_component_client && matches!(cap, "Audit" | "Deploy" | "Process") {
            diags.error(
                "X-801",
                format!(
                    "client-reachable component requires server-only capability '{}'",
                    cap
                ),
                span,
            );
        }
        if let Some(allowed) = &self.allowed_caps {
            if !allowed.contains(cap) {
                diags.error(
                    "E-401",
                    format!(
                        "capability '{}' is required here but missing from 'uses {{ ... }}' row",
                        cap
                    ),
                    span,
                );
            }
        }
    }

    fn check_item(&mut self, item: &Item, diags: &mut DiagnosticBag) {
        match &item.kind {
            ItemKind::Fn(f) => {
                self.push();
                for p in &f.params {
                    let lbl = self.label_from_type(p.ty.as_ref());
                    self.def(&p.name, lbl);
                }
                let prev_caps = if let Some(uses) = &f.uses {
                    let set: HashSet<String> = uses.iter().cloned().collect();
                    self.allowed_caps.replace(set)
                } else {
                    None
                };
                let _ = self.check_expr(&f.body, diags);
                if f.uses.is_some() {
                    self.allowed_caps = prev_caps;
                }
                self.pop();
            }
            ItemKind::Component(c) => {
                let prev_client = self.in_component_client;
                self.in_component_client = true;
                let prev_caps = self.allowed_caps.replace(c.uses.iter().cloned().collect());
                self.push();
                for sub in &c.logic {
                    self.check_item(sub, diags);
                }
                self.pop();
                self.allowed_caps = prev_caps;
                self.in_component_client = prev_client;
            }
            ItemKind::Derived { body, .. } => {
                // R-602: derived body cannot perform any capability effect
                let prev_caps = self.allowed_caps.replace(HashSet::new());
                let _ = self.check_expr(body, diags);
                self.allowed_caps = prev_caps;
            }
            ItemKind::Const { name, ty, value } | ItemKind::Let { name, ty, value, .. } => {
                let expr_lbl = self.check_expr(value, diags);
                let decl_lbl = self.label_from_type(ty.as_ref());
                let combined = FlowLabel {
                    conf: expr_lbl.conf.max(decl_lbl.conf),
                    integ: expr_lbl.integ.min(decl_lbl.integ),
                };
                // F-503: check if declared Validated/Trusted receives Untrusted
                if let Some(TypeExpr::Named(_, args)) = ty {
                    for a in args {
                        if let TypeExpr::Named(an, _) = a {
                            if (an == "Validated" && expr_lbl.integ < Integ::Validated)
                                || (an == "Trusted" && expr_lbl.integ < Integ::Trusted)
                            {
                                diags.error(
                                    "F-503",
                                    format!(
                                        "integrity loss: {:?} value assigned to '{}' expecting {}",
                                        expr_lbl.integ, name, an
                                    ),
                                    item.span,
                                );
                            }
                        }
                    }
                }
                self.def(name, combined);
            }
            ItemKind::Stmt(s) => self.check_stmt(s, diags),
            _ => {}
        }
    }

    fn check_block(&mut self, block: &Block, diags: &mut DiagnosticBag) -> FlowLabel {
        self.push();
        for s in &block.stmts {
            self.check_stmt(s, diags);
        }
        let res = if let Some(t) = &block.tail {
            self.check_expr(t, diags)
        } else {
            FlowLabel::PUBLIC_TRUSTED
        };
        self.pop();
        res
    }

    fn check_stmt(&mut self, stmt: &Stmt, diags: &mut DiagnosticBag) {
        match stmt {
            Stmt::Let { name, ty, value, span, .. } => {
                let expr_lbl = self.check_expr(value, diags);
                let decl_lbl = self.label_from_type(ty.as_ref());
                if let Some(TypeExpr::Named(_, args)) = ty {
                    for a in args {
                        if let TypeExpr::Named(an, _) = a {
                            if (an == "Validated" && expr_lbl.integ < Integ::Validated)
                                || (an == "Trusted" && expr_lbl.integ < Integ::Trusted)
                            {
                                diags.error(
                                    "F-503",
                                    format!(
                                        "integrity loss: {:?} value cannot flow to '{}' ({})",
                                        expr_lbl.integ, name, an
                                    ),
                                    *span,
                                );
                            }
                        }
                    }
                }
                self.def(
                    name,
                    FlowLabel {
                        conf: expr_lbl.conf.max(decl_lbl.conf),
                        integ: expr_lbl.integ.min(decl_lbl.integ),
                    },
                );
            }
            Stmt::Derived { body, .. } => {
                let prev = self.allowed_caps.replace(HashSet::new());
                let _ = self.check_expr(body, diags);
                self.allowed_caps = prev;
            }
            Stmt::Attest {
                expr,
                as_label,
                span,
                ..
            } => {
                let _ = self.check_expr(expr, diags);
                if matches!(as_label.as_str(), "Public" | "Internal" | "Secret") {
                    diags.error(
                        "F-504",
                        format!(
                            "wrong direction: 'attest' raises integrity, not confidentiality ('{}')",
                            as_label
                        ),
                        *span,
                    );
                }
                self.require_cap("Audit", *span, diags);
                self.audit.sinks_and_declassifications.push((
                    format!("attest(as: {})", as_label),
                    as_label.clone(),
                    span.line,
                ));
            }
            Stmt::Handle { cap, body, .. } => {
                let prev = self.allowed_caps.clone();
                if let Some(ref mut set) = self.allowed_caps {
                    set.insert(cap.clone());
                }
                let _ = self.check_block(body, diags);
                self.allowed_caps = prev;
            }
            Stmt::HandleComponent { withs, span, .. } => {
                // E-402: detect wildcard widening inside nested handle
                for w in withs {
                    if let ExprKind::MethodCall { args, .. } = &w.kind {
                        for a in args {
                            if let ExprKind::List(items) = &a.value.kind {
                                for it in items {
                                    if let ExprKind::Str(ps) = &it.kind {
                                        if matches!(ps.first(), Some(StrInterpPart::Literal(s)) if s == "*") {
                                            diags.error(
                                                "E-402",
                                                "handler widens authority with wildcard '*'",
                                                *span,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Stmt::For { body, .. }
            | Stmt::While { body, .. }
            | Stmt::Loop { body, .. }
            | Stmt::Transaction { body, .. }
            | Stmt::Effect { body, .. }
            | Stmt::OnHandler { body, .. } => {
                let _ = self.check_block(body, diags);
            }
            Stmt::Expr(e) => {
                let _ = self.check_expr(e, diags);
            }
            _ => {}
        }
    }

    fn check_expr(&mut self, expr: &Expr, diags: &mut DiagnosticBag) -> FlowLabel {
        match &expr.kind {
            ExprKind::Ident(n) => self.lookup(n),
            ExprKind::Str(parts) => {
                let mut lbl = FlowLabel::PUBLIC_TRUSTED;
                for p in parts {
                    if let StrInterpPart::Expr(e) = p {
                        let el = self.check_expr(e, diags);
                        if el.conf == Conf::Secret {
                            diags.error(
                                "F-501",
                                "Secret<T> cannot be interpolated into a rendered string without declassify()",
                                expr.span,
                            );
                        }
                        lbl = lbl.join(el);
                    }
                }
                lbl
            }
            ExprKind::Binary { left, right, .. } => {
                let l = self.check_expr(left, diags);
                let r = self.check_expr(right, diags);
                l.join(r)
            }
            ExprKind::Call { callee, args } => {
                let mut arg_lbl = FlowLabel::PUBLIC_TRUSTED;
                for a in args {
                    arg_lbl = arg_lbl.join(self.check_expr(&a.value, diags));
                }
                if let ExprKind::Ident(fname) = &callee.kind {
                    if fname == "Secret" {
                        return FlowLabel {
                            conf: Conf::Secret,
                            integ: arg_lbl.integ,
                        };
                    }
                    if matches!(fname.as_str(), "print" | "println" | "eprintln") {
                        self.require_cap("Console", expr.span, diags);
                        if arg_lbl.conf == Conf::Secret {
                            diags.error(
                                "F-501",
                                "Secret<T> flows into public Console sink; use declassify() with Audit",
                                expr.span,
                            );
                        }
                        self.audit.sinks_and_declassifications.push((
                            fname.clone(),
                            "Public".to_string(),
                            expr.span.line,
                        ));
                    }
                    if let Some(callee_caps) = self.fn_caps.get(fname).cloned() {
                        for c in callee_caps {
                            self.require_cap(&c, expr.span, diags);
                        }
                    }
                    if fname == "declassify" {
                        if let Some(allowed) = &self.allowed_caps {
                            if !allowed.contains("Audit") {
                                diags.error(
                                    "F-502",
                                    "declassification requires the 'Audit' capability in 'uses { ... }'",
                                    expr.span,
                                );
                            }
                        }
                        self.audit.sinks_and_declassifications.push((
                            "declassify".to_string(),
                            "Public".to_string(),
                            expr.span.line,
                        ));
                        return FlowLabel {
                            conf: Conf::Public,
                            integ: arg_lbl.integ,
                        };
                    }
                    if let Some(ret_ty_opt) = self.fn_ret_types.get(fname).cloned() {
                        if ret_ty_opt.is_some() {
                            return self.label_from_type(ret_ty_opt.as_ref());
                        }
                    }
                }
                arg_lbl
            }
            ExprKind::MethodCall { expr: recv, method, args } => {
                let rlbl = self.check_expr(recv, diags);
                let mut albl = FlowLabel::PUBLIC_TRUSTED;
                for a in args {
                    albl = albl.join(self.check_expr(&a.value, diags));
                }
                if let ExprKind::Ident(ns) = &recv.kind {
                    if matches!(
                        ns.as_str(),
                        "Console" | "Fs" | "Files" | "Env" | "Process" | "Clock" | "Random" | "Net" | "Storage" | "Audit" | "Identity" | "Gpu" | "Npu" | "Deploy"
                    ) {
                        self.require_cap(ns, expr.span, diags);
                    }
                    if ns == "Console" && (rlbl.conf == Conf::Secret || albl.conf == Conf::Secret) {
                        diags.error(
                            "F-501",
                            "Secret<T> flows into Console sink",
                            expr.span,
                        );
                    }
                }
                if method == "validate" {
                    return FlowLabel {
                        conf: albl.conf,
                        integ: Integ::Validated,
                    };
                }
                rlbl.join(albl)
            }
            ExprKind::Declassify { tier, expr: inner, why } => {
                let inner_lbl = self.check_expr(inner, diags);
                if tier.as_deref() == Some("edge") && !self.has_edge_disclosure {
                    diags.error(
                        "C-510",
                        "declassify at tier(edge) requires an @edge_disclosure policy on the product",
                        expr.span,
                    );
                }
                if let Some(allowed) = &self.allowed_caps {
                    if !allowed.contains("Audit") {
                        diags.error(
                            "F-502",
                            "declassification requires the 'Audit' capability in 'uses { ... }'",
                            expr.span,
                        );
                    }
                }
                self.audit.sinks_and_declassifications.push((
                    format!(
                        "declassify(at: {}, why: {})",
                        tier.as_deref().unwrap_or("origin"),
                        why.as_deref().unwrap_or("unspecified")
                    ),
                    "Public".to_string(),
                    expr.span.line,
                ));
                FlowLabel {
                    conf: Conf::Public,
                    integ: inner_lbl.integ,
                }
            }
            ExprKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                let cl = self.check_expr(cond, diags);
                let tl = self.check_expr(then_branch, diags);
                let el = else_branch
                    .as_ref()
                    .map(|e| self.check_expr(e, diags))
                    .unwrap_or(FlowLabel::PUBLIC_TRUSTED);
                cl.join(tl).join(el)
            }
            ExprKind::Block(b) | ExprKind::Transaction(b) => self.check_block(b, diags),
            ExprKind::Handle { cap, body, .. } => {
                let prev = self.allowed_caps.clone();
                if let Some(ref mut set) = self.allowed_caps {
                    set.insert(cap.clone());
                }
                let res = self.check_block(body, diags);
                self.allowed_caps = prev;
                res
            }
            _ => FlowLabel::PUBLIC_TRUSTED,
        }
    }
}
