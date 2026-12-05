//! Typed Core IR types, effect rows, 2-axis `(Conf, Integ)` + tier flow lattice, and provenance.

use std::collections::BTreeSet;
use std::fmt;

use bs_units::Unit;

/// Confidentiality axis (`Public < Internal < Secret`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ConfLevel {
    Public = 0,
    Internal = 1,
    Secret = 2,
}

/// Integrity axis (`Trusted > Validated > Untrusted`; note: taint ordering puts `Untrusted` higher risk).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IntegLevel {
    Trusted = 0,   // Highest trust / Verified
    Validated = 1, // Boundary-validated
    Untrusted = 2, // External / unvalidated / Tainted
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TierLocus {
    Client = 0,
    Edge = 1,
    Origin = 2,
    Worker = 3,
    Gpu = 4,
    Npu = 5,
}

impl TierLocus {
    pub fn from_name(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "client" => Some(TierLocus::Client),
            "edge" => Some(TierLocus::Edge),
            "origin" | "server" => Some(TierLocus::Origin),
            "worker" => Some(TierLocus::Worker),
            "gpu" => Some(TierLocus::Gpu),
            "npu" => Some(TierLocus::Npu),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            TierLocus::Client => "client",
            TierLocus::Edge => "edge",
            TierLocus::Origin => "origin",
            TierLocus::Worker => "worker",
            TierLocus::Gpu => "gpu",
            TierLocus::Npu => "npu",
        }
    }

    pub fn to_u8(self) -> u8 {
        self as u8
    }

    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(TierLocus::Client),
            1 => Some(TierLocus::Edge),
            2 => Some(TierLocus::Origin),
            3 => Some(TierLocus::Worker),
            4 => Some(TierLocus::Gpu),
            5 => Some(TierLocus::Npu),
            _ => None,
        }
    }
}

/// Product information-flow label `(Confidentiality, Integrity)` (T5 / S5').
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SecurityLabel {
    pub conf: ConfLevel,
    pub integ: IntegLevel,
}

impl SecurityLabel {
    pub const PUBLIC_TRUSTED: SecurityLabel = SecurityLabel {
        conf: ConfLevel::Public,
        integ: IntegLevel::Trusted,
    };
    pub const PUBLIC_UNTRUSTED: SecurityLabel = SecurityLabel {
        conf: ConfLevel::Public,
        integ: IntegLevel::Untrusted,
    };
    pub const SECRET_TRUSTED: SecurityLabel = SecurityLabel {
        conf: ConfLevel::Secret,
        integ: IntegLevel::Trusted,
    };

    /// Join two labels (conservatively higher confidentiality, higher untrusted taint).
    pub fn join(self, other: Self) -> Self {
        Self {
            conf: if self.conf >= other.conf {
                self.conf
            } else {
                other.conf
            },
            integ: if self.integ >= other.integ {
                self.integ
            } else {
                other.integ
            },
        }
    }

    /// Check `self <= target` in the information-flow lattice (T5).
    pub fn flows_to(self, target: Self) -> bool {
        self.conf <= target.conf && self.integ <= target.integ
    }
}

/// Evidence class per S12 / S16 (Edition 11 matrix).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ProvenanceClass {
    Proven = 0,
    Validated = 1,
    Assumed = 2,
}

impl ProvenanceClass {
    pub fn join(self, other: Self) -> Self {
        if self >= other {
            self
        } else {
            other
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            ProvenanceClass::Proven => "proven",
            ProvenanceClass::Validated => "validated",
            ProvenanceClass::Assumed => "assumed",
        }
    }
}

/// Canonical effect row (`BTreeSet` for deterministic canonical ordering).
pub type EffectRow = BTreeSet<String>;

/// Unified type algebra supporting Hindley-Milner inference (`Infer`),
/// error recovery (`Error` = `⊥`), rational units (`Quantity`), refinements, size bounds, and capabilities.
#[derive(Debug, Clone, PartialEq)]
pub enum Ty {
    Infer(u32),
    Error, // `⊥` — absorbs further mismatch noise after one error!
    Unit,
    Never,
    Bool,
    Int,
    Float,
    Decimal,
    Char,
    Str,
    Bytes,
    Quantity(Box<Ty>, Unit),
    Vec(usize, Box<Ty>),
    Uid(String),
    Pinned(Box<Ty>),
    Option(Box<Ty>),
    Result(Box<Ty>, Box<Ty>),
    Streamed(Box<Ty>),
    List(Box<Ty>),
    Set(Box<Ty>),
    Map(Box<Ty>, Box<Ty>),
    Table(Box<Ty>, String, Option<u64>),
    Tuple(Vec<Ty>),
    Borrow {
        mutable: bool,
        inner: Box<Ty>,
    },
    Linear(Box<Ty>),
    Cap(String),
    Secret(Box<Ty>),
    Tainted(Box<Ty>),
    Task(Box<Ty>),
    Sized {
        base: Box<Ty>,
        max: u64,
    },
    Refined {
        base: Box<Ty>,
        alias: String,
        provenance: ProvenanceClass,
    },
    Struct(String, Vec<Ty>),
    Enum(String, Vec<Ty>),
    TypeParam(String),
    Fn {
        params: Vec<Ty>,
        ret: Box<Ty>,
        uses: EffectRow,
    },
}

