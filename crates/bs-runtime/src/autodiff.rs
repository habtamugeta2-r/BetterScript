//! Forward-mode Dual-number Automatic Differentiation with exact `ℚ¹²` rational units.

use std::collections::BTreeMap;

use bs_diagnostics::{BsError, BsResult};
use bs_syntax::ast::{BinOp, Expr, ExprKind, UnaryOp};
use bs_units::{parse_unit, Unit};

use crate::value::Value;

#[derive(Debug, Clone)]
pub struct Dual {
    pub val: f64,
    pub deriv: f64,
    pub unit: Unit,
    pub deriv_unit: Unit,
}

/// Compute gradient `df/dx` of pure function body with respect to parameter `params[0]` at `args`.
pub fn compute_gradient(params: &[String], body: &Expr, args: &[Value]) -> BsResult<Value> {
    if params.is_empty() || args.is_empty() {
        return Err(BsError::new(
            "R-106",
            "grad(fn) requires a function taking at least 1 parameter",
        ));
    }
    let mut env = BTreeMap::new();
    let in_unit = match &args[0] {
        Value::Quantity { val, unit } => {
            let d_unit = Unit::dimensionless().div(unit)?;
            env.insert(
                params[0].clone(),
                Dual {
                    val: *val,
                    deriv: 1.0,
                    unit: unit.clone(),
                    deriv_unit: d_unit,
                },
            );
            unit.clone()
        }
        Value::Float(v) => {
            env.insert(
                params[0].clone(),
                Dual {
                    val: *v,
                    deriv: 1.0,
                    unit: Unit::dimensionless(),
                    deriv_unit: Unit::dimensionless(),
                },
            );
            Unit::dimensionless()
        }
        Value::Int(i) => {
            env.insert(
                params[0].clone(),
                Dual {
                    val: *i as f64,
                    deriv: 1.0,
                    unit: Unit::dimensionless(),
                    deriv_unit: Unit::dimensionless(),
                },
            );
            Unit::dimensionless()
        }
        other => {
            return Err(BsError::new(
                "T-214",
                format!(
                    "grad requires scalar or quantity input, found {}",
                    other.type_name()
                ),
            ));
        }
    };

    for (p, v) in params.iter().skip(1).zip(args.iter().skip(1)) {
        let d = match v {
            Value::Int(i) => Dual {
                val: *i as f64,
                deriv: 0.0,
                unit: Unit::dimensionless(),
                deriv_unit: Unit::dimensionless(),
            },
            Value::Float(f) => Dual {
                val: *f,
                deriv: 0.0,
                unit: Unit::dimensionless(),
                deriv_unit: Unit::dimensionless(),
            },
            Value::Quantity { val, unit } => Dual {
                val: *val,
                deriv: 0.0,
                unit: unit.clone(),
                deriv_unit: Unit::dimensionless(),
            },
            _ => continue,
        };
        env.insert(p.clone(), d);
    }

    let res = eval_dual(body, &mut env)?;
    let out_unit = res.unit.div(&in_unit)?;
    if out_unit.is_dimensionless() {
        Ok(Value::Float(res.deriv * out_unit.scale))
    } else {
        Ok(Value::Quantity {
            val: res.deriv,
            unit: out_unit,
        })
    }
}

