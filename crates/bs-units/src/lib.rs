#![allow(clippy::result_large_err)]

//! Rational 12D unit & dimensional algebra, layout unit isolation, and fixed-point Decimal.

#![allow(clippy::should_implement_trait)]
use std::collections::BTreeMap;
use std::fmt;

use bs_diagnostics::{BsError, BsResult, Span};

pub const FULL_DIM_COUNT: usize = 12;

pub const DIM_NAMES: [&str; FULL_DIM_COUNT] = [
    "m", "kg", "s", "A", "K", "mol", "cd", "byte", "rad", "usd", "px", "pct",
];

/// Canonical K2 dimension names for Base Dimensions matching Appendix K7 / canon_a.py.
pub const K2_DIM_NAMES: [&str; FULL_DIM_COUNT] = [
    "length",
    "mass",
    "time",
    "current",
    "temperature",
    "amount",
    "luminous",
    "bytes",
    "angle",
    "currency",
    "px",
    "pct",
];

/// Exact reduced fraction `num / den` (`den > 0`) for dimensional exponents (`ℚ¹²`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rational {
    pub num: i32,
    pub den: i32,
}

impl Rational {
    pub const ZERO: Rational = Rational { num: 0, den: 1 };
    pub const ONE: Rational = Rational { num: 1, den: 1 };
    pub const HALF: Rational = Rational { num: 1, den: 2 };

    pub fn new(mut num: i32, mut den: i32) -> Self {
        assert!(den != 0, "rational denominator cannot be zero");
        if num == 0 {
            return Self::ZERO;
        }
        if den < 0 {
            num = -num;
            den = -den;
        }
        let g = gcd(num.unsigned_abs(), den.unsigned_abs()) as i32;
        Self {
            num: num / g,
            den: den / g,
        }
    }

    pub fn from_int(n: i32) -> Self {
        Self { num: n, den: 1 }
    }

    pub fn from_i8(n: i8) -> Self {
        Self {
            num: n as i32,
            den: 1,
        }
    }

    pub fn is_zero(self) -> bool {
        self.num == 0
    }

    pub fn is_integer(self) -> bool {
        self.den == 1
    }

    pub fn as_f64(self) -> f64 {
        self.num as f64 / self.den as f64
    }

    pub fn add(self, rhs: Self) -> Self {
        Self::new(self.num * rhs.den + rhs.num * self.den, self.den * rhs.den)
    }

    pub fn sub(self, rhs: Self) -> Self {
        Self::new(self.num * rhs.den - rhs.num * self.den, self.den * rhs.den)
    }

    pub fn mul(self, rhs: Self) -> Self {
        Self::new(self.num * rhs.num, self.den * rhs.den)
    }

    pub fn div(self, rhs: Self) -> Option<Self> {
        if rhs.num == 0 {
            None
        } else {
            Some(Self::new(self.num * rhs.den, self.den * rhs.num))
        }
    }

    pub fn neg(self) -> Self {
        Self {
            num: -self.num,
            den: self.den,
        }
    }

    /// Best-effort exact rational approximation for small-denominator floats (`1..=12`).
    pub fn from_f64(x: f64) -> Option<Self> {
        if !x.is_finite() {
            return None;
        }
        for den in 1..=12i32 {
            let scaled = x * f64::from(den);
            let rounded = scaled.round();
            if (scaled - rounded).abs() < 1e-9
                && rounded >= f64::from(i32::MIN)
                && rounded <= f64::from(i32::MAX)
            {
                return Some(Self::new(rounded as i32, den));
            }
        }
        None
    }
}

impl fmt::Display for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a.max(1)
}

/// Classification of units for safety & isolation rules (e.g., §12.5 layout unit isolation).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UnitClass {
    Scalar,
    Physical,
    Angle,
    Information,
    Currency,
    Layout,
}

/// Dimensional unit vector in `ℚ¹²`, together with conversion factor to SI base and display unit.
#[derive(Debug, Clone, PartialEq)]
pub struct Unit {
    pub dims: [Rational; FULL_DIM_COUNT],
    pub scale: f64,
    pub display: Option<String>,
    pub currency: Option<String>,
    pub layout_unit: Option<String>,
}

impl Unit {
    pub fn dimensionless() -> Self {
        Self {
            dims: [Rational::ZERO; FULL_DIM_COUNT],
            scale: 1.0,
            display: None,
            currency: None,
            layout_unit: None,
        }
    }

    pub fn is_dimensionless(&self) -> bool {
        self.dims.iter().all(|d| d.is_zero())
            && self.currency.is_none()
            && self.layout_unit.is_none()
    }

