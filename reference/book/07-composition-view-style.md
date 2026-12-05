# Part VI — Composition, view, and style

---

# Chapter 28. Traits, implementations, and coherence

## 28.1 What a trait is for

A trait is a contract over types: a set of method signatures that a type may implement. BetterScript keeps traits deliberately narrow in scope — they exist for *generic algorithms and formatting*, not for describing rendering or interaction (those are behaviors and mixins).

```bs
trait Display:
    fn display(self: &Self) -> str

impl Display for Block:
    fn display(self: &Self) -> str:
        self.name
```

The separation in the specification's table is one of the language's better structural decisions:

| Construct | Purpose | Answers |
| :--- | :--- | :--- |
| `trait` | contract over *types* | "what can this value do?" |
| `behavior` | reusable *interaction* | "what happens when the user does X?" |
| `mixin` | reusable *presentation* | "what does it look like?" |
| `component` | a *unit of product* | "what is this feature?" |

Most languages with a single "component/class" construct conflate all four, which is why the classic React or Angular codebase contains button components that are really style mixins, hooks that are really behaviors, and HOCs that are really traits, all wearing the same costume.

## 28.2 Trait declarations

```bs
trait Comparable:
    fn compare(self: &Self, other: &Self) -> Ordering

trait Hashable:
    fn hash_into(self: &Self, h: &mut Hasher)

trait Serializable:
    fn encode(self: &Self) -> bytes
    fn decode(input: bytes) -> Result<Self, DecodeError>
```

- Methods take `self: &Self` (shared) or `self: &mut Self` (exclusive) or `self: Linear<Self>` (consuming). The receiver form is explicit, which is what makes the ownership story uniform across methods and free functions.
- A trait may declare **associated types** (`type Output`) and **default method bodies** (a method with a body may be overridden).
- A trait may declare **laws** in documentation (equivalence properties such as `compare(a,b) == compare(b,a).reverse()`), and the test toolchain can generate property tests from them (Chapter 49). Laws are documentation plus tests, never compiler-enforced — the specification does not offer proof obligations for trait laws, and pretending otherwise would be the unearned guarantee.

## 28.3 Coherence and orphan rules

Implementation coherence is enforced with the classic rule:

- An `impl Trait for Type` is legal only if the trait or the type is **local to the current package**. (The *orphan rule*.)
- Two `impl`s of the same trait for the same type are an error, regardless of where they appear.

Consequences: downstream packages cannot add an impl that changes behavior for everyone, and the trait solver can never be ambivalent. The cost is that a package cannot implement a foreign trait for a foreign type even when it "obviously" should; the mitigation is the standard one — a **newtype wrapper** (`struct MyBlock(Block)` with its own impls) or a trait declared locally with a blanket impl for the foreign trait's bound.

***Elaboration.*** The specification shows blanket impls are permitted where coherence holds. The recommendation is to use blanket impls sparingly: `impl<T: Display> Display for [T]` style abstractions are useful but they make error messages long and they interact poorly with inference. A library that needs them should document the resulting diagnostics.

## 28.4 Derived impls and their laws

Derivation (Chapter 13) produces impls for `Eq`, `Hash`, `Debug`, `Display`, `Serialize`, `Deserialize`, `Default`, `Ord`. Each has a law that the derivation satisfies *when its rejections are respected*:

- `Eq`: reflexive, symmetric, transitive. Enforced by rejecting float fields without an explicit approximate-equality declaration.
- `Hash`: `a == b ⟹ hash(a) == hash(b)`. This is the direction that matters, and it is why `Hash` requires `Eq` and why floats are excluded.
- `Ord`: total order consistent with `Eq`.
- `Serialize`/`Deserialize`: round-trip `decode(encode(x)) == x`, checked by the toolchain's generated round-trip tests for every derived type (Chapter 49).

Derived round-trip tests are cheap to generate and catch an astonishing number of bugs: a field excluded from the encoder, a unit dropped, a refinement not re-validated.

## 28.5 Generic bounds and inference

```bs
fn joined<T: Display>(items: [T], sep: str) -> str:
```

Where the specification omits a bound (as in `Selectable<T>`), the compiler infers the minimal set from use and *publishes it in the interface*. Two consequences to plan for:

- **Inferred bounds are visible.** Documentation and hover show `T: Eq + Clone`, so a reader is never surprised by a hidden requirement.
- **Inferred bounds are versioned.** A change that adds a bound is a breaking change for the module, and the toolchain's compatibility checker (Chapter 46) reports it as such.

## 28.6 What traits may not do

