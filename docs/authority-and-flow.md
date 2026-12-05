# Capabilities, Authority, and Information Flow

BetterScript eliminates ambient authority and tracks confidentiality and integrity statically and at runtime.

## 1. Explicit Capabilities (`uses { ... }` and `handle ... with ...`)

- **Closed capability set (20 capabilities):** `Console`, `Clock`, `Random`, `Net`, `Storage`, `Files`, `Fs`, `Env`, `Process`, `Clipboard`, `Camera`, `Microphone`, `SpatialSensor`, `Haptics`, `Gpu`, `Npu`, `Identity`, `Audit`, `Deploy`, `Pedersen`. (`Security` is a stdlib namespace, not a capability.)
- Importing a module never grants authority. Functions declare required capabilities with `uses { ... }`; calling a higher-authority function without declaring its capabilities fails checking (`E-401`).
- **`handle <Cap> with:`** substitutes capability handlers locally. Handlers may only maintain or **narrow** available authority (`E-402` rejects widening).
- **Sandbox CLI flags:** `bs --sandbox --allow Console run script.bs` denies every capability outside the allowlist during static checking and execution.

## 2. Attenuation, Delegation, and Transitive Revocation

- Scoped capabilities support `.attenuate(...)`, `.delegate(to: did)`, and `.revoke(child)`.
- Calling `.revoke(child)` transitively invalidates `child` and all descendant delegated handles. Subsequent calls raise `E-403`.
- `@capability` descriptors require an explicit non-ambient `grant_source` (`C-312`).

## 3. Product Information-Flow Lattice `(Confidentiality, Integrity)`

BetterScript tracks a 2-axis security label:

| Axis | Ordering | Lattice Operator |
| :--- | :--- | :--- |
| Confidentiality | `Public < Internal < Secret` | Join (`max`) |
| Integrity | `Untrusted < Validated < Trusted` | Meet (`min`) |

- **No silent secret leaks (`F-501`):** `Secret<T>` cannot flow to public `Console` sinks, string interpolation, or presence sync without `declassify(...)`.
- **Audited declassification (`F-502`, `C-510`):** `declassify` requires `Audit` authority (and `@edge_disclosure` for `tier(edge)`).
- **Integrity preservation (`F-503`–`F-505`):** Untrusted values must pass a `validator` (`Validated`) or `attest(..., audit: ...)` (`Trusted`) before entering trusted sinks.
- **Placement safety (`X-801`, `X-802`, `T-641`):** Client components cannot require server-only capabilities (`Audit`, `Deploy`, `Process`), `offline: full` products cannot use `consistency: strong` stores, and stale identity policies cannot `degrade`.

Inspect any file's authority map, sink/declassification log, and validator inventory with:

```bash
bs audit <file.bs>
```
