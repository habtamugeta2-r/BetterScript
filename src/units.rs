use crate::diagnostic::{BsError, BsResult};
use std::collections::HashMap;
use std::f64::consts::PI;
use std::fmt;

/// 10 base dimensions per Appendix E.1:
/// [m (L), kg (M), s (T), A (I), K (Θ), mol (N), cd (J), byte (B), rad (A), cur (C)]
pub const DIM_COUNT: usize = 10;
pub const DIM_NAMES: [&str; DIM_COUNT] =
    ["m", "kg", "s", "A", "K", "mol", "cd", "byte", "rad", "usd"];

/// Screen/layout context units use dedicated pseudo-dimensions at indices 10..13
/// We store a 12-element dimension vector:
/// [0:L(m), 1:M(kg), 2:T(s), 3:I(A), 4:Θ(K), 5:N(mol), 6:J(cd), 7:B(byte), 8:A(rad), 9:C(cur), 10:px, 11:pct]
pub const FULL_DIM_COUNT: usize = 12;
pub const FULL_DIM_NAMES: [&str; FULL_DIM_COUNT] = [
    "m", "kg", "s", "A", "K", "mol", "cd", "byte", "rad", "usd", "px", "pct",
];

#[derive(Debug, Clone, PartialEq)]
pub struct Unit {
    pub dims: [i8; FULL_DIM_COUNT],
    pub scale: f64,
    pub label: String,
    pub currency_tag: Option<String>,
}

impl Unit {
    pub fn dimensionless() -> Self {
        Self {
            dims: [0; FULL_DIM_COUNT],
            scale: 1.0,
            label: String::new(),
            currency_tag: None,
        }
    }

    pub fn is_dimensionless(&self) -> bool {
        self.dims == [0; FULL_DIM_COUNT]
    }

    pub fn is_angle(&self) -> bool {
        let mut expected = [0i8; FULL_DIM_COUNT];
        expected[8] = 1;
        self.dims == expected
    }

    pub fn is_time(&self) -> bool {
        let mut expected = [0i8; FULL_DIM_COUNT];
        expected[2] = 1;
        self.dims == expected
    }

    pub fn canonical_label(dims: &[i8; FULL_DIM_COUNT], currency_tag: Option<&str>) -> String {
        let mut num = Vec::new();
        let mut den = Vec::new();
        for (i, &exp) in dims.iter().enumerate() {
            let name = if i == 9 {
                currency_tag.unwrap_or("usd")
            } else {
                FULL_DIM_NAMES[i]
            };
            if exp > 0 {
                if exp == 1 {
                    num.push(name.to_string());
                } else {
                    num.push(format!("{}^{}", name, exp));
                }
            } else if exp < 0 {
                let p = -exp;
                if p == 1 {
                    den.push(name.to_string());
                } else {
                    den.push(format!("{}^{}", name, p));
                }
            }
        }
        if num.is_empty() && den.is_empty() {
            return String::new();
        }
        let num_str = if num.is_empty() {
            "1".to_string()
        } else {
            num.join("*")
        };
        if den.is_empty() {
            num_str
        } else {
            format!("{}/{}", num_str, den.join("*"))
        }
    }

    pub fn mul(&self, other: &Unit) -> BsResult<Unit> {
        if self.currency_tag.is_some()
            && other.currency_tag.is_some()
            && self.currency_tag != other.currency_tag
        {
            return Err(BsError::new(
                "T-214",
                "currency mismatch: explicit exchange rate required (Appendix E.3)",
            ));
        }
        let mut dims = [0i8; FULL_DIM_COUNT];
        for i in 0..FULL_DIM_COUNT {
            dims[i] = self.dims[i] + other.dims[i];
        }
        let currency_tag = self
            .currency_tag
            .clone()
            .or_else(|| other.currency_tag.clone());
        Ok(Unit {
            label: Self::canonical_label(&dims, currency_tag.as_deref()),
            dims,
            scale: 1.0,
            currency_tag,
        })
    }

    pub fn div(&self, other: &Unit) -> BsResult<Unit> {
        if self.currency_tag.is_some()
            && other.currency_tag.is_some()
            && self.currency_tag != other.currency_tag
        {
            return Err(BsError::new(
                "T-214",
                "currency mismatch: explicit exchange rate required (Appendix E.3)",
            ));
        }
        let mut dims = [0i8; FULL_DIM_COUNT];
        for i in 0..FULL_DIM_COUNT {
            dims[i] = self.dims[i] - other.dims[i];
        }
        let currency_tag = if dims[9] == 0 {
            None
        } else {
            self.currency_tag
                .clone()
                .or_else(|| other.currency_tag.clone())
        };
        Ok(Unit {
            label: Self::canonical_label(&dims, currency_tag.as_deref()),
            dims,
            scale: 1.0,
            currency_tag,
        })
    }