    /// Canonical base unit for `dims`: `scale == 1`, no presentation `display`,
    /// `currency` carried through. The quantity value must already be expressed
    /// in canonical scale (i.e. multiplied by any source `scale`).
    pub fn canonical_base(dims: [Rational; FULL_DIM_COUNT], currency: Option<String>) -> Self {
        Self {
            dims,
            scale: 1.0,
            display: None,
            currency,
            layout_unit: None,
        }
    }

    pub fn base(idx: usize, scale: f64, display: impl Into<String>) -> Self {
        let mut dims = [Rational::ZERO; FULL_DIM_COUNT];
        dims[idx] = Rational::ONE;
        Self {
            dims,
            scale,
            display: Some(display.into()),
            currency: None,
            layout_unit: None,
        }
    }

    pub fn class(&self) -> UnitClass {
        if self.currency.is_some() || !self.dims[9].is_zero() {
            UnitClass::Currency
        } else if self.layout_unit.is_some() || !self.dims[10].is_zero() || !self.dims[11].is_zero()
        {
            UnitClass::Layout
        } else if !self.dims[8].is_zero() && self.dims[..8].iter().all(|d| d.is_zero()) {
            UnitClass::Angle
        } else if !self.dims[7].is_zero() && self.dims[..7].iter().all(|d| d.is_zero()) {
            UnitClass::Information
        } else if self.dims.iter().all(|d| d.is_zero()) {
            UnitClass::Scalar
        } else {
            UnitClass::Physical
        }
    }

    pub fn is_layout_only(&self) -> bool {
        self.layout_unit.is_some() || !self.dims[10].is_zero() || !self.dims[11].is_zero()
    }

    pub fn is_angle(&self) -> bool {
        self.dims[..8].iter().all(|d| d.is_zero())
            && self.dims[9].is_zero()
            && self.dims[10].is_zero()
            && self.dims[11].is_zero()
            && !self.dims[8].is_zero()
    }

    pub fn is_time(&self) -> bool {
        self.dims[0].is_zero()
            && self.dims[1].is_zero()
            && !self.dims[2].is_zero()
            && self.dims[3..].iter().all(|d| d.is_zero())
    }

    /// Dimensional equality (compatible under linear conversion).
    /// Layout viewport units (`vw`, `vh`, `fr`, `%`) must match identically unless convertible (`px`/`in`/`cm`).
    /// Currencies must share the exact same currency code (`USD != EUR`).
    pub fn same_dimension(&self, other: &Unit) -> bool {
        if self.dims != other.dims {
            return false;
        }
        match (&self.currency, &other.currency) {
            (Some(a), Some(b)) if a != b => return false,
            (Some(_), None) | (None, Some(_)) => {
                // Nominal `usd` dim 9 without currency tag equals explicit `USD` only if compatible
                // Allow `usd` generic currency to match if one side omitted code? Wait: require explicit match if both specify
                if self.currency.as_deref() != other.currency.as_deref()
                    && self.currency.is_some()
                    && other.currency.is_some()
                {
                    return false;
                }
            }
            _ => {}
        }
        match (&self.layout_unit, &other.layout_unit) {
            (Some(a), Some(b)) => a == b,
            (Some(_), None) | (None, Some(_)) => false,
            (None, None) => true,
        }
    }

    pub fn compatible_with(&self, other: &Unit) -> bool {
        self.same_dimension(other)
    }

    pub fn mul(&self, rhs: &Unit) -> BsResult<Unit> {
        // Guard against silently mixing distinct layout relative units or currencies
        let currency = match (&self.currency, &rhs.currency) {
            (Some(a), Some(b)) if a != b => {
                return Err(BsError::new(
                    "U-201",
                    format!("cannot multiply incompatible currencies {} and {}", a, b),
                ))
            }
            (Some(a), _) | (_, Some(a)) => Some(a.clone()),
            (None, None) => None,
        };
        let mut dims = [Rational::ZERO; FULL_DIM_COUNT];
        for i in 0..FULL_DIM_COUNT {
            dims[i] = self.dims[i].add(rhs.dims[i]);
        }
        let layout_unit = match (&self.layout_unit, &rhs.layout_unit) {
            (Some(a), Some(b)) if a == b => Some(a.clone()),
            (Some(a), None) | (None, Some(a)) => Some(a.clone()),
            (Some(a), Some(b)) => Some(format!("{}*{}", a, b)),
            (None, None) => None,
        };
        Ok(Unit {
            dims,
            scale: self.scale * rhs.scale,
            display: combine_display(&self.display, &rhs.display, false),
            currency,
            layout_unit,
        })
    }

