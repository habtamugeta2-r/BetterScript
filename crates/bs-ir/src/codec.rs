//! Lossless deterministic binary codec for `.bsc` v4 metadata, UI templates,
//! compiled styles, capability grants, Datalog rules, and descriptors.
//!
//! Pure dependency-free LEB128/binary serialization — zero JSON/serde overhead.

use bs_diagnostics::{BsError, BsResult, Span};
use bs_syntax::ast::*;

use crate::bytecode::{
    AttestDesc, BindTarget, CallSiteDesc, CompiledComponentDesc, CompiledMixinDesc, CompiledPat,
    CompiledStyleItemDesc, CompiledStyleRuleDesc, CompiledTest, CompiledViewBindDesc,
    CompiledViewDeclDesc, CompiledViewEventDesc, CompiledViewNodeDesc, DeclassifyDesc, MatchSite,
    OnHookDesc, QuantityConst, QueryDesc, StructLitDesc, UpvalueDesc,
};
use crate::domain_ir::{
    ComponentRenderProfile, PartitionPlan, RenderHint, ServiceContract, ServiceMethodContract,
};
use crate::tir::{ProvenanceClass, TierLocus};

pub struct BinWriter {
    pub buf: Vec<u8>,
}

impl BinWriter {
    pub fn new() -> Self {
        Self { buf: Vec::new() }
    }

    pub fn push_u8(&mut self, v: u8) {
        self.buf.push(v);
    }

    pub fn push_bool(&mut self, v: bool) {
        self.buf.push(if v { 1 } else { 0 });
    }

    pub fn push_uleb(&mut self, mut value: u64) {
        loop {
            let mut byte = (value & 0x7f) as u8;
            value >>= 7;
            if value != 0 {
                byte |= 0x80;
            }
            self.buf.push(byte);
            if value == 0 {
                break;
            }
        }
    }

    pub fn push_sleb(&mut self, mut value: i64) {
        loop {
            let mut byte = (value & 0x7f) as u8;
            value >>= 7;
            let sign_bit = (byte & 0x40) != 0;
            let done = (value == 0 && !sign_bit) || (value == -1 && sign_bit);
            if !done {
                byte |= 0x80;
            }
            self.buf.push(byte);
            if done {
                break;
            }
        }
    }

    pub fn push_sleb128(&mut self, mut value: i128) {
        loop {
            let mut byte = (value & 0x7f) as u8;
            value >>= 7;
            let sign_bit = (byte & 0x40) != 0;
            let done = (value == 0 && !sign_bit) || (value == -1 && sign_bit);
            if !done {
                byte |= 0x80;
            }
            self.buf.push(byte);
            if done {
                break;
            }
        }
    }

    pub fn push_f64(&mut self, v: f64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn push_str(&mut self, s: &str) {
        self.push_uleb(s.len() as u64);
        self.buf.extend_from_slice(s.as_bytes());
    }

    pub fn push_bytes(&mut self, b: &[u8]) {
        self.push_uleb(b.len() as u64);
        self.buf.extend_from_slice(b);
    }

    pub fn push_opt<T>(&mut self, v: &Option<T>, f: impl FnOnce(&mut Self, &T)) {
        match v {
            Some(inner) => {
                self.push_u8(1);
                f(self, inner);
            }
            None => self.push_u8(0),
        }
    }

    pub fn push_opt_box<T>(&mut self, v: &Option<Box<T>>, f: impl FnOnce(&mut Self, &T)) {
        match v {
            Some(inner) => {
                self.push_u8(1);
                f(self, inner);
            }
            None => self.push_u8(0),
        }
    }

    pub fn push_vec<T>(&mut self, xs: &[T], mut f: impl FnMut(&mut Self, &T)) {
        self.push_uleb(xs.len() as u64);
        for item in xs {
            f(self, item);
        }
    }

    pub fn push_span(&mut self, s: Span) {
        self.push_uleb(s.line as u64);
        self.push_uleb(s.col as u64);
        self.push_uleb(s.len as u64);
    }
}

impl Default for BinWriter {
    fn default() -> Self {
        Self::new()
    }
}

pub struct BinReader<'a> {
    pub data: &'a [u8],
    pub pos: usize,
}

impl<'a> BinReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    pub fn read_u8(&mut self) -> BsResult<u8> {
        if self.pos >= self.data.len() {
            return Err(BsError::new("BSC-030", "unexpected EOF reading byte"));
        }
        let b = self.data[self.pos];
        self.pos += 1;
        Ok(b)
    }

    pub fn read_bool(&mut self) -> BsResult<bool> {
        Ok(self.read_u8()? != 0)
    }

    pub fn read_uleb(&mut self) -> BsResult<u64> {
        let mut result = 0u64;
        let mut shift = 0u32;
        loop {
            let b = self.read_u8()?;
            result |= ((b & 0x7f) as u64) << shift;
            if (b & 0x80) == 0 {
                return Ok(result);
            }
            shift += 7;
            if shift > 63 {
                return Err(BsError::new("BSC-031", "ULEB128 overflow"));
            }
        }
    }

    pub fn read_sleb(&mut self) -> BsResult<i64> {
        let mut result = 0i64;
        let mut shift = 0u32;
        let mut b;
        loop {
            b = self.read_u8()?;
            result |= ((b & 0x7f) as i64).wrapping_shl(shift);
            shift += 7;
            if (b & 0x80) == 0 {
                break;
            }
            if shift >= 64 {
                return Err(BsError::new("BSC-032", "SLEB128 overflow"));
            }
        }
        if shift < 64 && (b & 0x40) != 0 {
            result |= (!0i64).wrapping_shl(shift);
        }
        Ok(result)
    }

    pub fn read_sleb128(&mut self) -> BsResult<i128> {
        let mut result = 0i128;
        let mut shift = 0u32;
        let mut b;
        loop {
            b = self.read_u8()?;
            result |= ((b & 0x7f) as i128).wrapping_shl(shift);
            shift += 7;
            if (b & 0x80) == 0 {
                break;
            }
            if shift >= 128 {
                return Err(BsError::new("BSC-032", "SLEB128 overflow"));
            }
        }
        if shift < 128 && (b & 0x40) != 0 {
            result |= (!0i128).wrapping_shl(shift);
        }
        Ok(result)
    }

    pub fn read_f64(&mut self) -> BsResult<f64> {
        if self.pos + 8 > self.data.len() {
            return Err(BsError::new("BSC-033", "truncated f64"));
        }
        let v = f64::from_le_bytes(self.data[self.pos..self.pos + 8].try_into().unwrap());
        self.pos += 8;
        Ok(v)
    }

    pub fn read_str(&mut self) -> BsResult<String> {
        let len = self.read_uleb()? as usize;
        if self.pos + len > self.data.len() {
            return Err(BsError::new("BSC-034", "truncated string"));
        }
        let s = String::from_utf8_lossy(&self.data[self.pos..self.pos + len]).into_owned();
        self.pos += len;
        Ok(s)
    }

    pub fn read_bytes(&mut self) -> BsResult<Vec<u8>> {
        let len = self.read_uleb()? as usize;
        if self.pos + len > self.data.len() {
            return Err(BsError::new("BSC-035", "truncated byte vector"));
        }
        let v = self.data[self.pos..self.pos + len].to_vec();
        self.pos += len;
        Ok(v)
    }

    pub fn read_opt<T>(&mut self, f: impl FnOnce(&mut Self) -> BsResult<T>) -> BsResult<Option<T>> {
        if self.read_u8()? != 0 {
            Ok(Some(f(self)?))
        } else {
            Ok(None)
        }
    }

    pub fn read_vec<T>(&mut self, mut f: impl FnMut(&mut Self) -> BsResult<T>) -> BsResult<Vec<T>> {
        let n = self.read_uleb()? as usize;
        let mut out = Vec::with_capacity(n.min(4096));
        for _ in 0..n {
            out.push(f(self)?);
        }
        Ok(out)
    }

    pub fn read_span(&mut self) -> BsResult<Span> {
        let line = self.read_uleb()? as usize;
        let col = self.read_uleb()? as usize;
        let len = self.read_uleb()? as usize;
        Ok(Span::with_len(line, col, len))
    }
}

