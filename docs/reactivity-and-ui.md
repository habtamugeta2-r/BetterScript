# Reactivity, Structured Concurrency, and Semantic UI

BetterScript unifies push-pull transactional reactivity, structured async tasks, and accessible component/style compilation.

## 1. Transactional Reactivity

- **`state` and `store`:** Local reactive signals (`state`) and structured collections (`store` with `invariant:` and `on remove: cascade(...)`). `@history(limit: n)` records undo and redo snapshots.
- **`derived`:** Pure, memoized reactive computations. Cycles (`R-601`) and side effects (`R-602`) are rejected statically.
- **`transaction:` & `effect:`:** Mutations inside `transaction:` execute atomically and fire dependent `effect` observers once after commit.
- **`lens`:** First-class composable reactive paths checked for stability (`L-211`) and non-overlapping mutable borrows (`O-320`).

## 2. Structured Concurrency

- `async fn`, `start(expr)` (`Task<T>`), `await`, and `for await item in stream:` over `Stream<T>` parse and type-check statically.
- At runtime in the current tree-walking evaluator, `start` / `await` / `Stream<T>` execute eagerly; preemptive task scheduling and `cancel(task)` are not yet implemented (see `CHECKER-STATUS.md` and `SEMANTICS.md`).

## 3. Semantic Components, Styling, and Accessibility

- **`component` / `behavior` / `mixin` / `view`:** Modular UI building blocks with `logic:` state/methods, `view:` markup, and `style using Theme:` rules.
- **`.bst` Design Tokens:** Shared token modules defining `color` (`oklch`, `oklab`, `srgb`, `p3`), `space`, `radius`, `shadow`, `border`, `type`, `material`, `motion`, and `breakpoint`.
- **Deterministic CSS and web bundle (`bs build`):** Compile components, tokens, and product metadata into `index.html`, deterministic layered `styles.css`, interactive `app.js`, and `manifest.json`:

```bash
bs build examples/spatial_studio.bs -o out_dir
```

- **Static accessibility and keying verification:** Checks view trees for missing accessible labels (`A-101`, `A-102`), image alternative text (`A-103`), heading hierarchy (`A-104`), nested interactive elements (`A-105`), form/radio `fieldset` grouping (`A-106`), focus order deviations (`A-107`), `dialog` focus rules (`A-108`), accessible 3D `surface` exposure (`A-109`), static `oklch` contrast ratios (`A-110`), sanitized `markup` (`A-111`), keyboard paths on interactive spatial elements (`A-112`), landmark labels (`A-201`), reduced-motion style variants (`A-203`), and explicit `key=` values in reactive loops (`V-301`).
