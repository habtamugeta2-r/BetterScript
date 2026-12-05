//! L1 Hindley-Milner + Bidirectional Type Inference and L2 Dimensional Unit Algebra.

use std::collections::{BTreeMap, BTreeSet};

use bs_diagnostics::{DiagnosticBag, Span};
use bs_ir::tir::{EffectRow, Ty};
use bs_syntax::ast::{
    AssignOp, BinOp, Block, Expr, ExprKind, FnDecl, Item, ItemKind, Param, Pattern, Program, Stmt,
    StrInterpPart, UnaryOp,
};
use bs_units::{parse_unit_with_registry, Rational, Unit};

use crate::env::{
    module_fn_min_args, seed_prelude_and_stdlib, AliasDef, EnumDef, FnScheme, MethodInfo,
    StructDef, TraitDef, TypeDefs, DERIVED_TRAITS, KNOWN_MODULES,
};
use crate::resolve::{
    item_export_names, module_item_is_exported, std_module_namespace, ResolvedImports,
};

#[derive(Debug, Clone)]
pub struct TypeCheckOutput {
    pub defs: TypeDefs,
    pub fn_schemes: BTreeMap<String, FnScheme>,
    pub expr_types: BTreeMap<(usize, usize), Ty>,
}

pub fn check_types(
    prog: &Program,
    imported_names: &BTreeMap<String, String>,
    diags: &mut DiagnosticBag,
) -> TypeCheckOutput {
    let resolved = ResolvedImports {
        bindings: imported_names.clone(),
        ..Default::default()
    };
    check_types_with_imports(prog, &resolved, diags)
}

pub fn check_types_with_imports(
    prog: &Program,
    imported: &ResolvedImports,
    diags: &mut DiagnosticBag,
) -> TypeCheckOutput {
    let mut defs = TypeDefs::new();
    let mut fn_schemes: BTreeMap<String, FnScheme> = BTreeMap::new();
    let mut module_fns: BTreeMap<(String, String), FnScheme> = BTreeMap::new();
    seed_prelude_and_stdlib(&mut defs, &mut fn_schemes, &mut module_fns);

    // Collect type declarations and signatures from imported modules first.
    let mut token_defs: BTreeMap<(String, String), Ty> = BTreeMap::new();
    let mut has_token_catalogue = false;
    for loaded in imported.modules.values() {
        for item in &loaded.program.items {
            if module_item_is_exported(loaded, item) {
                collect_type_decl(item, &mut defs, diags);
                if let ItemKind::TokensDecl(td) = &item.kind {
                    has_token_catalogue = true;
                    register_token_types(td, &mut token_defs);
                }
            }
        }
    }
    for loaded in imported.modules.values() {
        for item in &loaded.program.items {
            if module_item_is_exported(loaded, item) {
                populate_type_bodies(item, &mut defs);
            }
        }
    }

    // Pass 1a: collect custom units, capabilities, enums, structs, traits, aliases
    for item in &prog.items {
        collect_type_decl(item, &mut defs, diags);
        if let ItemKind::TokensDecl(td) = &item.kind {
            has_token_catalogue = true;
            register_token_types(td, &mut token_defs);
        }
    }
    // Pass 1b: resolve struct fields & enum variant field types (allows forward references!)
    for item in &prog.items {
        populate_type_bodies(item, &mut defs);
    }

    let mut scopes_base: BTreeMap<String, Ty> = BTreeMap::new();
    for (local, src) in &imported.bindings {
        if !src.starts_with("std/") && !imported.modules.contains_key(src) {
            // Unresolved/in-memory abstract import falls back gracefully.
            scopes_base.insert(local.clone(), Ty::Error);
        }
    }

    let mut tc = TypeChecker {
        defs,
        fn_schemes,
        module_fns,
        module_consts: seed_module_consts(),
        imported_std_fns: BTreeMap::new(),
        imported_std_namespaces: BTreeMap::new(),
        token_defs,
        has_token_catalogue,
        scopes: vec![scopes_base],
        subst: Vec::new(),
        diags,
        in_style_context: false,
        current_struct: None,
        current_return_ty: None,
        expr_types: BTreeMap::new(),
    };

    // Import exported function/const/component/view/token bindings with real schemes.
    tc.import_resolved_modules(imported);

    // Pass 1c: collect function / store / state / derived / service / impl signatures
    for item in &prog.items {
        tc.collect_value_sig(item);
    }

    // Pass 1d: register stratified-Datalog relation names so `rel` facts and
    // rules resolve (`anchored.assert(...)`, `query(|x| supports(...))`, ...).
    for item in &prog.items {
        if let ItemKind::RelDecl(r) = &item.kind {
            tc.scopes
                .last_mut()
                .expect("scope")
                .insert(r.name.clone(), Ty::Struct(r.name.clone(), vec![]));
        }
    }

    // Pass 2: bidirectional inference + checking across all items & bodies
    for item in &prog.items {
        tc.check_item(item);
    }

    TypeCheckOutput {
        defs: tc.defs,
        fn_schemes: tc.fn_schemes,
        expr_types: tc.expr_types,
    }
}

fn infer_token_literal_ty(group: &str, expr: &Expr) -> Ty {
    match &expr.kind {
        ExprKind::RawStr(_) | ExprKind::Str(_) => Ty::Str,
        ExprKind::Bool(_) => Ty::Bool,
        ExprKind::Char(_) => Ty::Char,
        ExprKind::Int(_, None) => Ty::Int,
        ExprKind::Float(_, None) => Ty::Float,
        ExprKind::Decimal(_, None) => Ty::Decimal,
        ExprKind::Int(_, Some(u)) | ExprKind::Float(_, Some(u)) => {
            if let Ok(unit) = bs_units::parse_unit(u) {
                Ty::Quantity(Box::new(Ty::Float), unit)
            } else {
                token_group_ty(group)
            }
        }
        _ => token_group_ty(group),
    }
}

fn register_token_types(td: &bs_syntax::ast::TokensDef, out: &mut BTreeMap<(String, String), Ty>) {
    for (group, entries) in &td.groups {
        for (name, expr) in entries {
            out.insert(
                (group.clone(), name.clone()),
                infer_token_literal_ty(group, expr),
            );
        }
    }
}

fn token_group_ty(group: &str) -> Ty {
    match group {
        "color" | "palette" | "surface_color" => Ty::Struct("Color".into(), vec![]),
        "space" | "spacing" | "size" | "width" | "height" | "gap" | "radius" | "breakpoint" => {
            let px = bs_units::parse_unit("px").unwrap_or_else(|_| Unit::base(10, 1.0, "px"));
            Ty::Quantity(Box::new(Ty::Float), px)
        }
        "shadow" | "elevation" => Ty::Struct("Shadow".into(), vec![]),
        "border" | "stroke" => Ty::Struct("Border".into(), vec![]),
        "type" | "font" | "typography" => Ty::Struct("TypeStyle".into(), vec![]),
        "motion" | "duration" | "easing" => Ty::Struct("MotionCurve".into(), vec![]),
        "material" => Ty::Struct("Material".into(), vec![]),
        "z" => Ty::Int,
        _ => Ty::Str,
    }
}

fn seed_module_consts() -> BTreeMap<(String, String), Ty> {
    bs_stdlib::std_catalog().module_consts
}

fn extract_rational_const(expr: &Expr) -> Option<Rational> {
    match &expr.kind {
        ExprKind::Int(n, None) => i32::try_from(*n).ok().map(Rational::from_int),
        ExprKind::Float(f, None) => Rational::from_f64(*f),
        ExprKind::Unary {
            op: UnaryOp::Neg,
            expr: inner,
        } => extract_rational_const(inner).map(Rational::neg),
        ExprKind::Binary {
            op: BinOp::Div,
            left,
            right,
        } => {
            let l = extract_rational_const(left)?;
            let r = extract_rational_const(right)?;
            l.div(r)
        }
        _ => None,
    }
}

fn register_tokens_struct(defs: &mut TypeDefs, name: &str, td: &bs_syntax::ast::TokensDef) {
    let mut top_fields = BTreeMap::new();
    let mut top_order = Vec::new();
    for (group, entries) in &td.groups {
        let gty_name = format!("__TokensGroup_{name}_{group}");
        let mut gfields = BTreeMap::new();
        let mut gorder = Vec::new();
        for (k, expr) in entries {
            gfields.insert(k.clone(), (infer_token_literal_ty(group, expr), true));
            gorder.push(k.clone());
        }
        defs.structs.insert(
            gty_name.clone(),
            StructDef {
                generics: Vec::new(),
                fields: gfields,
                field_order: gorder,
                states: Vec::new(),
                attrs: Vec::new(),
            },
        );
        top_fields.insert(group.clone(), (Ty::Struct(gty_name, Vec::new()), true));
        top_order.push(group.clone());
    }
    defs.structs.insert(
        name.to_string(),
        StructDef {
            generics: Vec::new(),
            fields: top_fields,
            field_order: top_order,
            states: Vec::new(),
            attrs: Vec::new(),
        },
    );
}

fn collect_type_decl(item: &Item, defs: &mut TypeDefs, diags: &mut DiagnosticBag) {
    match &item.kind {
        ItemKind::UnitDecl { name, expr } => {
            match parse_unit_with_registry(expr, &defs.units, item.span) {
                Ok(u) => defs.units.register(name.clone(), u),
                Err(e) => diags.push(e),
            }
        }
        ItemKind::CapabilityDecl(cap) => {
            defs.capabilities.insert(cap.name.clone());
        }
        ItemKind::Struct {
            name,
            generics,
            state_transitions,
            ..
        } => {
            // Allow user declarations to shadow seeded prelude marker types.
            defs.enums.remove(name);
            defs.aliases.remove(name);
            let attrs = item.attrs.iter().map(|a| a.name.clone()).collect();
            defs.structs.insert(
                name.clone(),
                StructDef {
                    generics: generics.clone(),
                    fields: BTreeMap::new(),
                    field_order: Vec::new(),
                    states: state_transitions.clone(),
                    attrs,
                },
            );
        }
        ItemKind::Enum {
            name,
            generics,
            open,
            ..
        } => {
            defs.structs.remove(name);
            defs.aliases.remove(name);
            defs.enums.insert(
                name.clone(),
                EnumDef {
                    generics: generics.clone(),
                    open: *open,
                    variants: BTreeMap::new(),
                },
            );
        }
        ItemKind::Trait {
            name, assoc_types, ..
        } => {
            defs.traits.insert(
                name.clone(),
                TraitDef {
                    assoc_types: assoc_types.clone(),
                    methods: BTreeMap::new(),
                },
            );
        }
        ItemKind::TypeAlias {
            name,
            generics,
            ty,
            where_pred,
        } => {
            defs.structs.remove(name);
            defs.enums.remove(name);
            let resolved = crate::env::resolve_type_expr(ty, defs);
            defs.aliases.insert(
                name.clone(),
                AliasDef {
                    generics: generics.clone(),
                    target: resolved,
                    is_refined: where_pred.is_some(),
                    has_size_bound: ty.declared_max_size().is_some(),
                },
            );
        }
        ItemKind::Component(c) => {
            for sub in &c.logic {
                collect_type_decl(sub, defs, diags);
            }
        }
        ItemKind::TokensDecl(td) => {
            register_tokens_struct(defs, &td.name, td);
        }
        _ => {}
    }
}