pub fn encode_type_expr(w: &mut BinWriter, ty: &TypeExpr) {
    match ty {
        TypeExpr::Named(n, args) => {
            w.push_u8(0);
            w.push_str(n);
            w.push_vec(args, encode_type_expr);
        }
        TypeExpr::Unit => w.push_u8(1),
        TypeExpr::Never => w.push_u8(2),
        TypeExpr::Tuple(ts) => {
            w.push_u8(3);
            w.push_vec(ts, encode_type_expr);
        }
        TypeExpr::List(t) => {
            w.push_u8(4);
            encode_type_expr(w, t);
        }
        TypeExpr::Map(k, v) => {
            w.push_u8(5);
            encode_type_expr(w, k);
            encode_type_expr(w, v);
        }
        TypeExpr::Optional(t) => {
            w.push_u8(6);
            encode_type_expr(w, t);
        }
        TypeExpr::Streamed(t) => {
            w.push_u8(7);
            encode_type_expr(w, t);
        }
        TypeExpr::Borrow { mutable, inner } => {
            w.push_u8(8);
            w.push_bool(*mutable);
            encode_type_expr(w, inner);
        }
        TypeExpr::Fn { params, ret, uses } => {
            w.push_u8(9);
            w.push_vec(params, encode_type_expr);
            w.push_opt_box(ret, encode_type_expr);
            w.push_vec(uses, |w, s| w.push_str(s));
        }
    }
}

pub fn decode_type_expr(r: &mut BinReader<'_>) -> BsResult<TypeExpr> {
    Ok(match r.read_u8()? {
        0 => TypeExpr::Named(r.read_str()?, r.read_vec(decode_type_expr)?),
        1 => TypeExpr::Unit,
        2 => TypeExpr::Never,
        3 => TypeExpr::Tuple(r.read_vec(decode_type_expr)?),
        4 => TypeExpr::List(Box::new(decode_type_expr(r)?)),
        5 => TypeExpr::Map(
            Box::new(decode_type_expr(r)?),
            Box::new(decode_type_expr(r)?),
        ),
        6 => TypeExpr::Optional(Box::new(decode_type_expr(r)?)),
        7 => TypeExpr::Streamed(Box::new(decode_type_expr(r)?)),
        8 => TypeExpr::Borrow {
            mutable: r.read_bool()?,
            inner: Box::new(decode_type_expr(r)?),
        },
        9 => TypeExpr::Fn {
            params: r.read_vec(decode_type_expr)?,
            ret: r.read_opt(decode_type_expr)?.map(Box::new),
            uses: r.read_vec(|r| r.read_str())?,
        },
        t => return Err(BsError::new("BSC-036", format!("unknown TypeExpr tag {t}"))),
    })
}

pub fn encode_param(w: &mut BinWriter, p: &Param) {
    w.push_str(&p.name);
    w.push_opt(&p.ty, encode_type_expr);
    w.push_opt(&p.default, encode_expr);
}

pub fn decode_param(r: &mut BinReader<'_>) -> BsResult<Param> {
    Ok(Param {
        name: r.read_str()?,
        ty: r.read_opt(decode_type_expr)?,
        default: r.read_opt(decode_expr)?,
    })
}

pub fn encode_pattern(w: &mut BinWriter, p: &Pattern) {
    match p {
        Pattern::Wildcard => w.push_u8(0),
        Pattern::Ident(s) => {
            w.push_u8(1);
            w.push_str(s);
        }
        Pattern::Literal(e) => {
            w.push_u8(2);
            encode_expr(w, e);
        }
        Pattern::Range {
            start,
            end,
            inclusive,
        } => {
            w.push_u8(3);
            encode_expr(w, start);
            encode_expr(w, end);
            w.push_bool(*inclusive);
        }
        Pattern::Tuple(ps) => {
            w.push_u8(4);
            w.push_vec(ps, encode_pattern);
        }
        Pattern::List(ps) => {
            w.push_u8(5);
            w.push_vec(ps, encode_pattern);
        }
        Pattern::Variant {
            enum_name,
            variant,
            fields,
        } => {
            w.push_u8(6);
            w.push_opt(enum_name, |w, s| w.push_str(s));
            w.push_str(variant);
            w.push_vec(fields, encode_pattern);
        }
        Pattern::Struct { name, fields, rest } => {
            w.push_u8(7);
            w.push_str(name);
            w.push_vec(fields, |w, (k, p)| {
                w.push_str(k);
                encode_pattern(w, p);
            });
            w.push_bool(*rest);
        }
        Pattern::BindAt(n, p) => {
            w.push_u8(8);
            w.push_str(n);
            encode_pattern(w, p);
        }
        Pattern::TypeTest { name, ty } => {
            w.push_u8(9);
            w.push_str(name);
            encode_type_expr(w, ty);
        }
        Pattern::Alt(ps) => {
            w.push_u8(10);
            w.push_vec(ps, encode_pattern);
        }
    }
}

pub fn decode_pattern(r: &mut BinReader<'_>) -> BsResult<Pattern> {
    Ok(match r.read_u8()? {
        0 => Pattern::Wildcard,
        1 => Pattern::Ident(r.read_str()?),
        2 => Pattern::Literal(Box::new(decode_expr(r)?)),
        3 => Pattern::Range {
            start: Box::new(decode_expr(r)?),
            end: Box::new(decode_expr(r)?),
            inclusive: r.read_bool()?,
        },
        4 => Pattern::Tuple(r.read_vec(decode_pattern)?),
        5 => Pattern::List(r.read_vec(decode_pattern)?),
        6 => Pattern::Variant {
            enum_name: r.read_opt(|r| r.read_str())?,
            variant: r.read_str()?,
            fields: r.read_vec(decode_pattern)?,
        },
        7 => Pattern::Struct {
            name: r.read_str()?,
            fields: r.read_vec(|r| Ok((r.read_str()?, decode_pattern(r)?)))?,
            rest: r.read_bool()?,
        },
        8 => Pattern::BindAt(r.read_str()?, Box::new(decode_pattern(r)?)),
        9 => Pattern::TypeTest {
            name: r.read_str()?,
            ty: decode_type_expr(r)?,
        },
        10 => Pattern::Alt(r.read_vec(decode_pattern)?),
        t => return Err(BsError::new("BSC-036", format!("unknown Pattern tag {t}"))),
    })
}

fn encode_binop(op: BinOp) -> u8 {
    match op {
        BinOp::Add => 0,
        BinOp::Sub => 1,
        BinOp::Mul => 2,
        BinOp::Div => 3,
        BinOp::Mod => 4,
        BinOp::Pow => 5,
        BinOp::Eq => 6,
        BinOp::NotEq => 7,
        BinOp::Lt => 8,
        BinOp::LtEq => 9,
        BinOp::Gt => 10,
        BinOp::GtEq => 11,
        BinOp::And => 12,
        BinOp::Or => 13,
        BinOp::Coalesce => 14,
        BinOp::BitAnd => 15,
        BinOp::BitOr => 16,
        BinOp::BitXor => 17,
    }
}

fn decode_binop(v: u8) -> BsResult<BinOp> {
    Ok(match v {
        0 => BinOp::Add,
        1 => BinOp::Sub,
        2 => BinOp::Mul,
        3 => BinOp::Div,
        4 => BinOp::Mod,
        5 => BinOp::Pow,
        6 => BinOp::Eq,
        7 => BinOp::NotEq,
        8 => BinOp::Lt,
        9 => BinOp::LtEq,
        10 => BinOp::Gt,
        11 => BinOp::GtEq,
        12 => BinOp::And,
        13 => BinOp::Or,
        14 => BinOp::Coalesce,
        15 => BinOp::BitAnd,
        16 => BinOp::BitOr,
        17 => BinOp::BitXor,
        _ => return Err(BsError::new("BSC-036", "unknown BinOp")),
    })
}