    pub fn div(&self, rhs: &Unit) -> BsResult<Unit> {
        let mut dims = [Rational::ZERO; FULL_DIM_COUNT];
        for i in 0..FULL_DIM_COUNT {
            dims[i] = self.dims[i].sub(rhs.dims[i]);
        }
        let currency = match (&self.currency, &rhs.currency) {
            (Some(a), Some(b)) if a == b => None, // currency / currency cancels!
            (Some(a), Some(b)) => {
                return Err(BsError::new(
                    "U-201",
                    format!("cannot divide currency {} by {}", a, b),
                ))
            }
            (Some(a), None) => Some(a.clone()),
            (None, Some(b)) => Some(format!("{b}^-1")),
            (None, None) => None,
        };
        let layout_unit = match (&self.layout_unit, &rhs.layout_unit) {
            (Some(a), Some(b)) if a == b => None,
            (Some(a), _) => Some(a.clone()),
            (None, Some(b)) => Some(format!("{b}^-1")),
            (None, None) => None,
        };
        let mut u = Unit {
            dims,
            scale: self.scale / rhs.scale,
            display: combine_display(&self.display, &rhs.display, true),
            currency,
            layout_unit,
        };
        if u.dims.iter().all(|d| d.is_zero()) && u.currency.is_none() && u.layout_unit.is_none() {
            u.display = None;
        }
        Ok(u)
    }

    pub fn pow_rational(&self, exp: Rational) -> Unit {
        let mut dims = [Rational::ZERO; FULL_DIM_COUNT];
        for i in 0..FULL_DIM_COUNT {
            dims[i] = self.dims[i].mul(exp);
        }
        let scale = self.scale.powf(exp.as_f64());
        let display = self.display.as_ref().map(|d| {
            if exp == Rational::ONE {
                d.clone()
            } else if exp.is_integer() {
                format!("{d}^{}", exp.num)
            } else {
                format!("{d}^({exp})")
            }
        });
        Unit {
            dims,
            scale,
            display,
            currency: self.currency.clone(),
            layout_unit: self.layout_unit.clone(),
        }
    }

    pub fn pow_int(&self, exp: i32) -> Unit {
        self.pow_rational(Rational::from_int(exp))
    }

    pub fn sqrt(&self) -> Unit {
        self.pow_rational(Rational::HALF)
    }

    pub fn convert_factor_to(&self, target: &Unit) -> Option<f64> {
        if !self.same_dimension(target) {
            return None;
        }
        Some(self.scale / target.scale)
    }

    /// Canonical K2 dimension expression (`length`, `length/time`, `mass+length/time+time`, `1`).
    pub fn k2_dims_string(&self) -> String {
        let mut num_parts = Vec::new();
        let mut den_parts = Vec::new();
        for (i, d) in self.dims.iter().enumerate() {
            if d.is_zero() {
                continue;
            }
            let base = K2_DIM_NAMES[i];
            if d.num > 0 {
                if d.den == 1 {
                    for _ in 0..d.num {
                        num_parts.push(base.to_string());
                    }
                } else {
                    num_parts.push(format!("{base}^{d}"));
                }
            } else {
                let pos = d.neg();
                if pos.den == 1 {
                    for _ in 0..pos.num {
                        den_parts.push(base.to_string());
                    }
                } else {
                    den_parts.push(format!("{base}^{pos}"));
                }
            }
        }
        if num_parts.is_empty() && den_parts.is_empty() {
            return "1".to_string();
        }
        let num = if num_parts.is_empty() {
            "1".to_string()
        } else {
            num_parts.join("+")
        };
        if den_parts.is_empty() {
            num
        } else {
            format!("{num}/{}", den_parts.join("+"))
        }
    }

    pub fn canonical_symbol(&self) -> String {
        if let Some(d) = &self.display {
            return d.clone();
        }
        let mut num = Vec::new();
        let mut den = Vec::new();
        for (i, &r) in self.dims.iter().enumerate() {
            if r.is_zero() {
                continue;
            }
            let sym = DIM_NAMES[i];
            if r.num > 0 {
                if r == Rational::ONE {
                    num.push(sym.to_string());
                } else if r.is_integer() {
                    num.push(format!("{sym}^{}", r.num));
                } else {
                    num.push(format!("{sym}^({r})"));
                }
            } else {
                let p = r.neg();
                if p == Rational::ONE {
                    den.push(sym.to_string());
                } else if p.is_integer() {
                    den.push(format!("{sym}^{}", p.num));
                } else {
                    den.push(format!("{sym}^({p})"));
                }
            }
        }
        if let Some(c) = &self.currency {
            num.push(c.clone());
        }
        if let Some(l) = &self.layout_unit {
            num.push(l.clone());
        }
        if num.is_empty() && den.is_empty() {
            "1".to_string()
        } else if den.is_empty() {
            num.join("*")
        } else if num.is_empty() {
            format!("1/{}", den.join("*"))
        } else {
            format!("{}/{}", num.join("*"), den.join("*"))
        }
    }
}