fn eval_dual(expr: &Expr, env: &mut BTreeMap<String, Dual>) -> BsResult<Dual> {
    match &expr.kind {
        ExprKind::Int(v, u) => {
            let unit = match u {
                Some(us) => parse_unit(us)?,
                None => Unit::dimensionless(),
            };
            Ok(Dual {
                val: *v as f64,
                deriv: 0.0,
                unit,
                deriv_unit: Unit::dimensionless(),
            })
        }
        ExprKind::Float(v, u) => {
            let unit = match u {
                Some(us) => parse_unit(us)?,
                None => Unit::dimensionless(),
            };
            Ok(Dual {
                val: *v,
                deriv: 0.0,
                unit,
                deriv_unit: Unit::dimensionless(),
            })
        }
        ExprKind::Ident(s) => env.get(s).cloned().ok_or_else(|| {
            BsError::new(
                "N-201",
                format!("unbound variable '{s}' in grad expression"),
            )
        }),
        ExprKind::Unary {
            op: UnaryOp::Neg,
            expr: inner,
        } => {
            let d = eval_dual(inner, env)?;
            Ok(Dual {
                val: -d.val,
                deriv: -d.deriv,
                unit: d.unit,
                deriv_unit: d.deriv_unit,
            })
        }
        ExprKind::Binary { op, left, right } => {
            let a = eval_dual(left, env)?;
            let b = eval_dual(right, env)?;
            match op {
                BinOp::Add => {
                    let ratio = if a.unit.same_dimension(&b.unit) {
                        b.unit.scale / a.unit.scale
                    } else {
                        1.0
                    };
                    Ok(Dual {
                        val: a.val + b.val * ratio,
                        deriv: a.deriv + b.deriv * ratio,
                        unit: a.unit,
                        deriv_unit: a.deriv_unit,
                    })
                }
                BinOp::Sub => {
                    let ratio = if a.unit.same_dimension(&b.unit) {
                        b.unit.scale / a.unit.scale
                    } else {
                        1.0
                    };
                    Ok(Dual {
                        val: a.val - b.val * ratio,
                        deriv: a.deriv - b.deriv * ratio,
                        unit: a.unit,
                        deriv_unit: a.deriv_unit,
                    })
                }
                BinOp::Mul => Ok(Dual {
                    val: a.val * b.val,
                    deriv: a.deriv * b.val + a.val * b.deriv,
                    unit: a.unit.mul(&b.unit)?,
                    deriv_unit: Unit::dimensionless(),
                }),
                BinOp::Div => Ok(Dual {
                    val: a.val / b.val,
                    deriv: (a.deriv * b.val - a.val * b.deriv) / (b.val * b.val),
                    unit: a.unit.div(&b.unit)?,
                    deriv_unit: Unit::dimensionless(),
                }),
                BinOp::Pow => {
                    let exp = b.val;
                    let val = a.val.powf(exp);
                    let deriv = exp * a.val.powf(exp - 1.0) * a.deriv;
                    let exp_i = exp.round() as i32;
                    Ok(Dual {
                        val,
                        deriv,
                        unit: a.unit.pow_int(exp_i),
                        deriv_unit: Unit::dimensionless(),
                    })
                }
                _ => Err(BsError::new("R-106", "unsupported operator inside grad")),
            }
        }
        ExprKind::Block(b) => {
            let mut last = Dual {
                val: 0.0,
                deriv: 0.0,
                unit: Unit::dimensionless(),
                deriv_unit: Unit::dimensionless(),
            };
            for st in &b.stmts {
                match st {
                    bs_syntax::ast::Stmt::Let { name, value, .. } => {
                        let v = eval_dual(value, env)?;
                        env.insert(name.clone(), v.clone());
                        last = v;
                    }
                    bs_syntax::ast::Stmt::Return(Some(e), _) | bs_syntax::ast::Stmt::Expr(e) => {
                        last = eval_dual(e, env)?;
                    }
                    _ => {}
                }
            }
            if let Some(t) = &b.tail {
                last = eval_dual(t, env)?;
            }
            Ok(last)
        }
        ExprKind::MethodCall {
            expr: recv,
            method,
            args,
            ..
        } => {
            if let ExprKind::Ident(m) = &recv.kind {
                if m == "Math" && args.len() == 1 {
                    let x = eval_dual(&args[0].value, env)?;
                    return match method.as_str() {
                        "sin" => Ok(Dual {
                            val: x.val.sin(),
                            deriv: x.val.cos() * x.deriv,
                            unit: Unit::dimensionless(),
                            deriv_unit: Unit::dimensionless(),
                        }),
                        "cos" => Ok(Dual {
                            val: x.val.cos(),
                            deriv: -x.val.sin() * x.deriv,
                            unit: Unit::dimensionless(),
                            deriv_unit: Unit::dimensionless(),
                        }),
                        "sqrt" => Ok(Dual {
                            val: x.val.sqrt(),
                            deriv: 0.5 / x.val.sqrt() * x.deriv,
                            unit: x.unit.sqrt(),
                            deriv_unit: Unit::dimensionless(),
                        }),
                        "ln" => Ok(Dual {
                            val: x.val.ln(),
                            deriv: x.deriv / x.val,
                            unit: Unit::dimensionless(),
                            deriv_unit: Unit::dimensionless(),
                        }),
                        _ => Err(BsError::new(
                            "R-106",
                            format!("unsupported Math.{method} in grad"),
                        )),
                    };
                }
            }
            Err(BsError::new("R-106", "unsupported call inside grad"))
        }
        _ => Err(BsError::new("R-106", "unsupported expression in grad")),
    }
}
