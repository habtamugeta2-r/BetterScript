//! Bytecode optimization pipeline.
//!
//! A set of semantics-preserving peephole / control-flow rewrites applied to a
//! [`BytecodeModule`] after [`crate::bytecode::BytecodeCompiler`] emission.
//!
//! ## Goals
//!
//! BetterScript compiles to a compact stack-machine bytecode executed by the
//! `bs-runtime` VM. Raw compiler output is correct but verbose: it contains
//! `Nop`s, `Pop`s after pure pushes, jumps to jumps, unreachable tails, and
//! constant expressions that are re-evaluated on every iteration. This pass
//! rewrites those patterns into smaller, faster instruction streams **without
//! changing observable behavior**.
//!
//! ## Soundness invariants
//!
//! * **Jump-target safety.** A rewrite never removes or splits an instruction
//!   that is the target of any control-flow edge in its chunk. Constant folding
//!   of `Const;Const;BinOp` additionally refuses to fold when any jump targets
//!   the interior of the sequence. After every phase, all instruction-offset
//!   targets (`Jump*`, `IterNext`, `MatchOrFail::fail_jump`) are **remapped**
//!   to the new layout. Boundary target `code.len()` (jump-to-end) is preserved.
//! * **Stack neutrality.** Only rewrites that preserve the operand-stack shape
//!   on every path are applied (e.g. `Pop`-after-pure-push removes a value that
//!   is pushed then immediately popped).
//! * **No AST mutation.** Chunk bodies, retained `body_ast`, match-site tables,
//!   `ModuleDecl`s, `Constant`s and side tables are left intact except for
//!   *appending* new folded constants to `BytecodeModule::constants`. Constant
//!   indices referenced by `Const` are never renumbered.
//! * **Span preservation.** Folded/rewritten instructions keep a source span
//!   derived from the originals for diagnostics.
//!
//! ## Numeric semantics
//!
//! Constant folding only applies where it is provably identical to the runtime
//! `eval_binary_code`:
//!
//! * `Int op Int` for `Add`/`Sub`/`Mul` use **wrapping** arithmetic (matching
//!   `eval_add`/`eval_sub`/`eval_mul`); `BitAnd`/`BitOr`/`BitXor` match.
//! * `Bool` `Not`, `Int` `BitNot`, `Int` `Neg` (`wrapping_neg`) match the VM.
//! * `Eq`/`Ne` fold only for **identical scalar variants** (`Bool`, `Int`,
//!   `Float`, `Char`, `Str`, `Bytes`, `Unit`), matching `Value`'s `PartialEq`.
//!   `Decimal`, mixed numerics, quantities and aggregates are never folded.
//! * `Div`, `Mod`, `Pow`, `And`, `Or`, `Coalesce`, float arithmetic on constants
//!   are **not** folded (kept on the runtime slow path to avoid any divergence
//!   in edge cases such as division-by-zero, NaN, or `Decimal` scale).
//!
//! Float arithmetic is not folded at all; only float `Eq`/`Ne` on two constants
//! are folded, matching `f64` equality exactly (including `NaN != NaN`,
//! `-0.0 == 0.0`).

use bs_diagnostics::Span;

use crate::bytecode::{BinOpCode, BytecodeModule, Constant, Instr, OpCode};

/// Result of running [`optimize_module`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OptimizeStats {
    /// Total instructions before optimization (across all chunks).
    pub instructions_before: usize,
    /// Total instructions after optimization.
    pub instructions_after: usize,
    /// Number of `Nop`s removed.
    pub nops_removed: usize,
    /// Number of `Const;Pop` / pure-push `Pop` pairs removed.
    pub dead_pops_removed: usize,
    /// Number of constant-folded binary operations.
    pub constants_folded: usize,
    /// Number of `Not`/`Neg`/`BitNot` unary folds.
    pub unary_folded: usize,
    /// Number of jumps retargeted through `Jump` chains.
    pub jumps_threaded: usize,
    /// Number of unreachable instructions removed.
    pub unreachable_removed: usize,
    /// Constants appended to the constant pool by folding.
    pub constants_added: usize,
    /// Number of chunks processed.
    pub chunks: usize,
}