pub fn encode_expr(w: &mut BinWriter, e: &Expr) {
    w.push_span(e.span);
    match &e.kind {
        ExprKind::Int(v, u) => {
            w.push_u8(0);
            w.push_sleb(*v);
            w.push_opt(u, |w, s| w.push_str(s));
        }
        ExprKind::Float(v, u) => {
            w.push_u8(1);
            w.push_f64(*v);
            w.push_opt(u, |w, s| w.push_str(s));
        }
        ExprKind::Decimal(v, u) => {
            w.push_u8(2);
            w.push_str(v);
            w.push_opt(u, |w, s| w.push_str(s));
        }
        ExprKind::Bool(b) => {
            w.push_u8(3);
            w.push_bool(*b);
        }
        ExprKind::Char(c) => {
            w.push_u8(4);
            w.push_uleb(*c as u64);
        }
        ExprKind::Str(parts) => {
            w.push_u8(5);
            w.push_vec(parts, |w, p| match p {
                StrInterpPart::Literal(s) => {
                    w.push_u8(0);
                    w.push_str(s);
                }
                StrInterpPart::Expr(ex) => {
                    w.push_u8(1);
                    encode_expr(w, ex);
                }
            });
        }
        ExprKind::RawStr(s) => {
            w.push_u8(6);
            w.push_str(s);
        }
        ExprKind::Bytes(bs) => {
            w.push_u8(7);
            w.push_bytes(bs);
        }
        ExprKind::UnitLit => w.push_u8(8),
        ExprKind::Ident(s) => {
            w.push_u8(9);
            w.push_str(s);
        }
        ExprKind::TokenRef { group, name } => {
            w.push_u8(10);
            w.push_str(group);
            w.push_str(name);
        }
        ExprKind::List(xs) => {
            w.push_u8(11);
            w.push_vec(xs, encode_expr);
        }
        ExprKind::Tuple(xs) => {
            w.push_u8(12);
            w.push_vec(xs, encode_expr);
        }
        ExprKind::Map(es) => {
            w.push_u8(13);
            w.push_vec(es, |w, (k, v)| {
                encode_expr(w, k);
                encode_expr(w, v);
            });
        }
        ExprKind::StructLit { name, fields } => {
            w.push_u8(14);
            w.push_str(name);
            w.push_vec(fields, |w, (k, v)| {
                w.push_str(k);
                encode_expr(w, v);
            });
        }
        ExprKind::Field { expr, name } => {
            w.push_u8(15);
            encode_expr(w, expr);
            w.push_str(name);
        }
        ExprKind::Index { expr, index } => {
            w.push_u8(16);
            encode_expr(w, expr);
            encode_expr(w, index);
        }
        ExprKind::Call {
            callee,
            type_args,
            args,
        } => {
            w.push_u8(17);
            encode_expr(w, callee);
            w.push_vec(type_args, encode_type_expr);
            w.push_vec(args, |w, a| {
                w.push_opt(&a.name, |w, s| w.push_str(s));
                encode_expr(w, &a.value);
            });
        }
        ExprKind::MethodCall {
            expr,
            method,
            type_args,
            args,
        } => {
            w.push_u8(18);
            encode_expr(w, expr);
            w.push_str(method);
            w.push_vec(type_args, encode_type_expr);
            w.push_vec(args, |w, a| {
                w.push_opt(&a.name, |w, s| w.push_str(s));
                encode_expr(w, &a.value);
            });
        }
        ExprKind::Binary { op, left, right } => {
            w.push_u8(19);
            w.push_u8(encode_binop(*op));
            encode_expr(w, left);
            encode_expr(w, right);
        }
        ExprKind::Unary { op, expr } => {
            w.push_u8(20);
            w.push_u8(match op {
                UnaryOp::Neg => 0,
                UnaryOp::Not => 1,
                UnaryOp::Bnot => 2,
                UnaryOp::Borrow => 3,
                UnaryOp::BorrowMut => 4,
            });
            encode_expr(w, expr);
        }
        ExprKind::Assign { op, target, value } => {
            w.push_u8(21);
            w.push_u8(match op {
                AssignOp::Assign => 0,
                AssignOp::AddAssign => 1,
                AssignOp::SubAssign => 2,
                AssignOp::MulAssign => 3,
                AssignOp::DivAssign => 4,
                AssignOp::CoalesceAssign => 5,
            });
            encode_expr(w, target);
            encode_expr(w, value);
        }
        ExprKind::Try(inner) => {
            w.push_u8(22);
            encode_expr(w, inner);
        }
        ExprKind::Ternary {
            cond,
            then_expr,
            else_expr,
        } => {
            w.push_u8(23);
            encode_expr(w, cond);
            encode_expr(w, then_expr);
            encode_expr(w, else_expr);
        }
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            w.push_u8(24);
            encode_expr(w, cond);
            encode_expr(w, then_branch);
            w.push_opt_box(else_branch, encode_expr);
        }
        ExprKind::IfLet {
            pattern,
            expr,
            then_block,
            else_branch,
        } => {
            w.push_u8(25);
            encode_pattern(w, pattern);
            encode_expr(w, expr);
            encode_block(w, then_block);
            w.push_opt_box(else_branch, encode_expr);
        }
        ExprKind::Match { expr, arms } => {
            w.push_u8(26);
            encode_expr(w, expr);
            w.push_vec(arms, |w, a| {
                encode_pattern(w, &a.pattern);
                w.push_opt(&a.guard, encode_expr);
                encode_expr(w, &a.body);
            });
        }
        ExprKind::Closure {
            is_async,
            params,
            body,
        } => {
            w.push_u8(27);
            w.push_bool(*is_async);
            w.push_vec(params, encode_param);
            encode_expr(w, body);
        }
        ExprKind::Block(b) => {
            w.push_u8(28);
            encode_block(w, b);
        }
        ExprKind::Range {
            start,
            end,
            inclusive,
        } => {
            w.push_u8(29);
            encode_expr(w, start);
            encode_expr(w, end);
            w.push_bool(*inclusive);
        }
        ExprKind::Transaction(b) => {
            w.push_u8(30);
            encode_block(w, b);
        }
        ExprKind::Handle { cap, handler, body } => {
            w.push_u8(31);
            w.push_str(cap);
            encode_expr(w, handler);
            encode_block(w, body);
        }
        ExprKind::Declassify { tier, expr, why } => {
            w.push_u8(32);
            w.push_opt(tier, |w, s| w.push_str(s));
            encode_expr(w, expr);
            w.push_opt(why, |w, s| w.push_str(s));
        }
        ExprKind::Start(e) => {
            w.push_u8(33);
            encode_expr(w, e);
        }
        ExprKind::Await(e) => {
            w.push_u8(34);
            encode_expr(w, e);
        }
        ExprKind::Query { vars, rel, args } => {
            w.push_u8(35);
            w.push_vec(vars, |w, s| w.push_str(s));
            w.push_str(rel);
            w.push_vec(args, encode_expr);
        }
        ExprKind::Grad { func, at } => {
            w.push_u8(36);
            encode_expr(w, func);
            w.push_opt_box(at, encode_expr);
        }
        ExprKind::Panic(e) => {
            w.push_u8(37);
            encode_expr(w, e);
        }
    }
}

