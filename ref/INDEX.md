# BetterScript — the workspace, as content

This archive is everything that is *readable*: the book, its print edition, the published website,
the project's record, the evidence, and the screenshots the design was reviewed on. The build machinery
is not here — see the last section for what that means and where it lives.

```
BetterScript/
  INDEX.md                     this file
  book/
    BOOK.md                    the document of record, 152,811 words, v52.0
    BetterScript-The-Language-End-to-End.pdf     429 print pages, A4, cover and running heads
    book.html                  the whole book as one self-contained HTML file (open in any browser)
    book-print.html            the print stylesheet's copy, if you want to print from a browser
    diagrams/                  9 SVG figures (viewBox 900×360, light fills, dark text)
  site/                        the published website, exactly as built: 137 pages, 329 files
  docs/
    README.md                  the repository map and the book's contents in one page
    AUDIT.md                   the log: every defect found, its cause, its fix (§1–§21)
    CONFORMANCE.md             the current conformance run and the profile it produces
    CORPUS-REVIEW.md           the earlier drafts read against this book
    DEPLOY.md GITHUB.md UPLOAD.md PUBLISH-NOW.md   how it is published and handed over
    WORKSPACE.md               the map of the archive you are reading
    LICENSE
  evidence/                    what the checks printed, not the checks themselves
    CONFORMANCE.md             the run, the profile, each model's stated limits
    *.json                     figures, the T1 kernel result, the T13 census
  brand/
    brand-sheet.html           the identity sheet (open in a browser)
    brand/                     mark A, the inverse mark, the colour sheet
  screenshots/                 the design review: 1280 px and 390 px, light and dark
```

## How to read it

- **The book as a website:** `site/index.html`. The site uses root-absolute paths, so open it over a
  server rather than from the file system — `cd site && python3 -m http.server 8000`, then
  `http://localhost:8000`.
- **The book as one file:** `book/book.html` opens directly, no server needed.
- **The book as paper:** `book/BetterScript-The-Language-End-to-End.pdf`.
- **The book as text:** `book/BOOK.md` — one Markdown file, the source of everything above.

## What is deliberately not in this archive

| Left out | Why |
| :--- | :--- |
| `web/` — the Astro + Starlight sources, `theme.css`, `sync.py`, `publish.py` | build code: it produces `site/`, it is not part of what the site says |
| `conformance/` — `run.py`, T1–T7, `t11_kernel.py`, `t13_census.py`, `refs.py`, `inventory.py`, `figures.py`, `gate_math.py`, `site_audit.py` | the checks themselves; what they printed is in `evidence/` and `docs/` |
| `build.py`, `build_pdf.py`, `build_all.sh`, `make_upload.py` | build code |
| `web/node_modules/`, `web/package*.json`, `.astro/` | dependencies — 199 MB of them |
| `.git/`, `betterscript-repo.bundle` | history, kept separately as the bundle |
| the upload kit and the earlier workspace archives | duplicates of what is here |

If you want the repository with its build code, dependencies and git history, those live beside this
archive in the workspace as `betterscript-repo.bundle` (28+ commits) and `betterscript-workspace.zip`
(the working tree including the sources and the checks).

## What this thing actually claims

A specification, not a shipped implementation: there is no compiler, no runtime and no package. Two
published editions, a third-edition delta, 86 chapters, 19 appendices, 37 refusals, 54 questions of
which 13 are open — and a gate that states plainly what it can and cannot prove. The current profile is
`v42-census`: **0 guarantees covered, 8 partial, 8 uncovered**. Mapping is not measuring (R32); this
archive does not claim otherwise.
