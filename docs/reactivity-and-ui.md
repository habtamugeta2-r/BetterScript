# Reactivity, Structured Concurrency, and Semantic UI

BetterScript unifies push-pull transactional reactivity, structured async tasks, and accessible component/style compilation.

## 1. Transactional Reactivity

- **`state` and `store`:** Local reactive signals (`state`) and structured collections (`store` with `invariant:` and `on remove: cascade(...)`). `@history(limit: n)` records undo and redo snapshots.
- **`derived`:** Pure, memoized reactive computations. Cycles (`R-601`) and side effects (`R-602`) are rejected statically.
- **`transaction:` & `effect:`:** Mutations inside `transaction:` execute atomically and fire dependent `effect` observers once after commit.
- **`lens`:** First-class composable reactive paths checked for stability (`L-211`) and non-overlapping mutable borrows (`O-320`).

## 2. Structured Concurrency

- `async fn`, `start(expr)` (spawns a structured `Task<T>`), `await`, `cancel(task)`, and `for await item in stream:` over `Stream<T>`.
- Sibling tasks remain lexically scoped so background work does not leak outliving handles.

## 3. Semantic Components, Styling, and Accessibility

- **`component` / `behavior` / `mixin` / `view`:** Modular UI building blocks with `logic:` state/methods, `view:` markup, and `style using Theme:` rules.
- **`.bst` Design Tokens:** Shared token modules defining `color` (`oklch`, `oklab`, `srgb`, `p3`), `space`, `radius`, `shadow`, `border`, `type`, `material`, `motion`, and `breakpoint`.
- **Deterministic CSS and web bundle (`bs build`):** Compile components, tokens, and product metadata into `index.html`, deterministic layered `styles.css`, interactive `app.js`, and `manifest.json`:

```bash
bs build examples/spatial_studio.bs -o out_dir
```

- **Static accessibility and keying verification:** Checks view trees for missing accessible labels (`A-101`), heading hierarchy (`A-102`), image alternative text (`A-103`), clickable non-interactive elements, focus indicators, landmark structure, and explicit `key=` values in reactive loops (`V-301`).