pub fn decode_expr(r: &mut BinReader<'_>) -> BsResult<Expr> {
    let span = r.read_span()?;
    let tag = r.read_u8()?;
    let kind = match tag {
        0 => ExprKind::Int(r.read_sleb()?, r.read_opt(|r| r.read_str())?),
        1 => ExprKind::Float(r.read_f64()?, r.read_opt(|r| r.read_str())?),
        2 => ExprKind::Decimal(r.read_str()?, r.read_opt(|r| r.read_str())?),
        3 => ExprKind::Bool(r.read_bool()?),
        4 => {
            let code = r.read_uleb()? as u32;
            ExprKind::Char(char::from_u32(code).unwrap_or('\u{FFFD}'))
        }
        5 => ExprKind::Str(r.read_vec(|r| {
            Ok(if r.read_u8()? == 0 {
                StrInterpPart::Literal(r.read_str()?)
            } else {
                StrInterpPart::Expr(decode_expr(r)?)
            })
        })?),
        6 => ExprKind::RawStr(r.read_str()?),
        7 => ExprKind::Bytes(r.read_bytes()?),
        8 => ExprKind::UnitLit,
        9 => ExprKind::Ident(r.read_str()?),
        10 => ExprKind::TokenRef {
            group: r.read_str()?,
            name: r.read_str()?,
        },
        11 => ExprKind::List(r.read_vec(decode_expr)?),
        12 => ExprKind::Tuple(r.read_vec(decode_expr)?),
        13 => ExprKind::Map(r.read_vec(|r| Ok((decode_expr(r)?, decode_expr(r)?)))?),
        14 => ExprKind::StructLit {
            name: r.read_str()?,
            fields: r.read_vec(|r| Ok((r.read_str()?, decode_expr(r)?)))?,
        },
        15 => ExprKind::Field {
            expr: Box::new(decode_expr(r)?),
            name: r.read_str()?,
        },
        16 => ExprKind::Index {
            expr: Box::new(decode_expr(r)?),
            index: Box::new(decode_expr(r)?),
        },
        17 => ExprKind::Call {
            callee: Box::new(decode_expr(r)?),
            type_args: r.read_vec(decode_type_expr)?,
            args: r.read_vec(|r| {
                Ok(Arg {
                    name: r.read_opt(|r| r.read_str())?,
                    value: decode_expr(r)?,
                })
            })?,
        },
        18 => ExprKind::MethodCall {
            expr: Box::new(decode_expr(r)?),
            method: r.read_str()?,
            type_args: r.read_vec(decode_type_expr)?,
            args: r.read_vec(|r| {
                Ok(Arg {
                    name: r.read_opt(|r| r.read_str())?,
                    value: decode_expr(r)?,
                })
            })?,
        },
        19 => {
            let op = decode_binop(r.read_u8()?)?;
            ExprKind::Binary {
                op,
                left: Box::new(decode_expr(r)?),
                right: Box::new(decode_expr(r)?),
            }
        }
        20 => {
            let op = match r.read_u8()? {
                0 => UnaryOp::Neg,
                1 => UnaryOp::Not,
                2 => UnaryOp::Bnot,
                3 => UnaryOp::Borrow,
                4 => UnaryOp::BorrowMut,
                _ => return Err(BsError::new("BSC-036", "unknown UnaryOp")),
            };
            ExprKind::Unary {
                op,
                expr: Box::new(decode_expr(r)?),
            }
        }
        21 => {
            let op = match r.read_u8()? {
                0 => AssignOp::Assign,
                1 => AssignOp::AddAssign,
                2 => AssignOp::SubAssign,
                3 => AssignOp::MulAssign,
                4 => AssignOp::DivAssign,
                5 => AssignOp::CoalesceAssign,
                _ => return Err(BsError::new("BSC-036", "unknown AssignOp")),
            };
            ExprKind::Assign {
                op,
                target: Box::new(decode_expr(r)?),
                value: Box::new(decode_expr(r)?),
            }
        }
        22 => ExprKind::Try(Box::new(decode_expr(r)?)),
        23 => ExprKind::Ternary {
            cond: Box::new(decode_expr(r)?),
            then_expr: Box::new(decode_expr(r)?),
            else_expr: Box::new(decode_expr(r)?),
        },
        24 => ExprKind::If {
            cond: Box::new(decode_expr(r)?),
            then_branch: Box::new(decode_expr(r)?),
            else_branch: r.read_opt(decode_expr)?.map(Box::new),
        },
        25 => ExprKind::IfLet {
            pattern: decode_pattern(r)?,
            expr: Box::new(decode_expr(r)?),
            then_block: decode_block(r)?,
            else_branch: r.read_opt(decode_expr)?.map(Box::new),
        },
        26 => ExprKind::Match {
            expr: Box::new(decode_expr(r)?),
            arms: r.read_vec(|r| {
                Ok(MatchArm {
                    pattern: decode_pattern(r)?,
                    guard: r.read_opt(decode_expr)?,
                    body: decode_expr(r)?,
                })
            })?,
        },
        27 => ExprKind::Closure {
            is_async: r.read_bool()?,
            params: r.read_vec(decode_param)?,
            body: Box::new(decode_expr(r)?),
        },
        28 => ExprKind::Block(decode_block(r)?),
        29 => ExprKind::Range {
            start: Box::new(decode_expr(r)?),
            end: Box::new(decode_expr(r)?),
            inclusive: r.read_bool()?,
        },
        30 => ExprKind::Transaction(decode_block(r)?),
        31 => ExprKind::Handle {
            cap: r.read_str()?,
            handler: Box::new(decode_expr(r)?),
            body: decode_block(r)?,
        },
        32 => ExprKind::Declassify {
            tier: r.read_opt(|r| r.read_str())?,
            expr: Box::new(decode_expr(r)?),
            why: r.read_opt(|r| r.read_str())?,
        },
        33 => ExprKind::Start(Box::new(decode_expr(r)?)),
        34 => ExprKind::Await(Box::new(decode_expr(r)?)),
        35 => ExprKind::Query {
            vars: r.read_vec(|r| r.read_str())?,
            rel: r.read_str()?,
            args: r.read_vec(decode_expr)?,
        },
        36 => ExprKind::Grad {
            func: Box::new(decode_expr(r)?),
            at: r.read_opt(decode_expr)?.map(Box::new),
        },
        37 => ExprKind::Panic(Box::new(decode_expr(r)?)),
        _ => {
            return Err(BsError::new(
                "BSC-036",
                format!("unknown ExprKind tag {tag}"),
            ))
        }
    };
    Ok(Expr::new(kind, span))
}

pub fn encode_block(w: &mut BinWriter, b: &Block) {
    w.push_span(b.span);
    w.push_vec(&b.stmts, encode_stmt);
    w.push_opt_box(&b.tail, encode_expr);
}

pub fn decode_block(r: &mut BinReader<'_>) -> BsResult<Block> {
    let span = r.read_span()?;
    let stmts = r.read_vec(decode_stmt)?;
    let tail = r.read_opt(decode_expr)?.map(Box::new);
    Ok(Block { stmts, tail, span })
}

pub fn encode_stmt(w: &mut BinWriter, s: &Stmt) {
    match s {
        Stmt::Let {
            mutable,
            name,
            ty,
            value,
            span,
        } => {
            w.push_u8(0);
            w.push_bool(*mutable);
            w.push_str(name);
            w.push_opt(ty, encode_type_expr);
            encode_expr(w, value);
            w.push_span(*span);
        }
        Stmt::State {
            name,
            ty,
            tier,
            value,
            span,
        } => {
            w.push_u8(1);
            w.push_str(name);
            w.push_opt(ty, encode_type_expr);
            w.push_opt(tier, |w, s| w.push_str(s));
            encode_expr(w, value);
            w.push_span(*span);
        }
        Stmt::Derived {
            name,
            ty,
            body,
            span,
        } => {
            w.push_u8(2);
            w.push_str(name);
            w.push_opt(ty, encode_type_expr);
            encode_expr(w, body);
            w.push_span(*span);
        }
        Stmt::Effect {
            deps,
            when_cond,
            body,
            span,
        } => {
            w.push_u8(3);
            w.push_vec(deps, |w, s| w.push_str(s));
            w.push_opt(when_cond, encode_expr);
            encode_block(w, body);
            w.push_span(*span);
        }
        Stmt::OnHandler {
            hook,
            args,
            when_cond,
            body,
            span,
        } => {
            w.push_u8(4);
            w.push_str(hook);
            w.push_vec(args, |w, s| w.push_str(s));
            w.push_opt(when_cond, encode_expr);
            encode_block(w, body);
            w.push_span(*span);
        }
        Stmt::Return(e, sp) => {
            w.push_u8(5);
            w.push_opt(e, encode_expr);
            w.push_span(*sp);
        }
        Stmt::Break(l, sp) => {
            w.push_u8(6);
            w.push_opt(l, |w, s| w.push_str(s));
            w.push_span(*sp);
        }
        Stmt::Continue(sp) => {
            w.push_u8(7);
            w.push_span(*sp);
        }
        Stmt::For {
            pattern,
            iter,
            key,
            is_await,
            body,
            span,
        } => {
            w.push_u8(8);
            encode_pattern(w, pattern);
            encode_expr(w, iter);
            w.push_opt(key, encode_expr);
            w.push_bool(*is_await);
            encode_block(w, body);
            w.push_span(*span);
        }
        Stmt::While {
            pattern,
            cond,
            body,
            span,
        } => {
            w.push_u8(9);
            w.push_opt(pattern, encode_pattern);
            encode_expr(w, cond);
            encode_block(w, body);
            w.push_span(*span);
        }
        Stmt::Loop { label, body, span } => {
            w.push_u8(10);
            w.push_opt(label, |w, s| w.push_str(s));
            encode_block(w, body);
            w.push_span(*span);
        }
        Stmt::Transaction { body, span } => {
            w.push_u8(11);
            encode_block(w, body);
            w.push_span(*span);
        }
        Stmt::Handle {
            cap,
            handler,
            body,
            span,
        } => {
            w.push_u8(12);
            w.push_str(cap);
            encode_expr(w, handler);
            encode_block(w, body);
            w.push_span(*span);
        }
        Stmt::HandleComponent {
            target,
            withs,
            span,
        } => {
            w.push_u8(13);
            encode_expr(w, target);
            w.push_vec(withs, encode_expr);
            w.push_span(*span);
        }
        Stmt::Attest {
            expr,
            as_label,
            evidence,
            audit,
            span,
        } => {
            w.push_u8(14);
            encode_expr(w, expr);
            w.push_str(as_label);
            w.push_opt(evidence, encode_expr);
            w.push_opt(audit, encode_expr);
            w.push_span(*span);
        }
        Stmt::ExpectValidationError { body, span } => {
            w.push_u8(15);
            encode_block(w, body);
            w.push_span(*span);
        }
        Stmt::RelDecl(r) => {
            w.push_u8(16);
            encode_rel_def(w, r);
        }
        Stmt::Expr(e) => {
            w.push_u8(17);
            encode_expr(w, e);
        }
    }
}

