use super::core::*;
use bs_diagnostics::{BsError, BsResult};
use bs_ir::value::Value;
use bs_units::Rational;
use std::collections::HashMap;
use std::rc::Rc;

pub(crate) fn build_math_module() -> Value {
    let mut m = HashMap::new();
    m.insert("pi".into(), Value::Float(std::f64::consts::PI));
    m.insert("e".into(), Value::Float(std::f64::consts::E));
    m.insert("tau".into(), Value::Float(std::f64::consts::TAU));
    m.insert("phi".into(), Value::Float(1.618_033_988_749_894_f64));
    m.insert("sqrt2".into(), Value::Float(std::f64::consts::SQRT_2));

    // Unary functions. Angle-only functions reject non-angle quantities,
    // `abs`/`sqrt`/`cbrt` preserve dimensions, all others require a scalar.
    for (name, func) in [
        ("sin", f64::sin as fn(f64) -> f64),
        ("cos", f64::cos),
        ("tan", f64::tan),
        ("asin", f64::asin),
        ("acos", f64::acos),
        ("atan", f64::atan),
        ("sinh", f64::sinh),
        ("cosh", f64::cosh),
        ("tanh", f64::tanh),
        ("sqrt", f64::sqrt),
        ("cbrt", f64::cbrt),
        ("abs", f64::abs),
        ("floor", f64::floor),
        ("ceil", f64::ceil),
        ("round", f64::round),
        ("trunc", f64::trunc),
        ("fract", f64::fract),
        ("ln", f64::ln),
        ("log2", f64::log2),
        ("log10", f64::log10),
        ("exp", f64::exp),
    ] {
        let fname = format!("Math.{}", name);
        m.insert(
            name.into(),
            native(&fname.clone(), &[], move |args, _| {
                let v = arg_at(&args, 0, &fname)?;
                match v {
                    Value::Quantity { val, unit }
                        if matches!(name, "sin" | "cos" | "tan" | "asin" | "acos" | "atan") =>
                    {
                        if !unit.is_angle() {
                            return Err(BsError::new(
                                "T-214",
                                format!("{} requires an angle unit (rad or deg)", name),
                            ));
                        }
                        Ok(Value::Float(func(*val * unit.scale)))
                    }
                    Value::Quantity { val, unit }
                        if matches!(name, "abs" | "floor" | "ceil" | "round" | "trunc") =>
                    {
                        Ok(Value::Quantity {
                            val: func(*val),
                            unit: unit.clone(),
                        })
                    }
                    Value::Quantity { val, unit } if name == "sqrt" || name == "cbrt" => {
                        let power = if name == "sqrt" { 2i64 } else { 3i64 };
                        let result_u = unit.clone().pow_rational(Rational::new(1, power as _));
                        let canonical = (*val * unit.scale).powf(1.0 / power as f64);
                        if result_u.is_dimensionless() {
                            Ok(Value::Float(canonical))
                        } else {
                            Ok(Value::Quantity {
                                val: canonical,
                                unit: result_u,
                            })
                        }
                    }
                    other => Ok(Value::Float(func(number(other)?))),
                }
            }),
        );
    }

    for (name, f) in [
        ("min", f64::min as fn(f64, f64) -> f64),
        ("max", f64::max),
        ("pow", f64::powf),
        ("atan2", f64::atan2),
        ("hypot", f64::hypot),
    ] {
        let fname = format!("Math.{}", name);
        m.insert(
            name.into(),
            native(&fname.clone(), &[], move |args, _| {
                let a = number(arg_at(&args, 0, &fname)?)?;
                let b = number(arg_at(&args, 1, &fname)?)?;
                Ok(Value::Float(f(a, b)))
            }),
        );
    }

    m.insert(
        "clamp".into(),
        native("Math.clamp", &[], |args, _| {
            let v = number(arg_at(&args, 0, "Math.clamp")?)?;
            let lo = number(arg_at(&args, 1, "Math.clamp")?)?;
            let hi = number(arg_at(&args, 2, "Math.clamp")?)?;
            Ok(Value::Float(v.max(lo).min(hi)))
        }),
    );

    // Statistics. `sum`/`mean` keep the input dimension (§14 rule 3).
    m.insert(
        "sum".into(),
        native("Math.sum", &[], |args, _| {
            let items = elements(arg_at(&args, 0, "Math.sum")?)?;
            sum_values(&items, "Math.sum")
        }),
    );
    m.insert(
        "mean".into(),
        native("Math.mean", &[], |args, _| {
            let items = elements(arg_at(&args, 0, "Math.mean")?)?;
            if items.is_empty() {
                return Err(BsError::new("R-101", "Math.mean of empty sequence"));
            }
            let total = sum_values(&items, "Math.mean")?;
            let n = items.len() as f64;
            match total {
                Value::Quantity { val, unit } => Ok(Value::Quantity { val: val / n, unit }),
                Value::Float(f) => Ok(Value::Float(f / n)),
                Value::Int(i) => Ok(Value::Float(i as f64 / n)),
                other => Ok(other),
            }
        }),
    );
    m.insert(
        "median".into(),
        native("Math.median", &[], |args, _| {
            let mut items: Vec<f64> = elements(arg_at(&args, 0, "Math.median")?)?
                .iter()
                .map(number)
                .collect::<BsResult<_>>()?;
            if items.is_empty() {
                return Err(BsError::new("R-101", "Math.median of empty sequence"));
            }
            items.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let mid = items.len() / 2;
            let median = if items.len().is_multiple_of(2) {
                (items[mid - 1] + items[mid]) / 2.0
            } else {
                items[mid]
            };
            Ok(Value::Float(median))
        }),
    );
    m.insert(
        "variance".into(),
        native("Math.variance", &[], |args, _| {
            let items = elements(arg_at(&args, 0, "Math.variance")?)?;
            if items.len() < 2 {
                return Err(BsError::new("R-101", "Math.variance needs >= 2 samples"));
            }
            let avg = number(&sum_values(&items, "Math.variance")?)? / items.len() as f64;
            let mut squared = 0.0;
            for v in &items {
                let d = number(v)? - avg;
                squared += d * d;
            }
            Ok(Value::Float(squared / (items.len() - 1) as f64))
        }),
    );
    m.insert(
        "stddev".into(),
        native("Math.stddev", &[], |args, _| {
            let arg = arg_at(&args, 0, "Math.stddev")?;
            // `Math.stddev(seq)` computes sample standard deviation of a sequence;
            // `Math.stddev(variance)` square-roots an already-computed variance.
            match arg {
                Value::Int(_) | Value::Float(_) | Value::Quantity { .. } => {
                    Ok(Value::Float(number(arg)?.sqrt()))
                }
                _ => {
                    let items = elements(arg)?;
                    if items.len() < 2 {
                        return Err(BsError::new("R-101", "Math.stddev needs >= 2 samples"));
                    }
                    let avg = number(&sum_values(&items, "Math.stddev")?)? / items.len() as f64;
                    let mut squared = 0.0;
                    for v in &items {
                        let d = number(v)? - avg;
                        squared += d * d;
                    }
                    let variance = squared / (items.len() - 1) as f64;
                    Ok(Value::Float(variance.sqrt()))
                }
            }
        }),
    );

    // Linear algebra over lists/vectors.
    m.insert(
        "dot".into(),
        native("Math.dot", &[], |args, _| {
            let a = elements(arg_at(&args, 0, "Math.dot")?)?;
            let b = elements(arg_at(&args, 1, "Math.dot")?)?;
            if a.len() != b.len() {
                return Err(BsError::new("T-214", "Math.dot: vector arity mismatch"));
            }
            let mut result: Option<Value> = None;
            for (x, y) in a.iter().zip(b.iter()) {
                let p = match (x, y) {
                    (
                        Value::Quantity { val: v1, unit: u1 },
                        Value::Quantity { val: v2, unit: u2 },
                    ) => {
                        let prod = u1.mul(u2)?;
                        Value::Quantity {
                            val: v1 * u1.scale * v2 * u2.scale,
                            unit: prod,
                        }
                    }
                    _ => Value::Float(number(x)? * number(y)?),
                };
                result = Some(match result {
                    None => p,
                    Some(acc) => match (acc, p) {
                        (
                            Value::Quantity { val: a1, unit: u1 },
                            Value::Quantity { val: a2, unit: u2 },
                        ) => Value::Quantity {
                            val: a1 + in_unit(&Value::Quantity { val: a2, unit: u2 }, &u1)?,
                            unit: u1,
                        },
                        (a, b) => Value::Float(number(&a)? + number(&b)?),
                    },
                });
            }
            Ok(result.unwrap_or(Value::Float(0.0)))
        }),
    );
    m.insert(
        "cross".into(),
        native("Math.cross", &[], |args, _| {
            let a = elements(arg_at(&args, 0, "Math.cross")?)?;
            let b = elements(arg_at(&args, 1, "Math.cross")?)?;
            if a.len() != 3 || b.len() != 3 {
                return Err(BsError::new("T-214", "Math.cross expects two 3-vectors"));
            }
            let (a1, a2, a3) = (number(&a[0])?, number(&a[1])?, number(&a[2])?);
            let (b1, b2, b3) = (number(&b[0])?, number(&b[1])?, number(&b[2])?);
            Ok(list_value(vec![
                Value::Float(a2 * b3 - a3 * b2),
                Value::Float(a3 * b1 - a1 * b3),
                Value::Float(a1 * b2 - a2 * b1),
            ]))
        }),
    );
    m.insert(
        "norm".into(),
        native("Math.norm", &[], |args, _| {
            let a = elements(arg_at(&args, 0, "Math.norm")?)?;
            // Euclidean norm; preserve the element dimension when quantities are used.
            let mut sum = 0.0;
            let mut unit = None;
            for v in &a {
                match v {
                    Value::Quantity { val, unit: u } => {
                        sum += (*val * u.scale) * (*val * u.scale);
                        if unit.is_none() {
                            unit = Some(u.clone());
                        }
                    }
                    other => {
                        let x = number(other)?;
                        sum += x * x;
                    }
                }
            }
            let result = sum.sqrt();
            match unit {
                Some(u) if !u.is_dimensionless() => Ok(Value::Quantity {
                    val: result,
                    unit: u,
                }),
                _ => Ok(Value::Float(result)),
            }
        }),
    );
    m.insert(
        "distance".into(),
        native("Math.distance", &[], |args, _| {
            let a = elements(arg_at(&args, 0, "Math.distance")?)?;
            let b = elements(arg_at(&args, 1, "Math.distance")?)?;
            if a.len() != b.len() {
                return Err(BsError::new("T-214", "Math.distance: arity mismatch"));
            }
            let mut acc = 0.0;
            for (x, y) in a.iter().zip(b.iter()) {
                let d = match (x, y) {
                    (
                        Value::Quantity { val: v1, unit: u1 },
                        Value::Quantity { val: v2, unit: u2 },
                    ) => v1 * u1.scale - v2 * u2.scale,
                    _ => number(x)? - number(y)?,
                };
                acc += d * d;
            }
            Ok(Value::Float(acc.sqrt()))
        }),
    );
    m.insert(
        "transpose".into(),
        native("Math.transpose", &[], |args, _| {
            let rows = elements(arg_at(&args, 0, "Math.transpose")?)?;
            let mut matrix = Vec::new();
            for row in &rows {
                matrix.push(elements(row)?);
            }
            if matrix.is_empty() {
                return Ok(list_value(Vec::new()));
            }
            let cols = matrix[0].len();
            if matrix.iter().any(|r| r.len() != cols) {
                return Err(BsError::new("T-214", "Math.transpose: ragged matrix"));
            }
            let out = (0..cols)
                .map(|c| list_value(matrix.iter().map(|r| r[c].clone()).collect()))
                .collect();
            Ok(list_value(out))
        }),
    );
    m.insert(
        "mat_mul".into(),
        native("Math.mat_mul", &[], |args, _| {
            let a = elements(arg_at(&args, 0, "Math.mat_mul")?)?;
            let b = elements(arg_at(&args, 1, "Math.mat_mul")?)?;
            let mut left = Vec::new();
            for row in &a {
                left.push(elements(row)?);
            }
            let mut right = Vec::new();
            for row in &b {
                right.push(elements(row)?);
            }
            if left.is_empty() || right.is_empty() || right[0].len() != left.len() {
                return Err(BsError::new("T-214", "Math.mat_mul: shape mismatch"));
            }
            let cols = right[0].len();
            let mut out = Vec::new();
            for row in &left {
                let mut sums = vec![0.0; cols];
                for (k, x) in row.iter().enumerate() {
                    let xv = number(x)?;
                    for (dst, rk) in sums.iter_mut().zip(right[k].iter().take(cols)) {
                        *dst += xv * number(rk)?;
                    }
                }
                out.push(list_value(sums.into_iter().map(Value::Float).collect()));
            }
            Ok(list_value(out))
        }),
    );

    // Fixed-point and Decimal helpers make decimal precision explicit (§3.1).
    m.insert(
        "fixed".into(),
        native("Math.fixed", &[], |args, _| {
            let places = int_at(&args, 1, "Math.fixed").unwrap_or(3).max(0) as u32;
            let scale = 10i64.pow(places);
            Ok(Value::Int(
                (number(arg_at(&args, 0, "Math.fixed")?)? * scale as f64).round() as i64,
            ))
        }),
    );
    m.insert(
        "unfixed".into(),
        native("Math.unfixed", &[], |args, _| {
            let places = int_at(&args, 1, "Math.unfixed").unwrap_or(3).max(0) as u32;
            let scale = 10f64.powi(places as i32);
            Ok(Value::Float(
                int_at(&args, 0, "Math.unfixed")? as f64 / scale,
            ))
        }),
    );
    m.insert(
        "decimal".into(),
        native("Math.decimal", &[], |args, _| {
            let raw = arg_at(&args, 0, "Math.decimal")?;
            let scale = int_at(&args, 1, "Math.decimal").unwrap_or(2).clamp(0, 12) as u32;
            let factor = 10i64.pow(scale);
            let scaled = match raw {
                Value::Str(s) => {
                    let v: f64 = s.trim().parse().map_err(|_| {
                        BsError::new("R-102", format!("cannot parse '{}' as Decimal", s))
                    })?;
                    (v * factor as f64).round() as i64
                }
                other => (number(other)? * factor as f64).round() as i64,
            };
            Ok(struct_value(
                "Decimal",
                vec![
                    ("mantissa", Value::Int(scaled)),
                    ("scale", Value::Int(scale as i64)),
                ],
            ))
        }),
    );

    m.insert(
        "lerp".into(),
        native("Math.lerp", &[], |args, _| {
            let a = arg_at(&args, 0, "Math.lerp")?;
            let b = arg_at(&args, 1, "Math.lerp")?;
            let t = number(arg_at(&args, 2, "Math.lerp")?)?;
            if let (Value::Quantity { val: va, unit }, Value::Quantity { val: vb, .. }) = (a, b) {
                return Ok(Value::Quantity {
                    val: va + (vb - va) * t,
                    unit: unit.clone(),
                });
            }
            let lo = number(a)?;
            let hi = number(b)?;
            Ok(Value::Float(lo + (hi - lo) * t))
        }),
    );
    m.insert(
        "gcd".into(),
        native("Math.gcd", &[], |args, _| {
            let a = number(arg_at(&args, 0, "Math.gcd")?)? as i64;
            let b = number(arg_at(&args, 1, "Math.gcd")?)? as i64;
            let (mut x, mut y) = (a.abs(), b.abs());
            while y != 0 {
                let t = x % y;
                x = y;
                y = t;
            }
            Ok(Value::Int(x))
        }),
    );
    m.insert(
        "lcm".into(),
        native("Math.lcm", &[], |args, _| {
            let a = number(arg_at(&args, 0, "Math.lcm")?)? as i64;
            let b = number(arg_at(&args, 1, "Math.lcm")?)? as i64;
            if a == 0 || b == 0 {
                return Ok(Value::Int(0));
            }
            let (mut x, mut y) = (a.abs(), b.abs());
            while y != 0 {
                let t = x % y;
                x = y;
                y = t;
            }
            Ok(Value::Int((a.abs() / x) * b.abs()))
        }),
    );
    m.insert(
        "radians".into(),
        native("Math.radians", &[], |args, _| {
            Ok(Value::Float(
                number(arg_at(&args, 0, "Math.radians")?)? * std::f64::consts::PI / 180.0,
            ))
        }),
    );
    m.insert(
        "degrees".into(),
        native("Math.degrees", &[], |args, _| {
            Ok(Value::Float(
                number(arg_at(&args, 0, "Math.degrees")?)? * 180.0 / std::f64::consts::PI,
            ))
        }),
    );
    m.insert(
        "is_nan".into(),
        native("Math.is_nan", &[], |args, _| {
            Ok(Value::Bool(
                number(arg_at(&args, 0, "Math.is_nan")?)?.is_nan(),
            ))
        }),
    );
    m.insert(
        "is_infinite".into(),
        native("Math.is_infinite", &[], |args, _| {
            Ok(Value::Bool(
                number(arg_at(&args, 0, "Math.is_infinite")?)?.is_infinite(),
            ))
        }),
    );
    m.insert(
        "sign".into(),
        native("Math.sign", &[], |args, _| {
            let n = number(arg_at(&args, 0, "Math.sign")?)?;
            Ok(Value::Int(if n > 0.0 {
                1
            } else if n < 0.0 {
                -1
            } else {
                0
            }))
        }),
    );
    m.insert(
        "log".into(),
        native("Math.log", &[], |args, _| {
            let x = number(arg_at(&args, 0, "Math.log")?)?;
            match args.get(1) {
                Some(b) => Ok(Value::Float(x.ln() / number(b)?.ln())),
                None => Ok(Value::Float(x.ln())),
            }
        }),
    );
    m.insert(
        "range".into(),
        native("Math.range", &[], |args, _| {
            let min = number(arg_at(&args, 0, "Math.range")?)?;
            let max = number(arg_at(&args, 1, "Math.range")?)?;
            let step = if args.len() > 2 {
                number(arg_at(&args, 2, "Math.range")?)?
            } else {
                (max - min).max(1e-9)
            };
            if step <= 0.0 {
                return Err(BsError::new("R-101", "Math.range step must be positive"));
            }
            let mut out = Vec::new();
            let mut v = min;
            while v < max - 1e-12 {
                out.push(Value::Float(v));
                v += step;
            }
            if out.is_empty() {
                out.push(Value::Float(max));
            }
            Ok(list_value(out))
        }),
    );
    Value::Module(Rc::new(m))
}