fn combine_display(lhs: &Option<String>, rhs: &Option<String>, is_div: bool) -> Option<String> {
    match (lhs, rhs, is_div) {
        (Some(l), Some(r), false) => Some(format!("{l}*{r}")),
        (Some(l), Some(r), true) => Some(format!("{l}/{r}")),
        (Some(l), None, _) => Some(l.clone()),
        (None, Some(r), false) => Some(r.clone()),
        (None, Some(r), true) => Some(format!("1/{r}")),
        (None, None, _) => None,
    }
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.canonical_symbol())
    }
}

/// Registry storing built-in SI/layout/currency atoms plus user-declared `unit` aliases.
#[derive(Debug, Clone)]
pub struct UnitRegistry {
    pub custom: BTreeMap<String, Unit>,
}

impl Default for UnitRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl UnitRegistry {
    pub fn new() -> Self {
        Self {
            custom: BTreeMap::new(),
        }
    }

    pub fn register(&mut self, name: String, unit: Unit) {
        self.custom.insert(name, unit);
    }

    pub fn lookup_atom(&self, atom: &str) -> Option<Unit> {
        if let Some(u) = self.custom.get(atom) {
            return Some(u.clone());
        }
        builtin_atom(atom)
    }
}

pub fn builtin_atom(atom: &str) -> Option<Unit> {
    let mut dims = [Rational::ZERO; FULL_DIM_COUNT];
    let mut scale = 1.0;
    let mut currency = None;
    let mut layout_unit = None;

    match atom {
        // Length (idx 0: m)
        "m" => dims[0] = Rational::ONE,
        "cm" => {
            dims[0] = Rational::ONE;
            scale = 0.01;
        }
        "mm" => {
            dims[0] = Rational::ONE;
            scale = 0.001;
        }
        "um" | "µm" => {
            dims[0] = Rational::ONE;
            scale = 1e-6;
        }
        "nm" => {
            dims[0] = Rational::ONE;
            scale = 1e-9;
        }
        "km" => {
            dims[0] = Rational::ONE;
            scale = 1000.0;
        }
        "in" => {
            dims[0] = Rational::ONE;
            scale = 0.0254;
        }
        "ft" => {
            dims[0] = Rational::ONE;
            scale = 0.3048;
        }
        "yd" => {
            dims[0] = Rational::ONE;
            scale = 0.9144;
        }
        "mi" => {
            dims[0] = Rational::ONE;
            scale = 1609.344;
        }
        // Mass (idx 1: kg)
        "kg" => dims[1] = Rational::ONE,
        "g" => {
            dims[1] = Rational::ONE;
            scale = 0.001;
        }
        "mg" => {
            dims[1] = Rational::ONE;
            scale = 1e-6;
        }
        "t" => {
            dims[1] = Rational::ONE;
            scale = 1000.0;
        }
        "lb" => {
            dims[1] = Rational::ONE;
            scale = 0.45359237;
        }
        "oz" => {
            dims[1] = Rational::ONE;
            scale = 0.45359237 / 16.0;
        }
        // Time (idx 2: s)
        "s" => dims[2] = Rational::ONE,
        "ms" => {
            dims[2] = Rational::ONE;
            scale = 0.001;
        }
        "us" | "µs" => {
            dims[2] = Rational::ONE;
            scale = 1e-6;
        }
        "ns" => {
            dims[2] = Rational::ONE;
            scale = 1e-9;
        }
        "min" => {
            dims[2] = Rational::ONE;
            scale = 60.0;
        }
        "h" | "hr" => {
            dims[2] = Rational::ONE;
            scale = 3600.0;
        }
        "d" | "day" => {
            dims[2] = Rational::ONE;
            scale = 86400.0;
        }
        "wk" => {
            dims[2] = Rational::ONE;
            scale = 604800.0;
        }
        // Electric current (idx 3: A)
        "A" => dims[3] = Rational::ONE,
        "mA" => {
            dims[3] = Rational::ONE;
            scale = 0.001;
        }
        // Temperature (idx 4: K)
        "K" => dims[4] = Rational::ONE,
        // Substance (idx 5: mol)
        "mol" => dims[5] = Rational::ONE,
        // Luminous intensity (idx 6: cd)
        "cd" => dims[6] = Rational::ONE,
        // Derived SI mechanics / EM
        "hz" | "Hz" => dims[2] = Rational::from_int(-1),
        "khz" | "kHz" => {
            dims[2] = Rational::from_int(-1);
            scale = 1000.0;
        }
        "mhz" | "MHz" => {
            dims[2] = Rational::from_int(-1);
            scale = 1_000_000.0;
        }
        "ghz" | "GHz" => {
            dims[2] = Rational::from_int(-1);
            scale = 1_000_000_000.0;
        }
        "N" => {
            dims[1] = Rational::ONE;
            dims[0] = Rational::ONE;
            dims[2] = Rational::from_int(-2);
        }
        "kN" => {
            dims[1] = Rational::ONE;
            dims[0] = Rational::ONE;
            dims[2] = Rational::from_int(-2);
            scale = 1000.0;
        }
        "J" => {
            dims[1] = Rational::ONE;
            dims[0] = Rational::from_int(2);
            dims[2] = Rational::from_int(-2);
        }
        "kJ" => {
            dims[1] = Rational::ONE;
            dims[0] = Rational::from_int(2);
            dims[2] = Rational::from_int(-2);
            scale = 1000.0;
        }
        "W" => {
            dims[1] = Rational::ONE;
            dims[0] = Rational::from_int(2);
            dims[2] = Rational::from_int(-3);
        }
        "Pa" => {
            dims[1] = Rational::ONE;
            dims[0] = Rational::from_int(-1);
            dims[2] = Rational::from_int(-2);
        }
        "kPa" => {
            dims[1] = Rational::ONE;
            dims[0] = Rational::from_int(-1);
            dims[2] = Rational::from_int(-2);
            scale = 1000.0;
        }
        "kW" => {
            dims[1] = Rational::ONE;
            dims[0] = Rational::from_int(2);
            dims[2] = Rational::from_int(-3);
            scale = 1000.0;
        }
        "V" => {
            dims[1] = Rational::ONE;
            dims[0] = Rational::from_int(2);
            dims[2] = Rational::from_int(-3);
            dims[3] = Rational::from_int(-1);
        }
        "ohm" | "Ω" => {
            dims[1] = Rational::ONE;
            dims[0] = Rational::from_int(2);
            dims[2] = Rational::from_int(-3);
            dims[3] = Rational::from_int(-2);
        }
        "C" => {
            dims[3] = Rational::ONE;
            dims[2] = Rational::ONE;
        }
        // Information (idx 7: byte)
        "byte" | "B" | "b" => dims[7] = Rational::ONE,
        "bit" => {
            dims[7] = Rational::ONE;
            scale = 0.125;
        }
        "kb" | "KB" => {
            dims[7] = Rational::ONE;
            scale = 1000.0;
        }
        "kib" | "KiB" => {
            dims[7] = Rational::ONE;
            scale = 1024.0;
        }
        "mb" | "MB" => {
            dims[7] = Rational::ONE;
            scale = 1_000_000.0;
        }
        "mib" | "MiB" => {
            dims[7] = Rational::ONE;
            scale = 1_048_576.0;
        }
        "gb" | "GB" => {
            dims[7] = Rational::ONE;
            scale = 1_000_000_000.0;
        }
        "gib" | "GiB" => {
            dims[7] = Rational::ONE;
            scale = 1_073_741_824.0;
        }
        "tb" | "TB" => {
            dims[7] = Rational::ONE;
            scale = 1_000_000_000_000.0;
        }
        "tib" | "TiB" => {
            dims[7] = Rational::ONE;
            scale = 1_099_511_627_776.0;
        }
        // Angle (idx 8: rad)
        "rad" => dims[8] = Rational::ONE,
        "deg" => {
            dims[8] = Rational::ONE;
            scale = std::f64::consts::PI / 180.0;
        }
        "turn" => {
            dims[8] = Rational::ONE;
            scale = std::f64::consts::TAU;
        }
        "grad" => {
            dims[8] = Rational::ONE;
            scale = std::f64::consts::PI / 200.0;
        }
        // Currency (idx 9: usd)
        "usd" | "USD" => {
            dims[9] = Rational::ONE;
            currency = Some("USD".to_string());
        }
        "eur" | "EUR" => {
            dims[9] = Rational::ONE;
            currency = Some("EUR".to_string());
        }
        "gbp" | "GBP" => {
            dims[9] = Rational::ONE;
            currency = Some("GBP".to_string());
        }
        "jpy" | "JPY" => {
            dims[9] = Rational::ONE;
            currency = Some("JPY".to_string());
        }
        // Layout units (idx 10: px, idx 11: pct) — strictly isolated to style/view!
        "px" => {
            dims[10] = Rational::ONE;
            layout_unit = Some("px".to_string());
        }
        "rem" => {
            dims[10] = Rational::ONE;
            scale = 16.0;
            layout_unit = Some("rem".to_string());
        }
        "em" => {
            dims[10] = Rational::ONE;
            scale = 16.0;
            layout_unit = Some("em".to_string());
        }
        "vw" | "vh" | "vmin" | "vmax" | "fr" => {
            dims[10] = Rational::ONE;
            layout_unit = Some(atom.to_string());
        }
        "pct" | "%" => {
            dims[11] = Rational::ONE;
            layout_unit = Some("%".to_string());
        }
        "s⁻¹" => {
            dims[2] = Rational::from_int(-1);
        }
        "m⁻¹" => {
            dims[0] = Rational::from_int(-1);
        }
        _ => return None,
    }

    Some(Unit {
        dims,
        scale,
        display: Some(atom.to_string()),
        currency,
        layout_unit,
    })
}

