# BetterScript — Radical Rebuild

**Name:** BetterScript (`.bs` / `.bst`, `bs.toml`, `bs`, `bs-*`). Nothing is
renamed; **no separate product, no "Tessera."** This document is the design for
evolving the *existing* language (see `docs/REBUILD-AUDIT.md` for what exists
and is preserved) into a radically more advanced, optimized, fundamentally
different technology intended to **replace HTML, CSS, and JavaScript**, while
keeping everything that is already sound.

North star: **one unified language for structure + style + behavior; compile +
efficiently interpret; emit tiny, portable, self-describing executable units;
exceptional performance, flexibility, expressiveness, developer experience.**
"Think beyond existing paradigms" without discarding BetterScript's verified
foundations.

Honesty rule (inherited): every feature is tagged **[have]** (implemented +
tested), **[scaffold]** (code exists, not fully wired/verified),
**[roadmap]** (designed here, not built). Nothing aspirational is reported as
done.

---

## 0. What "fundamentally different" means concretely (not renaming)

Today BetterScript is already unified *source*, but web output is **lowered to
HTML + CSS + JS** (`bs-codegen::web`), i.e. it re-emits the three legacy web
formats. The rebuild's core move:

> **Stop emitting HTML/CSS/JS as the primary artifact. Emit a tiny portable
> BetterScript executable unit (`.bsc`) that carries structure, style, behavior,
> reactivity, and capabilities together, and run it on the BetterScript VM with
> a host. Keep HTML/CSS/JS lowering as an optional *compatibility target*, not
> the center.**

Everything else (type system, units, capabilities, reactivity, Datalog,
autodiff, canonicalization) is preserved and *feeds* this unit.

---

## 1. One unified model replacing HTML / CSS / JS

Three legacy formats → one typed tree + one behavior model + one style model,
all in BetterScript, all compiled to `.bsc`.

### Structure (replaces HTML)
- `component` / `view` / `behavior` / `mixin`, `ViewNode`, slots, `for`/`if`
  inside views, `$group.token`, typed props, `uses`. **[have]**
- A **portable semantic element tree**, not a DOM clone: `UiNode` & compiled
  `CompiledViewNodeDesc` serialized in `.bsc` v4 and mounted live by
  `LiveComponent`. **[have]**
  No HTML strings; accessibility is *checked* (`A-1xx`,`V-301`). **[have]**
- No `<script>`, no `onclick="…"`, no `<style>` strings; events are typed
  handlers bound to compiled `.bsc` chunks; style is evaluated data. **[have]**

### Style (replaces CSS)
- `style` + `.bst` design-token modules, `$group.token`, dimensional units
  (`px`,`rem`,`em`,`vw`,`vh`,`fr`,`%`, rational dims), `@media`-style
  conditionals (`@env`/`when`), computed styles as **pure derived expressions**. **[have]**
- **Style is compiled & component-scoped** (`CompiledStyleItemDesc`,
  `bs-render::paint` perceptual `oklch`/`oklab`/`display-p3` + WCAG contrast),
  not cascaded globally; web CSS vars `--g-k` + `--bs-g-k` remain in the
  compatibility target. **[have]**

### Behavior (replaces JavaScript)
- First-class **structured concurrency**, **capability-safe** effects, no ambient
  authority, no `eval`, no prototype pollution, no `==` coercion (`T-*`,
  strict types), no implicit globals. **[have]**
- **Reactivity is in the VM**, not a library. **[have]**

### Replacing the DOM/runtime
- The VM owns the reactive **scene graph** (`bs-runtime::scene`,
  `LiveComponent::refresh` -> `Vec<RenderPatch>`); `bs-render` owns layout,
  display lists, glyph/SDF rasterization, and `rasterize_dirty`; `bs-platform`
  coordinates multi-capsule hosting and surface composition. **[have]**

---

## 2. Compilation + efficient runtime interpretation (one pipeline)

