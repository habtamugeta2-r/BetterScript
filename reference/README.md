# BetterScript Reference & Conformance Archive

This directory preserves the specification-level reference material and the standalone Python conformance harness for BetterScript.

> **Source-of-truth note:** This archive documents the **intended specification**. For what the shipped Rust compiler and runtime accept, check, and execute today, see [`../SYNTAX.md`](../SYNTAX.md), [`../SEMANTICS.md`](../SEMANTICS.md), [`../CHECKER-STATUS.md`](../CHECKER-STATUS.md), and [`../docs/ARCHITECTURE.md`](../docs/ARCHITECTURE.md).

## Contents

| Path | Purpose |
| :--- | :--- |
| [`LANGUAGE-REFERENCE.md`](LANGUAGE-REFERENCE.md) | Concise language & standard-library reference derived from the specification book. |
| [`BOOK.md`](BOOK.md) | Full single-file specification book (v52.0, 86 chapters, 17 parts, Appendices A–S), assembled from `book/`. |
| [`book/`](book/) | Source Markdown chapters and appendices (`00-front-matter.md` – `48-appendix-s.md`). |
| [`build.py`](build.py) | Assembles `BOOK.md` (and optional HTML reader with `--html`) from `book/*.md` and `../diagrams/*.svg`. |
| [`conformance/`](conformance/) | 9-class Python conformance suite (`run.py`, `canon_a.py`/`canon_b.py`, `refs.py`, `gate_math.py`, `CONFORMANCE.md`). |
| [`AUDIT.md`](AUDIT.md) | Historical specification audit log. |
| [`CORPUS-REVIEW.md`](CORPUS-REVIEW.md) | Review of earlier specification drafts against the book. |

## Running the Reference Conformance Suite

```bash
python3 -B reference/conformance/run.py
(cd reference && python3 -B conformance/refs.py && python3 -B conformance/gate_math.py)
```

These checks test the independent Python reference canonicalizers and specification cross-references; they do **not** test the Rust `bs` compiler (which is verified via `make gate` / `cargo test --workspace`).