/// True when `atom` is a built-in BetterScript unit symbol (used by lexers).
pub fn is_known_unit_atom(atom: &str) -> bool {
    builtin_atom(atom).is_some()
}

/// Parse compound unit expressions such as `m/s`, `m/s^2`, `m*kg/s^2`, `m·s⁻¹`, `m^(1/2)`.
pub fn parse_unit(spec: &str) -> BsResult<Unit> {
    parse_unit_with_registry(spec, &UnitRegistry::new(), Span::unknown())
}

pub fn parse_unit_with_registry(spec: &str, registry: &UnitRegistry, span: Span) -> BsResult<Unit> {
    let trimmed = spec.trim();
    if trimmed.is_empty() || trimmed == "1" {
        return Ok(Unit::dimensionless());
    }

    // Handle explicit denominator separated by top-level `/` not inside `(...)`
    let (num_str, den_str) = split_top_level_slash(trimmed)?;
    let num = parse_unit_product(num_str, registry, span)?;
    if let Some(den) = den_str {
        let den_unit = parse_unit_product(den, registry, span)?;
        num.div(&den_unit)
            .map(|mut u| {
                u.display = Some(trimmed.to_string());
                u
            })
            .map_err(|e| e.with_span(span))
    } else {
        Ok(Unit {
            display: Some(trimmed.to_string()),
            ..num
        })
    }
}