fn populate_type_bodies(item: &Item, defs: &mut TypeDefs) {
    match &item.kind {
        ItemKind::Struct { name, fields, .. } => {
            let mut fmap = BTreeMap::new();
            let mut order = Vec::new();
            for f in fields {
                let ty = crate::env::resolve_type_expr(&f.ty, defs);
                order.push(f.name.clone());
                fmap.insert(f.name.clone(), (ty, f.default.is_some()));
            }
            if let Some(sd) = defs.structs.get_mut(name) {
                sd.fields = fmap;
                sd.field_order = order;
            }
        }
        ItemKind::Enum { name, variants, .. } => {
            let mut vmap = BTreeMap::new();
            for v in variants {
                let ftys = v
                    .fields
                    .iter()
                    .map(|(_, te)| crate::env::resolve_type_expr(te, defs))
                    .collect();
                vmap.insert(v.name.clone(), ftys);
            }
            if let Some(ed) = defs.enums.get_mut(name) {
                ed.variants = vmap;
            }
        }
        ItemKind::Trait { name, methods, .. } => {
            let mut mmap = BTreeMap::new();
            for m in methods {
                let params = m
                    .params
                    .iter()
                    .map(|p| {
                        p.ty.as_ref()
                            .map(|t| crate::env::resolve_type_expr(t, defs))
                            .unwrap_or(Ty::Unit)
                    })
                    .collect();
                let ret = m
                    .return_type
                    .as_ref()
                    .map(|t| crate::env::resolve_type_expr(t, defs))
                    .unwrap_or(Ty::Unit);
                mmap.insert(
                    m.name.clone(),
                    (
                        FnScheme {
                            generics: Vec::new(),
                            params,
                            ret,
                            uses: m.uses.iter().cloned().collect(),
                        },
                        m.default_body.is_some(),
                    ),
                );
            }
            if let Some(td) = defs.traits.get_mut(name) {
                td.methods = mmap;
            }
        }
        ItemKind::TypeAlias {
            name,
            generics,
            ty,
            where_pred,
        } => {
            let resolved = crate::env::resolve_type_expr(ty, defs);
            defs.aliases.insert(
                name.clone(),
                AliasDef {
                    generics: generics.clone(),
                    target: resolved,
                    is_refined: where_pred.is_some(),
                    has_size_bound: ty.declared_max_size().is_some(),
                },
            );
        }
        ItemKind::Component(c) => {
            for sub in &c.logic {
                populate_type_bodies(sub, defs);
            }
        }
        _ => {}
    }
}

struct TypeChecker<'a> {
    defs: TypeDefs,
    fn_schemes: BTreeMap<String, FnScheme>,
    module_fns: BTreeMap<(String, String), FnScheme>,
    module_consts: BTreeMap<(String, String), Ty>,
    imported_std_fns: BTreeMap<String, (String, String)>,
    imported_std_namespaces: BTreeMap<String, String>,
    token_defs: BTreeMap<(String, String), Ty>,
    has_token_catalogue: bool,
    scopes: Vec<BTreeMap<String, Ty>>,
    subst: Vec<Option<Ty>>,
    diags: &'a mut DiagnosticBag,
    in_style_context: bool,
    current_struct: Option<String>,
    current_return_ty: Option<Ty>,
    expr_types: BTreeMap<(usize, usize), Ty>,
}

impl<'a> TypeChecker<'a> {
    fn fresh_var(&mut self) -> Ty {
        let id = self.subst.len() as u32;
        self.subst.push(None);
        Ty::Infer(id)
    }

    fn resolve(&self, ty: &Ty) -> Ty {
        match ty {
            Ty::Infer(id) => match self.subst.get(*id as usize) {
                Some(Some(bound)) => self.resolve(bound),
                _ => Ty::Infer(*id),
            },
            Ty::List(a) => Ty::List(Box::new(self.resolve(a))),
            Ty::Set(a) => Ty::Set(Box::new(self.resolve(a))),
            Ty::Option(a) => Ty::Option(Box::new(self.resolve(a))),
            Ty::Streamed(a) => Ty::Streamed(Box::new(self.resolve(a))),
            Ty::Linear(a) => Ty::Linear(Box::new(self.resolve(a))),
            Ty::Secret(a) => Ty::Secret(Box::new(self.resolve(a))),
            Ty::Tainted(a) => Ty::Tainted(Box::new(self.resolve(a))),
            Ty::Pinned(a) => Ty::Pinned(Box::new(self.resolve(a))),
            Ty::Task(a) => Ty::Task(Box::new(self.resolve(a))),
            Ty::Result(ok, err) => {
                Ty::Result(Box::new(self.resolve(ok)), Box::new(self.resolve(err)))
            }
            Ty::Map(k, v) => Ty::Map(Box::new(self.resolve(k)), Box::new(self.resolve(v))),
            Ty::Table(r, k, m) => Ty::Table(Box::new(self.resolve(r)), k.clone(), *m),
            Ty::Tuple(ts) => Ty::Tuple(ts.iter().map(|t| self.resolve(t)).collect()),
            Ty::Borrow { mutable, inner } => Ty::Borrow {
                mutable: *mutable,
                inner: Box::new(self.resolve(inner)),
            },
            Ty::Sized { base, max } => Ty::Sized {
                base: Box::new(self.resolve(base)),
                max: *max,
            },
            Ty::Refined {
                base,
                alias,
                provenance,
            } => Ty::Refined {
                base: Box::new(self.resolve(base)),
                alias: alias.clone(),
                provenance: *provenance,
            },
            Ty::Fn { params, ret, uses } => Ty::Fn {
                params: params.iter().map(|p| self.resolve(p)).collect(),
                ret: Box::new(self.resolve(ret)),
                uses: uses.clone(),
            },
            other => other.clone(),
        }
    }

    fn occurs(&self, var: u32, ty: &Ty) -> bool {
        let r = self.resolve(ty);
        match r {
            Ty::Infer(v) => v == var,
            Ty::List(a)
            | Ty::Set(a)
            | Ty::Option(a)
            | Ty::Linear(a)
            | Ty::Secret(a)
            | Ty::Tainted(a)
            | Ty::Pinned(a)
            | Ty::Streamed(a)
            | Ty::Task(a)
            | Ty::Sized { base: a, .. }
            | Ty::Refined { base: a, .. }
            | Ty::Borrow { inner: a, .. }
            | Ty::Quantity(a, _)
            | Ty::Vec(_, a) => self.occurs(var, &a),
            Ty::Result(a, b) | Ty::Map(a, b) => self.occurs(var, &a) || self.occurs(var, &b),
            Ty::Tuple(ts) => ts.iter().any(|t| self.occurs(var, t)),
            Ty::Fn { params, ret, .. } => {
                params.iter().any(|p| self.occurs(var, p)) || self.occurs(var, &ret)
            }
            _ => false,
        }
    }

    fn instantiate_scheme(&mut self, scheme: &FnScheme) -> (Vec<Ty>, Ty, EffectRow) {
        let mut map = BTreeMap::new();
        for g in &scheme.generics {
            map.insert(g.clone(), self.fresh_var());
        }
        // Also instantiate implicit single-letter params `T`, `E`, `K`, `V`
        for letter in ["T", "E", "K", "V", "U", "A", "B"] {
            if !map.contains_key(letter) {
                map.insert(letter.to_string(), self.fresh_var());
            }
        }
        let params = scheme
            .params
            .iter()
            .map(|p| Self::sub_type_params(p, &map))
            .collect();
        let ret = Self::sub_type_params(&scheme.ret, &map);
        (params, ret, scheme.uses.clone())
    }

    fn sub_type_params(ty: &Ty, map: &BTreeMap<String, Ty>) -> Ty {
        match ty {
            Ty::TypeParam(n) => map
                .get(n)
                .cloned()
                .unwrap_or_else(|| Ty::TypeParam(n.clone())),
            Ty::Option(a) => Ty::Option(Box::new(Self::sub_type_params(a, map))),
            Ty::List(a) => Ty::List(Box::new(Self::sub_type_params(a, map))),
            Ty::Set(a) => Ty::Set(Box::new(Self::sub_type_params(a, map))),
            Ty::Streamed(a) => Ty::Streamed(Box::new(Self::sub_type_params(a, map))),
            Ty::Linear(a) => Ty::Linear(Box::new(Self::sub_type_params(a, map))),
            Ty::Secret(a) => Ty::Secret(Box::new(Self::sub_type_params(a, map))),
            Ty::Tainted(a) => Ty::Tainted(Box::new(Self::sub_type_params(a, map))),
            Ty::Pinned(a) => Ty::Pinned(Box::new(Self::sub_type_params(a, map))),
            Ty::Task(a) => Ty::Task(Box::new(Self::sub_type_params(a, map))),
            Ty::Result(a, b) => Ty::Result(
                Box::new(Self::sub_type_params(a, map)),
                Box::new(Self::sub_type_params(b, map)),
            ),
            Ty::Map(a, b) => Ty::Map(
                Box::new(Self::sub_type_params(a, map)),
                Box::new(Self::sub_type_params(b, map)),
            ),
            Ty::Tuple(ts) => Ty::Tuple(ts.iter().map(|t| Self::sub_type_params(t, map)).collect()),
            Ty::Borrow { mutable, inner } => Ty::Borrow {
                mutable: *mutable,
                inner: Box::new(Self::sub_type_params(inner, map)),
            },
            Ty::Fn { params, ret, uses } => Ty::Fn {
                params: params
                    .iter()
                    .map(|p| Self::sub_type_params(p, map))
                    .collect(),
                ret: Box::new(Self::sub_type_params(ret, map)),
                uses: uses.clone(),
            },
            other => other.clone(),
        }
    }

