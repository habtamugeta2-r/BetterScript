//! Closed capability vocabulary, standard library signatures, and type helpers.

use std::collections::{BTreeMap, BTreeSet};

use bs_diagnostics::BsError;
use bs_ir::tir::{EffectRow, ProvenanceClass, Ty};
use bs_stdlib::std_catalog;
use bs_syntax::ast::TypeExpr;
use bs_units::{parse_unit_with_registry, UnitRegistry};

pub use bs_stdlib::{DERIVED_TRAITS, KNOWN_CAPABILITIES, KNOWN_MODULES};

#[derive(Debug, Clone)]
pub struct FnScheme {
    pub generics: Vec<String>,
    pub params: Vec<Ty>,
    pub ret: Ty,
    pub uses: EffectRow,
}

#[derive(Debug, Clone)]
pub struct AliasDef {
    pub generics: Vec<String>,
    pub target: Ty,
    pub is_refined: bool,
    pub has_size_bound: bool,
}

#[derive(Debug, Clone)]
pub struct TypeDefs {
    pub structs: BTreeMap<String, StructDef>,
    pub enums: BTreeMap<String, EnumDef>,
    pub aliases: BTreeMap<String, AliasDef>,
    pub traits: BTreeMap<String, TraitDef>,
    pub impls: BTreeMap<(String, Option<String>), Vec<MethodInfo>>,
    pub capabilities: BTreeSet<String>,
    pub units: UnitRegistry,
}

#[derive(Debug, Clone)]
pub struct StructDef {
    pub generics: Vec<String>,
    pub fields: BTreeMap<String, (Ty, bool)>, // field -> (type, has_default)
    pub field_order: Vec<String>,
    pub states: Vec<String>,
    pub attrs: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct EnumDef {
    pub generics: Vec<String>,
    pub open: bool,
    pub variants: BTreeMap<String, Vec<Ty>>,
}

#[derive(Debug, Clone)]
pub struct TraitDef {
    pub assoc_types: Vec<String>,
    pub methods: BTreeMap<String, (FnScheme, bool)>,
}

#[derive(Debug, Clone)]
pub struct MethodInfo {
    pub name: String,
    pub scheme: FnScheme,
    pub requires_state: Option<String>,
    pub transitions_to: Option<String>,
}

impl TypeDefs {
    pub fn new() -> Self {
        let mut caps = BTreeSet::new();
        for &c in KNOWN_CAPABILITIES {
            caps.insert(c.to_string());
        }
        Self {
            structs: BTreeMap::new(),
            enums: BTreeMap::new(),
            aliases: BTreeMap::new(),
            traits: BTreeMap::new(),
            impls: BTreeMap::new(),
            capabilities: caps,
            units: UnitRegistry::new(),
        }
    }