pub fn decode_stmt(r: &mut BinReader<'_>) -> BsResult<Stmt> {
    Ok(match r.read_u8()? {
        0 => Stmt::Let {
            mutable: r.read_bool()?,
            name: r.read_str()?,
            ty: r.read_opt(decode_type_expr)?,
            value: decode_expr(r)?,
            span: r.read_span()?,
        },
        1 => Stmt::State {
            name: r.read_str()?,
            ty: r.read_opt(decode_type_expr)?,
            tier: r.read_opt(|r| r.read_str())?,
            value: decode_expr(r)?,
            span: r.read_span()?,
        },
        2 => Stmt::Derived {
            name: r.read_str()?,
            ty: r.read_opt(decode_type_expr)?,
            body: decode_expr(r)?,
            span: r.read_span()?,
        },
        3 => Stmt::Effect {
            deps: r.read_vec(|r| r.read_str())?,
            when_cond: r.read_opt(decode_expr)?,
            body: decode_block(r)?,
            span: r.read_span()?,
        },
        4 => Stmt::OnHandler {
            hook: r.read_str()?,
            args: r.read_vec(|r| r.read_str())?,
            when_cond: r.read_opt(decode_expr)?,
            body: decode_block(r)?,
            span: r.read_span()?,
        },
        5 => Stmt::Return(r.read_opt(decode_expr)?, r.read_span()?),
        6 => Stmt::Break(r.read_opt(|r| r.read_str())?, r.read_span()?),
        7 => Stmt::Continue(r.read_span()?),
        8 => Stmt::For {
            pattern: decode_pattern(r)?,
            iter: decode_expr(r)?,
            key: r.read_opt(decode_expr)?,
            is_await: r.read_bool()?,
            body: decode_block(r)?,
            span: r.read_span()?,
        },
        9 => Stmt::While {
            pattern: r.read_opt(decode_pattern)?,
            cond: decode_expr(r)?,
            body: decode_block(r)?,
            span: r.read_span()?,
        },
        10 => Stmt::Loop {
            label: r.read_opt(|r| r.read_str())?,
            body: decode_block(r)?,
            span: r.read_span()?,
        },
        11 => Stmt::Transaction {
            body: decode_block(r)?,
            span: r.read_span()?,
        },
        12 => Stmt::Handle {
            cap: r.read_str()?,
            handler: decode_expr(r)?,
            body: decode_block(r)?,
            span: r.read_span()?,
        },
        13 => Stmt::HandleComponent {
            target: decode_expr(r)?,
            withs: r.read_vec(decode_expr)?,
            span: r.read_span()?,
        },
        14 => Stmt::Attest {
            expr: decode_expr(r)?,
            as_label: r.read_str()?,
            evidence: r.read_opt(decode_expr)?,
            audit: r.read_opt(decode_expr)?,
            span: r.read_span()?,
        },
        15 => Stmt::ExpectValidationError {
            body: decode_block(r)?,
            span: r.read_span()?,
        },
        16 => Stmt::RelDecl(Box::new(decode_rel_def(r)?)),
        17 => Stmt::Expr(decode_expr(r)?),
        t => return Err(BsError::new("BSC-036", format!("unknown Stmt tag {t}"))),
    })
}

pub fn encode_rel_def(w: &mut BinWriter, rel: &RelDef) {
    w.push_str(&rel.name);
    w.push_vec(&rel.params, |w, (n, t)| {
        w.push_str(n);
        w.push_opt(t, encode_type_expr);
    });
    match &rel.kind {
        RelKind::Extensional(e) => {
            w.push_u8(0);
            encode_expr(w, e);
        }
        RelKind::Intensional { head_args, body } => {
            w.push_u8(1);
            w.push_vec(head_args, encode_expr);
            w.push_vec(body, |w, a| match a {
                RelAtom::Pos { name, args } => {
                    w.push_u8(0);
                    w.push_str(name);
                    w.push_vec(args, encode_expr);
                }
                RelAtom::Neg { name, args } => {
                    w.push_u8(1);
                    w.push_str(name);
                    w.push_vec(args, encode_expr);
                }
                RelAtom::Filter(e) => {
                    w.push_u8(2);
                    encode_expr(w, e);
                }
            });
        }
    }
    w.push_opt(&rel.aggregate, |w, a| {
        w.push_str(&a.field);
        w.push_str(&a.op);
        w.push_bool(a.monotone);
        w.push_bool(a.nonmonotone);
        w.push_bool(a.support_index);
    });
    w.push_span(rel.span);
}

pub fn decode_rel_def(r: &mut BinReader<'_>) -> BsResult<RelDef> {
    let name = r.read_str()?;
    let params = r.read_vec(|r| Ok((r.read_str()?, r.read_opt(decode_type_expr)?)))?;
    let kind = match r.read_u8()? {
        0 => RelKind::Extensional(decode_expr(r)?),
        1 => {
            let head_args = r.read_vec(decode_expr)?;
            let body = r.read_vec(|r| {
                Ok(match r.read_u8()? {
                    0 => RelAtom::Pos {
                        name: r.read_str()?,
                        args: r.read_vec(decode_expr)?,
                    },
                    1 => RelAtom::Neg {
                        name: r.read_str()?,
                        args: r.read_vec(decode_expr)?,
                    },
                    2 => RelAtom::Filter(decode_expr(r)?),
                    _ => return Err(BsError::new("BSC-036", "unknown RelAtom")),
                })
            })?;
            RelKind::Intensional { head_args, body }
        }
        _ => return Err(BsError::new("BSC-036", "unknown RelKind")),
    };
    let aggregate = r.read_opt(|r| {
        Ok(RelAggregate {
            field: r.read_str()?,
            op: r.read_str()?,
            monotone: r.read_bool()?,
            nonmonotone: r.read_bool()?,
            support_index: r.read_bool()?,
        })
    })?;
    let span = r.read_span()?;
    Ok(RelDef {
        name,
        params,
        kind,
        aggregate,
        span,
    })
}

pub fn encode_import_decl(w: &mut BinWriter, imp: &ImportDecl) {
    w.push_str(&imp.from);
    w.push_span(imp.span);
    match &imp.kind {
        ImportKind::Default(s) => {
            w.push_u8(0);
            w.push_str(s);
        }
        ImportKind::Namespace(s) => {
            w.push_u8(1);
            w.push_str(s);
        }
        ImportKind::Named(items) => {
            w.push_u8(2);
            w.push_vec(items, |w, it| {
                w.push_str(&it.name);
                w.push_opt(&it.alias, |w, s| w.push_str(s));
                w.push_bool(it.is_type);
            });
        }
    }
}

pub fn decode_import_decl(r: &mut BinReader<'_>) -> BsResult<ImportDecl> {
    let from = r.read_str()?;
    let span = r.read_span()?;
    let kind = match r.read_u8()? {
        0 => ImportKind::Default(r.read_str()?),
        1 => ImportKind::Namespace(r.read_str()?),
        2 => ImportKind::Named(r.read_vec(|r| {
            Ok(ImportItem {
                name: r.read_str()?,
                alias: r.read_opt(|r| r.read_str())?,
                is_type: r.read_bool()?,
            })
        })?),
        _ => return Err(BsError::new("BSC-036", "unknown ImportKind")),
    };
    Ok(ImportDecl { kind, from, span })
}

pub fn encode_compiled_pat(w: &mut BinWriter, pat: &CompiledPat) {
    match pat {
        CompiledPat::Wildcard => w.push_u8(0),
        CompiledPat::Bind(t) => {
            w.push_u8(1);
            w.push_uleb(*t as u64);
        }
        CompiledPat::BindAnd { target, inner } => {
            w.push_u8(2);
            w.push_uleb(*target as u64);
            encode_compiled_pat(w, inner);
        }
        CompiledPat::LiteralChunk(cid) => {
            w.push_u8(3);
            w.push_uleb(*cid as u64);
        }
        CompiledPat::Range {
            start_chunk,
            end_chunk,
            inclusive,
        } => {
            w.push_u8(4);
            w.push_uleb(*start_chunk as u64);
            w.push_uleb(*end_chunk as u64);
            w.push_bool(*inclusive);
        }
        CompiledPat::Tuple(ps) => {
            w.push_u8(5);
            w.push_vec(ps, encode_compiled_pat);
        }
        CompiledPat::List(ps) => {
            w.push_u8(6);
            w.push_vec(ps, encode_compiled_pat);
        }
        CompiledPat::Variant {
            enum_name,
            variant,
            fields,
        } => {
            w.push_u8(7);
            w.push_opt(enum_name, |w, s| w.push_str(s));
            w.push_str(variant);
            w.push_vec(fields, encode_compiled_pat);
        }
        CompiledPat::Struct { name, fields, rest } => {
            w.push_u8(8);
            w.push_str(name);
            w.push_vec(fields, |w, (k, p)| {
                w.push_str(k);
                encode_compiled_pat(w, p);
            });
            w.push_bool(*rest);
        }
        CompiledPat::TypeTest { target, ty } => {
            w.push_u8(9);
            w.push_uleb(*target as u64);
            encode_type_expr(w, ty);
        }
        CompiledPat::Alt(ps) => {
            w.push_u8(10);
            w.push_vec(ps, encode_compiled_pat);
        }
    }
}

