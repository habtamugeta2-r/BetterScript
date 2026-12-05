---

# Appendix K. View element and property reference

This appendix is the lookup table for the `view:` facet. It encodes what the compiler checks (Chapter 32) in a form a developer can consult while writing a view. Column meanings:

- **Required** — properties that must be present; omitting them is an error, not a default.
- **A11y** — the accessibility obligation the compiler enforces, with its diagnostic id (Appendix F).
- **Maps to** — the platform semantics the emitted artifact uses.

## K.1 Document structure

| Element | Required | Common optional | A11y | Maps to | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `main` | `label` if more than one | — | `A-101` landmark name | `<main>` | exactly one per view tree |
| `header` | — | `label` | `A-201` if it holds navigation | `<header>` | |
| `nav` | `label` | — | `A-101` | `<nav>` | must contain `link` or `button` |
| `section` | `label` | — | `A-101` | `<section>` | a section without a name is a `box` |
| `article` | `label` | — | `A-101` | `<article>` | |
| `aside` | `label` | — | `A-101` | `<aside>` | |
| `footer` | — | `label` | — | `<footer>` | |
| `fieldset` | `legend` | `disabled` | `A-106` | `<fieldset>` | grouping for related controls |
| `dialog` | `label`, `modal`, `initial_focus` | `on_close`, `restore_focus` | `A-108` | `<dialog>` | focus capture + restore required |

## K.2 Text

| Element | Required | Common optional | A11y | Maps to |
| :--- | :--- | :--- | :--- | :--- |
| `h1`…`h6` | content | — | `A-104` no skipped levels | `<h1>`…`<h6>` |
| `p` | content | — | — | `<p>` |
| `text` | content | `lang`, `dir` | — | `<span>` |
| `inline` | content | — | — | `<span>` with `display:inline` |
| `code` | content | `lang` | — | `<code>` |
| `output` | `for` | — | `live` region | `<output>` |
| `label` | content | `for` | `A-102` | `<label>` |
| `abbr` | `title` | — | — | `<abbr>` |
| `time` | `value: datetime` | `display` | — | `<time datetime>` |
| `markup` | `trusted_from: Source` | `sanitize` | `A-111` | sanitized fragment |

`text` and `markup` are deliberately different types: interpolation of a `str` produces text, never markup. A `markup` node requires a sanitizer or an explicit `Trusted` capability, and its content cannot carry a `Secret` label.

## K.3 Layout

| Element | Required | Common optional | Maps to | Notes |
| :--- | :--- | :--- | :--- | :--- |
| `box` | — | `label` | `<div>` | neutral container |
| `row` | — | `gap`, `align`, `justify` | `stack(horizontal)` | |
| `column` | — | `gap`, `align`, `justify` | `stack(vertical)` | |
| `grid` | `cols` | `rows`, `gap`, `areas` | CSS Grid | |
| `list` | — | `ordered`, `label` | `<ul>`/`<ol>` | children must be items |
| `table` | `columns`, `label` | `caption`, `sticky_header` | `<table>` | header cells required |
| `canvas` | `label` or fallback content | `prefer` | `<canvas>` | must expose an accessible alternative |
| `surface` | `label` | `scale_distance` | spatial bridge | Chapter 33, §33.5 |

## K.4 Controls