fn vec3_xyz(v: &Value) -> BsResult<(f64, f64, f64)> {
    match v {
        Value::Struct { fields, .. } => {
            let f = fields.borrow();
            let x = f.get("x").map(number).transpose()?.unwrap_or(0.0);
            let y = f.get("y").map(number).transpose()?.unwrap_or(0.0);
            let z = f.get("z").map(number).transpose()?.unwrap_or(0.0);
            Ok((x, y, z))
        }
        Value::List(xs) => {
            let b = xs.borrow();
            if b.len() < 3 {
                return Err(BsError::new("T-214", "expected 3D vector"));
            }
            Ok((number(&b[0])?, number(&b[1])?, number(&b[2])?))
        }
        _ => Err(BsError::new("T-214", "expected Vec3")),
    }
}

fn make_vec3(x: f64, y: f64, z: f64) -> Value {
    struct_value(
        "Vec3",
        vec![
            ("x", Value::Float(x)),
            ("y", Value::Float(y)),
            ("z", Value::Float(z)),
        ],
    )
}

pub(crate) fn build_spatial_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "dot".into(),
        native("std/spatial.dot", &[], |args, _| {
            let a = elements(arg_at(&args, 0, "Spatial.dot")?)?;
            let b = elements(arg_at(&args, 1, "Spatial.dot")?)?;
            let mut sum = 0.0;
            for (x, y) in a.iter().zip(b.iter()) {
                sum += number(x).unwrap_or(0.0) * number(y).unwrap_or(0.0);
            }
            Ok(Value::Float(sum))
        }),
    );
    m.insert(
        "pbr".into(),
        native("std/spatial.pbr", &[], |args, _| {
            let roughness = args.first().and_then(|v| number(v).ok()).unwrap_or(0.5);
            let metalness = args.get(1).and_then(|v| number(v).ok()).unwrap_or(0.0);
            Ok(struct_value(
                "Material",
                vec![
                    ("roughness", Value::Float(roughness)),
                    ("metalness", Value::Float(metalness)),
                ],
            ))
        }),
    );
    m.insert(
        "vec3".into(),
        native("Spatial.vec3", &[], |args, _| {
            let x = number(arg_at(&args, 0, "Spatial.vec3")?)?;
            let y = number(arg_at(&args, 1, "Spatial.vec3")?)?;
            let z = number(arg_at(&args, 2, "Spatial.vec3")?)?;
            Ok(make_vec3(x, y, z))
        }),
    );
    m.insert(
        "add".into(),
        native("Spatial.add", &[], |args, _| {
            let (ax, ay, az) = vec3_xyz(arg_at(&args, 0, "Spatial.add")?)?;
            let (bx, by, bz) = vec3_xyz(arg_at(&args, 1, "Spatial.add")?)?;
            Ok(make_vec3(ax + bx, ay + by, az + bz))
        }),
    );
    m.insert(
        "sub".into(),
        native("Spatial.sub", &[], |args, _| {
            let (ax, ay, az) = vec3_xyz(arg_at(&args, 0, "Spatial.sub")?)?;
            let (bx, by, bz) = vec3_xyz(arg_at(&args, 1, "Spatial.sub")?)?;
            Ok(make_vec3(ax - bx, ay - by, az - bz))
        }),
    );
    m.insert(
        "scale".into(),
        native("Spatial.scale", &[], |args, _| {
            let (x, y, z) = vec3_xyz(arg_at(&args, 0, "Spatial.scale")?)?;
            let s = number(arg_at(&args, 1, "Spatial.scale")?)?;
            Ok(make_vec3(x * s, y * s, z * s))
        }),
    );
    m.insert(
        "cross".into(),
        native("Spatial.cross", &[], |args, _| {
            let (ax, ay, az) = vec3_xyz(arg_at(&args, 0, "Spatial.cross")?)?;
            let (bx, by, bz) = vec3_xyz(arg_at(&args, 1, "Spatial.cross")?)?;
            Ok(make_vec3(
                ay * bz - az * by,
                az * bx - ax * bz,
                ax * by - ay * bx,
            ))
        }),
    );
    m.insert(
        "length".into(),
        native("Spatial.length", &[], |args, _| {
            let (x, y, z) = vec3_xyz(arg_at(&args, 0, "Spatial.length")?)?;
            Ok(Value::Float((x * x + y * y + z * z).sqrt()))
        }),
    );
    m.insert(
        "normalize".into(),
        native("Spatial.normalize", &[], |args, _| {
            let (x, y, z) = vec3_xyz(arg_at(&args, 0, "Spatial.normalize")?)?;
            let len = (x * x + y * y + z * z).sqrt();
            if len <= 1e-12 {
                Ok(make_vec3(0.0, 0.0, 0.0))
            } else {
                Ok(make_vec3(x / len, y / len, z / len))
            }
        }),
    );
    m.insert(
        "lerp".into(),
        native("Spatial.lerp", &[], |args, _| {
            let (ax, ay, az) = vec3_xyz(arg_at(&args, 0, "Spatial.lerp")?)?;
            let (bx, by, bz) = vec3_xyz(arg_at(&args, 1, "Spatial.lerp")?)?;
            let t = number(arg_at(&args, 2, "Spatial.lerp")?)?;
            Ok(make_vec3(
                ax + (bx - ax) * t,
                ay + (by - ay) * t,
                az + (bz - az) * t,
            ))
        }),
    );
    m.insert(
        "distance".into(),
        native("Spatial.distance", &[], |args, _| {
            let (ax, ay, az) = vec3_xyz(arg_at(&args, 0, "Spatial.distance")?)?;
            let (bx, by, bz) = vec3_xyz(arg_at(&args, 1, "Spatial.distance")?)?;
            let (dx, dy, dz) = (ax - bx, ay - by, az - bz);
            Ok(Value::Float((dx * dx + dy * dy + dz * dz).sqrt()))
        }),
    );
    m.insert(
        "transform".into(),
        native("Spatial.transform", &[], |args, _| {
            let pos = args
                .first()
                .cloned()
                .unwrap_or_else(|| make_vec3(0.0, 0.0, 0.0));
            let rot = args
                .get(1)
                .cloned()
                .unwrap_or_else(|| make_vec3(0.0, 0.0, 0.0));
            let scale = args
                .get(2)
                .cloned()
                .unwrap_or_else(|| make_vec3(1.0, 1.0, 1.0));
            Ok(struct_value(
                "Transform",
                vec![("position", pos), ("rotation", rot), ("scale", scale)],
            ))
        }),
    );
    m.insert(
        "box_bounds".into(),
        native("Spatial.box_bounds", &[], |args, _| {
            let min = arg_at(&args, 0, "Spatial.box_bounds")?.clone();
            let max = arg_at(&args, 1, "Spatial.box_bounds")?.clone();
            Ok(struct_value("BoxBounds", vec![("min", min), ("max", max)]))
        }),
    );
    m.insert(
        "ray_intersects_box".into(),
        native("Spatial.ray_intersects_box", &[], |args, _| {
            let (ox, oy, oz) = vec3_xyz(arg_at(&args, 0, "Spatial.ray_intersects_box")?)?;
            let (dx, dy, dz) = vec3_xyz(arg_at(&args, 1, "Spatial.ray_intersects_box")?)?;
            let bounds = arg_at(&args, 2, "Spatial.ray_intersects_box")?;
            let (minx, miny, minz) = vec3_xyz(&field(bounds, "min")?)?;
            let (maxx, maxy, maxz) = vec3_xyz(&field(bounds, "max")?)?;
            let slab = |o: f64, d: f64, lo: f64, hi: f64| -> (f64, f64) {
                if d.abs() < 1e-12 {
                    if o >= lo && o <= hi {
                        (f64::NEG_INFINITY, f64::INFINITY)
                    } else {
                        (f64::INFINITY, f64::NEG_INFINITY)
                    }
                } else {
                    let t1 = (lo - o) / d;
                    let t2 = (hi - o) / d;
                    (t1.min(t2), t1.max(t2))
                }
            };
            let (tx0, tx1) = slab(ox, dx, minx, maxx);
            let (ty0, ty1) = slab(oy, dy, miny, maxy);
            let (tz0, tz1) = slab(oz, dz, minz, maxz);
            let tmin = tx0.max(ty0).max(tz0);
            let tmax = tx1.min(ty1).min(tz1);
            Ok(Value::Bool(tmax >= tmin.max(0.0)))
        }),
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_rig_module(kind: &'static str) -> Value {
    let mut m = HashMap::new();
    m.insert(
        "create".into(),
        native(&format!("{kind}.create"), &[], move |args, _| {
            let cfg = args.into_iter().next().unwrap_or(Value::UnitLit);
            Ok(struct_value(
                kind,
                vec![("kind", Value::Str(kind.into())), ("config", cfg)],
            ))
        }),
    );
    Value::Module(Rc::new(m))
}

pub(crate) fn build_studio_lights_module() -> Value {
    let mut m = HashMap::new();
    m.insert(
        "three_point".into(),
        native("StudioLights.three_point", &[], |_, _| {
            Ok(struct_value(
                "StudioLights",
                vec![
                    ("key", Value::Float(1.0)),
                    ("fill", Value::Float(0.45)),
                    ("rim", Value::Float(0.75)),
                ],
            ))
        }),
    );
    Value::Module(Rc::new(m))
}