impl OptimizeStats {
    /// Net instruction reduction (before - after), saturating at 0.
    pub fn reduction(&self) -> usize {
        self.instructions_before
            .saturating_sub(self.instructions_after)
    }

    /// Fraction of instructions removed in `[0,1]`.
    pub fn reduction_ratio(&self) -> f64 {
        if self.instructions_before == 0 {
            0.0
        } else {
            self.reduction() as f64 / self.instructions_before as f64
        }
    }
}

/// Apply all optimization phases to every chunk in `module`, in place.
///
/// Appends folded constants to `module.constants`. Returns statistics.
pub fn optimize_module(module: &mut BytecodeModule) -> OptimizeStats {
    let mut stats = OptimizeStats {
        chunks: module.chunks.len(),
        instructions_before: module.chunks.iter().map(|c| c.code.len()).sum(),
        ..Default::default()
    };
    let consts_before = module.constants.len();

    // Process chunks sequentially; folding may append to `module.constants`.
    // We never renumber existing constants, only append, so a snapshot of the
    // readable constants per phase is sufficient.
    for ci in 0..module.chunks.len() {
        let mut code = std::mem::take(&mut module.chunks[ci].code);

        // Phase 1: constant folding + unary folding, iterated to a fixpoint.
        // A single left-to-right sweep can only fold chains whose operands are
        // already literal instructions (e.g. `2;3;4;*;+` folds only `3*4` on
        // the first pass). Re-running until quiescent turns the whole chain into
        // one constant while keeping every rewrite jump-target safe.
        loop {
            let folds_before = stats.constants_folded + stats.unary_folded;
            code = phase_constant_fold(code, &mut module.constants, &mut stats);
            if folds_before == stats.constants_folded + stats.unary_folded {
                break;
            }
        }
        // Phase 2: remove `Nop`s and dead `Pop`s.
        code = phase_remove_noops(code, &mut stats);
        // Phase 3: jump threading.
        code = phase_thread_jumps(code, &mut stats);
        // Phase 4: remove unreachable tails.
        code = phase_remove_unreachable(code, &mut stats);

        module.chunks[ci].code = code;
    }

    stats.instructions_after = module.chunks.iter().map(|c| c.code.len()).sum();
    stats.constants_added = module.constants.len() - consts_before;
    stats
}

/// Convenience: clone a module, optimize the clone, return `(optimized, stats)`.
pub fn optimize_module_cloned(module: &BytecodeModule) -> (BytecodeModule, OptimizeStats) {
    let mut m = module.clone();
    let stats = optimize_module(&mut m);
    (m, stats)
}

// ---------------------------------------------------------------------------
// Target bookkeeping
// ---------------------------------------------------------------------------

fn targets_of(op: &OpCode, out: &mut Vec<u32>) {
    match *op {
        OpCode::Jump(t)
        | OpCode::JumpIfFalse(t)
        | OpCode::JumpIfTrue(t)
        | OpCode::JumpIfFalsePeek(t)
        | OpCode::JumpIfTruePeek(t)
        | OpCode::JumpIfSomeUnwrap(t)
        | OpCode::JumpIfNullishPop(t)
        | OpCode::IterNext(t) => out.push(t),
        OpCode::MatchOrFail { fail_jump, .. } => out.push(fail_jump),
        _ => {}
    }
}

fn remap_targets(op: OpCode, f: &impl Fn(u32) -> u32) -> OpCode {
    match op {
        OpCode::Jump(t) => OpCode::Jump(f(t)),
        OpCode::JumpIfFalse(t) => OpCode::JumpIfFalse(f(t)),
        OpCode::JumpIfTrue(t) => OpCode::JumpIfTrue(f(t)),
        OpCode::JumpIfFalsePeek(t) => OpCode::JumpIfFalsePeek(f(t)),
        OpCode::JumpIfTruePeek(t) => OpCode::JumpIfTruePeek(f(t)),
        OpCode::JumpIfSomeUnwrap(t) => OpCode::JumpIfSomeUnwrap(f(t)),
        OpCode::JumpIfNullishPop(t) => OpCode::JumpIfNullishPop(f(t)),
        OpCode::IterNext(t) => OpCode::IterNext(f(t)),
        OpCode::MatchOrFail { site, fail_jump } => OpCode::MatchOrFail {
            site,
            fail_jump: f(fail_jump),
        },
        other => other,
    }
}