fn split_top_level_slash(s: &str) -> BsResult<(&str, Option<&str>)> {
    let mut depth = 0i32;
    let mut slash_pos = None;
    for (i, ch) in s.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth -= 1,
            '/' if depth == 0 => {
                if slash_pos.is_some() {
                    return Err(BsError::new(
                        "U-202",
                        format!("ambiguous multiple '/' in unit expression '{s}'; use parentheses or '*'"),
                    ));
                }
                slash_pos = Some(i);
            }
            _ => {}
        }
    }
    match slash_pos {
        Some(idx) => Ok((&s[..idx], Some(&s[idx + 1..]))),
        None => Ok((s, None)),
    }
}

fn parse_unit_product(expr: &str, registry: &UnitRegistry, span: Span) -> BsResult<Unit> {
    let expr = expr.trim();
    if expr.is_empty() || expr == "1" {
        return Ok(Unit::dimensionless());
    }
    let parts = split_product_terms(expr);
    let mut acc = Unit::dimensionless();
    for part in parts {
        let u = parse_unit_power(part, registry, span)?;
        acc = acc.mul(&u).map_err(|e| e.with_span(span))?;
    }
    Ok(acc)
}

fn split_product_terms(expr: &str) -> Vec<&str> {
    let mut terms = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    let iter = expr.char_indices();
    for (i, ch) in iter {
        match ch {
            '(' => depth += 1,
            ')' => depth -= 1,
            '*' | '·' if depth == 0 => {
                let slice = expr[start..i].trim();
                if !slice.is_empty() {
                    terms.push(slice);
                }
                start = i + ch.len_utf8();
            }
            _ => {}
        }
    }
    let tail = expr[start..].trim();
    if !tail.is_empty() {
        terms.push(tail);
    }
    terms
}

fn parse_unit_power(term: &str, registry: &UnitRegistry, span: Span) -> BsResult<Unit> {
    let term = term.trim();
    // Normalize unicode superscript exponents like `s⁻¹`, `m²`
    let normalized;
    let term =
        if term.contains('⁻') || term.contains('¹') || term.contains('²') || term.contains('³')
        {
            normalized = normalize_superscripts(term);
            normalized.as_str()
        } else {
            term
        };

    if let Some(caret_idx) = term.find('^') {
        let base_str = term[..caret_idx].trim();
        let exp_str = term[caret_idx + 1..].trim();
        let base = registry.lookup_atom(base_str).ok_or_else(|| {
            BsError::new("U-201", format!("unknown unit atom '{}'", base_str)).with_span(span)
        })?;
        let exp = parse_rational_exp(exp_str, span)?;
        Ok(base.pow_rational(exp))
    } else {
        registry.lookup_atom(term).ok_or_else(|| {
            BsError::new("U-201", format!("unknown unit atom '{}'", term)).with_span(span)
        })
    }
}

