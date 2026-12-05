# BetterScript Language Semantics

**Normative semantic companion to [`SYNTAX.md`](SYNTAX.md).**

This document specifies *what BetterScript programs mean*: evaluation model,
evaluation order, control flow, scoping, values & equality, truthiness, numeric &
**dimensional-unit** arithmetic, `Option`/`Result`/`?`/`??`/`panic`, patterns,
functions/closures, structs/enums/typestate, **refinements & boundary
validation**, **transactional reactivity** (`state`/`store`/`derived`/`effect`/
`transaction`/`@history`/`lens`), **structured concurrency**, **capabilities &
information flow**, **linearity**, **Datalog**, **`@diff` autodiff**,
**desugaring to BS-Core**, **determinism**, and **runtime error semantics**.

`SYNTAX.md` defines *surface syntax*; this defines *semantics*. **Same honesty
rule:** every claim is tagged **`[runs]`** (true in `crates/bs-runtime`, verified
against source + tests), **`[checked]`** (enforced statically in `crates/bs-check`
with `X-NNN`), or **`[aspirational]`** (in `SPEC.md`/`reference/` but **not** in
the live implementation; `CHECKER-STATUS.md`, `TODO.md`). Reconciliation with `SPEC.md` is §Q.

---

## 0. Pipeline & Roles

```
source → lex+layout (SYNTAX) → AST → desugar (bs-ir, §L.2) → CHECKER (bs-check, §A-§F [checked])
                                                       → RUNTIME (bs-runtime, §… [runs])
                                                       → WEB/CANON (bs-codegen, §I)
```

- **`bs check`** runs static checker; **`bs run`** rejects on any checker *error*, then evaluates. **Runtime semantic errors are separate `BsError`s (`R-*`, `E-*`, `F-*`, `K-*`, `PANIC`, `TEST-FAIL`, `T-*`)**.
- **Two layers, honestly:** the **checker is strict** (no truthiness, no implicit widening, `bool` conditions, exhaustive `match`, capability discipline, refinement discharge…); the **tree-walking runtime is more lenient** (truthy `Int`/`Option`, `Int`+`Float`, runtime `T-214`/`R-*` fallbacks, `match` `T-260`). A program that *checks* won't hit the lenient paths; unchecked `bs eval`/REPL can. `[checked]` vs `[runs]`.
- `bs-runtime` is **deterministic** (`BTreeMap`/`BTreeSet`, stable ordering, `format_float`), tree-walking, `Rc<RefCell>`, **not** a concurrent VM (§C).

---

## A. Value Model (`crates/bs-runtime/src/value.rs::Value`) `[runs]`

### A.1 Values

```
UnitLit                                                       () 
Bool(bool)
Int(i64)                                                      i64
Float(f64)                                                    IEEE-754 binary64; NaN/Infinity; 
Decimal(Decimal)                                              exact fixed-point (mantissa+scale) `…dec`
Char(char)                                                    Unicode scalar
Str(String)                                                   UTF-8
Bytes(Vec<u8>)
Quantity { val: f64, unit: Unit }                             dimensioned number (ℚ¹² unit + scale + currency)
Vec(Vec<Value>)                                               vec2/3/4 (+mat3/mat4/quat lowered) 
Color(String)
List(Rc<RefCell<Vec<Value>>>)                                 [T]
Tuple(Vec<Value>)                                             (T,U,…)
Map(Rc<RefCell<Vec<(Value,Value)>>>)                          [K:V]  (insertion order; no auto sort)
Set(Rc<RefCell<Vec<Value>>>)                                  Set<T> (deduped by ==)
Stream(Vec<Value>)                                            Stream<T>  (materialized!)
Struct { name, fields: Rc<RefCell<BTreeMap<String,Value>>>, state: Rc<RefCell<Option<String>>> }
Enum { name, variant, fields: Vec<Value> }
Option(Option<Box<Value>>)                                    Some/None
Result(Result<Box<Value>,Box<Value>>)                         Ok/Err
Store(Rc<RefCell<StoreData>>)                                 store (rows,key,max_history,history,redo,invariant,cascade)
Linear(Box<Value>, Rc<RefCell<bool>>)                         consumed flag
Secret(Box<Value>)                                            confidentiality
Tainted(Box<Value>)                                           integrity
Uid { tag, id }                                               uid<T>
Task(Box<Value>)                                              Task<T>  (EAGER; see §C)
Cap(CapToken)                                                 capability token {id,cap_name,scope,quota_bytes,ttl_s,delegate_to,parent_id}
Closure { params, body, env, is_async, uses, requires_state, transitions_to }
NativeFn { name, required_caps, func }
Module(Rc<HashMap<String,Value>>)                             imported module
```

- **`i8..u64` checked type widths are `[checked]` (`T-*`); runtime stores `Int(i64)`.** `f32` checked `[checked]`; runtime `Float(f64)`. `bool`,`char`,`str`,`bytes`,`color`,`did`,`PublicKey`,`Signature`,`hash<T>`,`ZkProof`,`Nat`,`Decimal`,`usize` type-level `[checked]`. `date/time/datetime/duration` types `[checked]`; runtime values stdlib `[runs]` partial. `m/s`,`m`,… `Quantity`. `Cap<C>`,`Linear`,`Pinned`,`Saw`,`Cap` `[checked]`.
- **`UnitLit`** `()`. `!` Never has no value. 
- Reference-like `&T`/`&mut T` are **erased at runtime** (`UnaryOp::Borrow|BorrowMut → val`); exclusivity is **`[checked]` static (`O-320`,`O-301`)**, not enforced by the evaluator. `lens` `[checked]` + `[runs]` partial.

