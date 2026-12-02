# Deploying the BetterScript docs site

> **Status (2 Dec 2026, v52.0):** the Vercel project `betterscript-docs` already exists (`prj_Gc6cK5snPeLZg2UgVgFaU7KUWlNT`) and credentials validate, but no deployment has been made: this connector's `create_deployment` requires every file's full content inline in one call, which cannot carry 5.7 MB of HTML. See **`PUBLISH-NOW.md`** for the two-minute route (CLI, drag-drop, or Git) and the three checks to run afterwards. This file remains the reference for what the build contains.

Two builds come out of one generator:

| Command | Output | Contains |
| :--- | :--- | :--- |
| `python3 web/scripts/sync.py` → `npm run build` in `web/` → `python3 web/publish.py` | `dist/` | the official site: Astro + Starlight, every page generated from `BOOK.md` |
| `npm run build` in `web/` | `web/dist/` | the Astro build, before publishing — a static host build |

<!-- auto:build -->
`dist/` is the artifact to publish, and it is what `vercel.json` already points at. It is 17.7 MB across 329 files: 137 HTML pages (the book and the project record), a Pagefind search index, `sitemap-index.xml`, `robots.txt`, `404.html`, the print edition as a download, and `build-stats.json`; zipped it is the drag-and-drop artifact in the repository root.
<!-- /auto:build -->

Nothing in the site needs a build step, a framework, or a server: `vercel.json` sets `cleanUrls` and cache headers, and every page is self-contained apart from `fetch('search.json')`, which degrades to the sidebar filter when it cannot be reached.

## Why it is not already live

The Vercel connector deploys **text files passed inline in a tool call**. A tool call can carry tens of kilobytes, not five megabytes, so the full site cannot be transmitted that way. Two routes work:

### Route A — drag and drop (fastest, no git)

1. Unzip `betterscript-docs-site.zip` (or use the `dist/` folder as-is).
2. Go to <https://vercel.com/new>, choose **Deploy** → drag the folder onto the page.
3. Project name: **`betterscript-docs`**. Framework preset: **Other**. Build command: empty. Output directory: `.`
4. Deploy. The site is static, so the first build takes seconds.

### Route B — GitHub, then a Vercel project linked to it (best for updates)

```bash
cd dist
git init -b main
git add .
git commit -m "BetterScript web edition, document v2.0"
git remote add origin git@github.com:<you>/betterscript-docs.git
git push -u origin main
```

Then in Vercel: **Add New → Project → Import** the repo, framework **Other**, no build command, output directory `.`. Every push to `main` republishes.

If the GitHub connector is turned on for this conversation, say so and the repository can be created and pushed from here, and the Vercel project created and linked to it in the same pass.

## What is on the site

- `/` — landing page: what the book is, the five numbers, the full contents, and the honest status line (a design, not a shipped implementation).
- 16 part pages, each with the chapter list for that part.
- 86 chapters and 19 appendices, one page each, with a section rail, previous/next pagers, copy-to-clipboard code blocks, heading permalinks and inlined SVG figures.
<!-- auto:docs -->
- **8 project-record pages** (`doc-*.html`): `README`, `AUDIT`, `CORPUS-REVIEW`, `CONFORMANCE`, `DEPLOY`, `PUBLISH-NOW`, `GITHUB`, `UPLOAD` — the state of the work in the same navigation as the book, because a reader who cannot see what has been checked cannot judge what is claimed.
<!-- /auto:docs -->
- Search: client-side over `search.json`, ranked by title, section and body hits; `⌘K`/`/` focuses the box. Falls back to filtering the contents list when `fetch` is unavailable.
- Light and dark themes, remembered per browser, defaulting to the reader's system preference.
- `404.html`, `sitemap.xml`, `robots.txt`, and a one-week cache header for `.pdf` (unused in the deploy build) and one hour for `search.json`.

## Rebuilding after an edit

```bash
python3 build.py         # BOOK.md + book.html
python3 build_pdf.py     # the PDF (not part of the deploy build)
python3 web/publish.py           # dist/ and, if you want it, re-zip:
python3 - <<'PY'
import zipfile, os, glob
with zipfile.ZipFile('betterscript-docs-site.zip', 'w', zipfile.ZIP_DEFLATED) as z:
    for f in sorted(glob.glob('dist/*')):
        z.write(f, os.path.basename(f))
PY
```
