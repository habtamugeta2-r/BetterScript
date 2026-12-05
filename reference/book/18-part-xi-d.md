# Chapter 58. The product surface: catalogues, locales, and direction (Q9)

## 58.1 The question, restated

Chapter 48 admits the gap: the standard library has no internationalisation. `str` is Unicode, and that is the whole of the story. A product that ships in more than one language — which is most products, and all products that intend to grow — must build catalogues, plural rules, locale-aware formatting, collation, and bidirectional layout itself, in userland, out of conventions.

That is exactly the kind of gap this language exists to remove, and it is the one gap that a compiler can close almost completely, because every one of those concerns is *statically knowable*: the set of messages is fixed at build time, the plural categories per locale come from CLDR, and the direction of a string is a property of its locale.

## 58.2 Locale is a value, not a global

The first rule is the one that makes the rest work:

```bs
view Invoice(order: Order, locale: Locale)
    text fmt.money(order.total, locale)
    text fmt.date(order.placed_at, locale, style: long)
```

`Locale` is an ordinary value threaded through the view tree from the root, resolved once from the request or the user's settings. Formatting functions take it explicitly. There is no ambient locale, for the same reason there is no ambient clock: an ambient locale makes behaviour depend on machine state, breaks deterministic replay (Chapter 27), and turns every test into a test of the environment.

The cost is one parameter in every view that formats, which is the same cost `Clock` and `Random` already impose through handlers. The benefit is that "what does this render in `de-CH`?" is a test you can write.

## 58.3 Catalogues are typed records

A catalogue is a declaration, not a data file:

```bs
catalogue Cart
    items(count: Nat): plural
        zero  -> "Keine Artikel"
        one   -> "{count} Artikel"
        other -> "{count} Artikel"

    removed(name: str): one
        other -> "{name} wurde entfernt"

    saved_at(at: Time): one
        other -> "Gespeichert am {at}"
```

Five properties fall out, and each of them is a class of bug that string-keyed catalogues cannot prevent:

1. **Missing keys are compile errors.** A call to `Cart.items` that has no declaration fails at the *call site*, with the catalogue and key named. In a string-keyed system this is a runtime lookup returning the key, discovered by a user in a screenshot.
2. **Placeholders are typed.** `{count}` has the type declared in the signature; interpolating a `str` where a `Nat` is declared is a type error. In string-keyed systems this is a rendering bug in one locale out of forty.
3. **Unused keys are diagnosed.** A catalogue entry with no call site is dead weight in every translation budget; the compiler reports it, and `@keep` silences a deliberate exception.
4. **Catalogue shape is part of the public surface.** A catalogue is exported with its type, so it appears in the contract fingerprint (§57.2) — which means adding a message is an `additive` change and removing one is `breaking`, automatically.
5. **Translations are checked against the shape, not the text.** A translation that drops a placeholder, invents one, or changes its type fails the build. This is the check that no translation pipeline performs today without a runtime test suite per locale.

## 58.4 Plural completeness, from CLDR

Plural rules are not `one`/`other`. Polish has four categories, Arabic six, Japanese one. A catalogue that handles `one` and `other` is silently wrong in most of the world, and silently wrong in a way that renders as ungrammatical text rather than an error — the classic failure that survives every test written by a team that speaks one language.

The rule: the compiler ships a CLDR-derived table (version pinned in the toolchain and recorded in the manifest), and for each supported locale it checks the categories the locale requires.

- Every required category MUST be present, **or** the catalogue MUST provide `other`, which is the defined fallback.
- A category that the locale never uses is diagnosed as unreachable (`G-212`) — the mirror of the missing case, and the one that keeps catalogues from accumulating folklore.
- `locale: "pl"` with only `one`/`other` is a build error naming the two categories it needs.

```bs
catalogue Cart @locales: [de, pl, ar, ja]
    items(count: Nat): plural
        one   -> "{count} artykuł"
        few   -> "{count} artykuły"
        many  -> "{count} artykułów"
        other -> "{count} artykułu"
```

The plural *selection* function is CLDR's, not the programmer's, and it is pure, so it is deterministic and testable. For languages whose plural selection depends on data the CLDR algorithm does not model, `@plural_rule(fn)` on the catalogue allows an explicit override — one escape hatch, declared, audited by review rather than by the compiler.

## 58.5 Formatting is pure, and direction is typed