| Element | Required | Common optional | A11y | Notes |
| :--- | :--- | :--- | :--- | :--- |
| `button` | accessible name (content or `label`) | `disabled`, `kind`, `busy` | `A-101` | `kind: submit\|reset\|button` |
| `link` | `href`, accessible name | `external`, `download` | `A-101` | |
| `form` | `on:submit` | `action`, `method`, `encoding` | — | `action`/`method` enable progressive enhancement |
| `field` | `label` | `hint`, `required`, `error` | `A-102` | wraps a control; propagates `aria-describedby` |
| `input` | `label` (via `field` or `aria_label`) | `bind`, `placeholder`, `type`, `readonly`, `autocomplete` | `A-102` | `bind` requires a lens of matching type |
| `textarea` | `label` | `bind`, `rows`, `max_length` | `A-102` | |
| `select` | `label`, `options` | `bind`, `multiple` | `A-102` | |
| `option` | `value` | `disabled` | — | |
| `checkbox` | `label`, `bind` | `indeterminate` | `A-102` | |
| `radio` | `label`, `bind`, `value`, `group` | — | `A-102`, `A-106` | grouped via `fieldset` |
| `switch` | `label`, `bind` | — | `A-102` | |
| `slider` | `label`, `bind` | `min`, `max`, `step` | `A-102` | **min/max derived from the bound refinement** (Ch. 14, §14.5) |
| `combobox` | `label`, `bind`, `options` | `filter`, `free_text` | `A-102`, `A-105` | |
| `dialog` | see K.1 | | | |

## K.5 Media

| Element | Required | Common optional | A11y | Notes |
| :--- | :--- | :--- | :--- | :--- |
| `image` | `src`, `alt` | `size`, `fit`, `loading` | `A-103` (`alt: ""` must be explicit for decorative) | |
| `audio` | `src` | `controls`, `loop`, `label` | `A-101` | |
| `video` | `src`, `label` | `controls`, `poster`, `captions` | captions required if audible speech | |
| `iframe` | `src`, `title` | `sandbox`, `allow` | `A-101` | sandbox defaults to fully restrictive |

## K.6 Spatial and graphics

| Element | Required | Common optional | Notes |
| :--- | :--- | :--- | :--- |
| `volume` | `label` | `camera`, `background` | viewport into a scene; participates in layout |
| `solid` | `shape` | `position`, `scale`, `rotation`, `material` | the primary renderable |
| `model` | `src` | `position`, `scale`, `origin` | imported asset; units declared |
| `mesh` | geometry source | `position`, `material` | procedural |
| `particles` | `count`, `emitter` | `material`, `lifetime` | GPU-backed |
| `camera` | `projection` | `fov`, `near`, `far` | controlled by a rig |
| `light` | `kind` | `intensity`, `color`, `position` | |
| `sky` | `kind` | `tokens` | environment |
| `surface` | `label` | `content` | 2D interface on a 3D object; enters the a11y tree |
| `sdf` | `assembly` | `bounds`, `max_steps` | field description usable for render, pick, collide |
| `rect`, `circle`, `path`, `polygon`, `line`, `curve`, `wave`, `group` | geometry | `fill`, `stroke`, `transform` | 2D; backend chosen per §32.5 |

## K.7 Node property reference

Any node accepts these, in addition to its element-specific properties:

| Property | Type | Meaning |
| :--- | :--- | :--- |
| `label` | `str` | accessible name (`aria-label` semantics) |
| `on <hook>` | handler | event subscription (`click`, `key(...)`, `submit.prevent`, …) |
| `bind` | `&mut T` | two-way binding through a lens |
| `use` | behavior call | attach a behavior |
| `when` | predicate | conditional presence |
| `key` | identity | reconciliation key on a loop element |
| `class` (dotted) | style hook | matched by the `style:` facet |
| `[state=value]` | state variant | sets `.state` in the style facet |
| `ref` | `Ref<T>` | handle for measurement/imperative access |
| `@focus_order` | attribute | explicit focus order (warning) |

## K.8 Style property reference (layout solvers)

| Solver | Properties | Constraint checked |
| :--- | :--- | :--- |
| `stack(vertical\|horizontal)` | `gap`, `align`, `justify`, `wrap` | `cols`/`rows` rejected |
| `grid` | `cols`, `rows`, `gap`, `areas`, `auto_flow` | `gap` requires ≥2 tracks |
| `flow` | `wrap`, `gap`, `align` | |
| `pin` | `top`, `right`, `bottom`, `left` | `gap` rejected; needs a positioned ancestor |
| `orbit` | `center`, `radius`, `start_angle`, `sweep` | `radius` must be a length |
| `free` | `x`, `y`, `z`, `rotation` | explicit positioning; no auto-layout |
| `overlay` | `layer: base\|content\|dialog\|tooltip\|toast` | managed stacking contexts |

