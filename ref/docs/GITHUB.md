# Pushing this workspace to github.com/habtamugeta2-r/BetterScript

## Status: repository prepared and committed; the push itself needs your credentials

| Step | Result |
| :--- | :--- |
| Read access to the repo | **verified** — `git ls-remote` returns `main` at `3033f55`; the repo currently holds one commit containing only `LICENSE` |
<!-- auto:git -->
| History | **29 commits** to document v42.0 — the initial `LICENSE` commit from your side, then the book, its decades, the conformance kit, the review round and the site's project record |
| Working tree | **646 files** tracked; **29 commits** local, **28 ahead** of `origin/main`, so a plain `git push` is a fast-forward — no force, no rewrite of your history |
| Objects | `.git` is 180.4 MB (history carries every PDF and site build); everything else is text |
| Handoff file | **`betterscript-repo.bundle`** (49.8 MB, in the workspace root) — a complete, verified clone source |
<!-- /auto:git -->
| Push | **blocked at authentication**, and only there: `git push --dry-run` → `fatal: could not read Username for 'https://github.com'` |

### Why I could not push it for you

There are no credentials in this sandbox — no `~/.netrc`, no `~/.git-credentials`, no `~/.ssh` key, no `GITHUB_TOKEN` in the environment, and no `gh` CLI. The GitHub connector is not available in this conversation (`list_connector_tools("github")` → **unsupported**), so there is no API path either. Read access works because the repo is public; writing needs a token I do not have and should not ask you to paste into a chat.

**One detail that will bite if it is not known:** your repository uses **SHA-256 object format**, not SHA-1. This workspace's repository was re-initialised with `--object-format=sha256` to match, which is why the fetch and the merged history worked. A normal `git init` (SHA-1) cannot fetch from this remote — `fatal: mismatched algorithms: client sha1; server sha256`. Any clone you make from the remote or from the bundle inherits the right format automatically.

## Route A — push from the bundle (recommended, three commands)

Download `betterscript-repo.bundle` from the workspace, then:

```bash
git clone betterscript-repo.bundle BetterScript     # sha256 format preserved
cd BetterScript
git remote add origin https://github.com/habtamugeta2-r/BetterScript.git
git push origin main                                # fast-forward over 3033f55
```

Authenticate when asked: username `habtamugeta2-r`, password = a **personal access token** with `repo` scope (GitHub no longer accepts account passwords). Or run `gh auth login` first and use `gh` as the credential helper.

## Route B — if you already have a working clone

```bash
cd /path/to/your/BetterScript            # must be a sha256 clone of this repo
git fetch /path/to/betterscript-repo.bundle 'refs/heads/*:refs/remotes/bundle/*'
git merge --ff-only bundle/main
git push origin main
```

## What is in the repository

| Path | What it is | Size |
| :--- | :--- | :--- |
<!-- auto:files -->
| `book/` | 48 sources: front matter, the part files, appendices A–S | 0.9 MB |
| `BOOK.md`, `book.html`, `book-print.html` | the assembled book (152,811 words, 86 chapters, 17 parts, appendices A–S) and the self-contained reader | 4.0 MB |
| `BetterScript-The-Language-End-to-End.pdf` | print edition, 429 pages | 2.3 MB |
| `dist/` | the **publish build** (Astro + Starlight): 137 pages, 329 files, with the print edition as a download | 17.7 MB |
| `web/` | the site's source: Astro + Starlight, the generated sidebar, the brand theme | 1.3 MB |
| `conformance/` | the test classes, the corpus, `CONFORMANCE.md`, the JSON reports (pre-amendment runs kept), `refs.py`, `figures.py`, `t13_census.py` | 0.4 MB |
| `diagrams/`, `brand/` | 9 SVG figures, the `b.` identity, the brand sheet | 0.1 MB |
| `AUDIT.md`, `CORPUS-REVIEW.md`, `DEPLOY.md`, `GITHUB.md`, `PUBLISH-NOW.md`, `README.md`, `UPLOAD.md`, `CONFORMANCE.md` | the process record — **all 8 published on the site** (8 as `doc-*.html`, 0 copied as itself) | 0.2 MB |
<!-- /auto:files -->

Excluded on purpose: `__pycache__/`, `.preview/` (throwaway screenshots). Nothing else was left out — you asked for all the artefacts, so `site/`, the zip and the PDF are all in the history.

## After the push: Vercel turns this into the live site

The repository already carries `vercel.json`, so the deploy is an import rather than a configuration:

1. **vercel.com/new → Import Git Repository → `habtamugeta2-r/BetterScript`.**
2. Framework preset: **Other**; build command: empty; output directory: **`dist`** (already in `vercel.json`, confirm it is picked up).
3. Deploy. Project name: `betterscript-docs` — it already exists in your account (`prj_Gc6cK5snPeLZg2UgVgFaU7KUWlNT`), so either import into it or delete the empty one and let the import create it.

From then on **every `git push` redeploys**, which is the only route that keeps the site current without a manual step.

GitHub Pages will not work directly: Pages serves `/` or `/docs`, and the site lives in `dist/`. If you want Pages as well, publish with `git subtree push --prefix dist origin gh-pages` and set Pages to that branch — but Vercel is the shorter path for a 98-page static site.

## Rebuilding and pushing after any edit

```bash
cd ~/betterscript-book
python3 build.py && python3 build_pdf.py && python3 build_site.py && python3 build_site.py --deploy
cd dist && zip -qr ../betterscript-docs-site.zip .
cd .. && python3 conformance/run.py          # regenerates CONFORMANCE.md
git add -A && git commit -m "docs: rebuild v22.0" && git push
```