    pub fn pow(&self, exp: i8) -> Unit {
        let mut dims = [0i8; FULL_DIM_COUNT];
        for i in 0..FULL_DIM_COUNT {
            dims[i] = self.dims[i].saturating_mul(exp);
        }
        let currency_tag = if dims[9] == 0 {
            None
        } else {
            self.currency_tag.clone()
        };
        Unit {
            label: Self::canonical_label(&dims, currency_tag.as_deref()),
            dims,
            scale: 1.0,
            currency_tag,
        }
    }

    pub fn compatible_with(&self, other: &Unit) -> bool {
        self.dims == other.dims && self.currency_tag == other.currency_tag
    }
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.label.is_empty() {
            write!(
                f,
                "{}",
                Self::canonical_label(&self.dims, self.currency_tag.as_deref())
            )
        } else {
            write!(f, "{}", self.label)
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct UnitRegistry {
    pub custom: HashMap<String, Unit>,
}

impl UnitRegistry {
    pub fn register(&mut self, name: String, unit: Unit) -> BsResult<()> {
        if builtin_atom_spec(&name).is_some() || self.custom.contains_key(&name) {
            return Err(BsError::new(
                "T-214",
                format!(
                    "unit name '{}' collides with an existing unit definition",
                    name
                ),
            ));
        }
        self.custom.insert(name, unit);
        Ok(())
    }

    pub fn parse(&self, expr: &str) -> BsResult<Unit> {
        parse_unit_with_registry(expr, Some(self))
    }
}

fn builtin_atom_spec(atom: &str) -> Option<([i8; FULL_DIM_COUNT], f64, Option<&'static str>)> {
    // Indices: [0:m, 1:kg, 2:s, 3:A, 4:K, 5:mol, 6:cd, 7:byte, 8:rad, 9:cur, 10:px, 11:pct]
    let spec = match atom {
        // Length (0)
        "m" => ([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1.0, None),
        "cm" => ([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 0.01, None),
        "mm" => ([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 0.001, None),
        "um" => ([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1e-6, None),
        "nm" => ([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1e-9, None),
        "km" => ([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1000.0, None),
        "in" => ([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 127.0 / 5000.0, None),
        "ft" => ([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 381.0 / 1250.0, None),
        "yd" => ([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1143.0 / 1250.0, None),
        "mi" => ([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 201168.0 / 125.0, None),

        // Mass (1)
        "kg" => ([0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1.0, None),
        "g" => ([0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 0.001, None),
        "mg" => ([0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1e-6, None),
        "t" => ([0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1000.0, None),
        "lb" => ([0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 45359237.0 / 1e8, None),
        "oz" => (
            [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            45359237.0 / 1.6e9,
            None,
        ),

        // Time (2)
        "s" => ([0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1.0, None),
        "ms" => ([0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0], 0.001, None),
        "us" | "µs" => ([0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1e-6, None),
        "ns" => ([0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1e-9, None),
        "min" => ([0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0], 60.0, None),
        "h" => ([0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0], 3600.0, None),
        "d" => ([0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0], 86400.0, None),

        // Current (3), Temp (4), Amount (5), Luminosity (6)
        "A" => ([0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0], 1.0, None),
        "K" => ([0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0], 1.0, None),
        "mol" => ([0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0], 1.0, None),
        "cd" => ([0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0], 1.0, None),

        // Information (7)
        "byte" | "b" => ([0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], 1.0, None),
        "kb" => ([0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], 1000.0, None),
        "mb" => ([0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], 1_000_000.0, None),
        "gb" => ([0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], 1_000_000_000.0, None),
        "tb" => (
            [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0],
            1_000_000_000_000.0,
            None,
        ),
        "kib" => ([0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], 1024.0, None),
        "mib" => ([0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], 1_048_576.0, None),
        "gib" => ([0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], 1_073_741_824.0, None),
        "tib" => (
            [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0],
            1_099_511_627_776.0,
            None,
        ),

        // Angle (8)
        "rad" => ([0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0], 1.0, None),
        "deg" => ([0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0], PI / 180.0, None),
        "turn" => ([0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0], 2.0 * PI, None),
        "grad" => ([0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0], PI / 200.0, None),

        // Currency (9)
        "usd" => ([0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0], 1.0, Some("usd")),
        "eur" => ([0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0], 1.0, Some("eur")),

        // Screen & Layout (10, 11)
        "px" => ([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0], 1.0, None),
        "rem" => ([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0], 16.0, None),
        "vw" => ([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0], 1.0, None),
        "vh" => ([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0], 1.0, None),
        "fr" => ([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1], 1.0, None),
        "pct" => ([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1], 1.0, None),

        // Derived SI
        "hz" | "Hz" => ([0, 0, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1.0, None),
        "khz" | "kHz" => ([0, 0, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1000.0, None),
        "mhz" | "MHz" => ([0, 0, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1_000_000.0, None),
        "ghz" | "GHz" => ([0, 0, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1_000_000_000.0, None),
        "N" => ([1, 1, -2, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1.0, None),
        "kN" => ([1, 1, -2, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1000.0, None),
        "J" => ([2, 1, -2, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1.0, None),
        "kJ" => ([2, 1, -2, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1000.0, None),
        "W" => ([2, 1, -3, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1.0, None),
        "kW" => ([2, 1, -3, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1000.0, None),
        "Pa" => ([-1, 1, -2, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1.0, None),
        "kPa" => ([-1, 1, -2, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1000.0, None),
        "C" => ([0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0], 1.0, None),
        "V" => ([2, 1, -3, -1, 0, 0, 0, 0, 0, 0, 0, 0], 1.0, None),
        _ => return None,
    };
    Some(spec)
}

pub fn is_known_unit_atom(atom: &str) -> bool {
    builtin_atom_spec(atom).is_some()
}

pub fn parse_unit(expr: &str) -> BsResult<Unit> {
    parse_unit_with_registry(expr, None)
}

pub fn parse_unit_with_registry(expr: &str, reg: Option<&UnitRegistry>) -> BsResult<Unit> {
    if expr.is_empty() {
        return Ok(Unit::dimensionless());
    }
    let bytes = expr.as_bytes();
    let mut i = 0;
    let mut dims = [0i8; FULL_DIM_COUNT];
    let mut scale = 1.0f64;
    let mut sign: i8 = 1;
    let mut currency_tag: Option<String> = None;

    while i < bytes.len() {
        let start = i;
        while i < bytes.len() && (bytes[i] as char).is_ascii_alphanumeric() {
            i += 1;
        }
        let atom = &expr[start..i];
        let (adims, ascale, acur) = if atom == "1" {
            ([0i8; FULL_DIM_COUNT], 1.0, None)
        } else if let Some(spec) = builtin_atom_spec(atom) {
            (spec.0, spec.1, spec.2.map(|s| s.to_string()))
        } else if let Some(u) = reg.and_then(|r| r.custom.get(atom)) {
            (u.dims, u.scale, u.currency_tag.clone())
        } else {
            return Err(BsError::new("T-214", format!("unknown unit '{}'", atom)));
        };

        if let Some(c) = acur {
            if currency_tag.is_some() && currency_tag.as_deref() != Some(c.as_str()) {
                return Err(BsError::new("T-214", "cannot mix currencies in unit"));
            }
            currency_tag = Some(c);
        }

        let mut exp: i8 = 1;
        if i < bytes.len() && bytes[i] == b'^' {
            i += 1;
            let estart = i;
            if i < bytes.len() && bytes[i] == b'-' {
                i += 1;
            }
            while i < bytes.len() && (bytes[i] as char).is_ascii_digit() {
                i += 1;
            }
            exp = expr[estart..i].parse::<i8>().map_err(|_| {
                BsError::new("T-214", format!("invalid unit exponent in '{}'", expr))
            })?;
        }

        let effective_exp = sign * exp;
        for d in 0..FULL_DIM_COUNT {
            dims[d] += adims[d] * effective_exp;
        }
        scale *= ascale.powi(effective_exp as i32);

        if i < bytes.len() {
            match bytes[i] {
                b'*' => {
                    sign = 1;
                    i += 1;
                }
                b'/' => {
                    sign = -1;
                    i += 1;
                }
                other => {
                    return Err(BsError::new(
                        "T-214",
                        format!("unexpected '{}' in unit '{}'", other as char, expr),
                    ))
                }
            }
        }
    }

    Ok(Unit {
        label: Unit::canonical_label(&dims, currency_tag.as_deref()),
        dims,
        scale,
        currency_tag: if dims[9] == 0 { None } else { currency_tag },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_parse_and_inverse_round_trip() {
        let inv = parse_unit("1/m").expect("parse 1/m");
        assert_eq!(inv.dims[0], -1);
        assert_eq!(inv.label, "1/m");

        let accel = parse_unit("m/s^2").expect("parse m/s^2");
        assert_eq!(accel.dims[0], 1);
        assert_eq!(accel.dims[2], -2);
        assert_eq!(accel.label, "m/s^2");

        let cancelled = parse_unit("m/m").expect("parse m/m");
        assert!(cancelled.is_dimensionless());
        assert_eq!(cancelled.label, "");
    }

    #[test]
    fn unit_currency_mismatch_is_rejected() {
        let usd = parse_unit("usd").unwrap();
        let eur = parse_unit("eur").unwrap();
        let err = usd.mul(&eur).unwrap_err();
        assert_eq!(err.code, "T-214");
    }
}