### A.2 Equality (`PartialEq`, `Value::eq`) `[runs]`

- `()`; `bool`; `i64`; **`f64`**: `NaN == NaN == true`; `(a-b).abs()<1e-12`; **cross `Int↔Float` `~1e-12`**; `Decimal==Decimal`; `Char`; `Str`; `Bytes`; **`Quantity`: `same_dimension && (v1*scale1 - v2*scale2).abs()<1e-9`** (scale-normalized!); `Vec`; `Color`; `List`; `Tuple`; `Map` (ordered-pair vector equality!); `Set`; `Stream`; `Struct{name,fields,state}`; `Enum{name,variant,fields}`; `Option`; `Result`; `Uid`; `Task`; `Cap`; else `false`. `Eq` derive `[checked]` no floats w/o `@eq_approx` `O-311`. `@eq_approx`. 
- `==`/`!=` → `Value::eq`. **`a == b` is structural**, not reference. `==` non-chaining `[checked]`.
- **Ordered** `< <= > >=` via `compare_vals`: `Int`,`Decimal`,`Float`(NaN→`R-108`),`Str`,`Char`,`Quantity`(same-dim; `T-214`; scale-normalized); `R-108`,`T-214`. `[checked]` too.
- `format_float`: integers plain; non-integers **10dp trimmed**; `NaN`/`Infinity`. `display_str`/`display_repr`. 

### A.3 Truthiness (`is_truthy`) — but checker forbids it `[runs]` `[checked]`

Runtime `is_truthy`: **`Bool(b)`**; **`Int(i!=0)`**; **`Option.is_some`**; **everything else `false`.** Used by `and`/`or`/`not`, `if`, `while`, `match` guard, `@when`, refinement. **`[checked]`: `if`/`while`/`when` require `bool` (`T-214`, no implicit truthiness).** `not x` → `!is_truthy` bool. 

### A.4 `contains_secret`, `contains_linear`, `contains_float` `[runs]` `[checked]`

Recursively detect `Secret`, `Linear`, `Float`. `contains_secret` → `F-501` (interp/sink); `contains_linear` → `O-301`; `@derive(Hash/Debug)` no `Secret` `O-312`. 

---

## B. Evaluation Model `[runs]`

### B.1 Call-by-value, expression-oriented, strict

- **Call-by-value.** Arguments, operands, operands-of-operator, collection elements, struct fields, match scrutinee, `if` branches all evaluated to `Value` before use. **Strict** (no laziness except short-circuit `and`/`or`, `??`, `if`, `match`, `try`, closures, `derived` re-computation, `effect`).
- **Expression-oriented.** Everything is an expression; `stmt` returns value/`()`. Blocks produce tail value. `if`/`match`/`transaction`/`handle`/`loop`-labelled/`closure`/`block` are expressions. `let`/`state`/`for`/`while`/`return`… produce `()`. 
- **Deterministic.** No randomness except `Random` cap; no time except `Clock`; `BTree*`; stable iteration; no `HashMap` iteration in semantics. `Value::PartialEq`. `Random`/`Clock` are **capabilities** (`uses { Random }`,`uses { Clock }`) `[checked]`. 

### B.2 `Control` — non-local exits `[runs]`

`eval_expr/eval_stmt → BsResult<Control>`. 

```
Control::Val(Value)          normal value
Control::Return(Value)       `return [e]` → unwind to enclosing fn
Control::Break(Option<String>)  `break` / `break label`
Control::Continue            `continue`
Control::TryFail(Value)      `?` short-circuit → unwind to enclosing fn; R-602/R-103 guards
```

- `Control::Val` discarded by statement sequencing. **`Break`/`Continue` not expressions**: `eval_expr_val`/`call_value` → `R-103` ("cannot be used as expression value" / "uncaught break/continue in function body"). `return`/`try` at program top → handled `[runs]`.
- `panic(msg)` → **`Err(BsError "PANIC")`** (not `Control`); uncaught → program error. **No `throw`/`catch`.** `!` `Never`. `R-103`.
- `Panic` message `display_str`. 

### B.3 Evaluation order `[runs]`

**Left-to-right, inside-out, strict.** Precisely (`eval_expr`):

- `Binary`: eval **left**, then **right** (except `and`/`or`/`??` short-circuit §E.3); then `eval_binary`. `Assign`: eval **RHS first**, then resolve+assign target (`perform_assign`; target evaluated for `.field`/`[idx]`); `+=` reads current then applies then writes. `Ternary`: cond→chosen. `Unary`: operand. `Field/Index/MethodCall/Call`: receiver → args (left→right; method args evaluated *before* receiver evaluation for `MethodCall`, then `eval_method`; note `query` special); `MethodCall` handler override first (args first). `If`: cond→branch. `Match`: scrutinee→arms in order→guard→body. `Range`: start→end. `List/Tuple/Map/StructLit`: element order (struct: declared defaults first, then provided in source order). `Str` interpolation: parts left→right. `block`: stmts→tail. `transaction`: body; commit after. `handle`: handler→body. `declassify`: inner→unwrap. `start`: **`inner` evaluated NOW** then wrapped `Task`. `await`: unwrap. `query`. `grad`. 
- **No undefined-behavior.** `R-106`,`R-107`,`R-108`,`R-101`,`R-103`,`R-105`,`T-214`,`R-602`,`R-603`,`R-604`,`O-301`,`E-401`,`E-403`,`F-501`,`F-502`,`PANIC` are errors, not UB. `[runs]`