```
source .bs/.bst
  → bs-syntax        lexer + layout + parser → AST            [have]
  → bs-check         L1–L4 + domain → CheckResult             [have]
  → bs-ir::desugar   BS-Core                                  [have]
  → bs-ir::bytecode  BytecodeCompiler → BytecodeModule         [have]
  → bs-ir::optimize  sound peephole/const-fold/jump-thread    [have]
  → bs-ir::lower     `.bsc` v4 `ExecutableUnit` lowering (`bs-ir::lower`)   **[have]**
  → bs-ir::executable → `.bsc` v4 (`write_unit` / `read_unit`, `bs-ir::codec`) **[have]**
  → bs-runtime VM (`bsc_vm` + `LiveComponent` + `bs-platform` `Capsule`s)      **[have]**
```

"Combines compilation with efficient runtime interpretation": **AOT compile to a
compact bytecode unit + efficient interpreter**, not source-tree-walking, not
(required) native AOT. (Native/`wasm` targets remain **[roadmap]** placement,
not a replacement.)

### Performance strategy **[have]** unless noted
- **Compact stack bytecode**, O(1) locals, register-free; closed-over upvalues;
  **constant pool** interning (`names`, `constants`, `bytes_pool`, `match_sites`, …).
- **Sound bytecode optimization** (`optimize_module`): no-op/dead-pop removal,
  constant folding with runtime-identical numeric semantics, unary folding,
  jump threading, unreachable elimination, append-only constants, span
  preservation, jump-target safety. **[have]**
- **Cheap values**: `Value` enum, `Rc` sharing, `Copy` scalars, **exact
  `Decimal`**, dimensioned `Quantity`; **no boxing for scalars** in hot paths.
  **[have]**
- **Reactivity minimal work**: dirty tracking, glitch-free topo order, cached
  `derived`, only re-run affected effects, batched `transaction`. **[have]**
- **Capability checks are compile-time first**, runtime re-check at capsule and
  function boundaries (`--sandbox --allow`, `CapsuleSpec`). **[have]**
- **Deterministic, fuel-metered & heap-budgeted** `.bsc` VM execution
  (`BSC-FUEL-001`, `BSC-MEM-001`, checker `cost:`, validators). **[have]**
- **K1–K7 canonical form + SHA-256 `ContentStore`** (`bs-platform`) enables
  **content-addressed unit deduplication** across capsules and `bs fingerprint`. **[have]**
- **Tiny artifacts**: LEB128 `.bsc` v4, interned strings, self-contained UI/style
  descriptors without web boilerplate. **[have]**

---

## 3. The portable executable code unit: `.bsc` v4 `ExecutableUnit`

Kept + evolved; not invented. **No new name.**

- **Magic `BSC1`, version 4 (reader backwards-compatible with v3), section table,
  little-endian, unsigned+signed LEB128.** **[have]**
- **Sections**: `Header` (name, entry, source-hash SHA-256, capability grants),
  `Strings`, `Constants` (unit/bool/int/i64 signed/float/decimal/char UTF-8/str/bytes/quantity),
  `Types`, `Functions` (code + metadata + caps + entry), `Reactive`, `Capabilities`,
  `UiTree`, `Debug`, and `Bundle` (`bs-ir::codec` encoded components, styles, mixins,
  decls, stores, match sites, and fn extras). **[have]**
- **Execution**: `bs-runtime::bsc_vm` executes all lowered opcodes inside `Runtime`,
  sharing stdlib, transactions, reactive graph, Datalog, and autodiff (`eval_unit_grad`). **[have]**
- **Fingerprint** `fingerprint_unit` SHA-256. **[have]**

---

## 4. VM + Post-Browser Platform Host (`bs-runtime` + `bs-platform`)

One VM core (`bs-runtime::bsc_vm` hooked via `UNIT_CHUNK_BASE` into `Runtime`).
Every `.bsc` v4 unit shares `Runtime`'s stdlib, ACID transactions, reactive DAG,
Datalog, autodiff, capability revocation, and `LiveComponent` UI engine. **[have]**

`bs-platform` layers isolated multi-capsule execution on top:
- **`ContentStore`**: SHA-256 `Arc<ExecutableUnit>` deduplication across capsules. **[have]**
- **`ServiceBus` / `TypedChannel`**: typed in-memory `Value` IPC enforcing `Secret<T>` non-interference (`F-501`). **[have]**
- **`Capsule` & `PlatformWorkspace`**: capability attenuation (`E-402`), transitive revocation, parent-child `EmbeddedSurface` composition, `hibernate()`/`wake()` state snapshots, pointer hit-testing, and incremental `rasterize_dirty`. **[have]**
- Host window/GPU swapchain integration (`winit`/`wgpu` equivalent) and WASM/AOT backends remain **[roadmap]**.