pub fn decode_compiled_pat(r: &mut BinReader<'_>) -> BsResult<CompiledPat> {
    Ok(match r.read_u8()? {
        0 => CompiledPat::Wildcard,
        1 => CompiledPat::Bind(r.read_uleb()? as u16),
        2 => CompiledPat::BindAnd {
            target: r.read_uleb()? as u16,
            inner: Box::new(decode_compiled_pat(r)?),
        },
        3 => CompiledPat::LiteralChunk(r.read_uleb()? as usize),
        4 => CompiledPat::Range {
            start_chunk: r.read_uleb()? as usize,
            end_chunk: r.read_uleb()? as usize,
            inclusive: r.read_bool()?,
        },
        5 => CompiledPat::Tuple(r.read_vec(decode_compiled_pat)?),
        6 => CompiledPat::List(r.read_vec(decode_compiled_pat)?),
        7 => CompiledPat::Variant {
            enum_name: r.read_opt(|r| r.read_str())?,
            variant: r.read_str()?,
            fields: r.read_vec(decode_compiled_pat)?,
        },
        8 => CompiledPat::Struct {
            name: r.read_str()?,
            fields: r.read_vec(|r| Ok((r.read_str()?, decode_compiled_pat(r)?)))?,
            rest: r.read_bool()?,
        },
        9 => CompiledPat::TypeTest {
            target: r.read_uleb()? as u16,
            ty: decode_type_expr(r)?,
        },
        10 => CompiledPat::Alt(r.read_vec(decode_compiled_pat)?),
        _ => return Err(BsError::new("BSC-036", "unknown CompiledPat")),
    })
}

pub fn encode_style_item(w: &mut BinWriter, s: &CompiledStyleItemDesc) {
    match s {
        CompiledStyleItemDesc::Prop { name, value_chunk } => {
            w.push_u8(0);
            w.push_str(name);
            w.push_uleb(*value_chunk as u64);
        }
        CompiledStyleItemDesc::When { cond, props } => {
            w.push_u8(1);
            w.push_str(cond);
            w.push_vec(props, |w, (k, v)| {
                w.push_str(k);
                w.push_uleb(*v as u64);
            });
        }
        CompiledStyleItemDesc::Rule(rule) => {
            w.push_u8(2);
            w.push_str(&rule.selector);
            w.push_vec(&rule.props, |w, (k, v)| {
                w.push_str(k);
                w.push_uleb(*v as u64);
            });
            w.push_vec(&rule.whens, |w, (c, ps)| {
                w.push_str(c);
                w.push_vec(ps, |w, (k, v)| {
                    w.push_str(k);
                    w.push_uleb(*v as u64);
                });
            });
            w.push_vec(&rule.uses, encode_named_args);
        }
        CompiledStyleItemDesc::Env { conds, rules } => {
            w.push_u8(3);
            w.push_vec(conds, |w, c| w.push_str(c));
            w.push_vec(rules, encode_style_item);
        }
        CompiledStyleItemDesc::Use { name, args } => {
            w.push_u8(4);
            encode_named_args(w, &(name.clone(), args.clone()));
        }
    }
}

pub fn decode_style_item(r: &mut BinReader<'_>) -> BsResult<CompiledStyleItemDesc> {
    Ok(match r.read_u8()? {
        0 => CompiledStyleItemDesc::Prop {
            name: r.read_str()?,
            value_chunk: r.read_uleb()? as usize,
        },
        1 => CompiledStyleItemDesc::When {
            cond: r.read_str()?,
            props: r.read_vec(|r| Ok((r.read_str()?, r.read_uleb()? as usize)))?,
        },
        2 => CompiledStyleItemDesc::Rule(CompiledStyleRuleDesc {
            selector: r.read_str()?,
            props: r.read_vec(|r| Ok((r.read_str()?, r.read_uleb()? as usize)))?,
            whens: r.read_vec(|r| {
                Ok((
                    r.read_str()?,
                    r.read_vec(|r| Ok((r.read_str()?, r.read_uleb()? as usize)))?,
                ))
            })?,
            uses: r.read_vec(decode_named_args)?,
        }),
        3 => CompiledStyleItemDesc::Env {
            conds: r.read_vec(|r| r.read_str())?,
            rules: r.read_vec(decode_style_item)?,
        },
        4 => {
            let (name, args) = decode_named_args(r)?;
            CompiledStyleItemDesc::Use { name, args }
        }
        _ => return Err(BsError::new("BSC-036", "unknown CompiledStyleItemDesc")),
    })
}

fn encode_named_args(w: &mut BinWriter, entry: &(String, Vec<(Option<String>, usize)>)) {
    w.push_str(&entry.0);
    w.push_vec(&entry.1, |w, (k, cid)| {
        w.push_opt(k, |w, s| w.push_str(s));
        w.push_uleb(*cid as u64);
    });
}

fn decode_named_args(r: &mut BinReader<'_>) -> BsResult<(String, Vec<(Option<String>, usize)>)> {
    let name = r.read_str()?;
    let args = r.read_vec(|r| Ok((r.read_opt(|r| r.read_str())?, r.read_uleb()? as usize)))?;
    Ok((name, args))
}

pub fn encode_view_node(w: &mut BinWriter, n: &CompiledViewNodeDesc) {
    match n {
        CompiledViewNodeDesc::Element {
            tag,
            classes,
            inline_props,
            text_chunk,
            dynamic_props,
            bindings,
            events,
            children,
            uses,
        } => {
            w.push_u8(0);
            w.push_str(tag);
            w.push_vec(classes, |w, c| w.push_str(c));
            w.push_vec(inline_props, |w, (k, c)| {
                w.push_str(k);
                w.push_uleb(*c as u64);
            });
            w.push_opt(text_chunk, |w, c| w.push_uleb(*c as u64));
            w.push_vec(dynamic_props, |w, (k, c)| {
                w.push_str(k);
                w.push_uleb(*c as u64);
            });
            w.push_vec(bindings, |w, b| {
                w.push_str(&b.prop_name);
                w.push_uleb(b.getter_chunk as u64);
                w.push_opt(&b.setter_chunk, |w, c| w.push_uleb(*c as u64));
            });
            w.push_vec(events, |w, ev| {
                w.push_str(&ev.hook);
                w.push_vec(&ev.modifiers, |w, m| w.push_str(m));
                w.push_uleb(ev.handler_chunk as u64);
            });
            w.push_vec(children, encode_view_node);
            w.push_vec(uses, encode_named_args);
        }
        CompiledViewNodeDesc::For {
            match_site,
            iter_chunk,
            key_chunk,
            body,
        } => {
            w.push_u8(1);
            w.push_uleb(*match_site as u64);
            w.push_uleb(*iter_chunk as u64);
            w.push_opt(key_chunk, |w, c| w.push_uleb(*c as u64));
            w.push_vec(body, encode_view_node);
        }
        CompiledViewNodeDesc::If {
            cond_chunk,
            then_nodes,
            else_nodes,
        } => {
            w.push_u8(2);
            w.push_uleb(*cond_chunk as u64);
            w.push_vec(then_nodes, encode_view_node);
            w.push_vec(else_nodes, encode_view_node);
        }
        CompiledViewNodeDesc::Match { expr_chunk, arms } => {
            w.push_u8(3);
            w.push_uleb(*expr_chunk as u64);
            w.push_vec(arms, |w, (ms, body)| {
                w.push_opt(ms, |w, m| w.push_uleb(*m as u64));
                w.push_vec(body, encode_view_node);
            });
        }
        CompiledViewNodeDesc::Use {
            name,
            args,
            children,
        } => {
            w.push_u8(4);
            encode_named_args(w, &(name.clone(), args.clone()));
            w.push_vec(children, encode_view_node);
        }
        CompiledViewNodeDesc::Text { expr_chunk } => {
            w.push_u8(5);
            w.push_uleb(*expr_chunk as u64);
        }
        CompiledViewNodeDesc::Let {
            mutable,
            name,
            value_chunk,
        } => {
            w.push_u8(6);
            w.push_bool(*mutable);
            w.push_str(name);
            w.push_uleb(*value_chunk as u64);
        }
        CompiledViewNodeDesc::Slot { name, fallback } => {
            w.push_u8(7);
            w.push_opt(name, |w, s| w.push_str(s));
            w.push_vec(fallback, encode_view_node);
        }
    }
}