### B.4 Scoping & environments (`Env`) `[runs]`

- **Lexical** nested `Env { parent, bindings: BTreeMap }`. `define`. **Child scope** per `block`, `fn` call, `for` iteration, `match` arm, `if let`, `while let`, `closure`, `handle`, `transaction`, `eval_program`. 
- **Name resolution:** current → parents → global prelude; else `N-201`. **Closures capture `env`** (`Rc<RefCell<Env>>`; reference semantics; shared mutable cells; no `move`). `derived` captures env. 
- `let`/`state`/params define; `let` no shadow-check `[checked]` `N-201`. **Redefinition in same scope overwrites.** Assignment `assign` walks parents; `O-301` immutable; `N-201` undefined. `let mut` → mutable; `let`/`const` → immutable. `state` → `is_state=true`, mutable. `struct` field assign mutates shared `fields`. List/Map/Store mutate shared `Rc`. 
- **`const`:** item-level; evaluated once at load; **cap_stack pushed empty** (no caps inside); **`?` forbidden `R-602`**; immutable. `[checked]` item-only. 
- **`eval_program`:** load imports; process items in order; **`main` called if present** (`run_main`); returns last `Value`; `ItemKind::Stmt` side effects; `R-603`. 

### B.5 Blocks `[runs]`

`block` = child scope; `stmts` sequential (non-`Val` `Control` short-circuits); **`tail`** last expr = value; no tail → `()`. `block_or_inline`. `transaction` body is a `block` (child scope via `eval_block`; assignment walks outward). `match` arm own child. `for`/`while` body child. `if`/`else` use caller env (no extra block scope beyond inner `block`s). 

### B.6 Assignment `[runs]` `[checked]`

```ebnf
assignment = ternary , [ ("="|"+="|"-="|"*="|"/="|"??=") , assignment ] ;   (* right-assoc; result () *)
```

- **Assignment evaluates to `()`** `[checked]`. Targets: `ident`, `.field`, `.0`, `[index]`. **No pattern `let`.** 
- `=` replace; `+= -= *= /=` `apply_compound_op(eval_binary)` read-current+write; `??=` if `Option(None)`→set, `Option(Some)`→keep, else keep (`apply_compound_op CoalesceAssign`). 
- `ident`: `env.assign` → **`O-301` if immutable**; reactive trigger §D if `is_state`. `.field`: struct field (`R-105`/`T-214`). `[i]`: list (int; **negative = len+i**; `R-106`; `R-...`), map (insert if missing!), `T-214`. `R-105`. 
- `P-103` invalid target. 
- **Reactivity:** assigning `state` → `dirty_states`; if `tx_depth==0` `commit_reactive({name})` immediately; else deferred until outermost `transaction` ends §D. `[runs]` `[checked]`. 

---

## C. Functions, Closures, Concurrency `[runs]` `[checked]`

### C.1 `fn` & closure calls (`call_value`) `[runs]`

- **`NativeFn`:** `require_cap` for each `required_caps`, then `func(args, self)`. 
- **`Closure`:** child env on captured `env`; **params bound left→right; `arg[i]` else `param.default` (evaluated in child env) else `R-101`; extra args ignored**; **`validate_refinement(param.ty)`** on each arg `[checked]`+`[runs]`; `uses` (`Some`): `require_cap` each + **`cap_stack.push(set)`** for body duration `[checked]` `E-401`+`[runs]`; typestate `@requires` **`T-281`**; body; `cap_stack.pop()`; **`@transitions(to:)`** sets receiver typestate after success; `return`/`try`→value; `R-103`. `is_async` currently inert. `[checked]`. 
- **Method call** `x.m(args)`: impl-method table `(type,method)`; prepend `self`; typestate check `T-281` before; `transitions_to` after; `Linear.consume/into_inner` `O-301`; `Cap.*` `E-403`; `Module`; capability-handler override §G. `eval_field`/`eval_method`. `[checked]`. 
- **Currying/partial:** not built-in; closures close over. **No named-arg reorder** at runtime (`[ident:]` name ignored, `[checked]` matches by position); named-field struct construction by name. **No varargs.** `R-101`. 
- **Arity:** missing→`R-101`; extra→ignored `[runs]`; checker strict `[checked]`. **R-102.** 

### C.2 `async`, `start`, `await`, `for await`, `Stream`, `streamed`, `cancel` `[checked]` `[aspirational]`

**Honest concurrency status:** syntactically full, **semantically minimal**. 

- `async fn` parses; `async |…|`. `start(expr)`. `await`. `for await`. `streamed T`,`Stream<T>`,`Task<T>`. `[syntax]`.
- **`[runs]` actual:** `start(inner)` **evaluates `inner` immediately** then `Value::Task(Box::new(v))`. `await` on `Task`→inner; `await` on non-`Task`→itself. `Value::Stream` is a **materialized `Vec`**; `for await x in s` = `for` over it (`is_await` ignored). `is_async` on closures ignored. **No preemption, no scheduling, no actual parallelism/async I/O, no task cancellation, no `cancel`.** `CHECKER-STATUS` `[not implemented]`, `SPEC.md` §6 `[aspirational]`. "Structured concurrency / sibling tasks lexically scoped" is **intended**, not runtime-guaranteed. `cancel(task)` **not keyword / not implemented**. `[aspirational]`. 
- `R-603`. 