Common box properties: `size`, `min_size`, `max_size`, `pad`, `margin`, `grow`, `shrink`, `basis`, `radius`, `bg`, `color`, `border`, `shadow`, `opacity`, `material`, `transition`, `transform`, `clip`, `overflow`, `cursor`, `z` (only inside `free`).

Every property is **type-checked**: a `color` where a length belongs is an error; `%` and `fr` are legal only inside a solver that defines their reference (Ch. 12, §12.5); `transition` requires a `$motion` token, not an ad-hoc duration, so that reduced-motion handling is automatic (`A-203`).

---

# Appendix L. Design decisions and questions

The specification states *what* BetterScript is. This appendix records *why* the sharp edges are where they are, in the form of short decision records, followed by the questions that a new team asks first.

## L.1 Decision records

Each record states the context, the decision, the consequences that were accepted, and the alternatives that were rejected.

**D1 — Layout instead of braces.**
*Context:* block structure must be visible during review. *Decision:* indentation defines blocks; one canonical formatter. *Accepted consequences:* invisible-character sensitivity; a formatter is mandatory tooling; copy-paste through whitespace-mangling media is unsafe. *Rejected:* braces (permit misleading indentation), optional-braces (two syntaxes for one meaning). *Mitigation:* tabs rejected, formatter idempotent, unterminated-block diagnostics point at the opener.

**D2 — One type, many artifacts.**
*Context:* every duplicated description drifts (Ch. 1). *Decision:* schema, validator, wire format, protocol and UI constraints are all derived from the type. *Accepted consequences:* the type system must be expressive enough for all consumers at once; adding a validator costs build time. *Rejected:* annotation-driven code generation (drifts), separate schema language (that is the problem).

**D3 — Refinements degrade to validators, not to errors.**
*Context:* a solver that decides everything does not exist; a solver that fails the build is unusable. *Decision:* undecided obligations become generated runtime checks at boundaries. *Accepted consequences:* validator code size; a second class of failure. *Rejected:* total static checking (impossible), silent assumption (unsound). *Metric:* the proof/validator ratio is published per build.

**D4 — No `as`-style cast.**
*Context:* "trust me" conversions void the type system exactly at the untrusted boundary. *Decision:* conversions are total functions returning `Result`/`Option`. *Accepted consequences:* more code at boundaries; friction for interop. *Rejected:* an escape hatch (would be used everywhere within a month).

**D5 — `let mut` is not `state`.**
*Context:* conflating local scratch with reactive state produces missed updates and invisible renders. *Decision:* two binding classes with different semantics and a lint for misuse. *Accepted consequences:* one concept to learn. *Rejected:* implicit reactivity for all mutation (unpredictable), one mutable class (loses the distinction).

**D6 — Lenses are compiler-tracked, not library values.**
*Context:* granular invalidation needs the graph to know the exact path. *Decision:* `lens` is a language construct; the compiler knows its target. *Accepted consequences:* a fixed set of lens shapes; cost classes must be reported. *Rejected:* library lenses (opaque to the graph, so over-invalidation).

**D7 — Effects are rows, capabilities are values.**
*Context:* a signature must say what the function may do; authority must be grantable and removable. *Decision:* `uses { … }` for the shape of authority, handlers for its extent. *Accepted consequences:* library plumbing; a closed capability vocabulary. *Rejected:* ambient globals (untestable, unauditable), open effect handlers (unreviewable authority).

**D8 — No `detach`.**
*Context:* work that outlives its caller must survive a restart, so it needs journaling and observability. *Decision:* structured concurrency only; long-lived work is a declared `job` on the server. *Accepted consequences:* some patterns need restructuring. *Rejected:* fire-and-forget (the most common source of "it runs fifty times on the unmounted component").