- **No trait objects with mutation across an effect boundary.** A `dyn Trait` value can be stored and passed, but a method call through it cannot introduce a capability the caller does not hold.
- **No specialization.** A more specific impl cannot override a blanket impl for performance. This is a real limitation; it exists because specialization's coherence story is unresolved in every language that has attempted it, and a language that must be maintainable for decades should not bet on unresolved semantics. ***Open question.*** If specialization is ever added, it must be opt-in per impl site and must not change observable behavior, only dispatch. → **Still open in edition 3** (P7, §56.2): a sealed form is specified as a *condition* rather than a feature, and it closes only when trace equivalence between the two dispatch paths becomes a build-time obligation instead of a test result.
- **No higher-kinded abstraction.** §10.7.

---

# Chapter 29. Behaviors

## 29.1 The problem behaviors solve

Interaction logic is the most-copied, least-factored code in UI development. Dragging, selecting, keyboard navigation, camera control, focus management, long-press, swipe, resize handles: each is subtle (pointer capture, cancel-on-escape, touch-action, pointer-type differences, accessibility announcements) and each is re-implemented per component.

A behavior is that logic, factored out, with an explicit interface of what it reads and what it changes:

```bs
export behavior PlaneDrag(
    position: &mut vec3<m>,
    plane: Plane = Plane.XZ
):
    logic:
        on drag.plane(plane)(event: DragEvent):
            position = event.world_point
```

```bs
export behavior Selectable<T>(id: T, selected: &mut Option<T>):
    logic:
        on click.stop:
            selected = Some(id)
```

## 29.2 The declaration contract

A behavior declares:

