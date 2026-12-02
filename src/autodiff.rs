use crate::ast::{BinOp, Expr, ExprKind, UnaryOp};
use crate::diagnostic::{BsError, BsResult};
use crate::units::{parse_unit, Unit};
use crate::value::Value;
use std::collections::HashMap;

/// Dual number `(primal, tangent)` for forward-mode Automatic Differentiation (`@diff` / `grad`, Ch. 42).
#[derive(Debug, Clone, Copy)]
struct Dual {
    val: f64,
    deriv: f64,
}

impl Dual {
    fn c(val: f64) -> Self {
        Self { val, deriv: 0.0 }
    }
    fn add(self, rhs: Self) -> Self {
        Self {
            val: self.val + rhs.val,
            deriv: self.deriv + rhs.deriv,
        }
    }
    fn sub(self, rhs: Self) -> Self {
        Self {
            val: self.val - rhs.val,
            deriv: self.deriv - rhs.deriv,
        }
    }
    fn mul(self, rhs: Self) -> Self {
        Self {
            val: self.val * rhs.val,
            deriv: self.deriv * rhs.val + self.val * rhs.deriv,
        }
    }
    fn div(self, rhs: Self) -> BsResult<Self> {
        if rhs.val == 0.0 {
            return Err(BsError::new("R-107", "division by zero in autodiff"));
        }
        Ok(Self {
            val: self.val / rhs.val,
            deriv: (self.deriv * rhs.val - self.val * rhs.deriv) / (rhs.val * rhs.val),
        })
    }
}

pub fn compute_gradient(params: &[String], body: &Expr, args: &[Value]) -> BsResult<Value> {
    if params.len() != args.len() {
        return Err(BsError::new(
            "R-101",
            format!(
                "grad() expected {} arguments, got {}",
                params.len(),
                args.len()
            ),
        ));
    }
    let mut grad_vals = Vec::with_capacity(args.len());
    for i in 0..args.len() {
        let mut env: HashMap<String, (Dual, Option<Unit>)> = HashMap::new();
        for (j, pname) in params.iter().enumerate() {
            let tangent = if i == j { 1.0 } else { 0.0 };
            let (v, unit) = match &args[j] {
                Value::Int(k) => (*k as f64, None),
                Value::Float(f) => (*f, None),
                Value::Quantity { val, unit } => (*val * unit.scale, Some(unit.clone())),
                other => {
                    return Err(BsError::new(
                        "T-214",
                        format!("@diff grad cannot differentiate '{}'", other.type_name()),
                    ))
                }
            };
            env.insert(
                pname.clone(),
                (
                    Dual {
                        val: v,
                        deriv: tangent,
                    },
                    unit,
                ),
            );
        }
        let (out, out_unit) = eval_dual(body, &env)?;
        let in_unit = env[&params[i]].1.clone();
        // Dimensional gradient unit: output_unit / input_unit (Ch. 42.3)
        let g_val = match (out_unit, in_unit) {
            (Some(ou), Some(iu)) => {
                let gu = ou.div(&iu)?;
                if gu.is_dimensionless() {
                    Value::Float(out.deriv)
                } else {
                    Value::Quantity {
                        val: out.deriv,
                        unit: gu,
                    }
                }
            }
            (None, Some(iu)) => {
                let gu = Unit::dimensionless().div(&iu)?;
                Value::Quantity {
                    val: out.deriv,
                    unit: gu,
                }
            }
            (Some(ou), None) => Value::Quantity {
                val: out.deriv,
                unit: ou,
            },
            (None, None) => Value::Float(out.deriv),
        };
        grad_vals.push(g_val);
    }

    if grad_vals.len() == 1 {
        Ok(grad_vals.into_iter().next().unwrap())
    } else {
        Ok(Value::Tuple(grad_vals))
    }
}

