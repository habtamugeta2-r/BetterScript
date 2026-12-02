use crate::ast::*;
use crate::diagnostic::{DiagnosticBag, Span};
use crate::units::{parse_unit_with_registry, Unit, UnitRegistry};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq)]
pub enum Ty {
    Unknown,
    Unit,
    Never,
    Bool,
    Char,
    Str,
    Bytes,
    Int(IntKind),
    Float(FloatKind),
    Quantity(Unit),
    Vec(u8, Box<Ty>),
    List(Box<Ty>),
    Map(Box<Ty>, Box<Ty>),
    Tuple(Vec<Ty>),
    Option(Box<Ty>),
    Result(Box<Ty>, Box<Ty>),
    Named(String, Vec<Ty>),
    Borrow(bool, Box<Ty>),
    Fn {
        params: Vec<Ty>,
        ret: Box<Ty>,
        uses: Vec<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntKind {
    I8,
    I16,
    I32,
    I64,
    U8,
    U16,
    U32,
    U64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloatKind {
    F32,
    F64,
}

#[derive(Debug, Clone)]
pub struct EnumMeta {
    pub open: bool,
    pub variants: Vec<String>,
    pub variant_arities: HashMap<String, usize>,
}

#[derive(Debug, Clone)]
pub struct StructMeta {
    pub fields: Vec<(String, Ty)>,
    pub derives: Vec<String>,
    pub has_eq_approx: bool,
    pub is_copy: bool,
    pub is_linear: bool,
}

pub fn check_types(prog: &Program, diags: &mut DiagnosticBag) {
    let mut checker = TypeChecker::default();
    checker.collect_decls(prog, diags);
    checker.check_program(prog, diags);
}

#[derive(Default)]
struct TypeChecker {
    units: UnitRegistry,
    structs: HashMap<String, StructMeta>,
    enums: HashMap<String, EnumMeta>,
    traits: HashMap<String, Vec<String>>,
    impls: HashSet<(Option<String>, String)>,
    env: Vec<HashMap<String, Ty>>,
    current_ret: Option<Ty>,
}

impl TypeChecker {
    fn push(&mut self) {
        self.env.push(HashMap::new());
    }
    fn pop(&mut self) {
        self.env.pop();
    }
    fn def(&mut self, name: &str, ty: Ty) {
        if let Some(top) = self.env.last_mut() {
            top.insert(name.to_string(), ty);
        }
    }
    fn lookup(&self, name: &str) -> Option<Ty> {
        for scope in self.env.iter().rev() {
            if let Some(t) = scope.get(name) {
                return Some(t.clone());
            }
        }
        None
    }

    fn resolve_type(&self, te: &TypeExpr) -> Ty {
        match te {
            TypeExpr::Unit => Ty::Unit,
            TypeExpr::Never => Ty::Never,
            TypeExpr::Optional(inner) => Ty::Option(Box::new(self.resolve_type(inner))),
            TypeExpr::List(inner) => Ty::List(Box::new(self.resolve_type(inner))),
            TypeExpr::Map(k, v) => {
                Ty::Map(Box::new(self.resolve_type(k)), Box::new(self.resolve_type(v)))
            }
            TypeExpr::Tuple(ts) => Ty::Tuple(ts.iter().map(|t| self.resolve_type(t)).collect()),
            TypeExpr::Streamed(inner) => self.resolve_type(inner),
            TypeExpr::Borrow { mutable, inner } => {
                Ty::Borrow(*mutable, Box::new(self.resolve_type(inner)))
            }
            TypeExpr::Fn { params, ret, uses } => Ty::Fn {
                params: params.iter().map(|p| self.resolve_type(p)).collect(),
                ret: Box::new(ret.as_ref().map(|r| self.resolve_type(r)).unwrap_or(Ty::Unit)),
                uses: uses.clone(),
            },
            TypeExpr::Named(name, args) => match name.as_str() {
                "bool" => Ty::Bool,
                "char" => Ty::Char,
                "str" | "NonEmpty" => Ty::Str,
                "bytes" | "Bytes" => Ty::Bytes,
                "i8" => Ty::Int(IntKind::I8),
                "i16" => Ty::Int(IntKind::I16),
                "i32" => Ty::Int(IntKind::I32),
                "i64" | "int" | "Nat" => Ty::Int(IntKind::I64),
                "u8" => Ty::Int(IntKind::U8),
                "u16" => Ty::Int(IntKind::U16),
                "u32" => Ty::Int(IntKind::U32),
                "u64" => Ty::Int(IntKind::U64),
                "f32" => Ty::Float(FloatKind::F32),
                "f64" | "float" => Ty::Float(FloatKind::F64),
                "Option" if args.len() == 1 => Ty::Option(Box::new(self.resolve_type(&args[0]))),
                "Result" if args.len() == 2 => Ty::Result(
                    Box::new(self.resolve_type(&args[0])),
                    Box::new(self.resolve_type(&args[1])),
                ),
                "vec2" => Ty::Vec(
                    2,
                    Box::new(args.first().map(|a| self.resolve_type(a)).unwrap_or(Ty::Float(FloatKind::F64))),
                ),
                "vec3" => Ty::Vec(
                    3,
                    Box::new(args.first().map(|a| self.resolve_type(a)).unwrap_or(Ty::Float(FloatKind::F64))),
                ),
                "vec4" => Ty::Vec(
                    4,
                    Box::new(args.first().map(|a| self.resolve_type(a)).unwrap_or(Ty::Float(FloatKind::F64))),
                ),
                _ => {
                    if let Ok(u) = parse_unit_with_registry(name, Some(&self.units)) {
                        if !u.is_dimensionless() {
                            return Ty::Quantity(u);
                        }
                    }
                    Ty::Named(
                        name.clone(),
                        args.iter().map(|a| self.resolve_type(a)).collect(),
                    )
                }
            },
        }
    }

    fn collect_decls(&mut self, prog: &Program, diags: &mut DiagnosticBag) {
        self.push();
        // Register built-in prelude signatures
        self.def("Some", Ty::Unknown);
        self.def("None", Ty::Option(Box::new(Ty::Unknown)));
        self.def("Ok", Ty::Unknown);
        self.def("Err", Ty::Unknown);

        for item in &prog.items {
            match &item.kind {
                ItemKind::UnitDecl {
                    name,
                    dim: _,
                    factor,
                    base_unit,
                } => {
                    let base = base_unit.as_deref().unwrap_or("m");
                    if let Ok(mut u) = parse_unit_with_registry(base, Some(&self.units)) {
                        if let Some(Expr {
                            kind: ExprKind::Binary { op: BinOp::Div, left, right },
                            ..
                        }) = factor
                        {
                            if let (ExprKind::Int(a, _), ExprKind::Int(b, _)) =
                                (&left.kind, &right.kind)
                            {
                                u.scale *= (*a as f64) / (*b as f64);
                            }
                        } else if let Some(Expr {
                            kind: ExprKind::Int(a, _),
                            ..
                        }) = factor
                        {
                            u.scale *= *a as f64;
                        }
                        u.label = name.clone();
                        if let Err(e) = self.units.register(name.clone(), u) {
                            diags.push(e.with_span(item.span));
                        }
                    }
                }
                ItemKind::Struct { name, fields, .. } => {
                    let mut derives = Vec::new();
                    let mut has_eq_approx = false;
                    let mut is_copy = false;
                    let mut is_linear = false;
                    for a in &item.attrs {
                        match a.name.as_str() {
                            "copy" => is_copy = true,
                            "linear" => is_linear = true,
                            "eq_approx" => has_eq_approx = true,
                            "derive" => {
                                for arg in &a.args {
                                    if let ExprKind::Ident(d) = &arg.value.kind {
                                        derives.push(d.clone());
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    let mut ftypes = Vec::new();
                    for f in fields {
                        let fty = self.resolve_type(&f.ty);
                        if f.attrs.iter().any(|at| at.name == "eq_approx") {
                            has_eq_approx = true;
                        }
                        ftypes.push((f.name.clone(), fty));
                    }
                    // O-311 / O-312: check @derive constraints
                    if derives.iter().any(|d| d == "Eq" || d == "Ord") && !has_eq_approx {
                        for (fname, fty) in &ftypes {
                            if matches!(fty, Ty::Float(_)) {
                                diags.error(
                                    "O-311",
                                    format!(
                                        "cannot derive Eq/Ord for '{}' containing float field '{}'; use @eq_approx(tol: ...)",
                                        name, fname
                                    ),
                                    item.span,
                                );
                            }
                        }
                    }
                    if derives.iter().any(|d| d == "Debug") {
                        for (fname, fty) in &ftypes {
                            if matches!(fty, Ty::Named(n, _) if n == "Secret") {
                                diags.error(
                                    "O-312",
                                    format!(
                                        "cannot derive Debug for '{}' containing Secret field '{}'",
                                        name, fname
                                    ),
                                    item.span,
                                );
                            }
                        }
                    }
                    self.structs.insert(
                        name.clone(),
                        StructMeta {
                            fields: ftypes,
                            derives,
                            has_eq_approx,
                            is_copy,
                            is_linear,
                        },
                    );
                }
                ItemKind::Enum {
                    name,
                    open,
                    variants,
                    ..
                } => {
                    let mut names = Vec::new();
                    let mut arities = HashMap::new();
                    for v in variants {
                        names.push(v.name.clone());
                        arities.insert(v.name.clone(), v.fields.len());
                    }
                    self.enums.insert(
                        name.clone(),
                        EnumMeta {
                            open: *open,
                            variants: names,
                            variant_arities: arities,
                        },
                    );
                }
                ItemKind::Trait { name, methods, .. } => {
                    let reqs: Vec<String> = methods
                        .iter()
                        .filter(|m| m.default_body.is_none())
                        .map(|m| m.name.clone())
                        .collect();
                    self.traits.insert(name.clone(), reqs);
                }
                ItemKind::Impl {
                    trait_name,
                    target,
                    methods,
                } => {
                    let key = (trait_name.clone(), target.clone());
                    if !self.impls.insert(key) {
                        diags.error(
                            "T-260",
                            format!(
                                "duplicate impl {:?} for '{}' violates trait coherence",
                                trait_name, target
                            ),
                            item.span,
                        );
                    }
                    if let Some(tr) = trait_name {
                        if let Some(reqs) = self.traits.get(tr) {
                            let provided: HashSet<&str> =
                                methods.iter().map(|m| m.name.as_str()).collect();
                            for req in reqs {
                                if !provided.contains(req.as_str()) {
                                    diags.error(
                                        "T-260",
                                        format!(
                                            "impl {} for {} is missing required method '{}'",
                                            tr, target, req
                                        ),
                                        item.span,
                                    );
                                }
                            }
                        }
                    }
                }
                ItemKind::Fn(f) => {
                    let fty = Ty::Fn {
                        params: f
                            .params
                            .iter()
                            .map(|p| {
                                p.ty.as_ref()
                                    .map(|t| self.resolve_type(t))
                                    .unwrap_or(Ty::Unknown)
                            })
                            .collect(),
                        ret: Box::new(
                            f.return_type
                                .as_ref()
                                .map(|t| self.resolve_type(t))
                                .unwrap_or(Ty::Unit),
                        ),
                        uses: f.uses.clone().unwrap_or_default(),
                    };
                    self.def(&f.name, fty);
                }
                ItemKind::Const { name, ty, .. } | ItemKind::Let { name, ty, .. } => {
                    let t = ty.as_ref().map(|x| self.resolve_type(x)).unwrap_or(Ty::Unknown);
                    self.def(name, t);
                }
                ItemKind::State { name, ty, .. } => {
                    if ty.is_none() {
                        // State requires type annotation in full spec (unless script mode)
                    }
                    let t = ty.as_ref().map(|x| self.resolve_type(x)).unwrap_or(Ty::Unknown);
                    self.def(name, t);
                }
                ItemKind::Derived { name, ty, .. } => {
                    let t = ty.as_ref().map(|x| self.resolve_type(x)).unwrap_or(Ty::Unknown);
                    self.def(name, t);
                }
                _ => {}
            }
        }
    }

    fn check_program(&mut self, prog: &Program, diags: &mut DiagnosticBag) {
        for item in &prog.items {
            self.check_item(item, diags);
        }
    }

    fn check_item(&mut self, item: &Item, diags: &mut DiagnosticBag) {
        match &item.kind {
            ItemKind::Fn(f) => self.check_fn(f, diags),
            ItemKind::Const { name, ty, value } | ItemKind::Let { name, ty, value, .. } => {
                let expected = ty.as_ref().map(|t| self.resolve_type(t));
                let inferred = self.check_expr(value, expected.as_ref(), diags);
                if let Some(exp) = expected {
                    self.check_assignable(&inferred, &exp, item.span, diags);
                    self.def(name, exp);
                } else {
                    self.def(name, inferred);
                }
            }
            ItemKind::State { name, ty, value, .. } => {
                let expected = ty.as_ref().map(|t| self.resolve_type(t));
                let inferred = self.check_expr(value, expected.as_ref(), diags);
                if let Some(exp) = expected {
                    self.check_assignable(&inferred, &exp, item.span, diags);
                } else {
                    self.def(name, inferred);
                }
            }
            ItemKind::Derived { name, ty, body } => {
                let expected = ty.as_ref().map(|t| self.resolve_type(t));
                let inferred = self.check_expr(body, expected.as_ref(), diags);
                if let Some(exp) = expected {
                    self.check_assignable(&inferred, &exp, item.span, diags);
                } else {
                    self.def(name, inferred);
                }
            }
            ItemKind::Impl { methods, .. } => {
                for m in methods {
                    self.check_fn(m, diags);
                }
            }
            ItemKind::Component(c) => {
                self.push();
                for p in &c.params {
                    let t = p.ty.as_ref().map(|x| self.resolve_type(x)).unwrap_or(Ty::Unknown);
                    self.def(&p.name, t);
                }
                for sub in &c.logic {
                    self.check_item(sub, diags);
                }
                self.pop();
            }
            ItemKind::Behavior(b) => {
                self.push();
                for p in &b.params {
                    let t = p.ty.as_ref().map(|x| self.resolve_type(x)).unwrap_or(Ty::Unknown);
                    self.def(&p.name, t);
                }
                for sub in &b.logic {
                    self.check_item(sub, diags);
                }
                self.pop();
            }
            ItemKind::Test { body, .. } | ItemKind::Property { body, .. } => {
                let _ = self.check_block(body, None, diags);
            }
            ItemKind::Stmt(s) => self.check_stmt(s, diags),
            _ => {}
        }
    }

    fn check_fn(&mut self, f: &FnDecl, diags: &mut DiagnosticBag) {
        self.push();
        for p in &f.params {
            let t = p.ty.as_ref().map(|x| self.resolve_type(x)).unwrap_or(Ty::Unknown);
            self.def(&p.name, t);
        }
        let ret = f.return_type.as_ref().map(|t| self.resolve_type(t));
        let prev = self.current_ret.replace(ret.clone().unwrap_or(Ty::Unit));
        let body_ty = self.check_expr(&f.body, ret.as_ref(), diags);
        if let Some(exp) = ret {
            self.check_assignable(&body_ty, &exp, f.span, diags);
        }
        self.current_ret = prev;
        self.pop();
    }

    fn check_block(&mut self, block: &Block, expected: Option<&Ty>, diags: &mut DiagnosticBag) -> Ty {
        self.push();
        for s in &block.stmts {
            self.check_stmt(s, diags);
        }
        let out = if let Some(tail) = &block.tail {
            self.check_expr(tail, expected, diags)
        } else {
            Ty::Unit
        };
        self.pop();
        out
    }

    fn check_stmt(&mut self, stmt: &Stmt, diags: &mut DiagnosticBag) {
        match stmt {
            Stmt::Let { name, ty, value, span, .. } | Stmt::State { name, ty, value, span, .. } => {
                let expected = ty.as_ref().map(|t| self.resolve_type(t));
                let inf = self.check_expr(value, expected.as_ref(), diags);
                if let Some(exp) = expected {
                    self.check_assignable(&inf, &exp, *span, diags);
                    self.def(name, exp);
                } else {
                    self.def(name, inf);
                }
            }
            Stmt::Derived { name, ty, body, span } => {
                let expected = ty.as_ref().map(|t| self.resolve_type(t));
                let inf = self.check_expr(body, expected.as_ref(), diags);
                if let Some(exp) = expected {
                    self.check_assignable(&inf, &exp, *span, diags);
                    self.def(name, exp);
                } else {
                    self.def(name, inf);
                }
            }
            Stmt::Effect { body, when_cond, .. } => {
                if let Some(w) = when_cond {
                    let wt = self.check_expr(w, Some(&Ty::Bool), diags);
                    if !matches!(wt, Ty::Bool | Ty::Unknown) {
                        diags.error("T-214", "effect 'when' guard must be bool", w.span);
                    }
                }
                let _ = self.check_block(body, None, diags);
            }
            Stmt::Return(Some(e), span) => {
                let exp = self.current_ret.clone();
                let inf = self.check_expr(e, exp.as_ref(), diags);
                if let Some(ex) = exp {
                    self.check_assignable(&inf, &ex, *span, diags);
                }
            }
            Stmt::For { pattern, iter, body, .. } => {
                let it = self.check_expr(iter, None, diags);
                self.push();
                if let Ty::List(elem) = it {
                    self.bind_pattern_types(pattern, &elem);
                } else {
                    self.bind_pattern_types(pattern, &Ty::Unknown);
                }
                let _ = self.check_block(body, None, diags);
                self.pop();
            }
            Stmt::While { cond, body, .. } => {
                let _ = self.check_expr(cond, None, diags);
                let _ = self.check_block(body, None, diags);
            }
            Stmt::Loop { body, .. }
            | Stmt::Transaction { body, .. }
            | Stmt::Handle { body, .. }
            | Stmt::OnHandler { body, .. }
            | Stmt::ExpectValidationError { body, .. } => {
                let _ = self.check_block(body, None, diags);
            }
            Stmt::Expr(e) => {
                let _ = self.check_expr(e, None, diags);
            }
            _ => {}
        }
    }

    fn bind_pattern_types(&mut self, pat: &Pattern, ty: &Ty) {
        match pat {
            Pattern::Ident(n) => self.def(n, ty.clone()),
            Pattern::BindAt(n, sub) => {
                self.def(n, ty.clone());
                self.bind_pattern_types(sub, ty);
            }
            Pattern::TypeTest { name, ty: t } => self.def(name, self.resolve_type(t)),
            Pattern::Tuple(ps) => {
                if let Ty::Tuple(ts) = ty {
                    for (p, t) in ps.iter().zip(ts.iter()) {
                        self.bind_pattern_types(p, t);
                    }
                } else {
                    for p in ps {
                        self.bind_pattern_types(p, &Ty::Unknown);
                    }
                }
            }
            Pattern::Variant { variant, fields, .. } => {
                if variant == "Some" && fields.len() == 1 {
                    if let Ty::Option(inner) = ty {
                        self.bind_pattern_types(&fields[0], inner);
                        return;
                    }
                }
                if variant == "Ok" && fields.len() == 1 {
                    if let Ty::Result(ok, _) = ty {
                        self.bind_pattern_types(&fields[0], ok);
                        return;
                    }
                }
                if variant == "Err" && fields.len() == 1 {
                    if let Ty::Result(_, err) = ty {
                        self.bind_pattern_types(&fields[0], err);
                        return;
                    }
                }
                for p in fields {
                    self.bind_pattern_types(p, &Ty::Unknown);
                }
            }
            Pattern::Alt(alts) => {
                if let Some(first) = alts.first() {
                    self.bind_pattern_types(first, ty);
                }
            }
            _ => {}
        }
    }

    fn check_expr(&mut self, expr: &Expr, expected: Option<&Ty>, diags: &mut DiagnosticBag) -> Ty {
        let span = expr.span;
        match &expr.kind {
            ExprKind::Int(_, None) => Ty::Int(IntKind::I64),
            ExprKind::Float(_, None) => Ty::Float(FloatKind::F64),
            ExprKind::Int(_, Some(u)) | ExprKind::Float(_, Some(u)) => {
                match parse_unit_with_registry(u, Some(&self.units)) {
                    Ok(unit) => Ty::Quantity(unit),
                    Err(e) => {
                        diags.push(e.with_span(span));
                        Ty::Unknown
                    }
                }
            }
            ExprKind::Bool(_) => Ty::Bool,
            ExprKind::Char(_) => Ty::Char,
            ExprKind::Str(parts) => {
                for p in parts {
                    if let StrInterpPart::Expr(e) = p {
                        let _ = self.check_expr(e, None, diags);
                    }
                }
                Ty::Str
            }
            ExprKind::RawStr(_) => Ty::Str,
            ExprKind::Bytes(_) => Ty::Bytes,
            ExprKind::UnitLit => Ty::Unit,
            ExprKind::TokenRef { .. } => Ty::Unknown,
            ExprKind::Ident(n) => self.lookup(n).unwrap_or(Ty::Unknown),
            ExprKind::List(elems) => {
                if let Some(Ty::Vec(arity, elem_ty)) = expected {
                    if elems.len() != *arity as usize {
                        diags.error(
                            "T-214",
                            format!("expected vec{} with {} elements, found {}", arity, arity, elems.len()),
                            span,
                        );
                    }
                    for e in elems {
                        let et = self.check_expr(e, Some(elem_ty), diags);
                        self.check_assignable(&et, elem_ty, e.span, diags);
                    }
                    return Ty::Vec(*arity, elem_ty.clone());
                }
                let inner_exp = match expected {
                    Some(Ty::List(t)) => Some(t.as_ref()),
                    _ => None,
                };
                let mut first_ty = Ty::Unknown;
                for (idx, e) in elems.iter().enumerate() {
                    let et = self.check_expr(e, inner_exp, diags);
                    if idx == 0 {
                        first_ty = et;
                    }
                }
                Ty::List(Box::new(first_ty))
            }
            ExprKind::Map(entries) => {
                let mut kt = Ty::Unknown;
                let mut vt = Ty::Unknown;
                for (i, (k, v)) in entries.iter().enumerate() {
                    let kty = self.check_expr(k, None, diags);
                    let vty = self.check_expr(v, None, diags);
                    if i == 0 {
                        kt = kty;
                        vt = vty;
                    }
                }
                Ty::Map(Box::new(kt), Box::new(vt))
            }
            ExprKind::Tuple(elems) => {
                Ty::Tuple(elems.iter().map(|e| self.check_expr(e, None, diags)).collect())
            }
            ExprKind::StructLit { name, fields } => {
                for (_, v) in fields {
                    let _ = self.check_expr(v, None, diags);
                }
                Ty::Named(name.clone(), vec![])
            }
            ExprKind::Unary { op, expr: inner } => {
                let it = self.check_expr(inner, expected, diags);
                match op {
                    UnaryOp::Not => Ty::Bool,
                    UnaryOp::Borrow => Ty::Borrow(false, Box::new(it)),
                    UnaryOp::BorrowMut => Ty::Borrow(true, Box::new(it)),
                    _ => it,
                }
            }
            ExprKind::Binary { op, left, right } => {
                let lt = self.check_expr(left, None, diags);
                let rt = self.check_expr(right, None, diags);
                self.check_binary(*op, &lt, &rt, span, diags)
            }
            ExprKind::Assign { target, value, .. } => {
                let tt = self.check_expr(target, None, diags);
                let vt = self.check_expr(value, Some(&tt), diags);
                self.check_assignable(&vt, &tt, span, diags);
                Ty::Unit
            }
            ExprKind::Range { start, end, .. } => {
                let st = self.check_expr(start, None, diags);
                let _ = self.check_expr(end, Some(&st), diags);
                Ty::List(Box::new(st))
            }
            ExprKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                let ct = self.check_expr(cond, Some(&Ty::Bool), diags);
                if !matches!(ct, Ty::Bool | Ty::Unknown) {
                    diags.error("T-214", format!("if condition must be bool, found {:?}", ct), cond.span);
                }
                let tt = self.check_expr(then_branch, expected, diags);
                if let Some(eb) = else_branch {
                    let _ = self.check_expr(eb, expected, diags);
                }
                tt
            }
            ExprKind::IfLet {
                pattern,
                expr,
                then_block,
                else_branch,
            } => {
                let et = self.check_expr(expr, None, diags);
                self.push();
                self.bind_pattern_types(pattern, &et);
                let tt = self.check_block(then_block, expected, diags);
                self.pop();
                if let Some(eb) = else_branch {
                    let _ = self.check_expr(eb, expected, diags);
                }
                tt
            }
            ExprKind::Match { expr, arms } => {
                let scrut = self.check_expr(expr, None, diags);
                self.check_match_exhaustiveness(&scrut, arms, span, diags);
                let mut res_ty = Ty::Unknown;
                for (i, arm) in arms.iter().enumerate() {
                    self.push();
                    if let Some(pat) = &arm.pattern {
                        self.bind_pattern_types(pat, &scrut);
                    }
                    if let Some(g) = &arm.guard {
                        let _ = self.check_expr(g, Some(&Ty::Bool), diags);
                    }
                    let bt = self.check_expr(&arm.body, expected, diags);
                    if i == 0 {
                        res_ty = bt;
                    }
                    self.pop();
                }
                res_ty
            }
            ExprKind::Block(b)
            | ExprKind::Transaction(b)
            | ExprKind::Handle { body: b, .. } => self.check_block(b, expected, diags),
            ExprKind::Call { callee, args } => {
                let cty = self.check_expr(callee, None, diags);
                for a in args {
                    let _ = self.check_expr(&a.value, None, diags);
                }
                if let Ty::Fn { ret, .. } = cty {
                    *ret
                } else {
                    Ty::Unknown
                }
            }
            ExprKind::MethodCall { expr, method, args } => {
                // Check G-213: str ordering without Collation; Math.sin/cos/tan requiring angle
                let rt = self.check_expr(expr, None, diags);
                for a in args {
                    let at = self.check_expr(&a.value, None, diags);
                    if matches!(&expr.kind, ExprKind::Ident(m) if m == "Math")
                        && matches!(method.as_str(), "sin" | "cos" | "tan")
                    {
                        if let Ty::Quantity(u) = &at {
                            if !u.is_angle() {
                                diags.error(
                                    "T-214",
                                    format!("Math.{} requires angle dimension (rad/deg), found '{}'", method, u),
                                    span,
                                );
                            }
                        } else if !matches!(at, Ty::Unknown) {
                            diags.error(
                                "T-214",
                                format!("Math.{} requires angle unit (e.g. 45deg or 1rad), found bare number", method),
                                span,
                            );
                        }
                    }
                }
                if matches!(rt, Ty::Str) && matches!(method.as_str(), "cmp" | "sort_by") {
                    diags.error(
                        "G-213",
                        "string ordering requires explicit Collation.for(locale) or Collation.codepoint",
                        span,
                    );
                }
                Ty::Unknown
            }
            ExprKind::Field { expr, .. } | ExprKind::Index { expr, .. } => {
                let _ = self.check_expr(expr, None, diags);
                Ty::Unknown
            }
            ExprKind::Try(inner) => match self.check_expr(inner, None, diags) {
                Ty::Result(ok, _) | Ty::Option(ok) => *ok,
                _ => Ty::Unknown,
            },
            ExprKind::Closure { params, body, .. } => {
                self.push();
                let mut pts = Vec::new();
                for p in params {
                    let t = p.ty.as_ref().map(|x| self.resolve_type(x)).unwrap_or(Ty::Unknown);
                    self.def(&p.name, t.clone());
                    pts.push(t);
                }
                let r = self.check_expr(body, None, diags);
                self.pop();
                Ty::Fn {
                    params: pts,
                    ret: Box::new(r),
                    uses: vec![],
                }
            }
            ExprKind::Start(e) | ExprKind::Await(e) | ExprKind::Declassify { expr: e, .. } => {
                self.check_expr(e, expected, diags)
            }
            ExprKind::Panic(e) => {
                let _ = self.check_expr(e, Some(&Ty::Str), diags);
                Ty::Never
            }
        }
    }

    fn check_binary(
        &self,
        op: BinOp,
        lt: &Ty,
        rt: &Ty,
        span: Span,
        diags: &mut DiagnosticBag,
    ) -> Ty {
        match op {
            BinOp::Add | BinOp::Sub => match (lt, rt) {
                (Ty::Quantity(u1), Ty::Quantity(u2)) => {
                    if !u1.compatible_with(u2) {
                        diags.error(
                            "T-214",
                            format!("dimension mismatch: cannot combine '{}' and '{}'", u1, u2),
                            span,
                        );
                        Ty::Unknown
                    } else {
                        Ty::Quantity(u1.clone())
                    }
                }
                (Ty::Vec(a1, e1), Ty::Vec(a2, e2)) => {
                    if a1 != a2 {
                        diags.error("T-214", "vector arity mismatch", span);
                        return Ty::Unknown;
                    }
                    let inner = self.check_binary(op, e1, e2, span, diags);
                    Ty::Vec(*a1, Box::new(inner))
                }
                (Ty::Int(k), Ty::Float(_)) | (Ty::Float(_), Ty::Int(k)) => {
                    if matches!(k, IntKind::I64 | IntKind::U64) {
                        diags.error(
                            "T-271",
                            "i64/u64 to f64 loses precision; convert explicitly with .to_float()",
                            span,
                        );
                    }
                    Ty::Float(FloatKind::F64)
                }
                (Ty::Quantity(u), _) | (_, Ty::Quantity(u)) if !matches!(lt, Ty::Unknown) && !matches!(rt, Ty::Unknown) => {
                    diags.error(
                        "T-214",
                        format!("cannot add/subtract quantity '{}' and scalar", u),
                        span,
                    );
                    Ty::Unknown
                }
                _ => lt.clone(),
            },
            BinOp::Mul => match (lt, rt) {
                (Ty::Quantity(u1), Ty::Quantity(u2)) => match u1.mul(u2) {
                    Ok(u) if u.is_dimensionless() => Ty::Float(FloatKind::F64),
                    Ok(u) => Ty::Quantity(u),
                    Err(e) => {
                        diags.push(e.with_span(span));
                        Ty::Unknown
                    }
                },
                (Ty::Quantity(u), Ty::Int(_))
                | (Ty::Quantity(u), Ty::Float(_))
                | (Ty::Int(_), Ty::Quantity(u))
                | (Ty::Float(_), Ty::Quantity(u)) => Ty::Quantity(u.clone()),
                _ => lt.clone(),
            },
            BinOp::Div => match (lt, rt) {
                (Ty::Quantity(u1), Ty::Quantity(u2)) => match u1.div(u2) {
                    Ok(u) if u.is_dimensionless() => Ty::Float(FloatKind::F64),
                    Ok(u) => Ty::Quantity(u),
                    Err(e) => {
                        diags.push(e.with_span(span));
                        Ty::Unknown
                    }
                },
                (Ty::Quantity(u), Ty::Int(_)) | (Ty::Quantity(u), Ty::Float(_)) => {
                    Ty::Quantity(u.clone())
                }
                _ => lt.clone(),
            },
            BinOp::Lt | BinOp::LtEq | BinOp::Gt | BinOp::GtEq => {
                if let (Ty::Quantity(u1), Ty::Quantity(u2)) = (lt, rt) {
                    if !u1.compatible_with(u2) {
                        diags.error(
                            "T-214",
                            format!("dimension mismatch in comparison: '{}' vs '{}'", u1, u2),
                            span,
                        );
                    }
                }
                if matches!(lt, Ty::Str) && matches!(rt, Ty::Str) {
                    diags.error(
                        "G-213",
                        "string ordering '<' / '>' is forbidden without an explicit Collation",
                        span,
                    );
                }
                Ty::Bool
            }
            BinOp::Eq | BinOp::NotEq => {
                if let (Ty::Quantity(u1), Ty::Quantity(u2)) = (lt, rt) {
                    if !u1.compatible_with(u2) {
                        diags.error(
                            "T-214",
                            format!("dimension mismatch in equality: '{}' vs '{}'", u1, u2),
                            span,
                        );
                    }
                }
                Ty::Bool
            }
            BinOp::And | BinOp::Or => Ty::Bool,
            _ => lt.clone(),
        }
    }

    fn check_assignable(&self, got: &Ty, expected: &Ty, span: Span, diags: &mut DiagnosticBag) {
        if matches!(got, Ty::Unknown | Ty::Never) || matches!(expected, Ty::Unknown) {
            return;
        }
        match (got, expected) {
            (Ty::Int(IntKind::I64), Ty::Float(FloatKind::F64))
            | (Ty::Int(IntKind::U64), Ty::Float(FloatKind::F64)) => {
                diags.error(
                    "T-271",
                    "implicit i64/u64 -> f64 loses precision; use explicit .to_float()",
                    span,
                );
            }
            (Ty::Quantity(u1), Ty::Quantity(u2)) => {
                if !u1.compatible_with(u2) {
                    diags.error(
                        "T-214",
                        format!("unit mismatch: expected '{}', found '{}'", u2, u1),
                        span,
                    );
                }
            }
            (Ty::Vec(a1, e1), Ty::Vec(a2, e2)) => {
                if a1 != a2 {
                    diags.error("T-214", format!("expected vec{}, found vec{}", a2, a1), span);
                } else {
                    self.check_assignable(e1, e2, span, diags);
                }
            }
            _ => {}
        }
    }

    /// Maranget-style witness-producing exhaustiveness check (Ch. 8.3, T-260, T-262)
    fn check_match_exhaustiveness(
        &self,
        scrut: &Ty,
        arms: &[MatchArm],
        span: Span,
        diags: &mut DiagnosticBag,
    ) {
        let has_default = arms.iter().any(|a| a.pattern.is_none());
        let has_wildcard = arms.iter().any(|a| {
            a.guard.is_none()
                && matches!(
                    a.pattern,
                    Some(Pattern::Wildcard) | Some(Pattern::Ident(_))
                )
        });

        let mut covered: HashSet<String> = HashSet::new();
        for arm in arms {
            if arm.guard.is_some() {
                continue; // Guarded arms do not unconditionally cover a constructor
            }
            if let Some(p) = &arm.pattern {
                collect_top_variants(p, &mut covered);
            }
        }

        match scrut {
            Ty::Option(_) => {
                if has_default {
                    diags.error(
                        "T-262",
                        "'default:' is forbidden on Option<T>; match Some(_) and None explicitly",
                        span,
                    );
                    return;
                }
                if !has_wildcard {
                    let missing: Vec<&str> = ["Some(_)", "None"]
                        .into_iter()
                        .filter(|v| {
                            let k = v.split('(').next().unwrap();
                            !covered.contains(k)
                        })
                        .collect();
                    if !missing.is_empty() {
                        diags.error(
                            "T-260",
                            format!("non-exhaustive match on Option; unmatched: {}", missing.join(", ")),
                            span,
                        );
                    }
                }
            }
            Ty::Result(_, _) => {
                if has_default {
                    diags.error(
                        "T-262",
                        "'default:' is forbidden on Result<T, E>; match Ok(_) and Err(_) explicitly",
                        span,
                    );
                    return;
                }
                if !has_wildcard {
                    let missing: Vec<&str> = ["Ok(_)", "Err(_)"]
                        .into_iter()
                        .filter(|v| {
                            let k = v.split('(').next().unwrap();
                            !covered.contains(k)
                        })
                        .collect();
                    if !missing.is_empty() {
                        diags.error(
                            "T-260",
                            format!("non-exhaustive match on Result; unmatched: {}", missing.join(", ")),
                            span,
                        );
                    }
                }
            }
            Ty::Named(ename, _) => {
                if let Some(meta) = self.enums.get(ename) {
                    if has_default && !meta.open {
                        diags.warn(
                            "T-262",
                            format!("'default:' on closed enum '{}' absorbs future variants", ename),
                            span,
                        );
                    }
                    if !has_default && !has_wildcard {
                        let mut missing = Vec::new();
                        for v in &meta.variants {
                            if !covered.contains(v) {
                                let arity = meta.variant_arities.get(v).copied().unwrap_or(0);
                                if arity == 0 {
                                    missing.push(format!("{}.{}", ename, v));
                                } else {
                                    let blanks = vec!["_"; arity].join(", ");
                                    missing.push(format!("{}.{}({})", ename, v, blanks));
                                }
                            }
                        }
                        if !missing.is_empty() {
                            diags.error(
                                "T-260",
                                format!("non-exhaustive match; unmatched: {}", missing.join(", ")),
                                span,
                            );
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

fn collect_top_variants(pat: &Pattern, out: &mut HashSet<String>) {
    match pat {
        Pattern::Variant { variant, .. } => {
            out.insert(variant.clone());
        }
        Pattern::Alt(alts) => {
            for a in alts {
                collect_top_variants(a, out);
            }
        }
        _ => {}
    }
}