- **Parameters**, some of which are `&mut` to state it is allowed to change. This is the key design point: a behavior's authority over state is in its signature, exactly as a function's authority over the world is in its `uses` row.
- **A `logic:` facet** containing handlers, derived values, and local state.
- **Requirements** on its host: which events it consumes, whether it needs a spatial node, whether it needs pointer capture. (In the specification's examples these are implied by the handlers; the recommended implementation makes them explicit in the behavior's documentation and available to the compiler for static checking against the host node's capabilities.)
- **Optional `uses { … }`** for capability-requiring behaviors (`Haptics` for a toggle, `SpatialSensor` for a pose-following reticle).

## 29.3 Attachment

```bs
solid.item[…]:
    shape: block.shape
    use Selectable(id: block.id, selected: &mut selected_id)
    use PlaneDrag(position: &mut block.position)
```

`use` attaches a behavior to a node. Rules:

- Handlers register **once at attach**, not per render (Chapter 25, §25.3).
- Two behaviors attaching handlers for the same event on the same node compose in declaration order, and the compiler reports the order in hover so that "which one wins" is never a mystery.
- `click.stop` (and the other modifiers: `.prevent`, `.capture`, `.passive`, `.once`, `.self`) are declared on the handler, and the compiler warns when a behavior and its host both stop propagation — a reliable source of "the click does nothing" bugs.
- A behavior that requires a capability not present in the enclosing component is a compile error naming the missing capability and the nearest `handle` block.

## 29.4 Behaviors in the 3D and spatial case

Behaviors are where the spatial and DOM worlds unify most cleanly. `PlaneDrag` is written once and works on any node with a position, whether that node is a 2D vector object, a 3D solid, or a DOM element positioned in a spatial surface. The event it consumes (`drag.plane`) is produced by the input system of the relevant medium, and the behavior does not care which.

```bs
on drag.plane(plane)(event: DragEvent):
    position = event.world_point
```

The `drag.plane` event carries a world point, so the behavior is medium-agnostic: a ray-based 2D drag and a ray-cast 3D drag both produce one. Providing this uniform event vocabulary is the input system's job, and it is the single most valuable interface in `std/spatial` (Chapter 33).

## 29.5 Behaviors versus components versus hooks

The comparison table, because this choice comes up in every review:

| Need | Use | Why |
| :--- | :--- | :--- |
| Reusable interaction on existing nodes | `behavior` | no visual structure, attaches to any host |
| Reusable visual treatment | `mixin` | no logic, no state |
| Reusable fragment of markup | `view` | parameterized tree, no state |
| A feature with its own state and lifecycle | `component` | full facets, owned scope |
| A pure reusable algorithm | `fn` | no lifecycle at all |

The specification's four constructs plus functions cover the space without overlap, which is the point: each "what do I make this?" question has exactly one answer.

---

# Chapter 30. Mixins

## 30.1 Presentation as a composable unit

```bs
export mixin ActionButton(background: color = $color.surface_high):
    pad: [$space.s2, $space.s3]
    radius: $radius.md
    bg: background
    cursor: pointer

    when :hover:
        bg: $color.accent

    when :disabled:
        opacity: 0.45
```

A mixin is a parameterized set of **style rules** that a node can compose. It has:

- Parameters with defaults (configuration, not state; a mixin cannot hold `state`).
- Property declarations applied to the host node.
- Conditional rules (`when :hover`, `when .selected`), which become *interaction* and *state variant* rules in the deterministic styling order (Chapter 34).
- Token references (`$color.surface_high`), so a theme change propagates.

## 30.2 Mixins versus CSS classes

The difference is that a mixin is a **compile-time construct with a declared parameter list**, not a string of class names resolved at runtime:

```bs
button.primary:
    use ActionButton(background: $color.accent_soft)
```

Three consequences:

- **No specificity war.** A mixin's rules participate in the ordering of Chapter 34 deterministically; there is no "which of these twenty overlapping class selectors wins" question because selectors are not the composition mechanism.
- **Parameters are typed.** `ActionButton(background: 12)` is a type error, not a silently ignored style.
- **Dead style elimination is trivial.** A mixin used by no reachable component is not emitted. With CSS classes, the bundler must guess which class names appear in template strings, which is why CSS purging is a perennial source of "the styles disappeared in production" incidents.

## 30.3 Composition and override

Mixins compose in declaration order, with later declarations taking precedence within the same specificity tier:

```bs
export mixin Danger(ActionButton):
    bg: $color.danger
    when :hover:
        bg: $color.danger_strong
```

A mixin may extend another (`Danger(ActionButton)`), which means the base's properties apply first and the extending mixin's apply after. This is inheritance by composition with an explicit order — the *only* form of inheritance in the language, restricted to presentation, and therefore safe from the fragility problems of implementation inheritance.

Override is **narrowing by re-declaration**, and the compiler warns when an extension overrides a property that a `when`-rule in the base also sets, because that combination's interaction is the one place where the ordering model can surprise (base `when :hover` vs. extension base-level `bg`). The warning suggests the explicit form.

## 30.4 Mixin parameters as design constraints

A well-designed mixin's parameter list is a design system's API:

```bs
export mixin Surface(
    elevation: 0..=4 = 1,
    tone: SurfaceTone = SurfaceTone.Default,
    interactive: bool = false
):
    …
```

Note the refinement in a parameter position: `elevation: 0..=4` constrains the call site, and an out-of-range literal is a compile error. This is Chapter 14's refinements doing work in the presentation layer, and it is how a design system enforces its own rules on product teams without documentation and code review.

## 30.5 What mixins deliberately exclude

- **No logic.** A mixin cannot have handlers or state; that is a behavior's job. The temptation to put "a little bit of logic" in a style construct is what produced the tangled component libraries of the 2010s.
- **No layout algorithms.** Layout is a property (`layout: stack(vertical)`) interpreted by the solver (Chapter 34), not a mixin.
- **No descendant selectors.** A mixin styles its host; styling children is done by the child's own mixin. This eliminates the cascade's most dangerous capability (a rule that reaches into an unrelated subtree) while keeping the useful part.

---

# Chapter 31. Components and their facets

## 31.1 The three facets

```bs
export component SpatialStudio(
    project_id: NonEmpty,
    project_name: NonEmpty = "Orbital Studio"
) uses { Identity, Net, Npu }:
    logic:
        …
    view:
        …
    style using StudioTheme:
        …
```

| Facet | Owns | Optional |
| :--- | :--- | :--- |
| `logic:` | state, stores, derived, lenses, functions, effects, handlers, child tasks | yes |
| `view:` | the semantic content and interactive structure | yes (a headless component) |
| `style:` | visual rules, tokens in scope, layout | yes |

A component's public surface is its parameter list plus its capability row. Everything else is private: internal `state` cannot be written from outside, internal functions cannot be called, and internal types are not visible. The only way in is parameters; the only way out is declared events (callbacks) or stores it writes.

## 31.2 Parameters, bindings, and events

```bs
export component InspectorPanel(
    selected: Option<&mut Block>,
    on_close: fn()
) uses { Storage }:
```

Parameter kinds:

| Kind | Meaning | Direction |
| :--- | :--- | :--- |
| `x: T` | value passed in; changes when the parent re-renders | parent → child |
| `x: &mut T` | a lens the child may read and write | two-way, explicit |
| `on_x: fn(…)` | an event the child raises | child → parent |
| `x: T = default` | optional with default | parent → child |

The `&mut` parameter is the mechanism that replaces both two-way prop binding and context stores. It is explicit in the signature (you can see from the type that the child may write), and the compiler can prove the child writes only through that path.

## 31.3 The `view:` facet is a tree of semantic nodes

```bs
view:
    main.studio label="Collaborative spatial studio":
        header.toolbar:
            h1.title "{project_name}"
            inline.status "{blocks.len} blocks"
            form.command on:submit.prevent=run_command:
                input.command_text:
                    label: "Describe a change"
                    bind: &mut command_text
                button.primary "Apply" kind=submit
```

Node syntax is `element.class[property=value] content_or_children`. Classes are *local style hooks* (matched by the component's `style:` facet), not global selectors. Properties are either presentation attributes handled by the view layer or element-specific attributes (`label`, `kind`, `bind`, `on:`).

The tree is **typed**: every element name resolves to a known interface with required and optional properties, and the compiler checks:

- Required properties are present (`input` requires an accessible name via `label` or `aria-label`).
- Property types are correct (`bind` requires a lens of a compatible type; `on:click` requires a handler of the right arity).
- Children are permitted (`button` may not contain a `button`).
- Semantic nesting is valid (`label` inside `field` inside `form`).
- Accessibility obligations are met (Chapter 32).

## 31.4 Headless and logic-only components

A component with no `view:` is legitimate and useful: a data provider, a keyboard-shortcut registry, a sync supervisor. Its `logic:` facet runs and its parameters/events are its interface.

A component with no `logic:` is also legitimate: a pure presentation unit with parameters. In that case it is nearly a `view` — the difference is that a `component` participates in the tree as a node with a name and can be styled and imported, while a `view` is a local fragment. The rule of thumb: **cross-module means component; local means view.**

## 31.5 Composition and slots

```bs
export component Card(title: str, body: Slots.Content, actions: Slots.Footer = Slots.empty):
    view:
        section.card:
            h2 "{title}"
            content: slot(body)
            footer: slot(actions)
```

Slots are typed content regions: `Slots.Content` accepts arbitrary view content; `Slots.Footer` accepts the restricted vocabulary of interactive elements (so that a footer cannot contain a `main` landmark). Typed slots are how the language prevents the "someone put a full form inside a card's footer" structural bug while keeping composition flexible.

## 31.6 The facet boundary rules

Three rules keep the facets honest:

1. **`logic:` cannot produce markup.** A function in `logic:` returns values; only `view:` builds nodes. This prevents string-built HTML, which is the single largest source of injection vulnerabilities in web applications. There is no `html()` escape hatch; where trusted markup must be embedded (a CMS body, a document), it goes through an explicit `markup(trusted_from: Source)` call that requires a sanitizer or an explicit `Trusted` capability, and the type system tracks it (`markup` is a distinct type from `str`).
2. **`style:` cannot select outside the component.** No global selectors, no `:global`, no descendant combinator reaching past a slot boundary.
3. **`view:` cannot mutate state.** Writes happen in handlers declared in `logic:`; a view node can call a handler but cannot assign to state directly. `bind=&mut` is the exception, and it is a *declared* two-way binding mediated by the runtime.

These three rules are the difference between a unified language and a language that merely hosts several sub-languages in one file.

---

# Chapter 32. The view facet and the semantic web interface

## 32.1 The element vocabulary

The specification enumerates the vocabulary. Organised by role:

| Role | Elements |
| :--- | :--- |
| Document structure | `main`, `header`, `nav`, `section`, `article`, `aside`, `footer`, `fieldset` |
| Text | `h1`–`h6`, `p`, `text`, `inline`, `code`, `output`, `label`, `abbr`, `time` |
| Layout | `box`, `row`, `column`, `grid`, `list`, `table` |
| Controls | `button`, `link`, `form`, `field`, `input`, `textarea`, `select`, `option`, `checkbox`, `radio`, `switch`, `slider`, `combobox`, `dialog` |
| Media | `image`, `audio`, `video`, `canvas`, `iframe` |
| Spatial | `volume`, `solid`, `model`, `mesh`, `particles`, `camera`, `light`, `sky`, `surface` |
| Graphics | `rect`, `circle`, `path`, `polygon`, `group`, `line`, `curve`, `wave` |

Each maps to platform semantics where the platform has them: `main` → `<main>`, `nav` → `<nav>`, `button` → `<button>`, `input` → `<input>` with a typed mode, `dialog` → `<dialog>`. The mapping is the compiler's responsibility, and the specification's requirement is explicit: *"The browser output should retain native keyboard behavior, focus management, accessible names, semantics, and browser interoperability."*

## 32.2 Why semantic output rather than a canvas

A rendering model that paints everything into a canvas or a single div tree can look identical and be unusable: no screen-reader access, no browser find, no native scrolling inertia, no form autofill, no translation, no caret, no system text scaling, no reader mode, no link previews, no printing. The specification's stance — *use native platform features where they are strongest rather than replacing them* — is a commitment to a much larger set of implicit environmental support than a custom renderer can reproduce.

The cost is real: a semantic tree constrains layout possibilities, and some visual designs are genuinely easier with unrestricted positioning. The mitigation is the `free` layout (Chapter 34) and the graphics vocabulary, which allow arbitrary visual composition *inside* a node while the surrounding structure stays semantic.

## 32.3 Accessibility: what the compiler checks

Accessibility is a domain where "checked at compile time" can eliminate a large fraction of real failures, because most failures are structural rather than aesthetic.

**Checked (errors):**

| Rule | Diagnostic |
| :--- | :--- |
| Every interactive element has an accessible name | `A-101` |
| Every `input` has an associated `label` (or explicit `aria-label`) | `A-102` |
| Every `image` has `alt` (possibly `alt=""` for decorative, which must be explicit) | `A-103` |
| Heading levels are not skipped within a section | `A-104` |
| No interactive element nested inside another interactive element | `A-105` |
| Every `form` field set has a `fieldset`/`legend` or an explicit group label | `A-106` |
| Focus order follows document order unless `@focus_order` is declared | `A-107` |
| Every `dialog` declares whether it is modal and where focus goes on open/close | `A-108` |
| A `surface` in a 3D scene exposes its content to the accessibility tree | `A-109` |
| Colour-bearing text/background pairs meet the declared contrast target (where statically known) | `A-110` |
| No `markup` content is injected from an untrusted source without sanitization | `A-111` |

**Checked (warnings):**

| Rule | Diagnostic |
| :--- | :--- |
| A region lacks a landmark role | `A-201` |
| Text smaller than the declared minimum scale | `A-202` |
| Motion-bearing `when` rules lack a `prefers-reduced-motion` variant | `A-203` |
| A control's state is conveyed only by colour | `A-204` |
| Animation longer than the declared budget without a reduced-motion path | `A-205` |

**Not checkable:** whether the label is *meaningful*, whether the interaction design is comprehensible, whether the content is well-written, whether the reading order matches the visual order in a complex layout. The specification says this outright — *"developers remain responsible for meaningful labels, useful interaction design, and correct content"* — and it is the right line to draw.

## 32.4 Focus and keyboard

- Focus order is document order by default. `@focus_order` allows an explicit order for spatial layouts, and its use is a warning (because explicit focus order is a maintenance liability).
- Every interactive element is reachable by keyboard and activatable by Enter/Space as appropriate to its role — properties of the element vocabulary, not something the developer implements.
- `dialog` captures focus while open and restores it on close, with a declared `initial_focus`.
- `field` propagates validation error state to its control's `aria-describedby`, automatically (Chapter 14's validator paths feed this directly).
- Keyboard shortcuts are declared with `on key(…)` and are *registered*, not implemented by hand, which is what makes them discoverable (`std/web` can enumerate them for a help panel) and conflict-checkable (the compiler warns on duplicate shortcuts in the same scope).

## 32.5 Rendering backend selection for 2D graphics

The renderer chooses among SVG, Canvas 2D, and WebGPU based on content and capability:

| Content | Default backend | Rationale |
| :--- | :--- | :--- |
| Few static/semantic shapes, needs DOM accessibility per shape | SVG | native semantics, hit-testing, CSS-consistent |
| Many primitives, per-frame mutation | Canvas 2D or WebGPU | no per-node DOM cost |
| Thousands of primitives with shaders | WebGPU | parallel rasterization |
| Mixed | hybrid: SVG for structure, Canvas/WebGPU for the dense layer | — |

`@render(prefer: svg|canvas|webgpu)` overrides where behavior differs. The specification allows the developer to specify a preference "when backend choice affects behavior", which is honest: the backends differ in anti-aliasing, text metrics, blend modes, and filter support, and a design that depends on those differences needs to say so.

## 32.6 Keyed reconciliation, state preservation, and focus

The `key=` clause on a view loop (Chapter 8, §8.4) is what makes lists behave:

```bs
for block in blocks.ordered_by(|b| b.name) key=block.id:
    solid.item[…]
```

With keys, moving a block in the list moves its node (preserving focus, animation state, and any attached behavior), rather than reusing the node at that index with different data — which is what causes the classic "I typed in a field and the text jumped to another row" bug.

The compiler requires `key=` on any loop whose body contains a focusable element or a stateful behavior, and errors otherwise (`V-301`). This is one of the highest-value checks in the whole language: it converts a subtle, runtime-only, hard-to-reproduce bug into a compile error with a one-line fix.

## 32.7 Server rendering and streaming

Inside a server-produced product, a client artifact can be *rendered* on the server to semantic HTML and streamed:

```bs
export product SpatialStudioProduct:
    client:
        entry: SpatialStudio
        platforms: [browser, desktop]
        offline: cached
```

Rendering modes for web targets:

| Mode | Behavior |
| :--- | :--- |
| `render: client` | empty shell; all rendering on the client |
| `render: server` | full HTML on the server per request |
| `render: stream` | HTML streamed as data becomes available (suspense boundaries flush early) |
| `render: static` | pre-rendered at production time for all reachable routes |

Hydration is **selective and component-scoped**: a component becomes interactive when its code and data are available, and static subtrees never hydrate. This is enforced by the compiler's partition (Chapter 41): a component whose `logic:` is empty hydrates to nothing.

Two hard rules follow from the product model:

- **Server-rendered output must be deterministic** (Chapter 18, §18.6): no unspecified iteration order, no clock reads during render, no randomness. The compiler rejects `Clock`/`Random` effects in a render path targeted at server rendering, which is the compile-time version of the hydration-mismatch bug.
- **A streaming response is not a success signal.** If the client cannot hydrate, it must fall back to the server-rendered HTML and report; the runtime MUST NOT treat a partial stream as complete (the same honesty rule as offline network operations).

## 32.8 Routing and forms

```bs
route "/projects/{id: uid<Project>}" to ProjectView
route "/projects/{id}/blocks/{block: uid<Block>}" to BlockView
```

Routes are typed: parameters are decoded, validated against their types (including `uid` prefixes and refinements), and passed as typed arguments. A malformed URL is a typed 404 or 400, not a crash.

Forms reuse the same domain types and refinements as server logic, *and* validate at the boundary:

```bs
form.command on:submit.prevent=run_command:
    input.command_text:
        label: "Describe a change"
        bind: &mut command_text
```

- **Client-side validation is UX.** It gives immediate feedback using the same `Validator<T>` values (Chapter 14).
- **Server-side validation is security.** The same validators run again on decode, because the client is untrusted (Chapter 22). The compiler's contribution is that *the same declaration* drives both, so they cannot disagree — which is the drift problem of Chapter 1 answered concretely.
- **Progressive enhancement.** A form declares its `action` and `method` (derived from the route and the handler), so it submits and works without JavaScript where the handler can be server-executed. The compiler reports when a form's handler requires client-only capabilities, because that is the case where progressive enhancement silently degrades.

---

# Chapter 33. Graphics, spatial scenes, and signed distance fields

## 33.1 One tree, several media

The `view:` facet uses a unified tree that contains both document nodes and spatial nodes. This is unusual and deliberate: most systems force a boundary between "the DOM" and "the canvas", and the boundary becomes an impedance mismatch (positioning a tooltip over a 3D object requires manual projection and a manual event bridge, and is done wrong in almost every implementation).

```bs
box.workspace:
    volume.viewport label="3D workspace":
        use OrbitRig(distance: 8m)
        use StudioLights(intensity: 2.0)
        sdf.assembly:
            union(blend: blend_radius):
                for block in blocks key=block.id:
                    solid.item[selected=(selected_id == Some(block.id))]:
                        shape: block.shape
                        position: block.position
                        scale: block.scale
    aside.inspector label="Block properties":
        match selected_block:
            case Some(block): …
            case None: …
```

The layout engine treats `volume` as a box that participates in layout; the spatial renderer treats it as a viewport into a scene. A `surface` placed on a solid inside that volume can contain ordinary semantic content, and that content participates in the *document's* focus order and accessibility tree (Chapter 33, §33.5).

## 33.2 The spatial node vocabulary

| Node | Meaning | Notes |
| :--- | :--- | :--- |
| `volume` | a spatial region; the viewport for a scene | participates in layout |
| `solid` | a renderable object with a shape, transform, material | the workhorse |
| `model` | an imported mesh/asset | with declared units and origin |
| `mesh` | procedurally specified geometry | |
| `particles` | a particle system | GPU-backed |
| `camera` | a camera | controllable by rigs |
| `light` | a light source | types: directional, point, spot, area |
| `sky` | environment/background | |
| `surface` | a 2D interface attached to a 3D object | the a11y bridge |
| `sdf` | a signed-distance-field assembly | §33.4 |

## 33.3 Rigs and input

`OrbitRig`, `PlaneDrag`, `Selectable`, `StudioLights` are `std/spatial` behaviors. A **rig** is a behavior that owns camera motion and input mapping:

```bs
use OrbitRig(distance: 8m)
```

Rigs declare their input vocabulary (mouse/touch/keyboard/gamepad/XR controllers) and their accessibility affordances (keyboard orbit, because a pointer-only camera is unusable for keyboard users — the rig declares this and the compiler's accessibility check `A-109`'s sibling `A-112` verifies a keyboard path exists).

## 33.4 Signed distance fields and constructive geometry

```bs
sdf.assembly:
    union(blend: 0.25m):
        for block in blocks key=block.id:
            solid.item:
                shape: block.shape
                position: block.position
                scale: block.scale
```

An SDF assembly describes geometry as a *field* rather than as a mesh. The advantages:

- **Smooth blending** between shapes (the `blend` parameter) without mesh boolean operations.
- **Ray marching** for rendering, so no tessellation is required and detail is resolution-independent.
- **One description for rendering, picking, and collision** — the specification makes this point explicitly, and it is the reason SDFs are in the language rather than in a library: the same field can answer "what colour is this pixel", "what did the user click", and "did these two objects collide", and those three answers cannot disagree.

The honest limits, which the specification states:

- Exactness depends on the field definition and the numerical method: a ray-marched surface at 64 steps has visible banding at grazing angles; a blend of two boxes is not exactly a box.
- Precision is bounded by the float format; an SDF with a large `blend` radius and small features needs `f64` or a domain-decomposition scheme.
- Sharp features are the hard case for SDFs; a `union` with zero blend still rounds edges at the sampling resolution.

The runtime MUST expose these limits "where they affect results" — in practice: expose the sampling parameters, report the max error bound where computable, and never claim an exact intersection test when ray marching was used. This is invariant 11 applied to graphics, and it is the difference between a renderer that can be used for a design tool (where a user will notice a 2 mm error) and one that cannot.

## 33.5 Surfaces: accessibility in space

```bs
surface on solid.item:
    field label="Name":
        input bind=&mut block.name
```

A `surface` places ordinary 2D content onto a 3D object. The critical clause: *"preserving focus order and screen-reader access rather than turning all controls into inaccessible textures."*

The mechanism:

- The surface's content enters the **document's accessibility tree** as a region associated with the spatial object, with a positional description.
- Focus order includes the surface's controls at the position the surface occupies in the view tree, not at an arbitrary global position.
- Screen readers announce the surface and its controls; activation works without a pointing device.
- Surface content scales with distance: below a threshold, the content is exposed as a *summary* region rather than as individual controls (because a 40-control panel at 0.3 m of apparent size is not usable, and pretending otherwise produces an unusable accessibility tree).

This is the only credible answer to "3D interfaces are inaccessible", and it is worth saying plainly that it still requires design effort: an accessible `surface` is a better path than a canvas of controls, not a guarantee of accessibility.

## 33.6 Physics and simulation

`std/spatial` provides rigid-body dynamics, collision detection, and constraint solving. Integration with the reactive graph follows a specific pattern:

```bs
state bodies: [Body] = []
derived positions: [vec3<m>] = simulate(bodies, dt)

on frame(dt: s):
    world.step(dt)              # fixed-timestep accumulator inside the solver
    sync_to_store()
```

The rules that matter:

- **Fixed timestep with an accumulator.** A variable `dt` into a physics solver produces inconsistent results and non-reproducible behaviour; the solver takes a fixed step and the frame handler feeds it real time.
- **Simulation state is not in the reactive graph by default.** Body transforms that change every frame in a store is 60 transactions per second of graph churn; the recommended pattern keeps hot simulation state in the solver and syncs observable state at a declared rate (`@sync(mode: presence(rate: 30hz))` is the same idea for replication).
- **Determinism is declared, not assumed.** A physics solver is deterministic given fixed timestep, fixed iteration order, and no float fast-math; the runtime provides that combination on the CPU, and GPU-solved physics is not bit-reproducible. Chapter 27, §27.3 governs.

---

# Chapter 34. The style facet

## 34.1 Tokens as a module

```bs
export tokens StudioTheme:
    color:
        canvas: oklch(14% 0.012 255)
        surface: oklch(20% 0.015 255)
        ink: oklch(96% 0.005 255)
        accent: oklch(65% 0.19 260)

    material:
        steel: pbr(roughness: 0.28, metalness: 0.92)
```

Tokens live in `.bst` modules and are typed:

| Group | Type | Notes |
| :--- | :--- | :--- |
| `color` | `color` (with declared space) | oklch/oklab/srgb/p3 |
| `space` | length (`px`/`rem`) | spacing scale |
| `radius` | length | |
| `shadow` | `Shadow` | offsets, blur, spread, color, layers |
| `border` | `Border` | width, style, color |
| `type` | `TypeStyle` | family, size, weight, line-height, tracking |
| `material` | `Material` | PBR for spatial; surface treatment for 2D |
| `motion` | `MotionCurve` | duration, easing, and reduced-motion alternative |
| `breakpoint` | length | |

Tokens are typed, which means:

- `bg: $color.accent` type-checks; `bg: $space.s3` does not.
- Contrast can be computed when both sides are static (Chapter 34, §34.6).
- A material token can be used by a 2D surface treatment and by a 3D material, so the theme applies across media.
- A `motion` token carries its reduced-motion variant, so the accessibility rule (`A-203`) is satisfied by construction rather than by remembering.

## 34.2 The deterministic order

The specification defines a five-step resolution order, and everything in this chapter depends on it:

1. **Base rules and inherited design tokens.**
2. **Composed mixins.**
3. **Environment conditions**: viewport size, input modality, color scheme (light/dark), contrast preference, immersive mode.
4. **Component state variants**: `.selected`, `.active`, `.disabled`, `.invalid`, `.dragging`.
5. **Interaction states**: `:hover`, `:focus-visible`, `:pressed`, `:active`.

Later steps win where they conflict. That is the entire model. There is no specificity calculation, no source-order dependence, no `!important`, and no descendant selector that could reach across a component.

Why this is the right model: the *reason* CSS's cascade is hard is not that it has an order, but that its order is a function of selector specificity and source position — two things that change as a codebase grows, in ways that a developer cannot see locally. A fixed five-tier order is a *total* order that any developer can predict from first principles, and it means "why is this red?" has a one-line answer: the highest-numbered tier that sets `bg`.

## 34.3 Environment conditions

```bs
style using StudioTheme:
    .workspace:
        layout: grid(cols: [1fr, 280px])
        grow: 1

    @env(width < 720px):
        .workspace:
            layout: stack(vertical)

    @env(input: touch):
        .toolbar:
            min_height: 48px

    @env(color_scheme: dark):
        .inspector:
            bg: $color.surface_dark

    @env(reduced_motion: true):
        .item:
            transition: none
```

Environment conditions are declared with `@env(...)` and are part of tier 3. They compile to the platform's mechanisms (`@media`, container queries, and capability detection) where those exist, so the result degrades natively: a browser without container-query support gets the base rules and the viewport rules.

The reversible-conditions discipline: an environment block applies only where its predicate holds, and there is no implicit "else" — a design that needs different behavior at two breakpoints declares two conditions. This avoids the mobile-last cascade problem where a base rule written for desktop silently leaks into narrow viewports.

## 34.4 Layout solvers

| Solver | Purpose | Underlying mechanism |
| :--- | :--- | :--- |
| `stack(vertical\|horizontal, gap, align, justify)` | one-dimensional flow | flexbox |
| `grid(cols, rows, gap, areas)` | two-dimensional tracks | CSS grid |
| `flow(wrap)` | wrapping content | flex-wrap |
| `pin(top, right, bottom, left)` | anchored positioning | absolute positioning within a containing block |
| `orbit(center, radius, start_angle)` | radial/spatial arrangement | computed transforms |
| `free` | explicit positioning | absolute, developer-owned |
| `overlay` | stacking layers | z-index-managed stacking contexts |

Layout is declared as a *property*, not as a set of CSS declarations:

```bs
.workspace:
    layout: grid(cols: [1fr, 280px])
    grow: 1
```

Properties are solver-specific and checked: `cols` on a `stack` is an error, `gap` on `pin` is an error, `1fr` outside a `grid` is an error (Chapter 12's context-dependent units). The check is what makes the declaration a *declaration* rather than a suggestion.

`overlay` deserves a note: z-index management is a notorious source of bugs, and the solver handles it by managing stacking contexts per overlay layer, so that a dialog is above all overlays by construction and a tooltip is above a dialog by declaring `layer: tooltip`. The developer declares *semantic layering*, not numbers.

## 34.5 Responsive behaviour without duplicate implementations

The specification's requirement — *"Responsive rules can adapt to available space and input capabilities without requiring separate application implementations"* — is met by three mechanisms:

- **Container-relative units** (`%`, `fr`, `vw`, `vh`, container queries) so that components adapt to their container rather than to the viewport.
- **Environment conditions** in style (tier 3) rather than a separate mobile component tree.
- **Input-modality conditions** so that a touch device gets larger hit targets and a keyboard path, without a second view.

The failure mode this prevents: the `MobileApp`/`DesktopApp` fork, where two implementations drift and the fixed bug in one never reaches the other. The language cannot prevent a team from writing two components, but it removes the *need*.

## 34.6 Contrast, color, and accessibility checking

Where both colors are statically known, the compiler computes contrast and compares to the declared target (WCAG 2.2 AA by default: 4.5:1 for normal text, 3:1 for large text and UI components):

```bs
style using StudioTheme:
    .status_badge:
        bg: $color.accent
        color: $color.canvas      # checked: computed contrast 7.1:1 ✓
```

Dynamic combinations (a color from data, a theme selected at runtime) cannot be checked statically; the runtime provides `contrast(a, b) -> f32` and the development build asserts the target for dynamically themed content, reporting violations in the console and in the accessibility test suite. The specification's phrasing — *"Dynamic combinations still need runtime or design-time validation"* — is exactly this split, and it is the right one: a compiler that claimed to check dynamic contrast would be lying.

## 34.7 Materials and the 2D/3D bridge

`material` tokens describe PBR properties for spatial objects and the corresponding surface treatment for 2D:

```bs
.item:
    material: $material.steel
    when .selected:
        color: $color.accent
```

One declaration serves the 3D solid's material and, where the same node has a 2D presence (in a list, an inspector preview), the 2D treatment that represents it. This is a small but real instance of the language's thesis: a design system that spans media should be one description, not two.

## 34.8 What the style facet refuses

- **No `!important`.** There is no escape from the five-tier order; if a rule cannot be expressed, the design is wrong or the token is missing.
- **No descendant selectors.** A component styles itself and its named slots' allowed properties.
- **No global CSS.** Third-party styles cannot leak in; if a product embeds untrusted content, it does so in an `iframe` or a sanitized `markup` region.
- **No runtime style strings.** Styles are declarative and compiled; there is no `style="…"` string API. This removes the injection surface (`style` attribute injection is a real vulnerability class) as well as the unpredictability.