fn collect_targets(code: &[Instr]) -> Vec<bool> {
    let mut hit = vec![false; code.len() + 1];
    for ins in code {
        let mut tmp = Vec::new();
        targets_of(&ins.op, &mut tmp);
        for t in tmp {
            let k = (t as usize).min(code.len());
            hit[k] = true;
        }
    }
    hit
}

/// Remap old-boundary -> new-boundary. `map[len]` is the new end. Removed
/// instructions (`None`) resolve forward to the next kept boundary or end.
fn remap_boundary(t: u32, map: &[Option<usize>], new_len: usize) -> u32 {
    let mut k = t as usize;
    while k < map.len() {
        if let Some(v) = map[k] {
            return v as u32;
        }
        k += 1;
    }
    new_len as u32
}

// ---------------------------------------------------------------------------
// Constant model
// ---------------------------------------------------------------------------

/// A literal pushed by an instruction, recoverable without executing.
fn const_value(op: &OpCode, consts: &[Constant]) -> Option<Constant> {
    match *op {
        OpCode::Const(i) => consts.get(i as usize).cloned(),
        OpCode::True => Some(Constant::Bool(true)),
        OpCode::False => Some(Constant::Bool(false)),
        OpCode::Unit => Some(Constant::Unit),
        _ => None,
    }
}

fn emit_constant(c: Constant, consts: &mut Vec<Constant>, span: Span) -> Instr {
    let op = match c {
        Constant::Bool(true) => OpCode::True,
        Constant::Bool(false) => OpCode::False,
        Constant::Unit => OpCode::Unit,
        other => {
            consts.push(other);
            OpCode::Const((consts.len() - 1) as u32)
        }
    };
    Instr { op, span }
}

fn scalar_eq(a: &Constant, b: &Constant) -> Option<bool> {
    match (a, b) {
        (Constant::Unit, Constant::Unit) => Some(true),
        (Constant::Bool(x), Constant::Bool(y)) => Some(x == y),
        (Constant::Int(x), Constant::Int(y)) => Some(x == y),
        (Constant::Float(x), Constant::Float(y)) => Some(x == y),
        (Constant::Char(x), Constant::Char(y)) => Some(x == y),
        (Constant::Str(x), Constant::Str(y)) => Some(x == y),
        (Constant::Bytes(x), Constant::Bytes(y)) => Some(x == y),
        // Decimal is intentionally excluded (scale/normalization edge cases).
        _ => None,
    }
}