pub fn decode_view_node(r: &mut BinReader<'_>) -> BsResult<CompiledViewNodeDesc> {
    Ok(match r.read_u8()? {
        0 => CompiledViewNodeDesc::Element {
            tag: r.read_str()?,
            classes: r.read_vec(|r| r.read_str())?,
            inline_props: r.read_vec(|r| Ok((r.read_str()?, r.read_uleb()? as usize)))?,
            text_chunk: r.read_opt(|r| Ok(r.read_uleb()? as usize))?,
            dynamic_props: r.read_vec(|r| Ok((r.read_str()?, r.read_uleb()? as usize)))?,
            bindings: r.read_vec(|r| {
                Ok(CompiledViewBindDesc {
                    prop_name: r.read_str()?,
                    getter_chunk: r.read_uleb()? as usize,
                    setter_chunk: r.read_opt(|r| Ok(r.read_uleb()? as usize))?,
                })
            })?,
            events: r.read_vec(|r| {
                Ok(CompiledViewEventDesc {
                    hook: r.read_str()?,
                    modifiers: r.read_vec(|r| r.read_str())?,
                    handler_chunk: r.read_uleb()? as usize,
                })
            })?,
            children: r.read_vec(decode_view_node)?,
            uses: r.read_vec(decode_named_args)?,
        },
        1 => CompiledViewNodeDesc::For {
            match_site: r.read_uleb()? as usize,
            iter_chunk: r.read_uleb()? as usize,
            key_chunk: r.read_opt(|r| Ok(r.read_uleb()? as usize))?,
            body: r.read_vec(decode_view_node)?,
        },
        2 => CompiledViewNodeDesc::If {
            cond_chunk: r.read_uleb()? as usize,
            then_nodes: r.read_vec(decode_view_node)?,
            else_nodes: r.read_vec(decode_view_node)?,
        },
        3 => CompiledViewNodeDesc::Match {
            expr_chunk: r.read_uleb()? as usize,
            arms: r.read_vec(|r| {
                Ok((
                    r.read_opt(|r| Ok(r.read_uleb()? as usize))?,
                    r.read_vec(decode_view_node)?,
                ))
            })?,
        },
        4 => {
            let (name, args) = decode_named_args(r)?;
            let children = r.read_vec(decode_view_node)?;
            CompiledViewNodeDesc::Use {
                name,
                args,
                children,
            }
        }
        5 => CompiledViewNodeDesc::Text {
            expr_chunk: r.read_uleb()? as usize,
        },
        6 => CompiledViewNodeDesc::Let {
            mutable: r.read_bool()?,
            name: r.read_str()?,
            value_chunk: r.read_uleb()? as usize,
        },
        7 => CompiledViewNodeDesc::Slot {
            name: r.read_opt(|r| r.read_str())?,
            fallback: r.read_vec(decode_view_node)?,
        },
        _ => return Err(BsError::new("BSC-036", "unknown CompiledViewNodeDesc")),
    })
}

pub fn encode_component(w: &mut BinWriter, c: &CompiledComponentDesc) {
    w.push_str(&c.name);
    w.push_vec(&c.params, |w, (n, dc)| {
        w.push_str(n);
        w.push_opt(dc, |w, i| w.push_uleb(*i as u64));
    });
    w.push_vec(&c.uses, |w, u| w.push_str(u));
    w.push_uleb(c.init_chunk as u64);
    w.push_opt(&c.style_theme, |w, s| w.push_str(s));
    w.push_vec(&c.styles, encode_style_item);
    w.push_vec(&c.view, encode_view_node);
}

pub fn decode_component(r: &mut BinReader<'_>) -> BsResult<CompiledComponentDesc> {
    Ok(CompiledComponentDesc {
        name: r.read_str()?,
        params: r
            .read_vec(|r| Ok((r.read_str()?, r.read_opt(|r| Ok(r.read_uleb()? as usize))?)))?,
        uses: r.read_vec(|r| r.read_str())?,
        init_chunk: r.read_uleb()? as usize,
        style_theme: r.read_opt(|r| r.read_str())?,
        styles: r.read_vec(decode_style_item)?,
        view: r.read_vec(decode_view_node)?,
    })
}

pub fn encode_mixin(w: &mut BinWriter, m: &CompiledMixinDesc) {
    w.push_str(&m.name);
    w.push_opt(&m.base, |w, s| w.push_str(s));
    w.push_vec(&m.params, |w, (n, dc)| {
        w.push_str(n);
        w.push_opt(dc, |w, i| w.push_uleb(*i as u64));
    });
    w.push_vec(&m.items, encode_style_item);
}

pub fn decode_mixin(r: &mut BinReader<'_>) -> BsResult<CompiledMixinDesc> {
    Ok(CompiledMixinDesc {
        name: r.read_str()?,
        base: r.read_opt(|r| r.read_str())?,
        params: r
            .read_vec(|r| Ok((r.read_str()?, r.read_opt(|r| Ok(r.read_uleb()? as usize))?)))?,
        items: r.read_vec(decode_style_item)?,
    })
}

pub fn encode_view_decl(w: &mut BinWriter, v: &CompiledViewDeclDesc) {
    w.push_opt(&v.name, |w, s| w.push_str(s));
    w.push_vec(&v.params, |w, (n, dc)| {
        w.push_str(n);
        w.push_opt(dc, |w, i| w.push_uleb(*i as u64));
    });
    w.push_vec(&v.uses, |w, s| w.push_str(s));
    w.push_vec(&v.nodes, encode_view_node);
}

pub fn decode_view_decl(r: &mut BinReader<'_>) -> BsResult<CompiledViewDeclDesc> {
    Ok(CompiledViewDeclDesc {
        name: r.read_opt(|r| r.read_str())?,
        params: r
            .read_vec(|r| Ok((r.read_str()?, r.read_opt(|r| Ok(r.read_uleb()? as usize))?)))?,
        uses: r.read_vec(|r| r.read_str())?,
        nodes: r.read_vec(decode_view_node)?,
    })
}

#[allow(clippy::too_many_arguments)]
pub fn encode_desc_tables(
    w: &mut BinWriter,
    quantities: &[QuantityConst],
    effect_deps: &[Vec<String>],
    struct_lits: &[StructLitDesc],
    call_sites: &[CallSiteDesc],
    match_sites: &[MatchSite],
    attest_descs: &[AttestDesc],
    declassify_descs: &[DeclassifyDesc],
    queries: &[QueryDesc],
    on_hooks: &[OnHookDesc],
    upvalues: &[Vec<UpvalueDesc>],
    tests: &[CompiledTest],
) {
    w.push_vec(quantities, |w, q| {
        w.push_f64(q.val);
        w.push_str(&q.unit);
    });
    w.push_vec(effect_deps, |w, ds| w.push_vec(ds, |w, s| w.push_str(s)));
    w.push_vec(struct_lits, |w, s| {
        w.push_str(&s.name);
        w.push_vec(&s.field_names, |w, f| w.push_str(f));
    });
    w.push_vec(call_sites, |w, c| {
        w.push_opt(&c.method_name, |w, s| w.push_str(s));
        w.push_vec(&c.arg_names, |w, n| w.push_opt(n, |w, s| w.push_str(s)));
    });
    w.push_vec(match_sites, |w, m| {
        encode_compiled_pat(w, &m.pattern);
        w.push_vec(&m.targets, |w, t| match t {
            BindTarget::Local {
                slot,
                mutable,
                is_state,
            } => {
                w.push_u8(0);
                w.push_uleb(*slot as u64);
                w.push_bool(*mutable);
                w.push_bool(*is_state);
            }
            BindTarget::Global {
                name,
                mutable,
                is_state,
            } => {
                w.push_u8(1);
                w.push_str(name);
                w.push_bool(*mutable);
                w.push_bool(*is_state);
            }
        });
    });
    w.push_vec(attest_descs, |w, a| {
        w.push_str(&a.as_label);
        w.push_bool(a.has_evidence);
        w.push_bool(a.has_audit);
    });
    w.push_vec(declassify_descs, |w, d| {
        w.push_opt(&d.tier, |w, s| w.push_str(s));
        w.push_opt(&d.why, |w, s| w.push_str(s));
    });
    w.push_vec(queries, |w, q| {
        w.push_str(&q.rel);
        w.push_vec(&q.vars, |w, s| w.push_str(s));
    });
    w.push_vec(on_hooks, |w, h| {
        w.push_str(&h.hook);
        w.push_vec(&h.args, |w, s| w.push_str(s));
        w.push_opt(&h.when_chunk, |w, c| w.push_uleb(*c as u64));
        w.push_uleb(h.body_chunk as u64);
    });
    w.push_vec(upvalues, |w, us| {
        w.push_vec(us, |w, u| {
            w.push_bool(u.is_local);
            w.push_uleb(u.index as u64);
        });
    });
    w.push_vec(tests, |w, t| {
        w.push_str(&t.name);
        w.push_bool(t.is_property);
        w.push_uleb(t.chunk_id as u64);
        w.push_span(t.span);
    });
}