    fn push_scope(&mut self) {
        self.scopes.push(BTreeMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn bind(&mut self, name: String, ty: Ty) {
        if let Some(top) = self.scopes.last_mut() {
            top.insert(name, ty);
        }
    }

    fn lookup(&self, name: &str) -> Option<Ty> {
        for s in self.scopes.iter().rev() {
            if let Some(t) = s.get(name) {
                return Some(t.clone());
            }
        }
        if let Some(f) = self.fn_schemes.get(name) {
            return Some(Ty::Fn {
                params: f.params.clone(),
                ret: Box::new(f.ret.clone()),
                uses: f.uses.clone(),
            });
        }
        None
    }

    fn unify(&mut self, expected: &Ty, actual: &Ty, span: Span) -> bool {
        let exp = self.resolve(expected);
        let act = self.resolve(actual);

        if matches!(exp, Ty::Error | Ty::Never) || matches!(act, Ty::Error | Ty::Never) {
            return true;
        }
        if exp == act {
            return true;
        }

        // HM type variable unification
        if let Ty::Infer(id) = exp {
            if !self.occurs(id, &act) {
                self.subst[id as usize] = Some(act);
            }
            return true;
        }
        if let Ty::Infer(id) = act {
            if !self.occurs(id, &exp) {
                self.subst[id as usize] = Some(exp);
            }
            return true;
        }

        // Transparently peel Refinement / Sized wrappers on compatibility when base matches
        if let Ty::Refined { base, .. } | Ty::Sized { base, .. } = &exp {
            return self.unify(base, &act, span);
        }
        if let Ty::Refined { base, .. } | Ty::Sized { base, .. } = &act {
            return self.unify(&exp, base, span);
        }

        // Also treat `TypeParam` identically when checking uninstantiated generic bodies
        if matches!(exp, Ty::TypeParam(_)) || matches!(act, Ty::TypeParam(_)) {
            return true;
        }

        match (&exp, &act) {
            (Ty::Quantity(b1, u1), Ty::Quantity(b2, u2)) => {
                if !u1.same_dimension(u2) {
                    self.diags.error(
                        "T-214",
                        format!("type mismatch: unit mismatch ({} vs {})", u1, u2),
                        span,
                    );
                    return false;
                }
                let r1 = self.resolve(b1);
                let r2 = self.resolve(b2);
                if matches!((&r1, &r2), (Ty::Int, Ty::Float) | (Ty::Float, Ty::Int)) {
                    return true;
                }
                self.unify(&r1, &r2, span)
            }
            (Ty::Quantity(_, u), scalar) | (scalar, Ty::Quantity(_, u))
                if u.is_dimensionless() && matches!(scalar, Ty::Int | Ty::Float) =>
            {
                true
            }
            (Ty::List(a), Ty::List(b))
            | (Ty::Set(a), Ty::Set(b))
            | (Ty::Option(a), Ty::Option(b))
            | (Ty::Streamed(a), Ty::Streamed(b))
            | (Ty::Linear(a), Ty::Linear(b))
            | (Ty::Secret(a), Ty::Secret(b))
            | (Ty::Tainted(a), Ty::Tainted(b))
            | (Ty::Pinned(a), Ty::Pinned(b))
            | (Ty::Task(a), Ty::Task(b)) => self.unify(a, b, span),
            (Ty::Result(ok1, err1), Ty::Result(ok2, err2)) => {
                self.unify(ok1, ok2, span) && self.unify(err1, err2, span)
            }
            (Ty::Map(k1, v1), Ty::Map(k2, v2)) => {
                self.unify(k1, k2, span) && self.unify(v1, v2, span)
            }
            (Ty::Table(r1, k1, _), Ty::Table(r2, k2, _)) => k1 == k2 && self.unify(r1, r2, span),
            // Empty list `[]` (`List(Infer)`) assignable to `table<Row by id>` too!
            (Ty::Table(_, _, _), Ty::List(_)) => true,
            (Ty::Tuple(ts1), Ty::Tuple(ts2)) => {
                if ts1.len() != ts2.len() {
                    self.diags.error(
                        "T-214",
                        format!("type mismatch: expected {exp}, found {act}"),
                        span,
                    );
                    return false;
                }
                ts1.iter()
                    .zip(ts2.iter())
                    .all(|(a, b)| self.unify(a, b, span))
            }
            (Ty::Vec(n1, b1), Ty::Vec(n2, b2)) if n1 == n2 => self.unify(b1, b2, span),
            // Literal list `[0m, 0m, 0m]` coercible to `vec3<m>`!
            (Ty::Vec(n, elem), Ty::List(list_elem)) => {
                let _ = n;
                self.unify(elem, list_elem, span)
            }
            (
                Ty::Borrow {
                    mutable: m1,
                    inner: i1,
                },
                Ty::Borrow {
                    mutable: m2,
                    inner: i2,
                },
            ) => {
                if *m1 && !*m2 {
                    self.diags.error(
                        "T-214",
                        format!("type mismatch: expected mutable borrow {exp}, found {act}"),
                        span,
                    );
                    return false;
                }
                self.unify(i1, i2, span)
            }
            // Auto-deref or auto-borrow for clean reference parameter passing (`fn f(d: &mut Doc)` called with `f(d)`)
            (other, Ty::Borrow { inner, .. }) if !matches!(other, Ty::Borrow { .. }) => {
                self.unify(other, inner, span)
            }
            (Ty::Borrow { inner, .. }, other) if !matches!(other, Ty::Borrow { .. }) => {
                self.unify(inner, other, span)
            }
            (Ty::Uid(a), Ty::Uid(b)) if a == b || a == "Entity" || b == "Entity" => true,
            (Ty::Struct(n1, a1), Ty::Struct(n2, a2)) => {
                if n1 != n2 {
                    self.diags.error(
                        "T-214",
                        format!("type mismatch: expected {exp}, found {act}"),
                        span,
                    );
                    return false;
                }
                if a1.len() == a2.len() {
                    a1.iter()
                        .zip(a2.iter())
                        .all(|(x, y)| self.unify(x, y, span))
                } else {
                    true
                }
            }
            (Ty::Enum(n1, _), Ty::Enum(n2, _)) => {
                if n1 != n2 {
                    self.diags.error(
                        "T-214",
                        format!("type mismatch: expected {exp}, found {act}"),
                        span,
                    );
                    return false;
                }
                true
            }
            (
                Ty::Fn {
                    params: p1,
                    ret: r1,
                    uses: u1,
                },
                Ty::Fn {
                    params: p2,
                    ret: r2,
                    uses: u2,
                },
            ) => {
                if p1.len() != p2.len() {
                    self.diags.error(
                        "T-214",
                        format!("type mismatch: expected {exp}, found {act}"),
                        span,
                    );
                    return false;
                }
                // Effect row subtyping: actual effects must be a subset of expected effects (`u2 ⊆ u1`)
                let excess: Vec<String> = u2.difference(u1).cloned().collect();
                if !excess.is_empty() {
                    self.diags.error(
                        "T-214",
                        format!(
                            "type mismatch: effect row {{{}}} is not permitted where {{{}}} is expected",
                            u2.iter().cloned().collect::<Vec<_>>().join(", "),
                            u1.iter().cloned().collect::<Vec<_>>().join(", ")
                        ),
                        span,
                    );
                    return false;
                }
                p1.iter()
                    .zip(p2.iter())
                    .all(|(a, b)| self.unify(a, b, span))
                    && self.unify(r1, r2, span)
            }
            _ => {
                self.diags.error(
                    "T-214",
                    format!("type mismatch: expected {exp}, found {act}"),
                    span,
                );
                false
            }
        }
    }

    fn register_namespace_module(&mut self, ns: &str, spec: &str, imported: &ResolvedImports) {
        self.bind(ns.to_string(), Ty::Struct(ns.to_string(), vec![]));
        if spec.starts_with("std/") {
            if let Some(canon) = std_module_namespace(spec) {
                self.imported_std_namespaces
                    .insert(ns.to_string(), canon.to_string());
            }
            return;
        }
        if let Some(loaded) = imported.modules.get(spec) {
            for item in &loaded.program.items {
                if !module_item_is_exported(loaded, item) {
                    continue;
                }
                match &item.kind {
                    ItemKind::Fn(f) => {
                        let scheme = self.fn_decl_to_scheme(f, None);
                        self.module_fns
                            .insert((ns.to_string(), f.name.clone()), scheme);
                    }
                    ItemKind::Const { name, ty, value } => {
                        let cty = ty
                            .as_ref()
                            .map(|t| crate::env::resolve_type_expr(t, &self.defs))
                            .unwrap_or_else(|| self.infer_literal_hint(value));
                        self.module_consts
                            .insert((ns.to_string(), name.clone()), cty);
                    }
                    ItemKind::TokensDecl(td) => {
                        self.module_consts.insert(
                            (ns.to_string(), td.name.clone()),
                            Ty::Struct(td.name.clone(), vec![]),
                        );
                    }
                    _ => {}
                }
            }
        }
    }

    fn import_resolved_modules(&mut self, imported: &ResolvedImports) {
        let mut exported_items: BTreeMap<(String, String), Item> = BTreeMap::new();
        let mut single_exports: BTreeMap<String, Option<Item>> = BTreeMap::new();
        for (spec, loaded) in &imported.modules {
            for item in &loaded.program.items {
                if module_item_is_exported(loaded, item) {
                    if let ItemKind::Impl { .. } = &item.kind {
                        self.collect_value_sig(item);
                    } else if !matches!(item.kind, ItemKind::Stmt(_)) {
                        single_exports
                            .entry(spec.clone())
                            .and_modify(|slot| *slot = None)
                            .or_insert_with(|| Some(item.clone()));
                    }
                    for name in item_export_names(item) {
                        exported_items.insert((spec.clone(), name), item.clone());
                    }
                }
            }
        }
        // Register named imports (with alias support and builtin std/ lookup)
        for (local, (spec, orig)) in &imported.named_bindings {
            if spec.starts_with("std/") {
                if let Some(ns) = std_module_namespace(spec) {
                    if self
                        .module_fns
                        .contains_key(&(ns.to_string(), orig.clone()))
                    {
                        self.imported_std_fns
                            .insert(local.clone(), (ns.to_string(), orig.clone()));
                        continue;
                    }
                    if let Some(cty) = self
                        .module_consts
                        .get(&(ns.to_string(), orig.clone()))
                        .cloned()
                    {
                        self.bind(local.clone(), cty);
                        continue;
                    }
                }
                self.bind(local.clone(), Ty::Struct(local.clone(), vec![]));
            } else if let Some(item) = exported_items.get(&(spec.clone(), orig.clone())) {
                self.register_exported_binding(local, item);
            }
        }
        // Register namespace imports (`import * as ns from "./mod"` or `"std/..."`)
        for (ns, spec) in &imported.namespace_bindings {
            self.register_namespace_module(ns, spec, imported);
        }
        // Register default imports (`import Theme from "./theme.bst"` or `import str from "std/str"`)
        for (local, spec) in &imported.default_bindings {
            if spec.starts_with("std/") {
                self.register_namespace_module(local, spec, imported);
            } else if let Some(item) = exported_items.get(&(spec.clone(), local.clone())) {
                self.register_exported_binding(local, item);
            } else if let Some(Some(single)) = single_exports.get(spec) {
                self.register_exported_binding(local, single);
            } else {
                self.register_namespace_module(local, spec, imported);
            }
        }
    }

    fn register_exported_binding(&mut self, local: &str, item: &Item) {
        match &item.kind {
            ItemKind::Fn(f) => {
                let scheme = self.fn_decl_to_scheme(f, None);
                self.fn_schemes.insert(local.to_string(), scheme);
            }
            ItemKind::Const { ty, value, .. } => {
                let cty = ty
                    .as_ref()
                    .map(|t| crate::env::resolve_type_expr(t, &self.defs))
                    .unwrap_or_else(|| self.infer_literal_hint(value));
                self.bind(local.to_string(), cty);
            }
            ItemKind::Component(c) => {
                let params = c
                    .params
                    .iter()
                    .map(|p| self.resolve_param(p, None))
                    .collect();
                self.fn_schemes.insert(
                    local.to_string(),
                    FnScheme {
                        generics: vec![],
                        params,
                        ret: Ty::Struct("UiInstance".into(), vec![]),
                        uses: c.uses.iter().cloned().collect(),
                    },
                );
            }
            ItemKind::ViewDecl(v) => {
                let params = v
                    .params
                    .iter()
                    .map(|p| self.resolve_param(p, None))
                    .collect();
                self.fn_schemes.insert(
                    local.to_string(),
                    FnScheme {
                        generics: vec![],
                        params,
                        ret: Ty::Struct("VNode".into(), vec![]),
                        uses: v.uses.iter().cloned().collect(),
                    },
                );
            }
            ItemKind::Behavior(b) => {
                let params = b
                    .params
                    .iter()
                    .map(|p| self.resolve_param(p, None))
                    .collect();
                self.fn_schemes.insert(
                    local.to_string(),
                    FnScheme {
                        generics: b.generics.clone(),
                        params,
                        ret: Ty::Unit,
                        uses: b.uses.iter().cloned().collect(),
                    },
                );
            }
            ItemKind::TokensDecl(td) => {
                if local != td.name {
                    register_tokens_struct(&mut self.defs, local, td);
                }
                self.bind(local.to_string(), Ty::Struct(local.to_string(), vec![]));
            }
            ItemKind::Struct { .. } => {
                self.bind(local.to_string(), Ty::Struct(local.to_string(), vec![]));
            }
            ItemKind::Enum { .. } => {
                self.bind(local.to_string(), Ty::Enum(local.to_string(), vec![]));
            }
            _ => {}
        }
    }

    fn infer_literal_hint(&mut self, expr: &Expr) -> Ty {
        match &expr.kind {
            ExprKind::Int(_, u) => self.wrap_unit(Ty::Int, u.as_deref(), expr.span),
            ExprKind::Float(_, u) => self.wrap_unit(Ty::Float, u.as_deref(), expr.span),
            ExprKind::Decimal(_, _) => Ty::Decimal,
            ExprKind::Bool(_) => Ty::Bool,
            ExprKind::Str(_) | ExprKind::RawStr(_) => Ty::Str,
            ExprKind::Char(_) => Ty::Char,
            ExprKind::Bytes(_) => Ty::Bytes,
            _ => self.fresh_var(),
        }
    }

    fn collect_value_sig(&mut self, item: &Item) {
        match &item.kind {
            ItemKind::Fn(f) => {
                let scheme = self.fn_decl_to_scheme(f, None);
                self.fn_schemes.insert(f.name.clone(), scheme);
            }
            ItemKind::ServiceDecl(svc) => {
                for m in &svc.methods {
                    let scheme = self.fn_decl_to_scheme(m, None);
                    self.module_fns
                        .insert((svc.name.clone(), m.name.clone()), scheme);
                }
            }
            ItemKind::Impl {
                trait_name,
                target,
                methods,
            } => {
                let mut list = Vec::new();
                for m in methods {
                    let mut call_scheme = self.fn_decl_to_scheme(m, Some(target));
                    call_scheme.params = m
                        .params
                        .iter()
                        .filter(|p| p.name != "self")
                        .map(|p| self.resolve_param(p, Some(target)))
                        .collect();
                    let key = format!("{target}.{}", m.name);
                    if trait_name.is_none() || !self.fn_schemes.contains_key(&key) {
                        self.fn_schemes.insert(key, call_scheme.clone());
                    }
                    list.push(MethodInfo {
                        name: m.name.clone(),
                        scheme: call_scheme,
                        requires_state: m.requires_state.clone(),
                        transitions_to: m.transitions_to.clone(),
                    });
                }
                self.defs
                    .impls
                    .entry((target.clone(), trait_name.clone()))
                    .or_default()
                    .extend(list);
            }
            ItemKind::Component(c) => {
                for sub in &c.logic {
                    self.collect_value_sig(sub);
                }
            }
            ItemKind::Behavior(b) => {
                let params = b
                    .params
                    .iter()
                    .map(|p| self.resolve_param(p, None))
                    .collect();
                self.fn_schemes.insert(
                    b.name.clone(),
                    FnScheme {
                        generics: b.generics.clone(),
                        params,
                        ret: Ty::Unit,
                        uses: b.uses.iter().cloned().collect(),
                    },
                );
            }
            _ => {}
        }
    }

    fn fn_decl_to_scheme(&self, f: &FnDecl, self_ty: Option<&str>) -> FnScheme {
        let params = f
            .params
            .iter()
            .map(|p| self.resolve_param(p, self_ty))
            .collect();
        let ret = f
            .return_type
            .as_ref()
            .map(|t| {
                let resolved = crate::env::resolve_type_expr(t, &self.defs);
                if let Some(st) = self_ty {
                    replace_self_ty(&resolved, st)
                } else {
                    resolved
                }
            })
            .unwrap_or(Ty::Unit);
        FnScheme {
            generics: f.generics.clone(),
            params,
            ret,
            uses: f.uses.iter().flatten().cloned().collect(),
        }
    }

    fn resolve_param(&self, p: &Param, self_ty: Option<&str>) -> Ty {
        p.ty.as_ref()
            .map(|t| {
                let r = crate::env::resolve_type_expr(t, &self.defs);
                if let Some(st) = self_ty {
                    replace_self_ty(&r, st)
                } else {
                    r
                }
            })
            .unwrap_or(Ty::Error)
    }

    fn check_item(&mut self, item: &Item) {
        self.check_derive_attrs(item);
        match &item.kind {
            ItemKind::Const { name, ty, value }
            | ItemKind::Let {
                name, ty, value, ..
            } => {
                let expected = ty
                    .as_ref()
                    .map(|t| crate::env::resolve_type_expr(t, &self.defs));
                let val_ty = self.check_or_synth(value, expected.as_ref());
                self.bind(name.clone(), expected.unwrap_or(val_ty));
            }
            ItemKind::State {
                name, ty, value, ..
            } => {
                let expected = ty
                    .as_ref()
                    .map(|t| crate::env::resolve_type_expr(t, &self.defs));
                let val_ty = self.check_or_synth(value, expected.as_ref());
                self.bind(name.clone(), expected.unwrap_or(val_ty));
            }
            ItemKind::Store {
                name,
                ty,
                value,
                invariant,
                ..
            } => {
                let expected = ty
                    .as_ref()
                    .map(|t| crate::env::resolve_type_expr(t, &self.defs));
                let val_ty = self.check_or_synth(value, expected.as_ref());
                let bound = expected.unwrap_or(val_ty);
                self.bind(name.clone(), bound);
                if let Some(inv) = invariant {
                    let it = self.synth_expr(inv);
                    self.unify(&Ty::Bool, &it, inv.span);
                }
            }
            ItemKind::Derived { name, ty, body } | ItemKind::Lens { name, ty, body } => {
                let expected = ty
                    .as_ref()
                    .map(|t| crate::env::resolve_type_expr(t, &self.defs));
                let bt = self.check_or_synth(body, expected.as_ref());
                self.bind(name.clone(), expected.unwrap_or(bt));
            }
            ItemKind::Effect {
                when_cond, body, ..
            } => {
                if let Some(w) = when_cond {
                    let wt = self.synth_expr(w);
                    self.unify(&Ty::Bool, &wt, w.span);
                }
                self.check_block(body, None);
            }
            ItemKind::Fn(f) => self.check_fn(f, None),
            ItemKind::Impl {
                trait_name,
                target,
                methods,
            } => {
                if let Some(tr_name) = trait_name {
                    if let Some(tr) = self.defs.traits.get(tr_name).cloned() {
                        for (req_method, (_, has_default)) in &tr.methods {
                            if !*has_default && !methods.iter().any(|m| &m.name == req_method) {
                                self.diags.error(
                                    "T-240",
                                    format!(
                                        "impl {} for {} is missing required trait method '{}'",
                                        tr_name, target, req_method
                                    ),
                                    item.span,
                                );
                            }
                        }
                    }
                }
                self.current_struct = Some(target.clone());
                for m in methods {
                    self.check_fn(m, Some(target));
                }
                self.current_struct = None;
            }
            ItemKind::Component(c) => {
                self.push_scope();
                for p in &c.params {
                    let pt = self.resolve_param(p, None);
                    self.bind(p.name.clone(), pt);
                }
                for sub in &c.logic {
                    self.collect_value_sig(sub);
                }
                for sub in &c.logic {
                    self.check_item(sub);
                }
                self.in_style_context = true;
                // Layout units inside style items are checked safely inside style context
                for si in &c.style {
                    self.check_style_item(si);
                }
                self.in_style_context = false;
                self.pop_scope();
            }
            ItemKind::Validator { params, body, .. } => {
                self.push_scope();
                for p in params {
                    let pt = self.resolve_param(p, None);
                    self.bind(p.name.clone(), pt);
                }
                self.check_block(body, Some(&Ty::Bool));
                self.pop_scope();
            }
            ItemKind::ServiceDecl(svc) => {
                for m in &svc.methods {
                    self.check_fn(m, None);
                }
            }
            ItemKind::Test { body, .. } | ItemKind::Property { body, .. } => {
                self.check_block(body, None);
            }
            ItemKind::Stmt(s) => {
                self.check_stmt(s);
            }
            _ => {}
        }
    }

    fn check_style_item(&mut self, si: &bs_syntax::ast::StyleItem) {
        match si {
            bs_syntax::ast::StyleItem::Prop { value, .. } => {
                let _ = self.synth_expr(value);
            }
            bs_syntax::ast::StyleItem::When { props, .. } => {
                for (_, v) in props {
                    let _ = self.synth_expr(v);
                }
            }
            bs_syntax::ast::StyleItem::Rule { props, whens, .. } => {
                for (_, v) in props {
                    let _ = self.synth_expr(v);
                }
                for (_, ps) in whens {
                    for (_, v) in ps {
                        let _ = self.synth_expr(v);
                    }
                }
            }
            bs_syntax::ast::StyleItem::Env { rules, .. } => {
                for r in rules {
                    self.check_style_item(r);
                }
            }
            bs_syntax::ast::StyleItem::Use { args, .. } => {
                for a in args {
                    let _ = self.synth_expr(&a.value);
                }
            }
        }
    }

    fn check_derive_attrs(&mut self, item: &Item) {
        let (name, fields) = match &item.kind {
            ItemKind::Struct { name, fields, .. } => (name, fields),
            _ => return,
        };
        for attr in &item.attrs {
            if attr.name != "derive" {
                continue;
            }
            for arg in &attr.args {
                let trait_name = match &arg.value.kind {
                    ExprKind::Ident(s) => s.as_str(),
                    _ => continue,
                };
                if !DERIVED_TRAITS.contains(&trait_name) {
                    self.diags.error(
                        "O-316",
                        format!("unknown trait '{}' in @derive on '{}'", trait_name, name),
                        attr.span,
                    );
                    continue;
                }
                for f in fields {
                    let ft = crate::env::resolve_type_expr(&f.ty, &self.defs);
                    match trait_name {
                        "Ord" | "PartialOrd" if ft.contains_float() => {
                            self.diags.error(
                                "O-311",
                                format!("@derive({trait_name}) on '{}' cannot derive ordering over float field '{}'", name, f.name),
                                attr.span,
                            );
                        }
                        "Display" | "Debug" if ft.contains_secret() => {
                            self.diags.error(
                                "O-312",
                                format!(
                                    "@derive({trait_name}) on '{}' cannot expose Secret field '{}'",
                                    name, f.name
                                ),
                                attr.span,
                            );
                        }
                        "Hash" if ft.contains_float() => {
                            self.diags.error(
                                "O-313",
                                format!(
                                    "@derive(Hash) on '{}' forbids float field '{}'",
                                    name, f.name
                                ),
                                attr.span,
                            );
                        }
                        "Serialize" if ft.contains_secret() => {
                            self.diags.error(
                                "O-314",
                                format!(
                                    "@derive(Serialize) on '{}' cannot serialize Secret field '{}'",
                                    name, f.name
                                ),
                                attr.span,
                            );
                        }
                        "Default" if ft.contains_linear() => {
                            self.diags.error(
                                "O-315",
                                format!(
                                    "@derive(Default) on '{}' cannot fabricate Linear field '{}'",
                                    name, f.name
                                ),
                                attr.span,
                            );
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    fn check_fn(&mut self, f: &FnDecl, self_ty: Option<&str>) {
        self.push_scope();
        for p in &f.params {
            let pt = if p.name == "self" {
                if let Some(st) = self_ty {
                    if let Some(te) = &p.ty {
                        replace_self_ty(&crate::env::resolve_type_expr(te, &self.defs), st)
                    } else {
                        Ty::Struct(st.to_string(), vec![])
                    }
                } else {
                    self.resolve_param(p, None)
                }
            } else {
                self.resolve_param(p, self_ty)
            };
            self.bind(p.name.clone(), pt);
        }
        let ret_expected = f.return_type.as_ref().map(|t| {
            let r = crate::env::resolve_type_expr(t, &self.defs);
            if let Some(st) = self_ty {
                replace_self_ty(&r, st)
            } else {
                r
            }
        });
        self.current_return_ty = ret_expected.clone();
        // If function is a service stub with UnitLit body and non-Unit declared return type, don't check body against return type
        let is_stub = matches!(f.body.kind, ExprKind::UnitLit) && ret_expected.is_some();
        if !is_stub {
            let body_ty = self.check_or_synth(&f.body, ret_expected.as_ref());
            if let Some(exp) = &ret_expected {
                self.unify(exp, &body_ty, f.body.span);
            }
        }
        self.current_return_ty = None;
        self.pop_scope();
    }

    fn check_block(&mut self, block: &Block, expected: Option<&Ty>) -> Ty {
        self.push_scope();
        for s in &block.stmts {
            self.check_stmt(s);
        }
        let res = if let Some(tail) = &block.tail {
            self.check_or_synth(tail, expected)
        } else {
            Ty::Unit
        };
        self.pop_scope();
        res
    }

    fn check_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Let {
                name, ty, value, ..
            } => {
                let expected = ty
                    .as_ref()
                    .map(|t| crate::env::resolve_type_expr(t, &self.defs));
                let val_ty = self.check_or_synth(value, expected.as_ref());
                self.bind(name.clone(), expected.unwrap_or(val_ty));
            }
            Stmt::State {
                name, ty, value, ..
            } => {
                let expected = ty
                    .as_ref()
                    .map(|t| crate::env::resolve_type_expr(t, &self.defs));
                let val_ty = self.check_or_synth(value, expected.as_ref());
                self.bind(name.clone(), expected.unwrap_or(val_ty));
            }
            Stmt::Derived { name, ty, body, .. } => {
                let expected = ty
                    .as_ref()
                    .map(|t| crate::env::resolve_type_expr(t, &self.defs));
                let bt = self.check_or_synth(body, expected.as_ref());
                self.bind(name.clone(), expected.unwrap_or(bt));
            }
            Stmt::Effect {
                when_cond, body, ..
            }
            | Stmt::OnHandler {
                when_cond, body, ..
            } => {
                if let Some(w) = when_cond {
                    let wt = self.synth_expr(w);
                    self.unify(&Ty::Bool, &wt, w.span);
                }
                self.check_block(body, None);
            }
            Stmt::Return(Some(e), _) => {
                let exp = self.current_return_ty.clone();
                self.check_or_synth(e, exp.as_ref());
            }
            Stmt::For {
                pattern,
                iter,
                body,
                ..
            } => {
                let it_ty = self.synth_expr(iter);
                let elem_ty = match it_ty {
                    Ty::List(e) | Ty::Set(e) | Ty::Streamed(e) => *e,
                    Ty::Table(r, _, _) => *r,
                    _ => Ty::Int,
                };
                self.push_scope();
                self.bind_pattern(pattern, &elem_ty);
                self.check_block(body, None);
                self.pop_scope();
            }
            Stmt::While {
                pattern,
                cond,
                body,
                ..
            } => {
                if let Some(pat) = pattern {
                    let ct = self.synth_expr(cond);
                    let inner = match ct {
                        Ty::Option(t) => *t,
                        _ => Ty::Error,
                    };
                    self.push_scope();
                    self.bind_pattern(pat, &inner);
                    self.check_block(body, None);
                    self.pop_scope();
                } else {
                    let ct = self.synth_expr(cond);
                    if !matches!(ct, Ty::Bool | Ty::Error | Ty::Infer(_)) {
                        self.diags.error(
                            "T-214",
                            format!("while condition must have type bool, found {ct}"),
                            cond.span,
                        );
                    }
                    self.check_block(body, None);
                }
            }
            Stmt::Loop { body, .. }
            | Stmt::Transaction { body, .. }
            | Stmt::ExpectValidationError { body, .. } => {
                self.check_block(body, None);
            }
            Stmt::Handle { handler, body, .. } => {
                let _ = self.synth_expr(handler);
                self.check_block(body, None);
            }
            Stmt::HandleComponent { target, withs, .. } => {
                let _ = self.synth_expr(target);
                for w in withs {
                    let _ = self.synth_expr(w);
                }
            }
            Stmt::Attest { expr, .. } | Stmt::Expr(expr) => {
                let _ = self.synth_expr(expr);
            }
            Stmt::RelDecl(r) => {
                self.bind(r.name.clone(), Ty::Struct(r.name.clone(), vec![]));
            }
            Stmt::Return(None, _) | Stmt::Break(_, _) | Stmt::Continue(_) => {}
        }
    }

    fn bind_pattern(&mut self, pat: &Pattern, scrut_ty: &Ty) {
        let scrut = self.resolve(scrut_ty);
        match pat {
            Pattern::Wildcard => {}
            Pattern::Ident(s) => self.bind(s.clone(), scrut),
            Pattern::BindAt(s, sub) => {
                self.bind(s.clone(), scrut.clone());
                self.bind_pattern(sub, &scrut);
            }
            Pattern::Tuple(ps) => {
                if let Ty::Tuple(ts) = scrut {
                    for (p, t) in ps.iter().zip(ts.iter()) {
                        self.bind_pattern(p, t);
                    }
                } else {
                    for p in ps {
                        self.bind_pattern(p, &Ty::Error);
                    }
                }
            }
            Pattern::List(ps) => {
                let elem = match scrut {
                    Ty::List(e) => *e,
                    _ => Ty::Error,
                };
                for p in ps {
                    self.bind_pattern(p, &elem);
                }
            }
            Pattern::Variant {
                enum_name,
                variant,
                fields,
            } => {
                let payload_tys =
                    self.resolve_variant_fields(enum_name.as_deref(), variant, &scrut);
                for (i, fp) in fields.iter().enumerate() {
                    let ft = payload_tys.get(i).cloned().unwrap_or(Ty::Error);
                    self.bind_pattern(fp, &ft);
                }
            }
            Pattern::Struct { name, fields, .. } => {
                let sdef = self.defs.structs.get(name).cloned();
                for (fname, fpat) in fields {
                    let fty = sdef
                        .as_ref()
                        .and_then(|s| s.fields.get(fname).map(|(t, _)| t.clone()))
                        .unwrap_or(Ty::Error);
                    self.bind_pattern(fpat, &fty);
                }
            }
            Pattern::Alt(alts) => {
                for a in alts {
                    self.bind_pattern(a, &scrut);
                }
            }
            Pattern::TypeTest { name, ty } => {
                let t = crate::env::resolve_type_expr(ty, &self.defs);
                self.bind(name.clone(), t);
            }
            Pattern::Literal(_) | Pattern::Range { .. } => {}
        }
    }

    fn resolve_variant_fields(
        &self,
        enum_name: Option<&str>,
        variant: &str,
        scrut: &Ty,
    ) -> Vec<Ty> {
        let inferred_name = match scrut {
            Ty::Option(inner) => {
                return if variant == "Some" {
                    vec![(**inner).clone()]
                } else {
                    vec![]
                };
            }
            Ty::Result(ok, err) => {
                return match variant {
                    "Ok" => vec![(**ok).clone()],
                    "Err" => vec![(**err).clone()],
                    _ => vec![],
                };
            }
            Ty::Enum(en, _) => Some(en.as_str()),
            _ => None,
        };
        if let Some(ename) = enum_name.or(inferred_name) {
            if let Some(ed) = self.defs.enums.get(ename) {
                if let Some(ftys) = ed.variants.get(variant) {
                    return ftys.clone();
                }
            }
        }
        vec![]
    }

    fn check_or_synth(&mut self, expr: &Expr, expected: Option<&Ty>) -> Ty {
        let inferred = match (&expr.kind, expected) {
            (ExprKind::Closure { params, body, .. }, Some(exp)) => {
                let resolved_exp = self.resolve(exp);
                if let Ty::Fn {
                    params: ep,
                    ret: er,
                    uses: eu,
                } = resolved_exp
                {
                    return self.check_closure_against(params, body, &ep, &er, &eu, expr.span);
                }
                self.synth_expr(expr)
            }
            (ExprKind::List(xs), Some(exp)) => {
                if let Ty::Vec(_, elem_ty) = self.resolve(exp) {
                    for x in xs {
                        let xt = self.synth_expr(x);
                        self.unify(&elem_ty, &xt, x.span);
                    }
                    return exp.clone();
                }
                if let Ty::Table(row, _, _) = self.resolve(exp) {
                    for x in xs {
                        let xt = self.synth_expr(x);
                        self.unify(&row, &xt, x.span);
                    }
                    return exp.clone();
                }
                self.synth_expr(expr)
            }
            _ => self.synth_expr(expr),
        };
        if let Some(exp) = expected {
            self.unify(exp, &inferred, expr.span);
        }
        inferred
    }

    fn check_closure_against(
        &mut self,
        params: &[Param],
        body: &Expr,
        exp_params: &[Ty],
        exp_ret: &Ty,
        exp_uses: &EffectRow,
        span: Span,
    ) -> Ty {
        let _ = exp_uses;
        self.push_scope();
        let mut p_tys = Vec::new();
        for (i, p) in params.iter().enumerate() {
            let pty =
                p.ty.as_ref()
                    .map(|t| crate::env::resolve_type_expr(t, &self.defs))
                    .or_else(|| exp_params.get(i).cloned())
                    .unwrap_or_else(|| self.fresh_var());
            p_tys.push(pty.clone());
            self.bind(p.name.clone(), pty);
        }
        let body_ty = self.check_or_synth(body, Some(exp_ret));
        self.unify(exp_ret, &body_ty, span);
        self.pop_scope();
        Ty::Fn {
            params: p_tys,
            ret: Box::new(body_ty),
            uses: exp_uses.clone(),
        }
    }

    fn synth_expr(&mut self, expr: &Expr) -> Ty {
        let ty = self.synth_expr_inner(expr);
        let res = self.resolve(&ty);
        self.expr_types
            .insert((expr.span.line, expr.span.col), res.clone());
        res
    }

    fn synth_expr_inner(&mut self, expr: &Expr) -> Ty {
        match &expr.kind {
            ExprKind::UnitLit => Ty::Unit,
            ExprKind::Bool(_) => Ty::Bool,
            ExprKind::Char(_) => Ty::Char,
            ExprKind::RawStr(_) => Ty::Str,
            ExprKind::Bytes(_) => Ty::Bytes,
            ExprKind::Decimal(_, unit) => self.wrap_unit(Ty::Decimal, unit.as_deref(), expr.span),
            ExprKind::Int(_, unit) => self.wrap_unit(Ty::Int, unit.as_deref(), expr.span),
            ExprKind::Float(_, unit) => self.wrap_unit(Ty::Float, unit.as_deref(), expr.span),
            ExprKind::Str(parts) => {
                for p in parts {
                    if let StrInterpPart::Expr(e) = p {
                        let _ = self.synth_expr(e);
                    }
                }
                Ty::Str
            }
            ExprKind::TokenRef { group, name } => {
                if let Some(ty) = self.token_defs.get(&(group.clone(), name.clone())) {
                    ty.clone()
                } else {
                    if self.has_token_catalogue {
                        self.diags.warn(
                            "N-201",
                            format!("unknown design token '${group}.{name}'"),
                            expr.span,
                        );
                    }
                    token_group_ty(group)
                }
            }
            ExprKind::Ident(id) => {
                if id == "None" {
                    let v = self.fresh_var();
                    return Ty::Option(Box::new(v));
                }
                if id == "true" || id == "false" {
                    return Ty::Bool;
                }
                // Built-in information-flow constructors.
                if id == "Secret" {
                    let v = self.fresh_var();
                    return Ty::Fn {
                        params: vec![v.clone()],
                        ret: Box::new(Ty::Secret(Box::new(v))),
                        uses: EffectRow::new(),
                    };
                }
                if id == "Tainted" {
                    let v = self.fresh_var();
                    return Ty::Fn {
                        params: vec![v.clone()],
                        ret: Box::new(Ty::Tainted(Box::new(v))),
                        uses: EffectRow::new(),
                    };
                }
                if let Some(t) = self.lookup(id) {
                    return t;
                }
                if let Some((mod_ns, fn_name)) = self.imported_std_fns.get(id).cloned() {
                    if let Some(scheme) = self.module_fns.get(&(mod_ns, fn_name)).cloned() {
                        let (params, ret, uses) = self.instantiate_scheme(&scheme);
                        return Ty::Fn {
                            params,
                            ret: Box::new(ret),
                            uses,
                        };
                    }
                }
                if KNOWN_MODULES.contains(&id.as_str())
                    || self.defs.enums.contains_key(id)
                    || self.defs.structs.contains_key(id)
                    || self.defs.capabilities.contains(id)
                {
                    return Ty::Struct(id.clone(), vec![]);
                }
                if self.in_style_context {
                    return Ty::Error;
                }
                self.diags
                    .error("N-201", format!("undefined variable '{id}'"), expr.span);
                Ty::Error
            }
            ExprKind::List(elems) => {
                let first_ty = elems
                    .first()
                    .map(|e| self.synth_expr(e))
                    .unwrap_or_else(|| self.fresh_var());
                for e in elems.iter().skip(1) {
                    let et = self.synth_expr(e);
                    self.unify(&first_ty, &et, e.span);
                }
                Ty::List(Box::new(first_ty))
            }
            ExprKind::Tuple(elems) => {
                let ts = elems.iter().map(|e| self.synth_expr(e)).collect();
                Ty::Tuple(ts)
            }
            ExprKind::Map(entries) => {
                let kt = entries
                    .first()
                    .map(|(k, _)| self.synth_expr(k))
                    .unwrap_or_else(|| self.fresh_var());
                let vt = entries
                    .first()
                    .map(|(_, v)| self.synth_expr(v))
                    .unwrap_or_else(|| self.fresh_var());
                for (k, v) in entries.iter().skip(1) {
                    let k2 = self.synth_expr(k);
                    let v2 = self.synth_expr(v);
                    self.unify(&kt, &k2, k.span);
                    self.unify(&vt, &v2, v.span);
                }
                Ty::Map(Box::new(kt), Box::new(vt))
            }
            ExprKind::StructLit { name, fields } => {
                let sdef = self.defs.structs.get(name).cloned();
                if let Some(sd) = sdef {
                    let mut provided = BTreeSet::new();
                    for (fname, fexpr) in fields {
                        provided.insert(fname.clone());
                        if let Some((fty, _)) = sd.fields.get(fname) {
                            let act = self.check_or_synth(fexpr, Some(fty));
                            self.unify(fty, &act, fexpr.span);
                        } else {
                            let _ = self.synth_expr(fexpr);
                            self.diags.error(
                                "N-201",
                                format!("struct '{}' has no field '{}'", name, fname),
                                fexpr.span,
                            );
                        }
                    }
                    for (req, (_, has_default)) in &sd.fields {
                        if !*has_default && !provided.contains(req) {
                            self.diags.error(
                                "T-215",
                                format!(
                                    "missing required field '{}' when constructing '{}'",
                                    req, name
                                ),
                                expr.span,
                            );
                        }
                    }
                    Ty::Struct(name.clone(), vec![])
                } else {
                    for (_, fexpr) in fields {
                        let _ = self.synth_expr(fexpr);
                    }
                    self.diags
                        .error("N-201", format!("unknown struct '{name}'"), expr.span);
                    Ty::Error
                }
            }
            ExprKind::Field { expr: base, name } => {
                // Handle Enum.Variant cleanly (`Shape.Cube`, `Status.Active`)
                if let ExprKind::Ident(ename) = &base.kind {
                    if let Some(ed) = self.defs.enums.get(ename) {
                        if ed.variants.contains_key(name) {
                            return Ty::Enum(ename.clone(), vec![]);
                        }
                    }
                    let is_user_var = matches!(self.lookup(ename), Some(Ty::Struct(s, _)) if self.defs.structs.contains_key(&s))
                        || matches!(self.lookup(ename), Some(t) if !matches!(t, Ty::Struct(_, _)));
                    if !is_user_var {
                        let canon = self
                            .imported_std_namespaces
                            .get(ename)
                            .map(String::as_str)
                            .unwrap_or(ename.as_str());
                        if let Some(cty) = self
                            .module_consts
                            .get(&(canon.to_string(), name.clone()))
                            .cloned()
                        {
                            return cty;
                        }
                    }
                }
                let bt = self.synth_expr(base);
                let inner = match bt {
                    Ty::Borrow { inner, .. } => *inner,
                    other => other,
                };
                match inner {
                    Ty::Error => Ty::Error,
                    Ty::List(_)
                    | Ty::Str
                    | Ty::Bytes
                    | Ty::Set(_)
                    | Ty::Map(_, _)
                    | Ty::Table(_, _, _)
                        if name == "len" || name == "is_empty" =>
                    {
                        if name == "len" {
                            Ty::Int
                        } else {
                            Ty::Bool
                        }
                    }
                    Ty::Quantity(b, _u) if name == "value" => *b,
                    Ty::Vec(_, b) if matches!(name.as_str(), "x" | "y" | "z" | "w") => *b,
                    Ty::Tuple(ts) => {
                        if let Ok(idx) = name.parse::<usize>() {
                            ts.get(idx).cloned().unwrap_or(Ty::Error)
                        } else {
                            Ty::Error
                        }
                    }
                    Ty::Struct(sname, _) => {
                        if let Some(sd) = self.defs.structs.get(&sname) {
                            if let Some((fty, _)) = sd.fields.get(name) {
                                fty.clone()
                            } else {
                                self.diags.error(
                                    "T-216",
                                    format!("no field '{}' on struct '{}'", name, sname),
                                    expr.span,
                                );
                                Ty::Error
                            }
                        } else {
                            Ty::Error
                        }
                    }
                    _ => Ty::Error,
                }
            }
            ExprKind::Index { expr: base, index } => {
                let bt = self.synth_expr(base);
                let it = self.synth_expr(index);
                match bt {
                    Ty::Error => Ty::Error,
                    Ty::List(elem) => {
                        self.unify(&Ty::Int, &it, index.span);
                        *elem
                    }
                    Ty::Map(k, v) => {
                        self.unify(&k, &it, index.span);
                        Ty::Option(v)
                    }
                    Ty::Table(row, _, _) => *row,
                    Ty::Str => {
                        self.unify(&Ty::Int, &it, index.span);
                        Ty::Char
                    }
                    other => {
                        self.diags.error(
                            "T-214",
                            format!("cannot index value of type {other}"),
                            expr.span,
                        );
                        Ty::Error
                    }
                }
            }
            ExprKind::Call {
                callee,
                type_args,
                args,
            } => {
                // Static enum variant constructor `Enum.Variant(...)`
                if let ExprKind::Field {
                    expr: mod_expr,
                    name: fname,
                } = &callee.kind
                {
                    if let ExprKind::Ident(mname) = &mod_expr.kind {
                        if let Some(ed) = self.defs.enums.get(mname).cloned() {
                            if let Some(ptys) = ed.variants.get(fname) {
                                if ptys.len() != args.len() {
                                    self.diags.error(
                                        "T-214",
                                        format!(
                                            "call expects {} argument(s), found {}",
                                            ptys.len(),
                                            args.len()
                                        ),
                                        expr.span,
                                    );
                                }
                                for (arg, pt) in args.iter().zip(ptys.iter()) {
                                    let at = self.check_or_synth(&arg.value, Some(pt));
                                    self.unify(pt, &at, arg.value.span);
                                }
                                return Ty::Enum(mname.clone(), vec![]);
                            }
                        }
                        if mname == "uid" && fname == "new" {
                            let target = type_args
                                .first()
                                .map(|t| match t {
                                    bs_syntax::ast::TypeExpr::Named(s, _) => s.clone(),
                                    _ => "Entity".to_string(),
                                })
                                .unwrap_or_else(|| "Entity".to_string());
                            for a in args {
                                let _ = self.synth_expr(&a.value);
                            }
                            return Ty::Uid(target);
                        }
                    }
                }

                if let ExprKind::Ident(fn_name) = &callee.kind {
                    if let Some(scheme) = self.fn_schemes.get(fn_name).cloned() {
                        // Special unit-preserving checks for `sqrt`, `sin`, `cos`, `tan`
                        if fn_name == "sqrt" && args.len() == 1 {
                            let at = self.synth_expr(&args[0].value);
                            if let Ty::Quantity(b, u) = at {
                                return Ty::Quantity(b, u.sqrt());
                            }
                            return Ty::Float;
                        }
                        if matches!(fn_name.as_str(), "sin" | "cos" | "tan") && args.len() == 1 {
                            let at = self.synth_expr(&args[0].value);
                            if let Ty::Quantity(_, u) = &at {
                                if !u.is_angle() && !u.is_dimensionless() {
                                    self.diags.error(
                                        "T-214",
                                        format!("trig function '{fn_name}' requires angle or dimensionless argument, found {u}"),
                                        args[0].value.span,
                                    );
                                }
                            }
                            return Ty::Float;
                        }
                        let (ps, ret, _) = self.instantiate_scheme(&scheme);
                        if ps.len() != args.len() && fn_name != "println" && fn_name != "print" {
                            self.diags.error(
                                "T-214",
                                format!(
                                    "call expects {} argument(s), found {}",
                                    ps.len(),
                                    args.len()
                                ),
                                expr.span,
                            );
                        }
                        for (i, arg) in args.iter().enumerate() {
                            let exp = ps.get(i);
                            let at = self.check_or_synth(&arg.value, exp);
                            if let Some(pt) = exp {
                                self.unify(pt, &at, arg.value.span);
                            }
                        }
                        return self.resolve(&ret);
                    }
                    if self.lookup(fn_name).is_none() {
                        if let Some((mod_ns, orig_fn)) = self.imported_std_fns.get(fn_name).cloned()
                        {
                            if let Some(ty) =
                                self.check_module_fn_call(&mod_ns, &orig_fn, args, expr.span)
                            {
                                return ty;
                            }
                        }
                    }
                }

                let ct = self.synth_expr(callee);
                match ct {
                    Ty::Fn { params, ret, .. } => {
                        if params.len() != args.len() {
                            self.diags.error(
                                "T-214",
                                format!(
                                    "call expects {} argument(s), found {}",
                                    params.len(),
                                    args.len()
                                ),
                                expr.span,
                            );
                        }
                        for (i, arg) in args.iter().enumerate() {
                            let exp = params.get(i);
                            let at = self.check_or_synth(&arg.value, exp);
                            if let Some(pt) = exp {
                                self.unify(pt, &at, arg.value.span);
                            }
                        }
                        self.resolve(&ret)
                    }
                    _ => {
                        for a in args {
                            let _ = self.synth_expr(&a.value);
                        }
                        Ty::Error
                    }
                }
            }
            ExprKind::MethodCall {
                expr: recv,
                method,
                type_args,
                args,
            } => {
                // Static module call: `Clock.now_ms()`, `Math.cos(x)`, `Fs.read_text(p)`, `uid.new<Block>()`
                if let ExprKind::Ident(mname) = &recv.kind {
                    if let Some(ed) = self.defs.enums.get(mname).cloned() {
                        if let Some(ptys) = ed.variants.get(method) {
                            if ptys.len() != args.len() {
                                self.diags.error(
                                    "T-214",
                                    format!(
                                        "call expects {} argument(s), found {}",
                                        ptys.len(),
                                        args.len()
                                    ),
                                    expr.span,
                                );
                            }
                            for (a, p) in args.iter().zip(ptys.iter()) {
                                let at = self.check_or_synth(&a.value, Some(p));
                                self.unify(p, &at, a.value.span);
                            }
                            return Ty::Enum(mname.clone(), vec![]);
                        }
                    }
                    if mname == "uid" && method == "new" {
                        let target = type_args
                            .first()
                            .map(|t| match t {
                                bs_syntax::ast::TypeExpr::Named(s, _) => s.clone(),
                                _ => "Entity".to_string(),
                            })
                            .unwrap_or_else(|| "Entity".to_string());
                        return Ty::Uid(target);
                    }
                    if let Some(ty) = self.check_module_fn_call(mname, method, args, expr.span) {
                        return ty;
                    }
                    if KNOWN_MODULES.contains(&mname.as_str()) {
                        for a in args {
                            let _ = self.synth_expr(&a.value);
                        }
                        return self.fresh_var();
                    }
                }

                let rt = self.synth_expr(recv);
                self.check_method_call(&rt, method, args, expr.span)
            }
            ExprKind::Binary { op, left, right } => {
                let lt = self.synth_expr(left);
                let rt = self.synth_expr(right);
                if *op == BinOp::Pow {
                    if let Ty::Quantity(b, u) = self.resolve(&lt) {
                        if let Some(exp) = extract_rational_const(right) {
                            return Ty::Quantity(b, u.pow_rational(exp));
                        }
                        self.diags.error(
                            "T-214",
                            "quantity exponent must be a constant rational expression",
                            right.span,
                        );
                        return Ty::Error;
                    }
                }
                self.check_binary(*op, &lt, &rt, expr.span)
            }
            ExprKind::Unary { op, expr: inner } => {
                let it = self.synth_expr(inner);
                match op {
                    UnaryOp::Neg => it,
                    UnaryOp::Not => {
                        self.unify(&Ty::Bool, &it, expr.span);
                        Ty::Bool
                    }
                    UnaryOp::Bnot => {
                        self.unify(&Ty::Int, &it, expr.span);
                        Ty::Int
                    }
                    UnaryOp::Borrow => Ty::Borrow {
                        mutable: false,
                        inner: Box::new(it),
                    },
                    UnaryOp::BorrowMut => Ty::Borrow {
                        mutable: true,
                        inner: Box::new(it),
                    },
                }
            }
            ExprKind::Assign { op, target, value } => {
                let tt = self.synth_expr(target);
                let vt = self.check_or_synth(value, Some(&tt));
                match op {
                    AssignOp::Assign => {
                        self.unify(&tt, &vt, expr.span);
                    }
                    AssignOp::AddAssign | AssignOp::SubAssign => {
                        let _ = self.check_binary(BinOp::Add, &tt, &vt, expr.span);
                    }
                    AssignOp::MulAssign | AssignOp::DivAssign => {
                        let _ = self.check_binary(BinOp::Mul, &tt, &vt, expr.span);
                    }
                    AssignOp::CoalesceAssign => {}
                }
                Ty::Unit
            }
            ExprKind::Try(inner) => {
                let it = self.synth_expr(inner);
                match it {
                    Ty::Result(ok, _) | Ty::Option(ok) => *ok,
                    Ty::Error => Ty::Error,
                    other => {
                        self.diags.error(
                            "T-214",
                            format!("'?' requires Option or Result, found {other}"),
                            expr.span,
                        );
                        Ty::Error
                    }
                }
            }
            ExprKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                let ct = self.synth_expr(cond);
                self.unify(&Ty::Bool, &ct, cond.span);
                let tt = self.synth_expr(then_branch);
                if let Some(eb) = else_branch {
                    let et = self.synth_expr(eb);
                    self.unify(&tt, &et, eb.span);
                    self.resolve(&tt)
                } else {
                    Ty::Unit
                }
            }
            ExprKind::IfLet {
                pattern,
                expr: scrut,
                then_block,
                else_branch,
            } => {
                let st = self.synth_expr(scrut);
                self.push_scope();
                self.bind_pattern(pattern, &st);
                let tt = self.check_block(then_block, None);
                self.pop_scope();
                if let Some(eb) = else_branch {
                    let et = self.synth_expr(eb);
                    self.unify(&tt, &et, eb.span);
                    self.resolve(&tt)
                } else {
                    Ty::Unit
                }
            }
            ExprKind::Match { expr: scrut, arms } => {
                let st = self.synth_expr(scrut);
                self.check_match_exhaustiveness(&st, arms, expr.span);
                let mut res_ty = self.fresh_var();
                for arm in arms {
                    self.push_scope();
                    self.bind_pattern(&arm.pattern, &st);
                    if let Some(g) = &arm.guard {
                        let gt = self.synth_expr(g);
                        if !matches!(gt, Ty::Bool | Ty::Error | Ty::Infer(_)) {
                            self.diags.error(
                                "T-214",
                                format!("match guard must have type bool, found {gt}"),
                                g.span,
                            );
                        }
                    }
                    let bt = self.check_or_synth(&arm.body, Some(&res_ty));
                    self.unify(&res_ty, &bt, arm.body.span);
                    res_ty = self.resolve(&res_ty);
                    self.pop_scope();
                }
                res_ty
            }
            ExprKind::Closure { params, body, .. } => {
                self.push_scope();
                let mut p_tys = Vec::new();
                for p in params {
                    let pt =
                        p.ty.as_ref()
                            .map(|t| crate::env::resolve_type_expr(t, &self.defs))
                            .unwrap_or_else(|| self.fresh_var());
                    p_tys.push(pt.clone());
                    self.bind(p.name.clone(), pt);
                }
                let r = self.synth_expr(body);
                self.pop_scope();
                Ty::Fn {
                    params: p_tys.into_iter().map(|t| self.resolve(&t)).collect(),
                    ret: Box::new(self.resolve(&r)),
                    uses: EffectRow::new(),
                }
            }
            ExprKind::Block(b) | ExprKind::Transaction(b) => self.check_block(b, None),
            ExprKind::Handle { handler, body, .. } => {
                let _ = self.synth_expr(handler);
                self.check_block(body, None)
            }
            ExprKind::Range { start, end, .. } => {
                let st = self.synth_expr(start);
                let et = self.synth_expr(end);
                self.unify(&st, &et, end.span);
                Ty::List(Box::new(st))
            }
            ExprKind::Declassify { expr: inner, .. } => {
                let it = self.synth_expr(inner);
                match it {
                    Ty::Secret(b) | Ty::Tainted(b) => *b,
                    other => other,
                }
            }
            ExprKind::Start(inner) => {
                let it = self.synth_expr(inner);
                Ty::Task(Box::new(it))
            }
            ExprKind::Await(inner) => {
                let it = self.synth_expr(inner);
                match it {
                    Ty::Task(b) | Ty::Streamed(b) => *b,
                    other => other,
                }
            }
            ExprKind::Query { vars, args, .. } => {
                // Query variables (`query(|x| rel(...))`) are bound within the
                // relation pattern, not in the enclosing scope.
                self.push_scope();
                for v in vars {
                    let vt = self.fresh_var();
                    self.bind(v.clone(), vt);
                }
                for a in args {
                    let _ = self.synth_expr(a);
                }
                self.pop_scope();
                let elem = self.fresh_var();
                Ty::List(Box::new(elem))
            }
            ExprKind::Grad { func, at } => {
                let ft = self.synth_expr(func);
                if let Some(pt) = at {
                    let _ = self.synth_expr(pt);
                }
                ft
            }
            ExprKind::Panic(msg) => {
                let _ = self.synth_expr(msg);
                Ty::Never
            }
            ExprKind::Ternary {
                cond,
                then_expr,
                else_expr,
            } => {
                let ct = self.synth_expr(cond);
                self.unify(&Ty::Bool, &ct, cond.span);
                let tt = self.synth_expr(then_expr);
                let et = self.synth_expr(else_expr);
                self.unify(&tt, &et, else_expr.span);
                self.resolve(&tt)
            }
        }
    }

    fn wrap_unit(&mut self, base: Ty, unit: Option<&str>, span: Span) -> Ty {
        let Some(u_str) = unit else {
            return base;
        };
        match parse_unit_with_registry(u_str, &self.defs.units, span) {
            Ok(u) => {
                if u.is_layout_only() && !self.in_style_context {
                    // Check later in binary ops, or allow property builders if needed; flag physics mix via U-203
                }
                Ty::Quantity(Box::new(base), u)
            }
            Err(e) => {
                self.diags.push(e);
                Ty::Error
            }
        }
    }

    fn check_binary(&mut self, op: BinOp, lt: &Ty, rt: &Ty, span: Span) -> Ty {
        let l = self.resolve(lt);
        let r = self.resolve(rt);
        if matches!(l, Ty::Error | Ty::Never) || matches!(r, Ty::Error | Ty::Never) {
            return Ty::Error;
        }
        match op {
            BinOp::Add | BinOp::Sub => {
                match (&l, &r) {
                    (Ty::Quantity(b1, u1), Ty::Quantity(b2, u2)) => {
                        if !self.in_style_context && (u1.is_layout_only() || u2.is_layout_only()) {
                            self.diags.error(
                            "U-203",
                            format!("layout unit cannot be combined in logic expression ({u1} and {u2})"),
                            span,
                        );
                        }
                        if !u1.same_dimension(u2) {
                            self.diags.error(
                                "T-214",
                                format!("type mismatch: cannot add/subtract {u1} and {u2}"),
                                span,
                            );
                            return Ty::Error;
                        }
                        let num_base = if matches!(**b1, Ty::Float) || matches!(**b2, Ty::Float) {
                            Ty::Float
                        } else {
                            (**b1).clone()
                        };
                        Ty::Quantity(Box::new(num_base), u1.clone())
                    }
                    (Ty::Quantity(_, u), other) | (other, Ty::Quantity(_, u)) => {
                        self.diags.error(
                        "T-214",
                        format!("type mismatch: cannot add/subtract quantity {u} and scalar {other}"),
                        span,
                    );
                        Ty::Error
                    }
                    (Ty::Vec(n1, b1), Ty::Vec(n2, b2)) if n1 == n2 => {
                        self.unify(b1, b2, span);
                        Ty::Vec(*n1, b1.clone())
                    }
                    (Ty::Str, Ty::Str) if op == BinOp::Add => Ty::Str,
                    (Ty::Decimal, Ty::Decimal) => Ty::Decimal,
                    _ => {
                        self.unify(&l, &r, span);
                        l
                    }
                }
            }
            BinOp::Mul | BinOp::Div => match (&l, &r) {
                (Ty::Quantity(b1, u1), Ty::Quantity(b2, u2)) => {
                    if !self.in_style_context && (u1.is_layout_only() || u2.is_layout_only()) {
                        self.diags.error(
                            "U-203",
                            "layout units are isolated to style facets and cannot be multiplied in logic",
                            span,
                        );
                    }
                    let res_u = if op == BinOp::Mul {
                        u1.mul(u2)
                    } else {
                        u1.div(u2)
                    };
                    match res_u {
                        Ok(u) => {
                            let base = if matches!(**b1, Ty::Float) || matches!(**b2, Ty::Float) {
                                Ty::Float
                            } else {
                                (**b1).clone()
                            };
                            if u.is_dimensionless() {
                                Ty::Float
                            } else {
                                Ty::Quantity(Box::new(base), u)
                            }
                        }
                        Err(e) => {
                            self.diags.push(e.with_span(span));
                            Ty::Error
                        }
                    }
                }
                (Ty::Quantity(b, u), Ty::Int | Ty::Float) => Ty::Quantity(b.clone(), u.clone()),
                (scalar, Ty::Quantity(b, u))
                    if matches!(scalar, Ty::Int | Ty::Float) && op == BinOp::Mul =>
                {
                    Ty::Quantity(b.clone(), u.clone())
                }
                (scalar, Ty::Quantity(b, u))
                    if matches!(scalar, Ty::Int | Ty::Float) && op == BinOp::Div =>
                {
                    match Unit::dimensionless().div(u) {
                        Ok(du) => Ty::Quantity(b.clone(), du),
                        Err(e) => {
                            self.diags.push(e.with_span(span));
                            Ty::Error
                        }
                    }
                }
                (Ty::Decimal, Ty::Decimal) => Ty::Decimal,
                _ => {
                    self.unify(&l, &r, span);
                    l
                }
            },
            BinOp::Mod => {
                self.unify(&l, &r, span);
                l
            }
            BinOp::Pow => match &l {
                Ty::Quantity(b, u) => {
                    // Best-effort constant exponent in literal form -> exact rational dims preserved at eval/type
                    Ty::Quantity(b.clone(), u.pow_int(2))
                }
                _ => l,
            },
            BinOp::Eq | BinOp::NotEq => {
                self.unify(&l, &r, span);
                Ty::Bool
            }
            BinOp::Lt | BinOp::LtEq | BinOp::Gt | BinOp::GtEq => {
                if matches!(l.peel_refinement(), Ty::Str) || matches!(r.peel_refinement(), Ty::Str)
                {
                    self.diags.error(
                        "G-213",
                        "string ordering requires explicit locale collation (collation.compare)",
                        span,
                    );
                } else {
                    self.unify(&l, &r, span);
                }
                Ty::Bool
            }
            BinOp::And | BinOp::Or => {
                self.unify(&Ty::Bool, &l, span);
                self.unify(&Ty::Bool, &r, span);
                Ty::Bool
            }
            BinOp::Coalesce => match l {
                Ty::Option(inner) => {
                    self.unify(&inner, &r, span);
                    *inner
                }
                other => other,
            },
            BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor => {
                self.unify(&Ty::Int, &l, span);
                self.unify(&Ty::Int, &r, span);
                Ty::Int
            }
        }
    }

    fn check_method_call(
        &mut self,
        recv_ty: &Ty,
        method: &str,
        args: &[bs_syntax::ast::Arg],
        span: Span,
    ) -> Ty {
        let mut inner = self.resolve(recv_ty);
        while let Ty::Borrow { inner: b, .. } = inner {
            inner = *b;
        }
        match inner {
            Ty::Error => {
                for a in args {
                    let _ = self.synth_expr(&a.value);
                }
                Ty::Error
            }
            Ty::Quantity(b, u) => {
                if method == "sqrt" && args.is_empty() {
                    return Ty::Quantity(b, u.sqrt());
                }
                if method == "to" && args.len() == 1 {
                    if let ExprKind::Str(ps) = &args[0].value.kind {
                        if let Some(StrInterpPart::Literal(target_s)) = ps.first() {
                            if let Ok(tu) =
                                parse_unit_with_registry(target_s, &self.defs.units, span)
                            {
                                if !u.same_dimension(&tu) {
                                    self.diags.error(
                                        "T-214",
                                        format!("incompatible unit conversion from {u} to {tu}"),
                                        span,
                                    );
                                    return Ty::Error;
                                }
                                return Ty::Quantity(b, tu);
                            }
                        }
                    }
                }
                for a in args {
                    let _ = self.synth_expr(&a.value);
                }
                Ty::Quantity(b, u)
            }
            Ty::List(elem) => match method {
                "len" => Ty::Int,
                "is_empty" => Ty::Bool,
                "push" => {
                    if let Some(a) = args.first() {
                        let at = self.check_or_synth(&a.value, Some(&elem));
                        self.unify(&elem, &at, a.value.span);
                    }
                    Ty::Unit
                }
                "pop" => Ty::Option(elem),
                "map" if args.len() == 1 => {
                    let ret_var = self.fresh_var();
                    let fn_ty = Ty::Fn {
                        params: vec![*elem],
                        ret: Box::new(ret_var.clone()),
                        uses: EffectRow::new(),
                    };
                    self.check_or_synth(&args[0].value, Some(&fn_ty));
                    Ty::List(Box::new(self.resolve(&ret_var)))
                }
                "filter" if args.len() == 1 => {
                    let fn_ty = Ty::Fn {
                        params: vec![(*elem).clone()],
                        ret: Box::new(Ty::Bool),
                        uses: EffectRow::new(),
                    };
                    self.check_or_synth(&args[0].value, Some(&fn_ty));
                    Ty::List(elem)
                }
                "reduce" if args.len() == 2 => {
                    let acc_ty = self.synth_expr(&args[0].value);
                    let fn_ty = Ty::Fn {
                        params: vec![acc_ty.clone(), *elem],
                        ret: Box::new(acc_ty.clone()),
                        uses: EffectRow::new(),
                    };
                    self.check_or_synth(&args[1].value, Some(&fn_ty));
                    self.resolve(&acc_ty)
                }
                "contains" if args.len() == 1 => {
                    let at = self.check_or_synth(&args[0].value, Some(&elem));
                    self.unify(&elem, &at, args[0].value.span);
                    Ty::Bool
                }
                _ => {
                    for a in args {
                        let _ = self.synth_expr(&a.value);
                    }
                    Ty::List(elem)
                }
            },
            Ty::Option(elem) => match method {
                "is_some" | "is_none" => Ty::Bool,
                "unwrap_or" if args.len() == 1 => {
                    let d = self.check_or_synth(&args[0].value, Some(&elem));
                    self.unify(&elem, &d, args[0].value.span);
                    *elem
                }
                "and_then" if args.len() == 1 => {
                    let out = self.fresh_var();
                    let opt_out = Ty::Option(Box::new(out.clone()));
                    let fn_ty = Ty::Fn {
                        params: vec![*elem],
                        ret: Box::new(opt_out.clone()),
                        uses: EffectRow::new(),
                    };
                    self.check_or_synth(&args[0].value, Some(&fn_ty));
                    self.resolve(&opt_out)
                }
                _ => {
                    for a in args {
                        let _ = self.synth_expr(&a.value);
                    }
                    self.fresh_var()
                }
            },
            Ty::Result(ok, err) => match method {
                "is_ok" | "is_err" => Ty::Bool,
                "unwrap_or" if args.len() == 1 => {
                    let d = self.check_or_synth(&args[0].value, Some(&ok));
                    self.unify(&ok, &d, args[0].value.span);
                    *ok
                }
                _ => {
                    let _ = err;
                    for a in args {
                        let _ = self.synth_expr(&a.value);
                    }
                    self.fresh_var()
                }
            },
            Ty::Table(row, _, _) => match method {
                "len" => Ty::Int,
                "insert" => {
                    if let Some(a) = args.first() {
                        let at = self.check_or_synth(&a.value, Some(&row));
                        self.unify(&row, &at, a.value.span);
                    }
                    Ty::Unit
                }
                "get" | "get_mut" | "remove" => {
                    for a in args {
                        let _ = self.synth_expr(&a.value);
                    }
                    if method == "get_mut" {
                        Ty::Option(Box::new(Ty::Borrow {
                            mutable: true,
                            inner: row,
                        }))
                    } else {
                        Ty::Option(row)
                    }
                }
                "values" => Ty::List(row),
                _ => {
                    for a in args {
                        let _ = self.synth_expr(&a.value);
                    }
                    self.fresh_var()
                }
            },
            Ty::Linear(inner) => {
                for a in args {
                    let _ = self.synth_expr(&a.value);
                }
                *inner
            }
            Ty::Struct(tname, _) | Ty::Enum(tname, _) => {
                if let Some(s) = self
                    .defs
                    .lookup_method(&tname, method)
                    .map(|mi| mi.scheme.clone())
                    .or_else(|| self.fn_schemes.get(&format!("{tname}.{method}")).cloned())
                {
                    let (ps, ret, _) = self.instantiate_scheme(&s);
                    if ps.len() != args.len() {
                        self.diags.error(
                            "T-214",
                            format!(
                                "call expects {} argument(s), found {}",
                                ps.len(),
                                args.len()
                            ),
                            span,
                        );
                    }
                    for (i, a) in args.iter().enumerate() {
                        let at = self.check_or_synth(&a.value, ps.get(i));
                        if let Some(p) = ps.get(i) {
                            self.unify(p, &at, a.value.span);
                        }
                    }
                    self.resolve(&ret)
                } else if matches!(method, "is_ok" | "is_err" | "is_some" | "is_none") {
                    for a in args {
                        let _ = self.synth_expr(&a.value);
                    }
                    Ty::Bool
                } else {
                    for a in args {
                        let _ = self.synth_expr(&a.value);
                    }
                    self.fresh_var()
                }
            }
            _ => {
                for a in args {
                    let _ = self.synth_expr(&a.value);
                }
                match method {
                    "len" => Ty::Int,
                    "is_empty" | "contains" => Ty::Bool,
                    "trim" | "to_uppercase" | "to_lowercase" | "display" => Ty::Str,
                    "lines" | "split" => Ty::List(Box::new(Ty::Str)),
                    _ => self.fresh_var(),
                }
            }
        }
    }

    fn check_module_fn_call(
        &mut self,
        mname: &str,
        method: &str,
        args: &[bs_syntax::ast::Arg],
        span: Span,
    ) -> Option<Ty> {
        let canon = self
            .imported_std_namespaces
            .get(mname)
            .map(String::as_str)
            .unwrap_or(mname)
            .to_string();
        if canon == "Math" && matches!(method, "sin" | "cos" | "tan") && args.len() == 1 {
            let at = self.synth_expr(&args[0].value);
            if let Ty::Quantity(_, u) = &at {
                if !u.is_angle() && !u.is_dimensionless() {
                    self.diags.error(
                        "T-214",
                        format!("Math.{method} requires angle or dimensionless value, found {u}"),
                        args[0].value.span,
                    );
                }
            }
            return Some(Ty::Float);
        }
        if canon == "Math" && method == "sqrt" && args.len() == 1 {
            let at = self.synth_expr(&args[0].value);
            if let Ty::Quantity(b, u) = at {
                return Some(Ty::Quantity(b, u.sqrt()));
            }
            return Some(Ty::Float);
        }
        let scheme = self
            .module_fns
            .get(&(canon.clone(), method.to_string()))
            .cloned()?;
        let (ps, ret, _) = self.instantiate_scheme(&scheme);
        let min_args = module_fn_min_args(&canon, method).unwrap_or(ps.len());
        if args.len() < min_args || args.len() > ps.len() {
            let expected = if min_args == ps.len() {
                format!("{}", ps.len())
            } else {
                format!("{}..={}", min_args, ps.len())
            };
            self.diags.error(
                "T-214",
                format!("call expects {expected} argument(s), found {}", args.len()),
                span,
            );
        }
        for (i, a) in args.iter().enumerate() {
            let at = self.check_or_synth(&a.value, ps.get(i));
            if let Some(p) = ps.get(i) {
                self.unify(p, &at, a.value.span);
            }
        }
        Some(self.resolve(&ret))
    }

    fn check_match_exhaustiveness(
        &mut self,
        scrut: &Ty,
        arms: &[bs_syntax::ast::MatchArm],
        span: Span,
    ) {
        let mut has_wildcard = false;
        let mut seen_variants = BTreeSet::new();
        for (idx, arm) in arms.iter().enumerate() {
            if has_wildcard {
                self.diags.error(
                    "T-262",
                    format!(
                        "unreachable match arm #{} after wildcard/catch-all",
                        idx + 1
                    ),
                    span,
                );
            }
            match &arm.pattern {
                Pattern::Wildcard if arm.guard.is_none() => has_wildcard = true,
                Pattern::Ident(_) if arm.guard.is_none() => has_wildcard = true,
                Pattern::Variant { variant, .. } => {
                    seen_variants.insert(variant.clone());
                }
                Pattern::Alt(alts) => {
                    for a in alts {
                        if let Pattern::Variant { variant, .. } = a {
                            seen_variants.insert(variant.clone());
                        }
                    }
                }
                _ => {}
            }
        }
        if has_wildcard {
            if matches!(scrut, Ty::Option(_) | Ty::Result(_, _)) {
                self.diags.error(
                    "T-262",
                    "wildcard/'default:' arm is forbidden when matching Option or Result; match all variants explicitly",
                    span,
                );
            }
            return;
        }
        match scrut {
            Ty::Enum(ename, _) => {
                if let Some(ed) = self.defs.enums.get(ename) {
                    if ed.open {
                        self.diags.error(
                            "T-260",
                            format!(
                                "non-exhaustive match on open enum '{ename}': add a 'default:' arm"
                            ),
                            span,
                        );
                        return;
                    }
                    for v in ed.variants.keys() {
                        if !seen_variants.contains(v) {
                            self.diags.error(
                                "T-260",
                                format!("non-exhaustive match on '{ename}': missing variant {ename}.{v}"),
                                span,
                            );
                        }
                    }
                }
            }
            Ty::Option(_) => {
                for v in ["Some", "None"] {
                    if !seen_variants.contains(v) {
                        self.diags.error(
                            "T-260",
                            format!("non-exhaustive match on Option: missing variant {v}"),
                            span,
                        );
                    }
                }
            }
            Ty::Result(_, _) => {
                for v in ["Ok", "Err"] {
                    if !seen_variants.contains(v) {
                        self.diags.error(
                            "T-260",
                            format!("non-exhaustive match on Result: missing variant {v}"),
                            span,
                        );
                    }
                }
            }
            _ => {}
        }
    }
}

fn replace_self_ty(ty: &Ty, struct_name: &str) -> Ty {
    match ty {
        Ty::Struct(n, _) if n == "Self" => Ty::Struct(struct_name.to_string(), vec![]),
        Ty::Borrow { mutable, inner } => Ty::Borrow {
            mutable: *mutable,
            inner: Box::new(replace_self_ty(inner, struct_name)),
        },
        Ty::Option(a) => Ty::Option(Box::new(replace_self_ty(a, struct_name))),
        Ty::List(a) => Ty::List(Box::new(replace_self_ty(a, struct_name))),
        Ty::Linear(a) => Ty::Linear(Box::new(replace_self_ty(a, struct_name))),
        other => other.clone(),
    }
}