---

## D. Transactional Reactivity `[checked]` `[runs]`

### D.1 `state`, `store`, `derived`, `effect`, `transaction`, `@history`, `lens`, `on`

- **`state name: T at tier = e`:** reactive mutable; `define(is_state=true, mutable=true)`; `@history`,`@sync`,`@durable`,`@quota`,`@tier`,`at tier`. `state` initializer can't use `?`. `[checked]`. 
- **`store name: T = e` + clauses:** `store` reactive + transactional; `invariant:` checked on writes `[checked]`; `on remove: cascade(child via field)`; `@history(limit)`,`@sync`,`@durable`; runtime `StoreData` rows+key+history+redo; `Value::Store`; `len`. `StoreData.snapshot/undo/redo_step`. `R-603`. `@history` partial; `@sync` partial `[aspirational]`. 
- **`derived name: T = e` (pure):** **memoized, dependency-tracked, recomputed lazily**; `read_tracker` records reads (idents); `deps`; `cached`. **`R-601`** cyclic; **`R-602`** `?` forbidden; pure `[checked]`. **`@`**… 
- **`effect [on a,b | (a,b)] [when cond]:`:** `EffectNode`; runs **post-commit**; only if `deps` empty or any `changed`; `when` truthy; new child env; errors inside propagate; **not** at init? `effect` registered; fires on changes. `R-602`. `[checked]` `R-602`. 
- **`transaction:`** (`Stmt` + `Expr`): `tx_depth += 1`; batch `dirty_states`; **atomic `commit_reactive` once at `tx_depth==0`**; nested transactions flatten; **result returned**; effects see **post-commit** values; **`R-…`**; `transaction` body is a `block` (child scope; assignments reach outer scopes). `[checked]` `[runs]`. *Honesty: runtime isn't fully atomic on error — in this implementation individual writes already made are **not** rolled back on inner error, and `commit_reactive` **still runs** at `tx_depth==0` (effects fire); `SPEC.md`'s "atomic batch" is `[checked]` intent, not a runtime rollback guarantee.* 
- **`@history(limit: n)`** store snapshots + undo/redo `[aspirational]` partial. **`lens`** `[checked]` `L-104/L-211`,`O-320` + `[runs]` partial. **`@sync(consistency:eventual|causal|strong|presence,…)`** `[aspirational]`; **`@durable`** `[aspirational]`; **`@tier`/`at tier`** `TierLocus` `client|edge|origin|server|worker|gpu|npu` `[checked]` partial. **`@consequential`,`@autonomous`** `[aspirational]`. 
- **`on hook …:`** `OnHandler` `[runs]` no-op base + hooks wired by web/reactive `[checked]`. **`@env`** style `[runs]`. 

### D.2 `commit_reactive` — glitch-free `[runs]`

`reactive.rs::sort_dependency_map` topological (deps first; cycles appended; sorted). On change set:

1. seed `changed` with `dirty_states`. 
2. recompute **dirty** `derived` in **topological order** (`dep ∩ changed`); **value-equality cut-off** (`old != new` ⇒ propagate `changed`); `R-601`. 
3. run `effect`s whose `deps` intersect `changed` (or empty); `when`. 
`derived` recomputation pushes **empty cap_stack** (no caps in pure derived!) `[checked]`. `read_tracker` propagates nested reads. **`R-602`,`R-603`,`R-601`.** 

---

## E. Operators & Built-ins `[checked]` `[runs]`

### E.1 Unary `[runs]`

- `-x`: `Int`,`Float`,`Decimal`,`Quantity`; `T-214`. `not x`→`!is_truthy`. `bnot x`→`!i64`. `&x`,`&mut x`→`x` (erased; `[checked]` ownership). 
- **`Neg` `-`, `Not`, `Bnot`, `Borrow`, `BorrowMut`.** `!` Never type. `-` unary vs `^` §SYNTAX. 

### E.2 Binary `eval_binary` `[runs]`

**`==`/`!=`** structural (§A.2). 

**`+`:** `Int+Int` **wrapping**; `Float`; `Decimal+Decimal`; **`Int↔Float`**; **`Str+Str` concat**; **`List+List` concat**; **`Quantity+Quantity` same-dim canonical `scale==1`** (`T-214`); `[checked]` no widening `T-271`. 
**`-`:** analogous; quantity same-dim canonical. 
**`*`:** int wrapping; float; dec; int↔float; **`Quantity*(Int|Float)`**; **`Quantity*Quantity`** canonical, `prod_unit.is_dimensionless→Float`; **`Str * Int` repeat**; `T-214`. 
**`/`:** **`Int/Int`: divisible→`Int` else `Float`!** `Int(0)`→**`R-107`**; `Float`→`Float`; **`Quantity / (Int|Float|Quantity)`** canonical; `dimensionless→Float`; **`R-107`**; `T-214`. *(checker `T-271` + `T-214`.)* 
**`%`:** `Int%Int`→`Int`; `R-107`; else `as_f64 % `; percent unit `pct`. `T-214`. 
**`^`:** `Int^nonneg→Int`; **`Quantity^Int`**; `Quantity^0.5 sqrt`; integer float exp; **non-rational `T-214`**; else `f64.powf`. dimension `m^2`,`m^(1/2)`,`m^-1`. 
**`< <= > >=`** §A.2; **`R-108` NaN**; `T-214`. 

