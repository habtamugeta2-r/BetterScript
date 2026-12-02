# Uploading this repository to GitHub

Two files are prepared for you, both in the workspace root (`/home/user`), outside the repository
itself so that they do not upload themselves:

| File | What it is |
| :--- | :--- |
<!-- auto:archive -->
| **`betterscript-github-upload.zip`** | **Everything** — all 979 files of the repository, with a `MANIFEST.txt` of SHA-256 checksums. No git history. |
| **`betterscript-repo.bundle`** | The **whole git history** (every commit, all branches) as one git bundle. |
<!-- /auto:archive -->

Sizes are deliberately not printed: this sheet travels **inside** the archive, and the bundle is
rewritten on every commit, so either number would be out of date before it was read. `ls -l` is the
answer and it is always right.

You need one of them, not both. The zip is the simplest to understand; the bundle is the only one
that preserves history and the only one that is a single `git` command.

---

## Route 1 — the zip, through the GitHub website (no terminal, no token)

1. Download **`betterscript-github-upload.zip`** and unzip it. You get a folder of files.
2. On GitHub, open your repository → **Add file → Upload files**.
3. Drag the **contents** of the folder in (not the folder itself).
4. Commit the upload.

**Two limits to know before you start.** GitHub's web uploader takes at most **100 files per
commit** and **25 MB per file**. This repository has the file count in the table above, so it takes four or five
batches; and none of the files is over 25 MB (the largest is 2.3 MB). Do the big directories
(`site/`, `dist/`) in their own batch.

If you would rather not batch: use route 2.

## Route 2 — the zip, from a terminal (one push)

```bash
unzip betterscript-github-upload.zip -d BetterScript
cd BetterScript
git init -b main
git add -A
git commit -m "BetterScript — the language, end to end (document v42.0)"
git remote add origin https://github.com/habtamugeta2-r/BetterScript.git
git push -u origin main
```

This produces a **fresh, single-commit history**. That is a feature if you want a small
repository: the existing history carries every build of the site and the PDF and is 78 MB.

## Route 3 — the bundle (keeps the history)

```bash
git clone betterscript-repo.bundle BetterScript
cd BetterScript
git remote add origin https://github.com/habtamugeta2-r/BetterScript.git
git push origin main
```

The bundle is a complete repository, not an archive: `git log` works inside the clone, and the
push is a fast-forward over your `Initial commit`. **Your repository is `sha256`**, which is why
the push must come from this clone or this bundle rather than from a fresh `git init` in an older
git — see `GITHUB.md`.

Pushing needs credentials. GitHub accepts a **personal access token** (scope `repo`) as the
password; the `GitHub` connector is not available in this conversation, and the sandbox has no
credentials, which is the only reason this step is yours.

---

## What is inside, and what is left out

Included, all of it:

| | |
| :--- | :--- |
| The book | `book/` (front matter, parts, appendices), `BOOK.md`, `book.html`, `book-print.html`, the PDF |
| The site | `site/` and `dist/` — 123 pages each, the built web editions |
| The tools | `build.py`, `build_pdf.py`, `build_all.sh`, `make_upload.py`, `web/` (the Astro site), `brand/`, `diagrams/` |
| The checks | `conformance/` — nine test classes, `refs.py`, `figures.py`, `site_audit.py`, `t13_census.py`, the corpus, the JSON reports |
| The record | `README.md`, `AUDIT.md` (§1–§15), `CORPUS-REVIEW.md`, `DEPLOY.md`, `PUBLISH-NOW.md`, `GITHUB.md`, `UPLOAD.md` (this file) |
| The deploy | `vercel.json`, `betterscript-docs-site.zip` |
| Housekeeping | `.gitignore`, `.gitattributes`, `LICENSE` |

Left out **on purpose** — nothing else is missing:

| Left out | Why |
| :--- | :--- |
| `.git/` | the zip carries files, not history; use the bundle for history |
| `__pycache__/`, `*.pyc` | build cache |
| `.vercel/`, `dist/.vercel/` | 9 MB of upload cache left by the Vercel CLI |
| `.preview/` | throwaway screenshots |

## Verifying what you received

Every file in the zip is listed in `MANIFEST.txt` as `sha256  path`. After unzipping:

```bash
sha256sum -c MANIFEST.txt          # Linux
shasum -a 256 -c MANIFEST.txt      # macOS
```

Every line should end in `OK`. If one does not, the download is damaged and the file should be
fetched again.

## Rebuilding all of it, after any edit

```bash
./build_all.sh
```

One command, in the order that matters: book → cross-references → PDF → site → figures → site →
zip → six checks. It fails on the first broken step, which is how a rebuild should behave.