---

## 5. Type system & expressiveness (preserved + extended)

Keep L1–L4 intact. Rebuild status:
- keep bidirectional HM + ADTs + `trait`/`impl` + exhaustive `match`.
- keep rational **ℚ¹² units**; add **comptime** unit computation. **[have]/[roadmap]**
- keep **refinements** (difference logic + bounded validators); roadmap **SMT**.
- keep **ownership/linearity** + lenses; harden soundness. **[have]/[roadmap]**
- keep **(Confidentiality × Integrity)** flow + capabilities; **[have]**.
- **effects** as first-class `uses` rows; **handlers**; **[have]**.
- **Datalog** relations; **session** types; **autodiff**; **[have]/[scaffold]**.
- **design tokens** `.bst` typed; **component contracts**; **[have]**.
- **typestate**; **[scaffold]**. **resource** `Linear<T>`; **[have]**.

---

## 6. Replacing the web stack — concrete output

Primary artifact: **`.bsc` v4** (+ `manifest.json`, content hashes, live `bs-render`/`bs-platform` host).
**Compatibility target** (kept): `--emit web` / default `--emit both` writes
`index.html`, `styles.css`, `app.js`, `manifest.json`. **[have]**

```
bs build app.bs --emit bsc -o dist      # pure portable .bsc v4     [have]
bs build app.bs -o dist                 # compat web + .bsc bundle  [have]
bs run dist/app.bsc                     # execute unit on VM        [have]
bs test dist/app.bsc                    # run tests inside .bsc     [have]
bs render dist/app.bsc                  # live VM native render     [have]
bs bench                                # reproducible benchmark suite [have]
```

A BetterScript app = a `.bsc` unit executed inside a `bs-platform` `Capsule`; **no hand-written HTML/CSS/JS**. **[have]**

---

## 7. Tooling / DX (preserve + sharpen)

`bs fmt` (idempotent canonical, `L-105`), `bs check`, `bs test`/`property` (`.bs` & `.bsc`),
`bs disasm -O`, `bs fingerprint` K1–K7, `bs audit`, `bs build [--emit bsc|web|both|native]`,
`bs run` (`.bs`/`.bsc`), `bs render`/`bs host` (live VM capsule), `bs bench`, `bs repl`,
LSP-shaped diagnostics (`X-NNN`, spans, hints, rendering), packages `bs.toml`/
`bs.lock`, sandbox `--sandbox --allow`, `ContentStore`, `reference/conformance`.
**[have]**. Roadmap: file-watching hot reload, GPU window backend, WASM/native AOT. **[roadmap]**

---

## 8. Hard lines carried over (not weakened by "radical")

- dependency-free Rust; acyclic `bs-*`; name **BetterScript**; **no Tessera**;
  no renaming.
- capability safety; no ambient authority; sandbox; info-flow; audited
  `declassify`; never silently leak `Secret`.
- deterministic, reproducible, fuel-metered; honest `[have]/[scaffold]/[roadmap]`.
- semantics-preserving optimization; never trade correctness for size/speed.
- preserve all existing verified behavior; this is **evolution**, not a rewrite
  that discards sound foundations.

---

## 9. Honest status summary

**[have] + tested:** no rename; dependency-free Rust workspace; full `.bsc` v4
`BytecodeModule -> ExecutableUnit` lowering (`bs-ir::lower` + `codec.rs`);
unified `.bsc` v4 VM execution & `LiveComponent` (`bs-runtime::bsc_vm`) with fuel/heap
quotas and `.bsc` `grad`; `bs-render` `oklch`/`oklab`/`display-p3` + layout + SDF/glyph
rasterizer + `rasterize_dirty`; `bs-platform` `ContentStore`, `ServiceBus`, `Capsule`
hibernate/wake, attenuation, and bounded surface composition; CLI `build --emit bsc|web|both|native`,
`run <.bsc>`, `test <.bsc>`, `render <.bsc>`, `host <.bsc>`, and `bench`.
**[scaffold]:** OS-level window/GPU swapchain, typestate state machines, session projection.
**[roadmap]:** SMT solver, native AOT / WASM targets, vector OpenType shaping, full CLDR.