**Integer overflow:** `i64::wrapping_*`. **`R-107`** zero; **`R-108`** NaN cmp. **`R-106`**. 

### E.3 Short-circuit & coalescing `[checked]` `[runs]`

- `a and b`: eval a; if !truthy→`false`; else `truthy(b)`. `a or b`: if truthy(a)→`true`; else `truthy(b)`. **bool result; `and`/`or` keyword; short-circuit; `[checked]` bool.** 
- **`a ?? b`:** eval a; **`Option(Some(x)→x`, `Option(None)→eval b`, other→a**. left-assoc. `x ??= y`. **no `!!`.** 
- **`cond ? a : b`** ≡ `if`. `else` `()`. 
- `and`/`or` no mixed `&|` precedence surprises §SYNTAX. 

### E.4 `?` `Try`, `Result`, `Option`, `panic` `[checked]` `[runs]`

- **`e?`:** `Result::Ok→v`, `Result::Err(e)→Control::TryFail(Result::Err(e))`, `Option::Some→v`, `Option::None→TryFail(Option::None)`, else `T-214`. Unwinds fn → **`eval_program` top `TryFail→Ok(v)`**; **`R-602` inside `derived`; `R-103`.** 
- `Result`,`Option`. `Some/None/Ok/Err`. `expect_validation_error`. 
- **`panic(msg)→PANIC`.** `!`. 

### E.5 Strings, interpolation `[checked]` `[runs]`

- **`"...{expr}..."`:** parts; `expr.display_str()`; **`Secret`→`F-501`**; **pure-only `[checked]`**; `{{`/`}}`/`\{`/`\}`; escapes §SYNTAX; nested; `expr` full. `Str`. `r"..."`. `b"..."`. `'c'`. 
- `display_str` vs `display_repr`. `format_float`. 

### E.6 Collections `[runs]` `[checked]`

- `[…]`,`[]`,`[k:v]`,`[:]`,`(…)`,`()`,tuple `.0`,`x[i]`,**negative index**,`R-106`,`R-105`, `for`, `len`,`is_empty`, map `k:v`, `Map`, `Set`, `List`, `Vec`, `Stream`, `Store`,`Str` index→`Char`,`Str.len`=chars,`Bytes.len`, `Quantity.value`,`Quantity.unit`,`x.field`,`Module`. `.method`. `+`. `[checked]`. 

### E.7 Ranges `[checked]` `[runs]`

`a..b`,`a..=b` **i64 only** `T-214`; **materialized `List<i64>`**; `for`; `pattern ranges`. `..`. 

### E.8 `@diff` & `grad` `[checked]` `[runs]`

`@diff fn`, `grad(f)`, `grad(f, at: x)`, `grad(f, @: x)`. **Forward-mode dual numbers `Dual{val,deriv,unit,deriv_unit}`**; `ℚ¹²`; **`df/dx` unit = `out_unit - arg_unit`** (`x:m->m^2`→`m`, `x:m->f64`→`1/m`); pure; wrt `params[0]`; scalar; returns `Value` or `NativeFn`. `R-106`,`T-214`. `@diff(smooth,max_tape)` `[aspirational]`. 

### E.9 `query`/Datalog `[checked]` `[runs]`

§K. 

### E.10 `declassify`, `attest`, `handle`, `Secret`, `Linear` `[checked]` `[runs]`

§G + `SYNTAX.md`. 

---

## F. Patterns `[checked]` `[runs]`

`bind_pattern(pat,val,env)->bool`. 

- **`_`** true. **`ident`** bind. **`x @ p`** bind-at. **`x: type`** bind + `[checked]` type-narrow (runtime always binds). **literal** `Value::eq`. **`-lit`.** **int range** `a..b`/`a..=b` + **`Quantity` range same-dim scale-normalized**. **tuple** arity. **list** arity. **`Some(v)`,`None`,`Ok(v)`,`Err(e)`,`Enum`,`Enum.Variant`,`Enum.Variant(…)`,`Enum{…}`** `[runs]`. **struct `S{f, f: p, ..}`** name+fields; `rest` `[checked]`, runtime ignores `..`. **`a | b | …`** ordered; **snapshot + merge bindings**; first match. **`when` guard** after bind. 
- **`match` exhaustive `[checked]` `T-260`** witness; `default:` `T-262`; `case`. **runtime `T-260`** non-exhaustive. **no fallthrough; first match wins.** `[checked]`. 
- `if let`, `while let`, `for`. **no `let`-pattern.** 

---

## G. Capabilities & Information Flow `[checked]` `[runs]`

### G.1 Capabilities `[checked]` `[runs]`