**D9 — Three confidentiality labels, no integrity labels (yet).**
*Context:* a security model must be reviewable by inspection. *Decision:* `Public ⊑ Internal ⊑ Secret`, per-recipient control inside declassification. *Accepted consequences:* coarse granularity for unusual models. *Rejected:* principal-set lattice (unreviewable in a diff). *Open:* integrity labels (Ch. 53, item 4).

**D10 — Consistency is declared per store.**
*Context:* the merge policy is a product decision with user-visible consequences. *Decision:* `eventual` / `causal` / `strong` / `presence`, with per-field register choice. *Accepted consequences:* developers must choose; the wrong choice is a design error. *Rejected:* framework-chosen defaults (which is how data gets silently lost), one-size "sync" (meaningless).

**D11 — Fail closed on incompatibility.**
*Context:* a false "compatible" is corruption; a false "incompatible" is a deploy with a converter. *Decision:* default verdict is refusal; compatibility is opt-in via declared converters and `@boundary_checked`. *Accepted consequences:* deploys can be blocked. *Rejected:* heuristic conversion.

**D12 — Central production, signed artifacts.**
*Context:* client-side compilation publishes source and removes supply-chain control. *Decision:* one trusted pipeline manufactures; clients verify and execute. *Accepted consequences:* a build service, key management, and an incident-response path are prerequisites. *Rejected:* per-device compilation (the first edition's implicit model, retired in Ch. 2).

**D13 — Reject, never approximate, on exotic targets.**
*Context:* silent approximation across execution models is unobservable until it is catastrophic. *Decision:* `@zk` and `@gpu` bodies are restricted, with explicit diagnostics. *Accepted consequences:* some algorithms cannot be expressed. *Rejected:* fallback-by-substitution.

**D14 — A closed attribute set.**
*Context:* a macro system reintroduces invisible dependency graphs. *Decision:* attributes are specified, finite, and each affects types, runtime, or artifact. *Accepted consequences:* new needs require a language revision. *Rejected:* user macros.

**D15 — No configuration of language semantics.**
*Context:* two projects must mean the same thing. *Decision:* formatter, lints, strictness and resolution are not configurable; *policy* (security profiles, unit registries, feature flags) is. *Accepted consequences:* teams that want a knob cannot have one. *Rejected:* per-project strictness flags (which silently change what `compiles` means).

**D16 — Honest limits, stated at the claim.**
*Context:* a guarantee believed beyond its reach is a security incident. *Decision:* every claim carries its adversary, mechanism and failure mode; non-goals are listed where the claim is made. *Accepted consequences:* documentation is long. *Rejected:* a single "limitations" section at the back, which nobody reads.

**D17 — A type carries no version label.**
*Context:* the obvious way to evolve a stored or wire type is to tag it (`@version(2)`, or the same thing renamed `@schema(2)`) and dispatch conversion on the tag. The tag is a second source of truth beside the type, and nothing checks that the two agree: it can be absent, stale, or copied from an unrelated type; two genuinely incompatible changes can share one number, and a compatible change can bump it. A peer can also send whatever tag it likes, which makes it an assertion by the least trustworthy party in the conversation.
*Decision:* no version attribute, no schema registry, no numbered schema version in application source. Identity is the compiler-derived structural description and its fingerprint; a store records the shape it was written under; compatibility is a function of the *pair* of descriptions (Chapter 37, §37.2–§37.3). Conversions are declared as `migrate` blocks, and the labels in `migrate X from n to m` name a pair of declarations inside a single statement — they are not a schema revision, and nothing outside that statement refers to them.
*Accepted consequences:* a converter must be declared per pair of shapes rather than per version bump; a hex fingerprint is less readable in review than "v2", so the toolchain must print the *description difference* and not the digest; a product that wants a human-readable compatibility story declares it relationally (`compat: [current, previous]`, §37.7) rather than numerically.
*Rejected:* `@version(n)` on a struct or store (unchecked duplicate identity, and forgeable by a peer); `@schema(n)`, which is the same defect under a name that sounds safer; a central schema registry (a second system that must be kept in agreement — the problem Chapter 1 opens with); semantic-version ranges as a compatibility test (they record intent, not structure).
*Mitigation:* the description normalizes field order and includes units, refinements, labels and defaults, so a change that matters cannot hide; an incompatible verdict names the offending field, which makes it falsifiable; and data already written under an older shape is handled by the fail-closed read plus a declared converter (§35.3).

## L.2 Questions a team asks first

**Q: Do I have to use the spatial/AI/distributed parts?**
No. They are reachable, not required. A three-page site produces a client artifact under 50 KB with no renderer, no sync, no inference — because partitioning and reachability pruning remove what the entry point cannot reach (Ch. 41, §41.4; Ch. 45, §45.3).

**Q: Why can't I just call `fetch`?**
Because authority is granted, not assumed (Ch. 19–20). Importing `std/net` gives you the API; using it needs a `Net` handler. In an application component the handler is usually supplied by the product runtime, so you write `Net.get(...)` and never think about it — until you want to test, preview, or contain something, at which point you are glad it was a value.

**Q: What happens when the refinement solver cannot prove my predicate?**
A validator is generated at the boundary and the result is a typed error (Ch. 14, §14.3). The IDE shows where a proof became a check. A rising validator count is a signal to simplify the domain model, not a build failure.

**Q: Is `derived` re-run on every render?**
No: it is memoized, recomputed only when a dependency's committed value changes, and skipped entirely during a transaction (Ch. 23–24). If you see unnecessary recomputation, the cause is usually a store write in a frame handler, or a derivation whose maintenance class is `full` because its predicate left the supported fragment.

**Q: Why not use the big global store everyone else uses?**
You can — declare one store at the root and pass lenses. It is not the default because the default shapes behaviour (Ch. 23, §23.7). The cost of the big store is coupling: every component can now write everything.

**Q: How do I do optimistic updates?**
Declare them: a `strong` store with `optimistic: true` applies locally and rolls back on rejection (Ch. 36, §36.4). The rollback is a declared behaviour, not a surprise, and the UI must have a state for it.

**Q: How do I test something that needs the network?**
Substitute the handler: `with Net.mock(routes: [...])`, `with Clock.fixed(...)`, `with Random.seeded(...)` (Ch. 49, §49.4). A test with no handler gets a deny-all handler, so an accidental real call fails loudly.

**Q: What is the difference between `view` and `component`?**
`view` is a local, parameterized fragment with no state or capabilities. `component` has facets, a scope, and lifecycle. Rule of thumb: local → `view`, cross-module → `component` (Ch. 9, §9.5).

**Q: Can two behaviors write the same field?**
Not via overlapping `&mut` lenses at the same time; the borrow checker rejects it with the two paths named (Ch. 15, §15.3). Sequence them, use a transaction, or use `table.modify`.

**Q: How do I ship an update if the data contract changed incompatibly?**
Ship a `migrate` declaration for local data (Ch. 35, §35.3), or a service-level converter with a declared direction and a compatibility window (Ch. 37, §37.7). The client checks contract compatibility *before* activation and refuses to corrupt its own store (Ch. 45, §45.6).

**Q: Is the client artifact open source by definition?**
It is readable by the client, but it contains no source, no server logic, and no secrets — only optimized artifacts, the manifest, and a symbol manifest for error reporting (Ch. 45, §45.5). Source maps are a separate, access-controlled development artifact.

**Q: What is the smallest responsible adoption?**
One island: compile a complex component, mount it in the existing app, talk through a typed interface, keep the host's routing and auth (Ch. 51, §51.2). Do not start with the product model; start where the drift hurts most.

**Q: What would make you say the design failed?**
Three signals: validator counts that grow without bound (the fragment is too weak), compile times that stop the edit loop (the analyses are too expensive), and permission sets that grow without review (the authority model is being routed around). Ch. 53, §53.4 tracks these as risks, with the mitigations.

---

*End of book.*