fn normalize_superscripts(s: &str) -> String {
    let mut base = String::new();
    let mut exp = String::new();
    let mut in_sup = false;
    for ch in s.chars() {
        let mapped = match ch {
            '⁻' => Some('-'),
            '⁰' => Some('0'),
            '¹' => Some('1'),
            '²' => Some('2'),
            '³' => Some('3'),
            '⁴' => Some('4'),
            '⁵' => Some('5'),
            '⁶' => Some('6'),
            '⁷' => Some('7'),
            '⁸' => Some('8'),
            '⁹' => Some('9'),
            _ => None,
        };
        if let Some(c) = mapped {
            in_sup = true;
            exp.push(c);
        } else if in_sup {
            // Unexpected non-superscript char
            base.push(ch);
        } else {
            base.push(ch);
        }
    }
    if exp.is_empty() {
        base
    } else {
        format!("{base}^{exp}")
    }
}

fn parse_rational_exp(s: &str, span: Span) -> BsResult<Rational> {
    let s = s.trim();
    let inner = if s.starts_with('(') && s.ends_with(')') && s.len() >= 2 {
        &s[1..s.len() - 1]
    } else {
        s
    };
    if let Some((a, b)) = inner.split_once('/') {
        let num: i32 = a.trim().parse().map_err(|_| {
            BsError::new("U-202", format!("invalid unit exponent numerator '{}'", a))
                .with_span(span)
        })?;
        let den: i32 = b.trim().parse().map_err(|_| {
            BsError::new(
                "U-202",
                format!("invalid unit exponent denominator '{}'", b),
            )
            .with_span(span)
        })?;
        if den == 0 {
            return Err(
                BsError::new("U-202", "unit exponent denominator cannot be 0").with_span(span),
            );
        }
        Ok(Rational::new(num, den))
    } else {
        let num: i32 = inner.parse().map_err(|_| {
            BsError::new("U-202", format!("invalid unit exponent '{}'", inner)).with_span(span)
        })?;
        Ok(Rational::from_int(num))
    }
}

/// Exact fixed-point base-10 decimal (`mantissa * 10^-scale`) avoiding IEEE-754 drift.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decimal {
    pub mantissa: i128,
    pub scale: u32,
}

impl Decimal {
    pub const ZERO: Decimal = Decimal {
        mantissa: 0,
        scale: 0,
    };

    pub fn from_i64(n: i64) -> Self {
        Self {
            mantissa: n as i128,
            scale: 0,
        }
    }

    pub fn parse(s: &str) -> BsResult<Self> {
        let s = s.trim().trim_end_matches(['d', 'D']);
        if s.is_empty() {
            return Err(BsError::new("T-214", "empty decimal literal"));
        }
        let (neg, body) = if let Some(rest) = s.strip_prefix('-') {
            (true, rest)
        } else if let Some(rest) = s.strip_prefix('+') {
            (false, rest)
        } else {
            (false, s)
        };
        let (int_part, frac_part) = match body.split_once('.') {
            Some((a, b)) => (a, b),
            None => (body, ""),
        };
        let scale = frac_part.len() as u32;
        let combined = format!("{int_part}{frac_part}");
        let mut mantissa: i128 = combined
            .parse()
            .map_err(|_| BsError::new("T-214", format!("invalid decimal literal '{}'", s)))?;
        if neg {
            mantissa = -mantissa;
        }
        Ok(Self { mantissa, scale }.normalize())
    }

    pub fn normalize(mut self) -> Self {
        while self.scale > 0 && self.mantissa % 10 == 0 {
            self.mantissa /= 10;
            self.scale -= 1;
        }
        if self.mantissa == 0 {
            self.scale = 0;
        }
        self
    }

    fn align(self, rhs: Self) -> (i128, i128, u32) {
        let s = self.scale.max(rhs.scale);
        let a = self.mantissa * 10i128.pow(s - self.scale);
        let b = rhs.mantissa * 10i128.pow(s - rhs.scale);
        (a, b, s)
    }

    #[allow(clippy::should_implement_trait)]
    pub fn add(self, rhs: Self) -> BsResult<Self> {
        let (a, b, scale) = self.align(rhs);
        let m = a
            .checked_add(b)
            .ok_or_else(|| BsError::new("R-401", "decimal addition overflow"))?;
        Ok(Self { mantissa: m, scale }.normalize())
    }