#[allow(clippy::type_complexity)]
pub fn decode_desc_tables(
    r: &mut BinReader<'_>,
) -> BsResult<(
    Vec<QuantityConst>,
    Vec<Vec<String>>,
    Vec<StructLitDesc>,
    Vec<CallSiteDesc>,
    Vec<MatchSite>,
    Vec<AttestDesc>,
    Vec<DeclassifyDesc>,
    Vec<QueryDesc>,
    Vec<OnHookDesc>,
    Vec<Vec<UpvalueDesc>>,
    Vec<CompiledTest>,
)> {
    let quantities = r.read_vec(|r| {
        Ok(QuantityConst {
            val: r.read_f64()?,
            unit: r.read_str()?,
        })
    })?;
    let effect_deps = r.read_vec(|r| r.read_vec(|r| r.read_str()))?;
    let struct_lits = r.read_vec(|r| {
        Ok(StructLitDesc {
            name: r.read_str()?,
            field_names: r.read_vec(|r| r.read_str())?,
        })
    })?;
    let call_sites = r.read_vec(|r| {
        Ok(CallSiteDesc {
            method_name: r.read_opt(|r| r.read_str())?,
            arg_names: r.read_vec(|r| r.read_opt(|r| r.read_str()))?,
        })
    })?;
    let match_sites = r.read_vec(|r| {
        let pattern = decode_compiled_pat(r)?;
        let targets = r.read_vec(|r| {
            Ok(match r.read_u8()? {
                0 => BindTarget::Local {
                    slot: r.read_uleb()? as u16,
                    mutable: r.read_bool()?,
                    is_state: r.read_bool()?,
                },
                1 => BindTarget::Global {
                    name: r.read_str()?,
                    mutable: r.read_bool()?,
                    is_state: r.read_bool()?,
                },
                _ => return Err(BsError::new("BSC-036", "unknown BindTarget")),
            })
        })?;
        Ok(MatchSite { pattern, targets })
    })?;
    let attest_descs = r.read_vec(|r| {
        Ok(AttestDesc {
            as_label: r.read_str()?,
            has_evidence: r.read_bool()?,
            has_audit: r.read_bool()?,
        })
    })?;
    let declassify_descs = r.read_vec(|r| {
        Ok(DeclassifyDesc {
            tier: r.read_opt(|r| r.read_str())?,
            why: r.read_opt(|r| r.read_str())?,
        })
    })?;
    let queries = r.read_vec(|r| {
        Ok(QueryDesc {
            rel: r.read_str()?,
            vars: r.read_vec(|r| r.read_str())?,
        })
    })?;
    let on_hooks = r.read_vec(|r| {
        Ok(OnHookDesc {
            hook: r.read_str()?,
            args: r.read_vec(|r| r.read_str())?,
            when_chunk: r.read_opt(|r| Ok(r.read_uleb()? as usize))?,
            body_chunk: r.read_uleb()? as usize,
        })
    })?;
    let upvalues = r.read_vec(|r| {
        r.read_vec(|r| {
            Ok(UpvalueDesc {
                is_local: r.read_bool()?,
                index: r.read_uleb()? as u16,
            })
        })
    })?;
    let tests = r.read_vec(|r| {
        Ok(CompiledTest {
            name: r.read_str()?,
            is_property: r.read_bool()?,
            chunk_id: r.read_uleb()? as usize,
            span: r.read_span()?,
        })
    })?;
    Ok((
        quantities,
        effect_deps,
        struct_lits,
        call_sites,
        match_sites,
        attest_descs,
        declassify_descs,
        queries,
        on_hooks,
        upvalues,
        tests,
    ))
}

pub fn encode_partition_plan(w: &mut BinWriter, plan: &PartitionPlan) {
    w.push_uleb(plan.assignments.len() as u64);
    for (name, tier) in &plan.assignments {
        w.push_str(name);
        w.push_u8(tier.to_u8());
    }
    w.push_vec(&plan.rpc_stubs, |w, s| w.push_str(s));
    w.push_uleb(plan.export_evidence.len() as u64);
    for (name, prov) in &plan.export_evidence {
        w.push_str(name);
        w.push_u8(*prov as u8);
    }
    w.push_uleb(plan.component_profiles.len() as u64);
    for (name, prof) in &plan.component_profiles {
        w.push_str(name);
        w.push_str(&prof.name);
        w.push_bool(prof.is_pure_static);
        w.push_bool(prof.has_events);
        w.push_uleb(prof.state_count as u64);
        w.push_uleb(prof.derived_count as u64);
        w.push_uleb(prof.view_node_count as u64);
        w.push_bool(prof.requires_server_state);
        w.push_bool(prof.uses_secret);
        w.push_vec(&prof.declared_caps, |w, s| w.push_str(s));
        w.push_opt(&prof.render_hint, |w, h| w.push_u8(*h as u8));
        w.push_u8(prof.tier.to_u8());
    }
    w.push_vec(&plan.services, |w, svc| {
        w.push_str(&svc.name);
        w.push_u8(svc.tier.to_u8());
        w.push_vec(&svc.methods, |w, m| {
            w.push_str(&m.name);
            w.push_vec(&m.required_caps, |w, c| w.push_str(c));
            w.push_bool(m.is_async);
        });
        w.push_vec(&svc.routes, |w, (p, t)| {
            w.push_str(p);
            w.push_str(t);
        });
    });
}

pub fn decode_partition_plan(r: &mut BinReader<'_>) -> BsResult<PartitionPlan> {
    let assign_len = r.read_uleb()? as usize;
    let mut assignments = std::collections::BTreeMap::new();
    for _ in 0..assign_len {
        let name = r.read_str()?;
        let tier = TierLocus::from_u8(r.read_u8()?)
            .ok_or_else(|| BsError::new("BSC-036", "unknown TierLocus tag"))?;
        assignments.insert(name, tier);
    }
    let rpc_stubs = r.read_vec(|r| r.read_str())?;
    let ev_len = r.read_uleb()? as usize;
    let mut export_evidence = std::collections::BTreeMap::new();
    for _ in 0..ev_len {
        let name = r.read_str()?;
        let prov = match r.read_u8()? {
            0 => ProvenanceClass::Proven,
            1 => ProvenanceClass::Validated,
            2 => ProvenanceClass::Assumed,
            _ => return Err(BsError::new("BSC-036", "unknown ProvenanceClass tag")),
        };
        export_evidence.insert(name, prov);
    }
    let prof_len = r.read_uleb()? as usize;
    let mut component_profiles = std::collections::BTreeMap::new();
    for _ in 0..prof_len {
        let key = r.read_str()?;
        let name = r.read_str()?;
        let is_pure_static = r.read_bool()?;
        let has_events = r.read_bool()?;
        let state_count = r.read_uleb()? as usize;
        let derived_count = r.read_uleb()? as usize;
        let view_node_count = r.read_uleb()? as usize;
        let requires_server_state = r.read_bool()?;
        let uses_secret = r.read_bool()?;
        let declared_caps = r.read_vec(|r| r.read_str())?;
        let render_hint = r.read_opt(|r| {
            RenderHint::from_u8(r.read_u8()?)
                .ok_or_else(|| BsError::new("BSC-036", "unknown RenderHint tag"))
        })?;
        let tier = TierLocus::from_u8(r.read_u8()?)
            .ok_or_else(|| BsError::new("BSC-036", "unknown TierLocus tag"))?;
        component_profiles.insert(
            key,
            ComponentRenderProfile {
                name,
                is_pure_static,
                has_events,
                state_count,
                derived_count,
                view_node_count,
                requires_server_state,
                uses_secret,
                declared_caps,
                render_hint,
                tier,
            },
        );
    }
    let services = r.read_vec(|r| {
        let name = r.read_str()?;
        let tier = TierLocus::from_u8(r.read_u8()?)
            .ok_or_else(|| BsError::new("BSC-036", "unknown TierLocus tag"))?;
        let methods = r.read_vec(|r| {
            Ok(ServiceMethodContract {
                name: r.read_str()?,
                required_caps: r.read_vec(|r| r.read_str())?,
                is_async: r.read_bool()?,
            })
        })?;
        let routes = r.read_vec(|r| Ok((r.read_str()?, r.read_str()?)))?;
        Ok(ServiceContract {
            name,
            tier,
            methods,
            routes,
        })
    })?;
    Ok(PartitionPlan {
        assignments,
        rpc_stubs,
        export_evidence,
        component_profiles,
        services,
    })
}