impl Ty {
    pub fn contains_secret(&self) -> bool {
        match self {
            Ty::Secret(_) => true,
            Ty::Option(inner)
            | Ty::Streamed(inner)
            | Ty::List(inner)
            | Ty::Set(inner)
            | Ty::Linear(inner)
            | Ty::Task(inner)
            | Ty::Pinned(inner)
            | Ty::Sized { base: inner, .. }
            | Ty::Refined { base: inner, .. }
            | Ty::Quantity(inner, _)
            | Ty::Borrow { inner, .. } => inner.contains_secret(),
            Ty::Result(ok, err) | Ty::Map(ok, err) => ok.contains_secret() || err.contains_secret(),
            Ty::Tuple(ts) => ts.iter().any(|t| t.contains_secret()),
            _ => false,
        }
    }

    pub fn contains_linear(&self) -> bool {
        match self {
            Ty::Linear(_) => true,
            Ty::Option(inner)
            | Ty::Streamed(inner)
            | Ty::List(inner)
            | Ty::Set(inner)
            | Ty::Task(inner)
            | Ty::Sized { base: inner, .. }
            | Ty::Refined { base: inner, .. }
            | Ty::Borrow { inner, .. } => inner.contains_linear(),
            Ty::Result(ok, err) | Ty::Map(ok, err) => ok.contains_linear() || err.contains_linear(),
            Ty::Tuple(ts) => ts.iter().any(|t| t.contains_linear()),
            _ => false,
        }
    }

    pub fn contains_float(&self) -> bool {
        match self {
            Ty::Float => true,
            Ty::Quantity(inner, _)
            | Ty::Option(inner)
            | Ty::List(inner)
            | Ty::Set(inner)
            | Ty::Refined { base: inner, .. }
            | Ty::Borrow { inner, .. } => inner.contains_float(),
            Ty::Vec(_, inner) => inner.contains_float() || matches!(**inner, Ty::Float),
            Ty::Result(ok, err) | Ty::Map(ok, err) => ok.contains_float() || err.contains_float(),
            Ty::Tuple(ts) => ts.iter().any(|t| t.contains_float()),
            _ => false,
        }
    }

    pub fn peel_refinement(&self) -> &Ty {
        match self {
            Ty::Refined { base, .. } | Ty::Sized { base, .. } => base.peel_refinement(),
            other => other,
        }
    }
}

impl fmt::Display for Ty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Ty::Infer(v) => write!(f, "?T{v}"),
            Ty::Error => write!(f, "⊥"),
            Ty::Unit => write!(f, "()"),
            Ty::Never => write!(f, "!"),
            Ty::Bool => write!(f, "bool"),
            Ty::Int => write!(f, "i64"),
            Ty::Float => write!(f, "f64"),
            Ty::Decimal => write!(f, "decimal"),
            Ty::Char => write!(f, "char"),
            Ty::Str => write!(f, "str"),
            Ty::Bytes => write!(f, "bytes"),
            Ty::Quantity(base, u) => write!(f, "{base}<{u}>"),
            Ty::Vec(n, elem) => write!(f, "vec{n}<{elem}>"),
            Ty::Uid(n) => write!(f, "uid<{n}>"),
            Ty::Pinned(inner) => write!(f, "Pinned<{inner}>"),
            Ty::Option(t) => write!(f, "Option<{t}>"),
            Ty::Result(ok, err) => write!(f, "Result<{ok}, {err}>"),
            Ty::Streamed(t) => write!(f, "streamed {t}"),
            Ty::List(t) => write!(f, "[{t}]"),
            Ty::Set(t) => write!(f, "Set<{t}>"),
            Ty::Map(k, v) => write!(f, "[{k}: {v}]"),
            Ty::Table(r, k, Some(m)) => write!(f, "table<{r} by {k}, max: {m}>"),
            Ty::Table(r, k, None) => write!(f, "table<{r} by {k}>"),
            Ty::Tuple(ts) => {
                let s: Vec<_> = ts.iter().map(|t| t.to_string()).collect();
                write!(f, "({})", s.join(", "))
            }
            Ty::Borrow {
                mutable: true,
                inner,
            } => write!(f, "&mut {inner}"),
            Ty::Borrow {
                mutable: false,
                inner,
            } => write!(f, "&{inner}"),
            Ty::Linear(t) => write!(f, "Linear<{t}>"),
            Ty::Cap(c) => write!(f, "Cap<{c}>"),
            Ty::Secret(t) => write!(f, "Secret<{t}>"),
            Ty::Tainted(t) => write!(f, "Tainted<{t}>"),
            Ty::Task(t) => write!(f, "Task<{t}>"),
            Ty::Sized { base, max } => write!(f, "{base}<{max}>"),
            Ty::Refined { alias, .. } => write!(f, "{alias}"),
            Ty::Struct(n, _) | Ty::Enum(n, _) | Ty::TypeParam(n) => write!(f, "{n}"),
            Ty::Fn { params, ret, uses } => {
                let ps: Vec<_> = params.iter().map(|t| t.to_string()).collect();
                let u: Vec<_> = uses.iter().cloned().collect();
                write!(
                    f,
                    "fn({}) -> {} uses {{{}}}",
                    ps.join(", "),
                    ret,
                    u.join(", ")
                )
            }
        }
    }
}