- **Closed `KNOWN_CAPABILITIES` (20):** `Clock Random Net Storage Clipboard Camera Microphone SpatialSensor Haptics Gpu Npu Identity Audit Files Process Deploy Pedersen Console Fs Env`. `E-405`. **No ambient authority; `import`≠authority.** 
- **`uses { … }`** on `fn`/`async fn`/component/behavior/service/view/`handle`-type; **`uses { * }` `E-402`.** **calling higher-authority fn without declaring `E-401`.** `export fn` explicit `[checked]`. 
- **`require_cap(cap)`:** `handlers[cap].last()` **OR** `current_caps`. `cap_stack`. **`uses {…}` pushes exactly `set` for body; `derived` pushes `∅`; `const` pushes `∅`.** runtime `E-401`. `NativeFn.required_caps`. `E-403`. 
- **`handle Cap with handler:`** (`Stmt`+`Expr`): push handler on `handlers[cap]`; body; pop. **`Cap.method(...)` dispatches to handler member first** (`E-403` deny `__cap_policy=="deny"`); else real. **monotonic narrowing `E-402`** `check_runtime_narrowing` + `[checked]`; **no widening; `__cap_scope` prefix; `__cap_policy`; `E-401`.** `handle` target form `handle T: with …`. `with`. 
- **`.attenuate`, `.delegate(to: did)`, `.revoke(child)`, `.use_scoped`, `.scoped`, `.cap`, `Cap<C>`, `CapToken`, `Pinned`, `@capability`, `@authority`, `@checkpoint_floor`, `KeyEvent`, `OsGrant|OperatorGrant|ProxyOf`, `Audit`.** `[checked]` partial + `[runs]`. 
- **`.revoke` transitive** `RevocationSet`+`cap_parents` walk; `E-403`. **`is_cap_revoked`.** `[runs]`. 
- **`@capability` descriptor** `scope/grant_source/ops/attenuation/audit/expires` `[checked]` partial; `C-312`. 
- **`bs --sandbox --allow Cap,…`** `set_sandbox_caps`. `[runs]`. `Security` not a cap. `Pedersen` cap. 
- **`@consequential`,`@autonomous`,`@edge_disclosure`** `[checked]` partial. 

### G.2 `(Confidentiality, Integrity)` lattice `[checked]` `[runs]`

`bs_ir::tir::SecurityLabel { conf: ConfLevel, integ: IntegLevel }`. 

- **Conf `Public(0) < Internal(1) < Secret(2)`.** `join=max`. **Integ `Trusted(0) < Validated(1) < Untrusted(2)`.** `flows_to: conf<= && integ<=`. 
- **`Secret<T>`** (`Value::Secret`); **can't reach public sinks** (`Console`, interp, logs, presence) **`F-501`**; `contains_secret`. 
- **`declassify(...)`** requires **`Audit` `F-502`** + **non-empty `why:`/`reason:` `C-511`**; **`@edge_disclosure` for `tier(edge)` `C-510`.** call+clause §SYNTAX. `[checked]`. 
- **runtime `declassify`:** `require_cap("Audit")`, eval, **audit log** `declassify`, **unwrap `Secret`**, return. `tier`. 
- **Integrity:** `str<Untrusted>`→`Validated` via `validator`/`sanitizer` `F-505`; `Trusted` via `attest(…,as:Trusted,evidence:…,audit:…)` `F-504`,`Audit`; drop `F-503`. `Tainted`. **`F-502`.** `[checked]`. 
- **`attest(...)`** runtime `require_cap("Audit")`, audit, return value. `[checked]`. 
- **`Public/Internal/Secret`,`Untrusted/Validated/Trusted`.** `@require_integrity`,`@boundary_checked`. `C-501…C-511`. 

### G.3 `Linear` & ownership `[checked]` `[runs]`

`Value::Linear`, `consumed`. **`Linear<T>`,`@linear`.** `O-301` every-CFG-path `[checked]`; `.consume()/.into_inner()` once `O-301`. no `@sync`. `O-320`. affine/`Copy`/`@copy`. `[checked]`. 

### G.4 Typestate `[checked]` `[runs]`

`@state(S…)`,`@requires(S)`,`@transitions(to:S)`, `T-280`,`T-281`,`Struct.state`,`@state(Next=,Rejected=)` `[aspirational]`. `@requires` checked caller+callee; `@transitions` after. runtime `T-281`. 

---

## H. Structs, Enums, Traits, Typestate `[checked]` `[runs]`

- **`struct`:** named fields; `=` defaults (pure, applied first, overridden); **no positional**; `BTreeMap`; `@copy/@linear/@derive/@eq_approx/@state/@require…`; `@state`. `self`,`Self`. `[checked]`. 
- **`enum`:** closed/`open`; variant arity; `Value::Enum`; `match`. `Option`/`Result` `Value::Option`/`Value::Result`. `@derive`. `[checked]`. 
- **`trait`/`impl`:** `type Out`, defaults, `impl Trait for T`, `[T]`, coherence `[checked]`; runtime method table `(type,name)`; **`impl` fns only**; no assoc-type binding `[syntax]`. `[checked]`. 
- **Constructors** `Some Ok Err Name(...)`. `[checked]`. 

---

## I. Refinements, Boundaries, Validators `[checked]` `[runs]`

- **`type X = T where P`**; `self`; quantifier-free difference-logic `x-y<=c`,`x<=c`,`x=y`,`and`,`or`,…; **Bellman-Ford `T-472`,`T-471`.** `@verify(strict)` `T-509`; `@verify(exempt)` `X-442`. `[checked]`. 
- **Runtime `validate_refinement`:** `TypeExpr::Named`→`refinements[name]`, eval pred with `self`, truthy; else **refinement error (`T-241`)**; called on `let`,`state`,param binding. `[runs]`. 
- **`validator Name.f(params)->bool cost: <= …:`**; **pure `E-404`**; **`cost` budget `T-617/T-618`,`K-503 BudgetExceeded`,`@budget(size:…)`.** `ValidatorRegistry`; `expect_validation_error`. `[checked]`. 
- **Boundary sizing** `str<N>`,`Bytes<N>`,`table<…,max:N>`,`@budget`,`T-617/T-618`. **Two-phase atomic `decode_atomic`** `DecodeError`,`K-…`,`str<Untrusted>`,`Validated`. `[checked]`. 
- `@verify`. no unchecked `as`. `Safe boundaries`. 