`fmt.num`, `fmt.money`, `fmt.date`, `fmt.relative`, `fmt.list` are pure functions of `(value, locale)` and are the *only* sanctioned way to render those types. Rendering a `Money` by string concatenation is a type error, not a style violation: `Money`'s `Show` instance is deliberately absent, and the diagnostic says "format with `fmt.money` and a locale".

Direction is a property of the *text*, not of the page:

```bs
view Profile(user: User, locale: Locale)
    dir: from(locale)              # derived from the locale, not hard-coded
    text user.display_name
        dir: auto                  # the name's own direction, isolated
```

Two normative rules:

1. **A node's `dir` derives from the locale** unless explicitly overridden. A layout that hard-codes `ltr` is a compile error when a bidirectional locale is declared in the product manifest.
2. **Interpolating an `Untrusted` `str` into a bidi context MUST be wrapped in an isolate** (FSI/PDI). This is not a rendering nicety; it is the UI analogue of the Trojan Source class of attack: a display name containing a right-to-left override can reverse the visual order of the surrounding text, so a filename built as `invoice` + U+202E + `fdp.exe` displays as `invoiceexe.pdf`. The isolation is inserted by the compiler from the label (§55.3), and a sanitizer that strips bidi controls is not a valid promotion.

Rule 2 is the reason i18n belongs in *this* chapter rather than in a "nice to have" list: the moment a product renders user-supplied text in a bidirectional context, the direction logic is security-relevant, and a type system that already tracks provenance is the right place to enforce it.

## 58.6 Collation is explicit, and the default is removed

`<` on `str` is a byte comparison. Almost every product uses it for *sorting things for humans*, which is a different operation, and the difference is invisible until a Turkish user sees `İ` sorted wrongly or a French user sees `cote`, `côte`, `coté` in an order no dictionary agrees with.

The proposal removes the footgun rather than documenting it:

```bs
sort(names, by: Collation.for(locale))     # required
sort(names, by: Collation.codepoint)       # explicit, for canonical ordering
names < other                              # compile error: str has no ordering
```

`str` keeps equality. Ordering requires a `Collation`. Migration is total: the tool inserts `Collation.codepoint` where a `str` comparison existed, which preserves the current behaviour exactly, and flags each site so a human can decide whether the intended order was for humans.

This is the smallest proposal in the part and probably the one that removes the most real bugs, because it converts a silent correctness failure into a compile error in a place where every codebase has code.

## 58.7 Testing: pseudo-locales at build time

The toolchain provides two pseudo-locales, and the accessibility and layout checkers (Chapter 32) run against them:

| Pseudo-locale | What it exposes |
| :--- | :--- |
| `en-XA` | 1.4× string expansion — truncation, overflow, clipped buttons |
| `ar-XB` | right-to-left mirroring — icon direction, margin assumptions, absolute positioning |

A layout that passes only in `en-US` is not internationalised; it is untested. Making the pseudo-locale part of the build means the first time a team sees truncated text is in CI, not in a customer's screenshot. This is genuinely cheap: it is a preview mode the existing pipeline already supports (Chapter 4's preview handlers), pointed at a different catalogue.

## 58.8 Cost, class, and residual

- **Class M (migration):** two breaking details — boundary `str` ordering and the removal of `Money`'s default rendering — plus catalogue declarations for existing hard-coded strings, which the tool can extract heuristically but not perfectly. The two-release window accepts the old behaviour with warnings and marks the artifact `unverified` in the ledger.
- **Toolchain size:** the CLDR subset for plural rules and date/number skeletons, roughly 1 MB compressed; pinned per toolchain version and recorded in the manifest, because a CLDR update can change a plural boundary for some locale and that is a semantic change.
- **Build time:** catalogue completeness is a table lookup per key per locale; linear and small.
- **Runtime:** plural selection is a table lookup; formatting is the same ICU-shaped work the platform already does, reached through a pure function.
- **Residual:** catalogue completeness proves that a translation *exists*, not that it is *good*; and `@plural_rule` overrides are trusted, unverified code. Both are recorded in the ledger as `validated`-class evidence at best — the honest description of what a compiler can check about language.

What this proposal does *not* do is solve translation management: no vendor integration, no review workflow, no string-freeze discipline. Those are products. What it does is make the *type-level* part correct, which is the part a compiler is uniquely able to do — and, importantly, the part that today is re-derived by hand in every codebase that ships more than one language.