    pub fn lookup_method(&self, target_type: &str, method: &str) -> Option<&MethodInfo> {
        // Inherent impl first, then trait impls
        if let Some(methods) = self.impls.get(&(target_type.to_string(), None)) {
            if let Some(m) = methods.iter().find(|m| m.name == method) {
                return Some(m);
            }
        }
        for ((t, trait_opt), methods) in &self.impls {
            if t == target_type && trait_opt.is_some() {
                if let Some(m) = methods.iter().find(|m| m.name == method) {
                    return Some(m);
                }
            }
        }
        None
    }
}

impl Default for TypeDefs {
    fn default() -> Self {
        Self::new()
    }
}

/// Convert syntactic `TypeExpr` into semantic `Ty` using `TypeDefs`.
pub fn resolve_type_expr(te: &TypeExpr, defs: &TypeDefs) -> Ty {
    match te {
        TypeExpr::Unit => Ty::Unit,
        TypeExpr::Never => Ty::Never,
        TypeExpr::Tuple(elems) => {
            Ty::Tuple(elems.iter().map(|e| resolve_type_expr(e, defs)).collect())
        }
        TypeExpr::List(inner) => Ty::List(Box::new(resolve_type_expr(inner, defs))),
        TypeExpr::Map(k, v) => Ty::Map(
            Box::new(resolve_type_expr(k, defs)),
            Box::new(resolve_type_expr(v, defs)),
        ),
        TypeExpr::Optional(inner) => Ty::Option(Box::new(resolve_type_expr(inner, defs))),
        TypeExpr::Streamed(inner) => Ty::Streamed(Box::new(resolve_type_expr(inner, defs))),
        TypeExpr::Borrow { mutable, inner } => Ty::Borrow {
            mutable: *mutable,
            inner: Box::new(resolve_type_expr(inner, defs)),
        },
        TypeExpr::Fn { params, ret, uses } => {
            let ps = params.iter().map(|p| resolve_type_expr(p, defs)).collect();
            let r = ret
                .as_ref()
                .map(|t| resolve_type_expr(t, defs))
                .unwrap_or(Ty::Unit);
            let row: EffectRow = uses.iter().cloned().collect();
            Ty::Fn {
                params: ps,
                ret: Box::new(r),
                uses: row,
            }
        }
        TypeExpr::Named(name, args) => {
            // Sized type index like `str<256>` or `Bytes<4096>`
            if (name == "str" || name == "Bytes" || name == "bytes") && args.len() == 1 {
                if let Some(max) = te.declared_max_size() {
                    let base = if name == "str" { Ty::Str } else { Ty::Bytes };
                    return Ty::Sized {
                        base: Box::new(base),
                        max,
                    };
                }
            }
            match name.as_str() {
                "bool" => Ty::Bool,
                "i64" | "int" | "i32" | "u64" | "u32" | "usize" => Ty::Int,
                "f64" | "f32" | "float" => Ty::Float,
                "decimal" | "Decimal" => Ty::Decimal,
                "char" => Ty::Char,
                "str" => Ty::Str,
                "bytes" | "Bytes" => Ty::Bytes,
                "Option" => Ty::Option(Box::new(
                    args.first()
                        .map(|a| resolve_type_expr(a, defs))
                        .unwrap_or(Ty::Error),
                )),
                "Result" => Ty::Result(
                    Box::new(
                        args.first()
                            .map(|a| resolve_type_expr(a, defs))
                            .unwrap_or(Ty::Error),
                    ),
                    Box::new(
                        args.get(1)
                            .map(|a| resolve_type_expr(a, defs))
                            .unwrap_or(Ty::Str),
                    ),
                ),
                "Set" => Ty::Set(Box::new(
                    args.first()
                        .map(|a| resolve_type_expr(a, defs))
                        .unwrap_or(Ty::Error),
                )),
                "table" => {
                    let row = args
                        .first()
                        .map(|a| resolve_type_expr(a, defs))
                        .unwrap_or(Ty::Error);
                    let key = args
                        .get(1)
                        .map(|a| match a {
                            TypeExpr::Named(k, _) => k.clone(),
                            _ => "id".to_string(),
                        })
                        .unwrap_or_else(|| "id".to_string());
                    let max = te.declared_max_size();
                    Ty::Table(Box::new(row), key, max)
                }
                "uid" => Ty::Uid(
                    args.first()
                        .map(|a| match a {
                            TypeExpr::Named(s, _) => s.clone(),
                            _ => "Entity".to_string(),
                        })
                        .unwrap_or_else(|| "Entity".to_string()),
                ),
                "Pinned" => Ty::Pinned(Box::new(
                    args.first()
                        .map(|a| resolve_type_expr(a, defs))
                        .unwrap_or(Ty::Str),
                )),
                "Linear" => Ty::Linear(Box::new(
                    args.first()
                        .map(|a| resolve_type_expr(a, defs))
                        .unwrap_or(Ty::Error),
                )),
                "Secret" => Ty::Secret(Box::new(
                    args.first()
                        .map(|a| resolve_type_expr(a, defs))
                        .unwrap_or(Ty::Error),
                )),
                "Tainted" => Ty::Tainted(Box::new(
                    args.first()
                        .map(|a| resolve_type_expr(a, defs))
                        .unwrap_or(Ty::Error),
                )),
                "Task" => Ty::Task(Box::new(
                    args.first()
                        .map(|a| resolve_type_expr(a, defs))
                        .unwrap_or(Ty::Unit),
                )),
                "Cap" => Ty::Cap(
                    args.first()
                        .map(|a| match a {
                            TypeExpr::Named(s, _) => s.clone(),
                            _ => "Cap".to_string(),
                        })
                        .unwrap_or_else(|| "Cap".to_string()),
                ),
                "vec2" | "vec3" | "vec4" => {
                    let n = match name.as_str() {
                        "vec2" => 2,
                        "vec3" => 3,
                        _ => 4,
                    };
                    let elem = args
                        .first()
                        .map(|a| resolve_type_expr(a, defs))
                        .unwrap_or(Ty::Float);
                    Ty::Vec(n, Box::new(elem))
                }
                "Principal" => Ty::Struct("Principal".to_string(), vec![]),
                _ => {
                    if let Some(alias) = defs.aliases.get(name) {
                        if alias.is_refined {
                            return Ty::Refined {
                                base: Box::new(alias.target.clone()),
                                alias: name.clone(),
                                provenance: ProvenanceClass::Proven,
                            };
                        }
                        return alias.target.clone();
                    }
                    if defs.structs.contains_key(name) {
                        let ts = args.iter().map(|a| resolve_type_expr(a, defs)).collect();
                        return Ty::Struct(name.clone(), ts);
                    }
                    if defs.enums.contains_key(name) {
                        let ts = args.iter().map(|a| resolve_type_expr(a, defs)).collect();
                        return Ty::Enum(name.clone(), ts);
                    }
                    if let Ok(u) =
                        parse_unit_with_registry(name, &defs.units, bs_diagnostics::Span::unknown())
                    {
                        return Ty::Quantity(Box::new(Ty::Float), u);
                    }
                    if name.len() <= 3 && name.chars().all(|c| c.is_ascii_uppercase()) {
                        return Ty::TypeParam(name.clone());
                    }
                    Ty::Struct(
                        name.clone(),
                        args.iter().map(|a| resolve_type_expr(a, defs)).collect(),
                    )
                }
            }
        }
    }
}

/// Seed typed stdlib functions & module capability signatures from `bs_stdlib::std_catalog()`.
pub fn seed_prelude_and_stdlib(
    defs: &mut TypeDefs,
    vars: &mut BTreeMap<String, FnScheme>,
    module_fns: &mut BTreeMap<(String, String), FnScheme>,
) {
    let cat = std_catalog();
    for sname in cat.struct_names {
        defs.structs.entry(sname.to_string()).or_insert(StructDef {
            generics: Vec::new(),
            fields: BTreeMap::new(),
            field_order: Vec::new(),
            states: Vec::new(),
            attrs: Vec::new(),
        });
    }
    for (name, sig) in cat.globals {
        vars.insert(
            name,
            FnScheme {
                generics: sig.generics,
                params: sig.params,
                ret: sig.ret,
                uses: sig.uses,
            },
        );
    }
    for (key, sig) in cat.module_fns {
        module_fns.insert(
            key,
            FnScheme {
                generics: sig.generics,
                params: sig.params,
                ret: sig.ret,
                uses: sig.uses,
            },
        );
    }
}

/// Optional minimum argument count for stdlib methods that support defaults/overloads.
pub fn module_fn_min_args(module: &str, func: &str) -> Option<usize> {
    std_catalog()
        .module_fns
        .get(&(module.to_string(), func.to_string()))
        .and_then(|sig| sig.min_args)
}

pub fn validate_capability_name(name: &str, defs: &TypeDefs) -> Result<(), BsError> {
    if defs.capabilities.contains(name) {
        Ok(())
    } else {
        Err(BsError::new(
            "E-405",
            format!(
                "unknown capability '{}'; capability vocabulary is closed",
                name
            ),
        ))
    }
}