---

## J. `@capability`, `@history`, `@sync`, `@durable`, `migrate`, stores `[checked]` `[aspirational]`

`@capability`. `@history`. `@sync`. `@durable`. `@quota`. `@ordered`. `@alias`. `@preserve_unknown`/`@drop_unknown`. `migrate T from v1 to v2:`. `store`. `@sync` `presence`. **`@sync`,`@durable`,`@history`,CRDT,`migrate`,`@ordered`,`@alias`,`@preserve_unknown`,`@drop_unknown`,`Pinned`,`@checkpoint_floor`,key-rotation `KeyEvent`** `[checked]` partial + `[aspirational]`. Structural `K1–K7` + `C-501…C-506` §K. 

---

## K. Datalog `[checked]` `[runs]`

`crates/bs-runtime::datalog::DatalogEngine`. 

- **`rel name(params):`** extensional (`cond`/`false`/block) or intensional **`:-`** body; multi-rule accumulate (`BTreeMap<_,Vec<RelDef>>`); head; `rel_param`. 
- Body atoms `rel(...)`, **`not rel(...)`** negation, **filter** expr; joins on shared vars; built-ins. 
- **Stratified semi-naive bottom-up fixpoint** `evaluate_all`; `compute_strata` (`positive keep`,`negated +1`); `R-604` unstratifiable; **monotone lattice `aggregate field: op monotone|nonmonotone support_index=…`** `min max count sum union`; `@monotone/@nonmonotone`. `R-604`. **fixpoint cap 256.** `[checked]`. 
- **`query(|v1,…| rel(args))`** / **`query(|v| rel(...))`**; query vars = **unbound output slots**; bound = patterns; **1 unbound→value; >1→`Tuple`; 0→full row `Tuple`; dedup;** `query` also `ExprKind::Query`. `[checked]`. 
- `.assert`,`.retract`; `materialized`. `R-604`,`S-…`. 

---

## L. `@diff` / BS-Core / `K1–K7` `[checked]` `[runs]`

### L.1 `@diff` autodiff `[checked]` `[runs]`

§E.8. `crates/bs-runtime::autodiff`. 

### L.2 BS-Core desugaring (`crates/bs-ir`) `[checked]`

`desugar_program`. **`c ? a : b` → `ExprKind::If`.** **inline `fn f()=e` == `fn f(): e`.** **block==inline.** then→`bs-ir`. `R-…`. 

**BS-Core kernel** `crates/bs-ir::core_kernel::{CoreTerm,CoreTy}` (`Unit`,`Nat`,`Bool`,`Pair`,`Fn`; `Zero/Succ/Pred/IsZero`,`True/False`,`Var`,`Lam`,`App`,`Let`,`Fst/Snd`,`If`,`Fix`; **call-by-value**; capture-avoiding substitution `F4`; small-step; bidirectional inference; **bounded exhaustive soundness**; `CoreTy::…`). `tir::Ty`. `cfg.rs`. `[checked]`. 

### L.3 Structural canonicalization `K1–K7` + SHA-256 `[checked]` `[runs]`

`crates/bs-codegen::canon` + `bs-runtime::canon`. **order-invariant K1…K7; SHA-256; `C-501…C-506`,`K-503`.** `ContractFingerprint`. `bs fingerprint`. `@evidence(proven|validated|assumed)`,`ProvenanceClass`,`@verify`,`@budget`,`@consequential`,`@autonomous`. signed `manifest`. `[checked]` partial. 

---

## M. `Session`, `Service`, `Product`, `Catalogue`, `migrate`, UI `[checked]` `[aspirational]`

- **`session`** `[checked]` projection scaffolding; `S-701`,`S-702`,`S-604`; **full multiparty endpoint projection `[aspirational]`.** 
- **`service`** `[checked]`; `route`. **`product`** `[checked]`; `@edge_disclosure`,`on_stale`,`@consequential`,`@autonomous`,`@tier`; `X-801/X-802`,`T-641` partial. **`@durable`.** 
- **`catalogue`** `[checked]` CLDR `G-210/G-212`,`@locales`,`@plural_rule` partial; **`@consequential`/`@autonomous`.** 
- **`component/behavior/mixin/view/tokens`** `[checked]`+`[runs]` web `bs build` `[runs]` HTML5+det CSS+JS+`manifest`; `A-*`,`V-301`; **`@env`,`@tier`,`@render`,`@focus_order`,`@edge`,`@server`,`@client`,`@history`,`@sync`,`@durable`,`@locales`,`@plural_rule`,`@evidence`.** `@diff`. 
- **`migrate`** `[checked]`. `migrate`. 
- **`streamed`,`@streamed`.** 

---

## N. Modules, `const`, `main`, program `[checked]` `[runs]`

- `eval_program_in`. **`std/` reserved.** `N-201/N-202`. `Module`. `load_import`. `modular::*`. `bs-runtime::module`. `bs.toml`. `.bs/.bst`. `module`. 
- `main`. `bs run`. `bs test` `test`/`property`+`expect`+`expect_validation_error`. `last`. `R-602`. 
- `@capability`. `Secret`. `@edge_disclosure`. 