fn fold_binop(op: BinOpCode, a: &Constant, b: &Constant) -> Option<Constant> {
    match op {
        BinOpCode::Eq => scalar_eq(a, b).map(Constant::Bool),
        BinOpCode::Ne => scalar_eq(a, b).map(|e| Constant::Bool(!e)),
        BinOpCode::Add => match (a, b) {
            (Constant::Int(x), Constant::Int(y)) => Some(Constant::Int(x.wrapping_add(*y))),
            _ => None,
        },
        BinOpCode::Sub => match (a, b) {
            (Constant::Int(x), Constant::Int(y)) => Some(Constant::Int(x.wrapping_sub(*y))),
            _ => None,
        },
        BinOpCode::Mul => match (a, b) {
            (Constant::Int(x), Constant::Int(y)) => Some(Constant::Int(x.wrapping_mul(*y))),
            _ => None,
        },
        BinOpCode::BitAnd => match (a, b) {
            (Constant::Int(x), Constant::Int(y)) => Some(Constant::Int(x & y)),
            _ => None,
        },
        BinOpCode::BitOr => match (a, b) {
            (Constant::Int(x), Constant::Int(y)) => Some(Constant::Int(x | y)),
            _ => None,
        },
        BinOpCode::BitXor => match (a, b) {
            (Constant::Int(x), Constant::Int(y)) => Some(Constant::Int(x ^ y)),
            _ => None,
        },
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Phase 1: constant + unary folding
// ---------------------------------------------------------------------------

fn phase_constant_fold(
    code: Vec<Instr>,
    consts: &mut Vec<Constant>,
    stats: &mut OptimizeStats,
) -> Vec<Instr> {
    if code.is_empty() {
        return code;
    }
    // Snapshot readable constants for the whole phase; folding appends to
    // `consts` but existing entries are never modified.
    let readable: Vec<Constant> = consts.clone();
    let targets = collect_targets(&code);

    let mut new_code: Vec<Instr> = Vec::with_capacity(code.len());
    let mut map: Vec<Option<usize>> = vec![None; code.len() + 1];
    let mut i = 0usize;
    while i < code.len() {
        // ---- try `Const;Const;BinOp` -> `Const` ----
        if i + 2 < code.len() {
            let not_target_interior = !targets[i + 1] && !targets[i + 2];
            if not_target_interior {
                if let OpCode::BinOp(bop) = code[i + 2].op {
                    if let (Some(a), Some(b)) = (
                        const_value(&code[i].op, &readable),
                        const_value(&code[i + 1].op, &readable),
                    ) {
                        if let Some(folded) = fold_binop(bop, &a, &b) {
                            let span = code[i].span.merge(code[i + 2].span);
                            map[i] = Some(new_code.len());
                            new_code.push(emit_constant(folded, consts, span));
                            stats.constants_folded += 1;
                            i += 3;
                            continue;
                        }
                    }
                }
            }
        }

        // ---- try unary `Not`/`Neg`/`BitNot` on a constant ----
        if i + 1 < code.len() && !targets[i + 1] {
            let unary = match code[i + 1].op {
                OpCode::Not => Some(Unary::Not),
                OpCode::Neg => Some(Unary::Neg),
                OpCode::BitNot => Some(Unary::BitNot),
                _ => None,
            };
            if let Some(u) = unary {
                if let Some(v) = const_value(&code[i].op, &readable) {
                    let folded = match (u, &v) {
                        (Unary::Not, Constant::Bool(b)) => Some(Constant::Bool(!b)),
                        (Unary::Neg, Constant::Int(x)) => Some(Constant::Int(x.wrapping_neg())),
                        (Unary::Neg, Constant::Float(x)) => Some(Constant::Float(-x)),
                        (Unary::BitNot, Constant::Int(x)) => Some(Constant::Int(!x)),
                        _ => None,
                    };
                    if let Some(folded) = folded {
                        let span = code[i].span.merge(code[i + 1].span);
                        map[i] = Some(new_code.len());
                        new_code.push(emit_constant(folded, consts, span));
                        stats.unary_folded += 1;
                        i += 2;
                        continue;
                    }
                }
            }
        }

        map[i] = Some(new_code.len());
        new_code.push(code[i]);
        i += 1;
    }
    map[code.len()] = Some(new_code.len());

    let new_len = new_code.len();
    new_code
        .into_iter()
        .map(|ins| Instr {
            op: remap_targets(ins.op, &|t| remap_boundary(t, &map, new_len)),
            span: ins.span,
        })
        .collect()
}

#[derive(Clone, Copy)]
enum Unary {
    Not,
    Neg,
    BitNot,
}

// ---------------------------------------------------------------------------
// Phase 2: remove Nop + dead Pop
// ---------------------------------------------------------------------------

fn is_pure_push(op: &OpCode) -> bool {
    // Only instructions that push exactly one value AND cannot fail are safe
    // to drop when immediately followed by `Pop`. `Load*`/`Borrow`/`Dup` can
    // raise errors (e.g. linearity `O-301`, `Borrow` is a no-op, `Dup` needs a
    // value on the stack), so they are excluded.
    matches!(
        op,
        OpCode::Const(_) | OpCode::True | OpCode::False | OpCode::Unit | OpCode::NullOption
    )
}

fn phase_remove_noops(code: Vec<Instr>, stats: &mut OptimizeStats) -> Vec<Instr> {
    if code.is_empty() {
        return code;
    }
    let targets = collect_targets(&code);
    let mut new_code: Vec<Instr> = Vec::with_capacity(code.len());
    let mut map: Vec<Option<usize>> = vec![None; code.len() + 1];
    let mut i = 0usize;
    while i < code.len() {
        // remove Nop (never load-bearing); a target at `i` resolves forward.
        if matches!(code[i].op, OpCode::Nop) {
            // `Nop` is not a target we need to preserve, but if something jumps
            // to it we must not drop its boundary semantics; `remap_boundary`
            // scans forward, so dropping is safe. We still must not let a
            // dangling target skip a real instruction: nothing is added after.
            map[i] = None;
            stats.nops_removed += 1;
            i += 1;
            continue;
        }
        // remove `pure-push; Pop` pair when neither side is a target.
        if i + 1 < code.len()
            && matches!(code[i + 1].op, OpCode::Pop)
            && is_pure_push(&code[i].op)
            && !targets[i]
            && !targets[i + 1]
        {
            map[i] = None;
            map[i + 1] = None;
            stats.dead_pops_removed += 1;
            i += 2;
            continue;
        }
        map[i] = Some(new_code.len());
        new_code.push(code[i]);
        i += 1;
    }
    map[code.len()] = Some(new_code.len());
    let new_len = new_code.len();
    let mut out = Vec::with_capacity(new_len);
    // We need remap using `map`; new_code currently holds old-target offsets.
    for ins in new_code {
        out.push(Instr {
            op: remap_targets(ins.op, &|t| remap_boundary(t, &map, new_len)),
            span: ins.span,
        });
    }
    out
}

// ---------------------------------------------------------------------------
// Phase 3: jump threading
// ---------------------------------------------------------------------------

fn unconditional_target(code: &[Instr], t: usize) -> Option<u32> {
    match code.get(t) {
        Some(Instr {
            op: OpCode::Jump(u),
            ..
        }) => Some(*u),
        _ => None,
    }
}

fn phase_thread_jumps(code: Vec<Instr>, stats: &mut OptimizeStats) -> Vec<Instr> {
    let mut out = code;
    // Iterate to fixpoint (short chains).
    for _ in 0..8 {
        let snapshot = out.clone();
        let mut changed = false;
        for ins in out.iter_mut() {
            let op = ins.op;
            let rethreaded = match op {
                OpCode::Jump(t) => unconditional_target(&snapshot, t as usize).map(OpCode::Jump),
                OpCode::JumpIfFalse(t) => {
                    unconditional_target(&snapshot, t as usize).map(OpCode::JumpIfFalse)
                }
                OpCode::JumpIfTrue(t) => {
                    unconditional_target(&snapshot, t as usize).map(OpCode::JumpIfTrue)
                }
                OpCode::JumpIfFalsePeek(t) => {
                    unconditional_target(&snapshot, t as usize).map(OpCode::JumpIfFalsePeek)
                }
                OpCode::JumpIfTruePeek(t) => {
                    unconditional_target(&snapshot, t as usize).map(OpCode::JumpIfTruePeek)
                }
                _ => None,
            };
            if let Some(newop) = rethreaded {
                // avoid self-loop rewrite `Jump(i)->Jump(i)`
                if !same_target(op, newop) {
                    ins.op = newop;
                    stats.jumps_threaded += 1;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    out
}

fn same_target(a: OpCode, b: OpCode) -> bool {
    match (a, b) {
        (OpCode::Jump(x), OpCode::Jump(y)) => x == y,
        (OpCode::JumpIfFalse(x), OpCode::JumpIfFalse(y)) => x == y,
        (OpCode::JumpIfTrue(x), OpCode::JumpIfTrue(y)) => x == y,
        (OpCode::JumpIfFalsePeek(x), OpCode::JumpIfFalsePeek(y)) => x == y,
        (OpCode::JumpIfTruePeek(x), OpCode::JumpIfTruePeek(y)) => x == y,
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// Phase 4: remove unreachable code
// ---------------------------------------------------------------------------

fn is_terminator(op: &OpCode) -> bool {
    matches!(
        op,
        OpCode::Jump(_) | OpCode::Return | OpCode::NonExhaustiveMatch | OpCode::PanicExpr
    )
}

fn phase_remove_unreachable(code: Vec<Instr>, stats: &mut OptimizeStats) -> Vec<Instr> {
    if code.is_empty() {
        return code;
    }
    let targets = collect_targets(&code);
    let mut reachable = vec![false; code.len()];
    let mut reach = true;
    for i in 0..code.len() {
        if targets[i] {
            reach = true;
        }
        reachable[i] = reach;
        if reach && is_terminator(&code[i].op) {
            reach = false;
        }
    }

    let mut new_code: Vec<Instr> = Vec::with_capacity(code.len());
    let mut map: Vec<Option<usize>> = vec![None; code.len() + 1];
    for i in 0..code.len() {
        if reachable[i] {
            map[i] = Some(new_code.len());
            new_code.push(code[i]);
        } else {
            stats.unreachable_removed += 1;
        }
    }
    map[code.len()] = Some(new_code.len());
    let new_len = new_code.len();
    let mut out = Vec::with_capacity(new_len);
    for ins in new_code {
        out.push(Instr {
            op: remap_targets(ins.op, &|t| remap_boundary(t, &map, new_len)),
            span: ins.span,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use bs_diagnostics::Span;

    fn ins(op: OpCode) -> Instr {
        Instr {
            op,
            span: Span::unknown(),
        }
    }

    fn module(code: Vec<Instr>) -> BytecodeModule {
        BytecodeModule {
            entry_chunk: 0,
            chunks: vec![crate::bytecode::Chunk {
                id: 0,
                name: "t".into(),
                local_count: 0,
                param_count: 0,
                params: Vec::new(),
                default_chunks: Vec::new(),
                body_ast: None,
                upvalues: Vec::new(),
                is_async: false,
                uses: None,
                requires_state: None,
                transitions_to: None,
                code,
            }],
            constants: Vec::new(),
            quantities: Vec::new(),
            names: Vec::new(),
            types: Vec::new(),
            effect_deps: Vec::new(),
            struct_lits: Vec::new(),
            call_sites: Vec::new(),
            match_sites: Vec::new(),
            stores: Vec::new(),
            attest_descs: Vec::new(),
            declassify_descs: Vec::new(),
            queries: Vec::new(),
            on_hooks: Vec::new(),
            decls: Vec::new(),
            tests: Vec::new(),
            components: Vec::new(),
            mixins: Vec::new(),
            views: Vec::new(),
            partition: crate::domain_ir::PartitionPlan::default(),
        }
    }

    fn ops(m: &BytecodeModule) -> Vec<OpCode> {
        m.chunks[0].code.iter().map(|i| i.op).collect()
    }

    #[test]
    fn removes_nop_and_dead_const_pop() {
        // Const(0); Nop; Const(1); Pop; Return
        let mut m = module(vec![
            ins(OpCode::Const(0)),
            ins(OpCode::Nop),
            ins(OpCode::Const(1)),
            ins(OpCode::Pop),
            ins(OpCode::Return),
        ]);
        m.constants.push(Constant::Int(1));
        m.constants.push(Constant::Int(2));
        let stats = optimize_module(&mut m);
        assert!(stats.nops_removed >= 1);
        assert!(stats.dead_pops_removed >= 1);
        let o = ops(&m);
        assert_eq!(o, vec![OpCode::Const(0), OpCode::Return]);
    }

    #[test]
    fn folds_constant_int_arithmetic() {
        // 2 + 3 * 4 -> 14
        let mut m = module(vec![
            ins(OpCode::Const(0)),              // 2
            ins(OpCode::Const(1)),              // 3
            ins(OpCode::Const(2)),              // 4
            ins(OpCode::BinOp(BinOpCode::Mul)), // 12
            ins(OpCode::BinOp(BinOpCode::Add)), // 14
            ins(OpCode::Return),
        ]);
        m.constants = vec![Constant::Int(2), Constant::Int(3), Constant::Int(4)];
        let stats = optimize_module(&mut m);
        assert!(stats.constants_folded >= 2);
        let o = ops(&m);
        // expect single Const + Return
        assert_eq!(o.len(), 2);
        assert!(matches!(o[0], OpCode::Const(_)));
        // verify value
        let Constant::Int(v) = m.constants[if let OpCode::Const(i) = o[0] {
            i as usize
        } else {
            0
        }] else {
            panic!("not int")
        };
        assert_eq!(v, 14);
    }

    #[test]
    fn folds_not_and_neg() {
        let mut m = module(vec![
            ins(OpCode::False),
            ins(OpCode::Not),
            ins(OpCode::Return),
        ]);
        let stats = optimize_module(&mut m);
        assert!(stats.unary_folded >= 1);
        assert_eq!(ops(&m), vec![OpCode::True, OpCode::Return]);
    }

    #[test]
    fn threads_jump_chains_and_removes_unreachable() {
        // 0: Jump(2); 1: Nop; 2: Jump(4); 3: Const; 4: Return
        let mut m = module(vec![
            ins(OpCode::Jump(2)),
            ins(OpCode::Nop),
            ins(OpCode::Jump(4)),
            ins(OpCode::Const(0)),
            ins(OpCode::Return),
        ]);
        m.constants.push(Constant::Int(9));
        let stats = optimize_module(&mut m);
        let o = ops(&m);
        // jump-to-jump threaded, unreachable removed, no Nop.
        assert!(!o.contains(&OpCode::Nop));
        assert!(stats.unreachable_removed >= 1 || stats.nops_removed >= 1);
        // first instr should target the Return
        match o[0] {
            OpCode::Jump(t) => assert_eq!(t as usize, o.len() - 1),
            _ => panic!("expected Jump, got {o:?}"),
        }
    }

    #[test]
    fn does_not_fold_when_jump_targets_interior() {
        // A jump targets the BinOp interior; must NOT fold.
        let mut m = module(vec![
            ins(OpCode::Jump(2)),               // 0 -> target 2
            ins(OpCode::Const(0)),              // 1
            ins(OpCode::Const(1)),              // 2  <- targeted
            ins(OpCode::BinOp(BinOpCode::Add)), // 3
            ins(OpCode::Return),
        ]);
        m.constants = vec![Constant::Int(1), Constant::Int(2)];
        let stats = optimize_module(&mut m);
        assert_eq!(
            stats.constants_folded, 0,
            "must not fold jump-targeted interior"
        );
    }

    #[test]
    fn wrapping_arithmetic_matches_runtime() {
        let mut m = module(vec![
            ins(OpCode::Const(0)),
            ins(OpCode::Const(1)),
            ins(OpCode::BinOp(BinOpCode::Add)),
            ins(OpCode::Return),
        ]);
        m.constants = vec![Constant::Int(i64::MAX), Constant::Int(1)];
        optimize_module(&mut m);
        let o = ops(&m);
        if let OpCode::Const(i) = o[0] {
            assert_eq!(m.constants[i as usize], Constant::Int(i64::MIN));
        } else {
            panic!("not folded: {o:?}");
        }
    }

    #[test]
    fn no_fold_division() {
        let mut m = module(vec![
            ins(OpCode::Const(0)),
            ins(OpCode::Const(1)),
            ins(OpCode::BinOp(BinOpCode::Div)),
            ins(OpCode::Return),
        ]);
        m.constants = vec![Constant::Int(4), Constant::Int(2)];
        let stats = optimize_module(&mut m);
        assert_eq!(stats.constants_folded, 0, "Div is not folded");
    }
}
