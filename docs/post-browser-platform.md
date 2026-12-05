# BetterScript Post-Browser Platform

This document describes the **implemented post-browser execution and presentation architecture** for BetterScript, grounded in the current workspace crates.

It does not rename BetterScript.

## 1. Unified Architecture

BetterScript integrates compiler, runtime, rendering, and multi-application hosting in one dependency-free Rust workspace:

- **Compiler & IR (`bs-syntax`, `bs-check`, `bs-ir`)**: parses unified `component`/`view`/`style`/`tokens` source, runs L1–L4 static checks (HM types, rational `ℚ¹²` units, refinements, linearity, authority, `(C,I)` flow), and lowers to portable **`.bsc` v4** binary `ExecutableUnit`s (`bs-ir::lower` + `bs-ir::codec`).
- **Execution & Reactive UI (`bs-runtime`)**: runs `.bsc` v4 units directly (`bs_runtime::eval_unit`, `run_unit_tests`) and mounts stateful interactive UI trees via `LiveComponent`, driving glitch-free reactivity, atomic transactions, Datalog, and bytecode forward-mode `grad` with fuel (`BSC-FUEL-001`) and heap (`BSC-MEM-001`) limits.
- **Native Rendering (`bs-render`)**: converts semantic scenes directly into laid-out geometry (`column`/`row`/`stack`/`grid`), perceptual `oklch`/`oklab`/`display-p3` colors, display lists (`FillRoundedRect`, `StrokeRoundedRect`, `BoxShadow`, `PushClip`/`PopClip`, `Text`), hit testing (`hit_test`), bitmap-glyph rasterization, incremental dirty-rect repaints (`rasterize_dirty`), and ANSI/text frames—with no HTML DOM or CSS cascade.
- **Multi-Capsule Host (`bs-platform`)**: replaces heavy multi-process browser tabs cleanly with:
  - `ContentStore`: SHA-256 content-addressed deduplication of immutable `Arc<ExecutableUnit>`s.
  - `Capsule`: sandboxed, fuel/heap-budgeted isolated units supporting monotonic capability attenuation (`E-402`), transitive revocation, parent-child `EmbeddedSurface` composition, and zero-parse `hibernate()` / `wake()` snapshots.
  - `ServiceBus` & `TypedChannel`: zero-serialization in-memory typed `Value` IPC enforcing `Secret<T>` non-interference (`F-501`).
  - `PlatformWorkspace`: unified spatial pointer click routing (`hit_test` -> ancestor bubbling -> atomic event transaction -> `RenderPatch` -> `rasterize_dirty`).

## 2. Artifact Targets & CLI (`bs`)

- `bs build <file.bs> --emit bsc -o <dir>`: compiles to `<stem>.bsc` + `manifest.json` (`bsapp/bsc-v4`, zero HTML/CSS/JS).
- `bs build <file.bs> -o <dir>`: default `--emit both` writes `<stem>.bsc` alongside compatibility `web_codegen` output (`index.html`, `styles.css`, `app.js`, `manifest.json`).
- `bs run <app.bsc>`, `bs test <app.bsc>`: executes `.bsc` binaries directly with `--sandbox`/`--allow`.
- `bs render <app.bs|.bsc>` / `bs host <app.bs|.bsc>`: mounts live `Capsule`s in `bs-platform` and emits `scene.json`, `layout.json`, `display.json`, `frame.ppm`, `frame.ansi`, `frame.txt`, and `manifest.json`.
- `bs bench`: measures `.bsc` size vs web bundles, source vs `.bsc` startup latency, `ContentStore` deduplication, capsule hibernation footprint reduction, and `rasterize_dirty` incremental pixel savings.

## 3. Current boundaries (honest)

- Presentation currently targets in-memory RGBA framebuffers, PPM image artifacts, and ANSI/text terminal frames; an OS windowing / GPU swapchain backend (`winit`/`wgpu` equivalent) is intentionally out of scope while keeping the core workspace dependency-free.
- Font rendering uses a fixed embedded 5x7 ASCII bitmap glyph set (`bs_render::font`), not vector OpenType/HarfBuzz text shaping.
- Compatibility HTML/CSS/JS output (`bs-codegen::web`) remains available under `--emit web` / default `--emit both`.