---

## O. Runtime Errors `[runs]` + Static `[checked]`

`BsError{code,message,span}`. `BsResult`. `Control` not error. 

| Code | When |
| :--- | :--- |
| `PANIC` | `panic(msg)` |
| `R-101` | missing argument (no default) |
| `R-103` | `break`/`continue` as value; uncaught break/continue in fn; outside loop |
| `R-105` | no field/key/module member; `R-106` index/key out of bounds; `R-107` division/modulo by zero; `R-108` NaN comparison |
| `R-601` `R-602` `R-603` `R-604` | reactive cycle; `?` in `derived`/`const`; reactivity violation; Datalog stratification |
| `T-214` | runtime type/unit mismatch; `T-260` non-exhaustive; `T-271` widening; `T-281` typestate; `T-241` refinement; `T-280`; `T-471/472`; `T-509`; `T-617/618`; `T-641`; `P-…`,`L-…`,`N-201`,`N-202`,`U-201`,`U-202` `[checked]` |
| `O-301` `O-320` `O-311…` | immutable/linear; borrow; derive `[checked]`+`[runs]` |
| `E-401` `E-402` `E-403` `E-404` `E-405` `F-501…F-505` `C-510` `C-511` `C-501…C-506` `K-503` `S-*` `G-*` `X-*` `A-*` `V-301` `N-201` | capability/flow/canon `[checked]`+`[runs]` |
| `TEST-FAIL` | `expect_validation_error` failed; `test` fail |
| `R-…` `K-…` `F-…` `E-…` `P-…` `L-…` `N-…` `T-…` `O-…` `S-…` `G-…` `C-…` `X-…` `V-…` `A-…` `U-…` | full catalog `CHECKER-STATUS` + `SYNTAX.md §15` |

---

## P. Determinism & `Value::display` `[runs]`

`BTree*`, no hash-order, no time/random without cap, `format_float`, `display_str`/`display_repr`, `@history`, `K1-K7`. `@diff`. `@evidence`. 

---

## Q. Reconciliation vs `SPEC.md` / `reference/` / `docs/` (honesty)

| Topic | Claim elsewhere | **This spec (verified)** |
| :--- | :--- | :--- |
| Evaluation | "glitch-free transactional reactivity"; `@sync`; `cancel`; structured concurrency | reactivity `[checked]+[runs]`; `@sync/@durable/@history` partial `[aspirational]`; **`cancel` absent**; concurrency **eager** `[aspirational]` |
| Types | full HM L1; L2 `ℚ¹⁰`; L3 SMT; L4; full session; `@zk`; `@npu/@gpu/@wasm`; fixed-point | **L1 bidirectional `[checked]`; L2 `ℚ¹²` `[checked]`; L3 difference-logic+bounded `[checked]`, no SMT; L4 partial; session scaffold; placement `[aspirational]`; `Decimal` `Value`, storage `[aspirational]`; `@zk` `[aspirational]`; `T-271`; `Value::Decimal`; `Decimal` not in `Ty::…` runtime `Value`** |
| Unit scale custom | `unit cm = 1/100 m` | syntax `[checked]` **but scale rejected `U-201`**; builtin scaled; `unit name=expr` `[SYNTAX §8.3]` |
| `?` | `Result/Option` | `Result::Err`,`Option::None`; `R-602`,`R-103`; `TryFail`; `??` |
| Mutation | affine/`Copy`/`@linear`; `O-320`; lens | `[checked]`; runtime `O-301`; `&/&mut` erased runtime |
| `Secret`/flow | `(C,I)`; `F-501…`; `declassify` `Audit`; `@edge_disclosure` | `[checked]`+`[runs]`; `SecurityLabel`; `F-502`,`C-510`,`C-511`; `@consequential`… |
| `@history`,`@sync`,`@durable`,`@tier` | … | `@history`,`@sync`,`@durable`,`@tier`,`at tier`,`TierLocus` `[checked]`+`[runs]` partial `[aspirational]` |
| `service/product/catalogue` | … | `[checked]`+`[runs]` partial; CLDR partial |
| `@derive` etc | ~48 attrs | syntax; subset honored `CHECKER-STATUS` |
| `K1-K7`,`@evidence`,signed | … | `K1-K7`,`C-501-506`,`@evidence`,partial signed `[checked]`+`[runs]` `[aspirational]` |

**Honesty (mirrors `CHECKER-STATUS`):** ships real compiler+runtime; **not a conformance certificate**; `SPEC.md` intended; `reference/` book aspirational; `CHECKER-STATUS`+`TODO` gaps; `R-*`/`PANIC` runtime vs `X-NNN` checked. `docs/ARCHITECTURE`. 

---

*Semantics ground truth = `crates/bs-runtime` (`runtime.rs`,`value.rs`,`reactive.rs`,`datalog.rs`,`autodiff.rs`,`validator.rs`,`module.rs`,`json.rs`,`canon.rs`) + `crates/bs-ir` (`desugar.rs`,`core_kernel.rs`,`tir.rs`,`cfg.rs`) + `crates/bs-check` (`types.rs`,`refinement.rs`,`ownership.rs`,`authority.rs`,`domain.rs`,`env.rs`,`resolve.rs`) + `crates/bs-units`. Surface syntax = `SYNTAX.md`.*
