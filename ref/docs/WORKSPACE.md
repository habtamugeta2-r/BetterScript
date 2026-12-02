# BetterScript — the workspace, as one archive

`betterscript-workspace.zip` is the whole workspace: the repository, its built
output, the published deliverable, the git history in bundled form, and the
screenshots the last design pass was judged on.

## What is inside

```
betterscript-book/                  the repository (working tree)
  BOOK.md                           152,811 words, the document of record
  book/                             48 chapter sources
  conformance/                      the nine checks: run.py, T1–T7, t11, t13,
                                    refs.py, inventory.py, figures.py,
                                    gate_math.py, site_audit.py (12 site findings),
                                    figures.json
  web/                              Astro 5 + Starlight site sources
    src/                            pages, components, theme.css, fonts.css
    public/fonts/                   3 self-hosted variable faces, 204 KB
    publish.py  scripts/sync.py     publishing and page generation
  dist/                             the built site: 137 pages, 329 files
  build_all.sh                      one command: book, PDF, site, gates, archive
  BetterScript-The-Language-End-to-End.pdf   429 print pages
  AUDIT.md                          the log, through §21
  README.md DEPLOY.md PUBLISH-NOW.md GITHUB.md UPLOAD.md LICENSE
  diagrams/ brand/ brand-sheet.html
betterscript-repo.bundle            the full git history, 28 commits
betterscript-github-upload.zip      the upload kit (every file + SHA-256 manifest)
.preview/                           screenshots used for the design review
WORKSPACE.md                        this file
```

## What is deliberately not inside

| Excluded | Why | How to restore |
| :--- | :--- | :--- |
| `betterscript-book/web/node_modules/` (199 MB) | dependencies, reproducible | `cd betterscript-book/web && npm install` |
| `betterscript-book/.git/` (176 MB) | duplicated by the bundle, and git objects do not compress | `git clone betterscript-repo.bundle betterscript-book` |
| `~/.local/node` (203 MB) | the Node 22 runtime download | install Node ≥ 22.23.4 |
| `~/.npm`, `~/.cache` (1.6 GB) | package caches | not needed |
| `web/.astro`, `__pycache__` | build scratch | regenerated |

Everything excluded is regenerable or already represented by an artefact in the
archive, so the archive stays a workspace rather than a snapshot of a machine.

## How to bring it back to a working state

```bash
git clone betterscript-repo.bundle betterscript-book   # if you want git, or just use the tree
cd betterscript-book/web && npm install                # ~200 MB of dependencies
cd ../.. && ./build_all.sh                             # book, PDF, site, nine checks, archive
```

`./build_all.sh` needs Node ≥ 22.23.4 on `PATH`, Python 3, and WeasyPrint for the
PDF. The last full run of the archive: 137 pages / 0 findings, inventory 0
findings, conformance profile `v42-census` (0 covered, 8 partial, 8 uncovered),
T13 48 attributes / 42 parameter keys, gate math PASS — and the site audit's
check 12, which samples passages from `BOOK.md` and looks for them in the pages,
because a page that loses a passage is a build failure rather than a reading
surprise.