    #[allow(clippy::should_implement_trait)]
    pub fn sub(self, rhs: Self) -> BsResult<Self> {
        let (a, b, scale) = self.align(rhs);
        let m = a
            .checked_sub(b)
            .ok_or_else(|| BsError::new("R-401", "decimal subtraction overflow"))?;
        Ok(Self { mantissa: m, scale }.normalize())
    }

    #[allow(clippy::should_implement_trait)]
    pub fn mul(self, rhs: Self) -> BsResult<Self> {
        let m = self
            .mantissa
            .checked_mul(rhs.mantissa)
            .ok_or_else(|| BsError::new("R-401", "decimal multiplication overflow"))?;
        Ok(Self {
            mantissa: m,
            scale: self.scale + rhs.scale,
        }
        .normalize())
    }

    pub fn div(self, rhs: Self, precision: u32) -> BsResult<Self> {
        if rhs.mantissa == 0 {
            return Err(BsError::new("R-401", "decimal division by zero"));
        }
        let target_scale = precision.max(self.scale);
        let factor = 10i128
            .checked_pow(target_scale + rhs.scale - self.scale)
            .ok_or_else(|| BsError::new("R-401", "decimal precision overflow"))?;
        let num = self
            .mantissa
            .checked_mul(factor)
            .ok_or_else(|| BsError::new("R-401", "decimal division overflow"))?;
        Ok(Self {
            mantissa: num / rhs.mantissa,
            scale: target_scale,
        }
        .normalize())
    }

    pub fn as_f64(self) -> f64 {
        self.mantissa as f64 / 10f64.powi(self.scale as i32)
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let (a, b, _) = self.align(*other);
        a.cmp(&b)
    }
}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.scale == 0 {
            return write!(f, "{}", self.mantissa);
        }
        let neg = self.mantissa < 0;
        let abs = self.mantissa.unsigned_abs();
        let div = 10u128.pow(self.scale);
        let whole = abs / div;
        let frac = abs % div;
        if neg {
            write!(f, "-{whole}.{frac:0width$}", width = self.scale as usize)
        } else {
            write!(f, "{whole}.{frac:0width$}", width = self.scale as usize)
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn rational_sub_uses_rhs_denominator() {
        // m^(1/2) / m^(1/3) = m^(1/2 - 1/3) = m^(1/6)
        let half = Rational::new(1, 2);
        let third = Rational::new(1, 3);
        assert_eq!(half.sub(third), Rational::new(1, 6));
        let sixth = Rational::new(1, 6);
        assert_eq!(half.sub(sixth), Rational::new(1, 3));
    }

    use super::*;

    #[test]
    fn rational_unit_powers_and_conversions() {
        let m = parse_unit("m").unwrap();
        let s = parse_unit("s").unwrap();
        let speed = m.div(&s).unwrap();
        let km = parse_unit("km").unwrap();
        let h = parse_unit("h").unwrap();
        let kmh = km.div(&h).unwrap();
        assert!(speed.same_dimension(&kmh));
        let factor = kmh.convert_factor_to(&speed).unwrap();
        assert!((factor - (1000.0 / 3600.0)).abs() < 1e-12);

        let root_m = m.sqrt();
        assert_eq!(root_m.dims[0], Rational::HALF);
        assert_eq!(root_m.mul(&root_m).unwrap().dims[0], Rational::ONE);
    }

    #[test]
    fn currency_isolation_and_decimal_exactness() {
        let usd = parse_unit("USD").unwrap();
        let eur = parse_unit("EUR").unwrap();
        assert!(!usd.same_dimension(&eur));
        let ratio = usd.div(&usd).unwrap();
        assert!(ratio.is_dimensionless());

        let a = Decimal::parse("0.1").unwrap();
        let b = Decimal::parse("0.2").unwrap();
        let c = Decimal::parse("0.3").unwrap();
        assert_eq!(a.add(b).unwrap(), c);
    }

    #[test]
    fn layout_units_are_classified_and_isolated() {
        let px = parse_unit("px").unwrap();
        let vw = parse_unit("vw").unwrap();
        assert!(px.is_layout_only());
        assert!(vw.is_layout_only());
        assert!(!px.same_dimension(&vw));
        assert_eq!(px.class(), UnitClass::Layout);
    }

    #[test]
    fn k2_dimension_names_match_canon() {
        assert_eq!(parse_unit("m/s").unwrap().k2_dims_string(), "length/time");
        assert_eq!(parse_unit("km/h").unwrap().k2_dims_string(), "length/time");
        assert_eq!(parse_unit("kg").unwrap().k2_dims_string(), "mass");
        assert_eq!(parse_unit("m·s⁻¹").unwrap().k2_dims_string(), "length/time");
    }
}