fn eval_dual(
    expr: &Expr,
    env: &HashMap<String, (Dual, Option<Unit>)>,
) -> BsResult<(Dual, Option<Unit>)> {
    match &expr.kind {
        ExprKind::Int(i, None) => Ok((Dual::c(*i as f64), None)),
        ExprKind::Float(f, None) => Ok((Dual::c(*f), None)),
        ExprKind::Int(i, Some(u)) => {
            let unit = parse_unit(u)?;
            Ok((Dual::c((*i as f64) * unit.scale), Some(unit)))
        }
        ExprKind::Float(f, Some(u)) => {
            let unit = parse_unit(u)?;
            Ok((Dual::c(*f * unit.scale), Some(unit)))
        }
        ExprKind::Ident(n) => env
            .get(n)
            .cloned()
            .ok_or_else(|| BsError::new("E-103", format!("undefined '{}' in @diff", n))),
        ExprKind::Unary {
            op: UnaryOp::Neg,
            expr,
        } => {
            let (d, u) = eval_dual(expr, env)?;
            Ok((
                Dual {
                    val: -d.val,
                    deriv: -d.deriv,
                },
                u,
            ))
        }
        ExprKind::Binary { op, left, right } => {
            let (ld, lu) = eval_dual(left, env)?;
            let (rd, ru) = eval_dual(right, env)?;
            match op {
                BinOp::Add => Ok((ld.add(rd), lu.or(ru))),
                BinOp::Sub => Ok((ld.sub(rd), lu.or(ru))),
                BinOp::Mul => {
                    let u = match (lu, ru) {
                        (Some(a), Some(b)) => {
                            let m = a.mul(&b)?;
                            if m.is_dimensionless() {
                                None
                            } else {
                                Some(m)
                            }
                        }
                        (Some(a), None) | (None, Some(a)) => Some(a),
                        (None, None) => None,
                    };
                    Ok((ld.mul(rd), u))
                }
                BinOp::Div => {
                    let u = match (lu, ru) {
                        (Some(a), Some(b)) => {
                            let d = a.div(&b)?;
                            if d.is_dimensionless() {
                                None
                            } else {
                                Some(d)
                            }
                        }
                        (Some(a), None) => Some(a),
                        (None, Some(b)) => Some(Unit::dimensionless().div(&b)?),
                        (None, None) => None,
                    };
                    Ok((ld.div(rd)?, u))
                }
                BinOp::Pow => {
                    let k = rd.val;
                    let val = ld.val.powf(k);
                    let deriv = k * ld.val.powf(k - 1.0) * ld.deriv;
                    let u = lu.map(|unit| unit.pow(k as i8));
                    Ok((Dual { val, deriv }, u))
                }
                _ => Err(BsError::new("T-214", "unsupported operator in @diff")),
            }
        }
        ExprKind::MethodCall {
            expr: recv,
            method,
            args,
        } => {
            if matches!(&recv.kind, ExprKind::Ident(m) if m == "Math") && args.len() == 1 {
                let (x, _) = eval_dual(&args[0].value, env)?;
                let d = match method.as_str() {
                    "sin" => Dual {
                        val: x.val.sin(),
                        deriv: x.val.cos() * x.deriv,
                    },
                    "cos" => Dual {
                        val: x.val.cos(),
                        deriv: -x.val.sin() * x.deriv,
                    },
                    "sqrt" => {
                        let s = x.val.sqrt();
                        Dual {
                            val: s,
                            deriv: 0.5 / s * x.deriv,
                        }
                    }
                    "ln" => Dual {
                        val: x.val.ln(),
                        deriv: x.deriv / x.val,
                    },
                    _ => {
                        return Err(BsError::new(
                            "T-214",
                            format!("Math.{} is not supported in @diff", method),
                        ))
                    }
                };
                return Ok((d, None));
            }
            Err(BsError::new("T-214", "unsupported call in @diff"))
        }
        ExprKind::Block(b) => {
            if let Some(t) = &b.tail {
                eval_dual(t, env)
            } else {
                Err(BsError::new("T-214", "empty block in @diff"))
            }
        }
        _ => Err(BsError::new("T-214", "unsupported expression in @diff")),
    }
}
