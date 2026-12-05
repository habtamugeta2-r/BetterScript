#!/usr/bin/env python3
"""Assemble the BetterScript book from chapter files into BOOK.md and a
single-file HTML reader (book.html).

The reader is deliberately self-contained: no external fonts, stylesheets,
scripts or images, so it renders identically offline and inside sandboxed
previews.  Everything lives in one <style> and one <script> in this file.

Usage:  python3 build.py
"""
import os
import re
import glob
import html
import markdown

HERE = os.path.dirname(os.path.abspath(__file__))
REPO_ROOT = os.path.dirname(HERE)
SRC = os.path.join(HERE, "book")
FIGDIR = os.path.join(REPO_ROOT, "diagrams")
OUT_MD = os.path.join(HERE, "BOOK.md")
OUT_HTML = os.path.join(HERE, "book.html")

FILES = sorted(glob.glob(os.path.join(SRC, "*.md")))
if not FILES:
    raise SystemExit("no chapter files found in " + SRC)


def read_all():
    parts = []
    for f in FILES:
        with open(f, encoding="utf-8") as fh:
            parts.append(fh.read().rstrip() + "\n")
    return "\n\n---\n\n".join(parts)


FIG_RE = re.compile(r"<!--FIGURE:\s*([a-z0-9_-]+)\s*\|\s*(.*?)\s*-->")
_figures = []


def load_svg(name):
    with open(os.path.join(FIGDIR, name + ".svg"), encoding="utf-8") as fh:
        return fh.read().strip()


def scope_svg(svg, name):
    """Scope each SVG's internal CSS to its own figure id so inlined
    diagrams cannot restyle the surrounding document."""
    def fix_style(m):
        css = m.group(1)
        def fix_sel(s):
            sel = s.strip()
            if not sel or sel.startswith("#") or sel.startswith("@"):
                return s
            parts = [p if not p.strip().startswith(".") else f"#fig-{name} {p.strip()}"
                     for p in sel.split(",")]
            return " " + ", ".join(parts)
        css = re.sub(r"(?m)^([^\n{}@]+)\{", lambda mm: fix_sel(mm.group(1)) + "{", css)
        return "<style>" + css + "</style>"
    return re.sub(r"<style>(.*?)</style>", fix_style, svg, flags=re.S)


def figure_html(match):
    name, caption = match.group(1), match.group(2)
    _figures.append((name, caption))
    svg = scope_svg(load_svg(name), name)
    return (
        f'<figure id="fig-{name}" class="figure">\n<div class="figframe">{svg}</div>\n'
        f'<figcaption>{html.escape(caption)}</figcaption>\n</figure>'
    )


def figure_md(match):
    name, caption = match.group(1), match.group(2)
    return f"![{caption}](diagrams/{name}.svg)\n\n**{caption}**"


def build_markdown():
    text = read_all()
    md = FIG_RE.sub(figure_md, text)
    with open(OUT_MD, "w", encoding="utf-8") as fh:
        fh.write(md)
    return text  # HTML is built from source so that SVGs can be inlined


def slug(s):
    s = s.lower()
    s = re.sub(r"[^a-z0-9\s-]", "", s)
    s = re.sub(r"\s+", "-", s.strip())
    return s


# --------------------------------------------------------------------------
# post-processing of the rendered body
# --------------------------------------------------------------------------
def wrap_tables(body):
    return body.replace("<table>", '<div class="table-wrap"><table>').replace(
        "</table>", "</table></div>")


def hero(body):
    """The front matter opens with a title block; give it a masthead."""
    m = re.match(r"(?s)(<h1.*?)(<hr\s*/?>)", body)
    if not m:
        return body
    return (f'<header class="masthead">{m.group(1)}</header>{m.group(2)}'
            + body[m.end():])


def code_labels(body):
    """Wrap every fenced block in a chrome bar: language chip + copy button."""
    LABELS = {"bs": "BetterScript", "text": "output", "sh": "shell", "bash": "shell",
              "json": "json", "toml": "config", "ebnf": "grammar"}

    def rep(m):
        lang = m.group(1) or "text"
        label = LABELS.get(lang, lang)
        return (f'<div class="code" data-lang="{html.escape(label)}">'
                f'<pre><code class="language-{lang}">{m.group(2)}</code></pre></div>')

    return re.sub(r'<pre><code(?: class="language-([a-z0-9]*)?")?>(.*?)</code></pre>',
                  rep, body, flags=re.S)


CH_RE = re.compile(r'<h1 id="([^"]*)">Chapter (\d+)\. (.*?)</h1>', re.S)
AP_RE = re.compile(r'<h1 id="([^"]*)">Appendix ([A-Z])\. (.*?)</h1>', re.S)
PA_RE = re.compile(r'<h1 id="([^"]*)">Part ([IVX]+) \u2014 (.*?)</h1>', re.S)


def eyebrows(body):
    """Turn 'Chapter 54. How a language changes' into a labelled heading."""
    body = CH_RE.sub(lambda m: f'<h1 id="{m.group(1)}" class="ch"><span class="eyebrow">Chapter {m.group(2)}</span>{m.group(3)}</h1>', body)
    body = AP_RE.sub(lambda m: f'<h1 id="{m.group(1)}" class="ch"><span class="eyebrow">Appendix {m.group(2)}</span>{m.group(3)}</h1>', body)
    body = PA_RE.sub(lambda m: f'<h1 id="{m.group(1)}" class="part"><span class="eyebrow">Part {m.group(2)}</span>{m.group(3)}</h1>', body)
    return body


H1_RE = re.compile(r'<h1 id="([^"]*)"[^>]*>(.*?)</h1>', re.S)


def _plain(inner):
    txt = re.sub(r'<[^>]+>', ' ', inner)
    return re.sub(r'\s+', ' ', html.unescape(txt)).strip().replace('#', '').strip()


def pagers(body):
    """Insert a previous/next pager between consecutive chapters."""
    heads = list(H1_RE.finditer(body))
    if len(heads) < 2:
        return body
    out, last = [], 0
    for i in range(1, len(heads)):
        cur, prev = heads[i], heads[i - 1]
        pager_html = (
            f'<nav class="pager" aria-label="Chapter navigation">'
            f'<a class="pgprev" href="#{prev.group(1)}"><span>Previous</span>{html.escape(_plain(prev.group(2)))}</a>'
            f'<a class="pgnext" href="#{cur.group(1)}"><span>Next</span>{html.escape(_plain(cur.group(2)))}</a>'
            f'</nav>\n')
        chunk = re.sub(r'(\s*<hr\s*/?>)+\s*$', '\n', body[last:cur.start()])
        out.append(chunk)
        out.append(pager_html)
        last = cur.start()
    out.append(body[last:])
    return "".join(out)


# --------------------------------------------------------------------------
# navigation
# --------------------------------------------------------------------------
NUM_RE = re.compile(r"^(Chapter|Appendix)\s+([0-9]+|[A-Z])[.:]\s*(.*)$")


def nav_tree(toc):
    """Group the flat H1 list into parts, chapters and appendices."""
    groups = []
    front = None
    for t in toc:
        name = t["name"]
        if name.startswith("Part "):
            groups.append({"title": name, "id": t["id"], "items": [], "part": True})
            continue
        if not groups:
            groups.append({"title": "Front matter", "id": None, "items": [], "part": False})
        key = groups[-1]
        m = NUM_RE.match(name)
        if m:
            key["items"].append({"id": t["id"], "num": m.group(2), "text": m.group(3)})
        else:
            for child in t["children"]:
                if child["name"].startswith("The Language, End to End"):
                    continue
                key["items"].append({"id": child["id"], "num": "", "text": child["name"]})
            if not t["children"]:
                key["items"].append({"id": t["id"], "num": "", "text": name})
    return groups


def render_nav(groups):
    out = ['<nav id="nav" aria-label="Contents">',
           '<div class="sidesearch"><input id="filter" type="search" '
           'placeholder="Filter chapters  ( / )" aria-label="Filter chapters" '
           'autocomplete="off" spellcheck="false"><kbd>/</kbd></div>',
           '<div class="navscroll">']
    for g in groups:
        gid = f'g-{slug(g["title"])}'
        label = g["title"]
        part_anchor = f'<a class="gtitle" href="#{g["id"]}">{html.escape(label)}</a>' if g["id"] else \
                      f'<span class="gtitle">{html.escape(label)}</span>'
        out.append(f'<section class="grp" id="{gid}">')
        out.append(f'<div class="ghead">{part_anchor}'
                   f'<button class="gbtn" aria-expanded="true" aria-label="Collapse section">'
                   f'<span class="chev"></span></button></div>')
        out.append('<ul class="glist">')
        for it in g["items"]:
            num = f'<span class="num">{html.escape(it["num"])}</span>' if it["num"] else ""
            out.append(f'<li><a class="glink" href="#{it["id"]}" data-text="{html.escape(it["text"]).lower()}">'
                       f'{num}<span class="glabel">{html.escape(it["text"])}</span></a></li>')
        out.append('</ul></section>')
    out.append('</div></nav>')
    return "\n".join(out)


# --------------------------------------------------------------------------
# the page
# --------------------------------------------------------------------------
DARKVARS = """
  --ink:#e7eaf0; --ink-2:#cfd6e2; --muted:#8b95a7; --faint:#6b7686;
  --bg:#0f1218; --panel:#141922; --sunk:#171d27; --rule:#232b37; --rule-2:#1c2430;
  --accent:#6fb3dd; --accent-soft:#16232e; --accent-ink:#9ccbe8;
  --code-bg:#131923; --code-rule:#232c39; --mark:#4a3d12;
  --shadow:0 1px 2px rgba(0,0,0,.4), 0 12px 32px -16px rgba(0,0,0,.7);
"""

CSS = """
:root{
  --ink:#14171c; --ink-2:#2b313a; --muted:#657085; --faint:#9aa3b2;
  --bg:#fcfcfb; --panel:#ffffff; --sunk:#f5f6f8; --rule:#e4e7ec; --rule-2:#eef0f4;
  --accent:#1f5f8b; --accent-soft:#eaf1f6; --accent-ink:#155a86;
  --code-bg:#f7f8fa; --code-rule:#e6e9ee; --mark:#ffe9a8;
  --shadow:0 1px 2px rgba(16,20,28,.05), 0 8px 24px -12px rgba(16,20,28,.18);
  --sans:ui-sans-serif,system-ui,-apple-system,"Segoe UI",Inter,Roboto,Helvetica,Arial,sans-serif;
  --serif:"Iowan Old Style","Charter","Palatino Linotype",Palatino,"Source Serif 4",Georgia,serif;
  --mono:ui-monospace,"SF Mono","JetBrains Mono",Menlo,Consolas,"Liberation Mono",monospace;
  --bar:56px; --side:296px; --rail:238px; --measure:77ch;
}
html[data-theme="dark"]{__VARS__}
@media (prefers-color-scheme: dark){html:not([data-theme="light"]){__VARS__}}
*{box-sizing:border-box}
html{scroll-behavior:smooth; scroll-padding-top:calc(var(--bar) + 18px)}
body{margin:0; background:var(--bg); color:var(--ink); font-family:var(--serif);
  font-size:18px; line-height:1.68; -webkit-font-smoothing:antialiased;
  text-rendering:optimizeLegibility; font-kerning:normal}
a{color:var(--accent); text-decoration:none}
a:hover{text-decoration:underline; text-underline-offset:.18em; text-decoration-thickness:.06em}
::selection{background:var(--mark); color:#14171c}
:focus-visible{outline:2px solid var(--accent); outline-offset:3px; border-radius:4px}

/* ---------------------------------------------------------------- top bar */
.top{position:fixed; inset:0 0 auto 0; height:var(--bar); z-index:60; display:flex;
  align-items:center; gap:14px; padding:0 18px 0 20px; background:var(--panel);
  background:color-mix(in srgb, var(--panel) 88%, transparent);
  backdrop-filter:saturate(140%) blur(12px); border-bottom:1px solid var(--rule)}
.top .brand{display:flex; align-items:center; gap:11px; text-decoration:none; color:inherit}
.top .brand svg{width:26px; height:26px; display:block}
.top .brand .nm{font-family:var(--sans); font-weight:680; font-size:15px; letter-spacing:-.01em}
.top .brand .ed{font-family:var(--sans); font-size:11.5px; color:var(--muted);
  border-left:1px solid var(--rule); padding-left:12px; margin-left:2px; line-height:1.25}
.top .spacer{flex:1}
.tbtn{font-family:var(--sans); font-size:12.5px; color:var(--muted); background:transparent;
  border:1px solid transparent; border-radius:8px; padding:7px 10px; cursor:pointer;
  display:inline-flex; align-items:center; gap:7px}
.tbtn:hover{background:var(--sunk); color:var(--ink); border-color:var(--rule); text-decoration:none}
.tbtn svg{width:15px; height:15px; stroke:currentColor; fill:none; stroke-width:1.7}
#progress{position:fixed; top:var(--bar); left:0; height:2px; width:0; z-index:61;
  background:linear-gradient(90deg, var(--accent), color-mix(in srgb, var(--accent) 40%, transparent))}

/* ---------------------------------------------------------------- shell */
.shell{display:grid; grid-template-columns:var(--side) minmax(0,1fr) var(--rail);
  max-width:1640px; margin:0 auto; padding-top:var(--bar)}
nav#nav{position:sticky; top:var(--bar); height:calc(100vh - var(--bar)); align-self:start;
  display:flex; flex-direction:column; gap:10px; padding:18px 10px 0 16px;
  border-right:1px solid var(--rule); font-family:var(--sans); background:var(--bg)}
.sidesearch{position:sticky; top:0; z-index:2; display:flex; align-items:center;
  background:var(--bg); padding:2px 0 10px}
.sidesearch input{width:100%; font:inherit; font-size:12.5px; color:var(--ink);
  background:var(--sunk); border:1px solid var(--rule); border-radius:9px; padding:8px 30px 8px 11px}
.sidesearch input::placeholder{color:var(--faint)}
.sidesearch input:focus{outline:none; border-color:var(--accent); background:var(--panel);
  box-shadow:0 0 0 3px var(--accent-soft)}
.sidesearch kbd{position:absolute; right:8px; font-family:var(--mono); font-size:10.5px;
  color:var(--faint); border:1px solid var(--rule); border-radius:4px; padding:1px 4px; background:var(--panel)}
.navscroll{overflow-y:auto; overscroll-behavior:contain; padding-bottom:64px;
  scrollbar-width:thin; scrollbar-color:var(--rule) transparent}
.navscroll::-webkit-scrollbar{width:8px}
.navscroll::-webkit-scrollbar-thumb{background:var(--rule); border-radius:8px}
.grp{margin:2px 0 14px}
.ghead{display:flex; align-items:center; gap:6px; padding:5px 6px 5px 8px; border-radius:7px}
.ghead:hover{background:var(--sunk)}
.gtitle{flex:1; font-size:11px; font-weight:660; letter-spacing:.09em; text-transform:uppercase;
  color:var(--muted); text-decoration:none; line-height:1.3}
a.gtitle:hover{color:var(--accent); text-decoration:none}
.gbtn{appearance:none; border:0; background:none; padding:2px; cursor:pointer; color:var(--faint);
  line-height:0; border-radius:5px}
.gbtn:hover{color:var(--ink); background:var(--rule-2)}
.chev{display:block; width:8px; height:8px; border-right:1.6px solid currentColor;
  border-bottom:1.6px solid currentColor; transform:rotate(45deg) translateY(-2px); transition:transform .18s}
.grp[data-open="false"] .chev{transform:rotate(-45deg) translateX(-2px)}
.grp[data-open="false"] .glist{display:none}
.glist{list-style:none; margin:2px 0 0; padding:0}
.glink{display:flex; gap:8px; align-items:baseline; padding:4.5px 8px; border-radius:7px;
  color:var(--ink-2); text-decoration:none; font-size:12.8px; line-height:1.35}
.glink:hover{background:var(--sunk); color:var(--ink); text-decoration:none}
.glink .num{flex:0 0 auto; min-width:15px; font-family:var(--mono); font-size:10.5px;
  color:var(--faint); padding-top:2px}
.glink[aria-current="true"]{background:var(--accent-soft); color:var(--accent-ink); font-weight:600}
.glink[aria-current="true"] .num{color:var(--accent)}
.grp.hide{display:none}
.empty{font-size:12px; color:var(--faint); padding:10px 8px; display:none}
nav#nav.isfiltered .empty{display:block}

/* ---------------------------------------------------------------- rail */
aside#rail{position:sticky; top:var(--bar); height:calc(100vh - var(--bar)); align-self:start;
  overflow-y:auto; padding:26px 10px 60px 6px; font-family:var(--sans);
  scrollbar-width:thin; scrollbar-color:var(--rule) transparent}
#rail .rlabel{font-size:10px; letter-spacing:.07em; text-transform:uppercase; color:var(--faint);
  margin:0 0 12px; font-weight:670; line-height:1.35; padding-right:4px}
#rail ul{list-style:none; margin:0; padding:0; border-left:1px solid var(--rule)}
#rail li a{display:block; padding:4px 0 4px 12px; margin-left:-1px; font-size:12.3px; line-height:1.4;
  color:var(--muted); text-decoration:none; border-left:2px solid transparent}
#rail li a:hover{color:var(--ink); text-decoration:none}
#rail li a.active{color:var(--accent-ink); border-left-color:var(--accent); font-weight:600}
#rail li a.h3{padding-left:24px; font-size:11.8px; color:var(--faint)}

/* ---------------------------------------------------------------- content */
main{min-width:0; margin:0 auto; padding:52px 56px 160px;
  width:100%; max-width:calc(var(--measure) + 112px)}
.masthead{padding:10px 0 38px; border-bottom:1px solid var(--rule); margin-bottom:0}
.masthead h1{margin:0 0 6px; border:0; padding:0; font-size:clamp(34px,4.4vw,50px);
  letter-spacing:-.028em; line-height:1.04}
.masthead h2{margin:0 0 18px; font-size:clamp(19px,2.2vw,25px); font-weight:500; color:var(--muted);
  letter-spacing:-.01em; line-height:1.25}
.masthead h3{font-size:13px; font-weight:640; letter-spacing:.12em; text-transform:uppercase;
  color:var(--accent); margin:0 0 26px}
.masthead table{font-size:13.5px; margin-top:8px}
.masthead td:first-child{color:var(--muted); width:30%}

h1,h2,h3,h4,h5,h6{font-family:var(--sans); color:var(--ink); scroll-margin-top:calc(var(--bar) + 20px)}
h1{font-size:clamp(27px,3vw,36px); line-height:1.12; letter-spacing:-.022em; font-weight:700;
  margin:2.6em 0 .55em; padding-bottom:.34em; border-bottom:1px solid var(--rule)}
h1:first-child, .masthead + h1{margin-top:1.2em}
.masthead + hr{display:none}
.masthead + hr + h2{margin-top:1.15em}
main > h1:not(:first-child)::before{content:""; display:block}
h2{font-size:clamp(19px,2vw,23px); line-height:1.24; letter-spacing:-.014em; font-weight:660;
  margin:2.2em 0 .5em}
h3{font-size:16.5px; line-height:1.3; letter-spacing:-.006em; font-weight:650; margin:1.9em 0 .4em}
h4{font-size:13px; letter-spacing:.08em; text-transform:uppercase; color:var(--muted);
  font-weight:660; margin:1.7em 0 .35em}
h5,h6{font-size:13px; font-weight:650; color:var(--muted); margin:1.4em 0 .3em}
.eyebrow{display:block; font-family:var(--sans); font-size:11.5px; font-weight:680;
  letter-spacing:.15em; text-transform:uppercase; color:var(--accent); margin:0 0 .5em;
  -webkit-font-smoothing:auto}
h1.part{border:0; padding:0; margin-top:3em; font-size:clamp(30px,3.6vw,44px); letter-spacing:-.026em}
h1.part::before{content:""; display:block; width:46px; height:3px; background:var(--accent);
  margin-bottom:26px; border-radius:2px}
h1.part + p{font-size:18.5px; color:var(--muted)}
.hlink{opacity:0; margin-left:.34em; font-size:.62em; color:var(--faint); text-decoration:none;
  vertical-align:middle; transition:opacity .12s}
h1:hover .hlink, h2:hover .hlink, h3:hover .hlink, h4:hover .hlink{opacity:1}
p{margin:.82em 0}
em{color:var(--ink-2)}
strong{font-weight:650; color:var(--ink)}
hr{border:0; border-top:1px solid var(--rule); margin:3em 0}
ul,ol{margin:.7em 0 1em; padding-left:1.45em}
li{margin:.3em 0}
li::marker{color:var(--faint)}
ul ul,ol ol,ul ol,ol ul{margin:.25em 0 .35em}
blockquote{margin:1.5em 0; padding:14px 18px; border-left:3px solid var(--accent);
  background:var(--accent-soft); border-radius:0 10px 10px 0; color:var(--ink-2);
  font-size:16.5px}
blockquote p{margin:.3em 0}
blockquote strong{color:var(--accent-ink)}

/* inline code + code blocks */
code{font-family:var(--mono); font-size:.845em; letter-spacing:-.01em}
:not(pre) > code{background:var(--sunk); border:1px solid var(--rule-2); color:var(--ink);
  padding:.06em .26em; border-radius:5px; white-space:nowrap}
.code{position:relative; margin:1.5em 0; border:1px solid var(--code-rule); border-radius:12px;
  background:var(--code-bg); overflow:hidden; box-shadow:var(--shadow)}
.code::before{content:attr(data-lang); position:absolute; top:0; left:0; padding:6px 12px;
  font-family:var(--sans); font-size:10px; letter-spacing:.1em; text-transform:uppercase;
  color:var(--faint); pointer-events:none}
.code pre{margin:0; padding:26px 18px 18px; overflow-x:auto; font-size:13.2px; line-height:1.62;
  color:var(--ink); tab-size:4; scrollbar-width:thin}
.code pre code{font-size:inherit; letter-spacing:0}
.code .copy{position:absolute; top:6px; right:8px; font-family:var(--sans); font-size:11px;
  color:var(--muted); background:var(--panel); border:1px solid var(--rule); border-radius:6px;
  padding:3px 8px; cursor:pointer; opacity:0; transition:opacity .15s}
.code:hover .copy, .code .copy:focus-visible{opacity:1}
.code .copy:hover{color:var(--accent); border-color:var(--accent)}
.code .copy.done{color:#1c7c54; border-color:#1c7c54}

/* tables */
.table-wrap{margin:1.6em 0; overflow-x:auto; border:1px solid var(--rule); border-radius:12px;
  background:var(--panel); box-shadow:var(--shadow)}
table{border-collapse:collapse; width:100%; font-family:var(--sans); font-size:13.4px;
  line-height:1.5}
thead th{position:sticky; top:0; background:var(--sunk); backdrop-filter:blur(4px)}
th,td{text-align:left; vertical-align:top; padding:10px 14px; border-bottom:1px solid var(--rule-2)}
th{font-size:11px; letter-spacing:.07em; text-transform:uppercase; color:var(--muted);
  font-weight:680; border-bottom:1px solid var(--rule); white-space:nowrap}
td:first-child{color:var(--ink); font-weight:560}
tbody tr:last-child td{border-bottom:0}
tbody tr:hover{background:color-mix(in srgb, var(--accent-soft) 55%, transparent)}
td code{white-space:nowrap}

/* figures */
figure.figure{margin:2em 0; border:1px solid var(--rule); border-radius:14px; background:var(--panel);
  overflow:hidden; box-shadow:var(--shadow)}
.figframe{padding:22px 22px 16px; overflow-x:auto; background:#ffffff}
figure.figure svg{display:block; width:100%; height:auto; max-width:100%}
figure.figure figcaption{font-family:var(--sans); font-size:12.6px; line-height:1.55; color:var(--muted);
  padding:12px 20px 15px; border-top:1px solid var(--rule-2); background:var(--sunk)}
figure.figure figcaption b{color:var(--accent-ink); letter-spacing:.02em}

/* pager */
.pager{display:grid; grid-template-columns:1fr 1fr; gap:14px; margin:3.2em 0 0;
  font-family:var(--sans); font-size:13px}
.pager a{display:block; padding:14px 16px; border:1px solid var(--rule); border-radius:12px;
  background:var(--panel); color:var(--ink); text-decoration:none; line-height:1.4;
  transition:border-color .15s, transform .15s}
.pager a:hover{border-color:var(--accent); transform:translateY(-1px); text-decoration:none}
.pager a span{display:block; font-size:10px; letter-spacing:.11em; text-transform:uppercase;
  color:var(--faint); margin-bottom:4px}
.pager .pgnext{text-align:right}
.pager .pgnext span{color:var(--accent)}
@media (max-width:640px){ .pager{grid-template-columns:1fr} .pager .pgnext{text-align:left} }

/* misc */
.totop{position:fixed; right:26px; bottom:26px; z-index:50; width:38px; height:38px;
  display:grid; place-items:center; border-radius:50%; border:1px solid var(--rule);
  background:var(--panel); color:var(--muted); cursor:pointer; box-shadow:var(--shadow);
  opacity:0; pointer-events:none; transition:opacity .2s, transform .2s}
.totop.show{opacity:1; pointer-events:auto}
.totop:hover{color:var(--accent); transform:translateY(-2px)}
.totop svg{width:16px; height:16px; stroke:currentColor; fill:none; stroke-width:2}
.endmark{font-family:var(--sans); text-align:center; color:var(--faint); font-size:12px;
  letter-spacing:.16em; text-transform:uppercase; margin:4em 0 0}
.skip{position:fixed; left:-999px; top:8px; z-index:100; background:var(--panel); color:var(--ink);
  padding:9px 14px; border-radius:8px; border:1px solid var(--rule); font-family:var(--sans); font-size:13px}
.skip:focus{left:8px}

/* ---------------------------------------------------------------- responsive */
@media (max-width:1280px){
  .shell{grid-template-columns:var(--side) minmax(0,1fr)}
  aside#rail{display:none}
  main{max-width:calc(var(--measure) + 96px); padding:44px 44px 140px}
}
@media (max-width:560px){
  #pdfbtn{display:none}
}
@media (max-width:820px){
  .top{padding:0 10px 0 12px; gap:6px}
  .top .brand .nm{font-size:14px}
  .top .brand{gap:9px}
  .top .brand .ed{display:none}
  #pdfbtn span.long{display:none}
  #themetoggle span{display:none}
  .top .brand .nm{white-space:nowrap}
}
@media (max-width:760px){ .table-wrap table{min-width:560px} }
@media (max-width:940px){
  .shell{grid-template-columns:minmax(0,1fr)}
  nav#nav{position:fixed; top:var(--bar); left:0; bottom:0; width:min(86vw,340px); height:auto;
    z-index:70; background:var(--panel); box-shadow:var(--shadow); transform:translateX(-102%);
    transition:transform .22s ease; border-right:1px solid var(--rule); padding-top:14px}
  body.navopen nav#nav{transform:none}
  .backdrop{position:fixed; inset:var(--bar) 0 0; background:rgba(10,13,18,.42); z-index:65;
    opacity:0; pointer-events:none; transition:opacity .2s}
  body.navopen .backdrop{opacity:1; pointer-events:auto}
  #navtoggle{display:inline-flex}
  main{padding:30px 20px 120px; max-width:none}
  body{font-size:17px}
  h1{margin-top:2.2em}
  .code pre{font-size:12.4px; padding:16px 14px}
}
@media (min-width:941px){ #navtoggle{display:none} }
@media (prefers-reduced-motion:reduce){ html{scroll-behavior:auto} *{transition:none!important} }

/* ---------------------------------------------------------------- print */
@media print{
  .top, nav#nav, aside#rail, .totop, #progress, .code .copy, .backdrop{display:none!important}
  .shell{display:block; padding:0} main{max-width:none; padding:0}
  body{font-size:10.5pt; background:#fff; color:#000}
  a{color:#000; text-decoration:none}
  pre,table,figure.figure,blockquote{break-inside:avoid}
  h1,h2,h3{break-after:avoid}
  .code{border-color:#ccc; box-shadow:none}
  .table-wrap{box-shadow:none}
}
"""

JS = """
(function(){
  var root = document.documentElement;
  var KEY = 'bs-theme';
  /* storage can be unavailable (sandboxed preview, private mode): degrade quietly */
  var store = {
    get: function(k){ try { return window.localStorage.getItem(k); } catch(e){ return null; } },
    set: function(k,v){ try { window.localStorage.setItem(k,v); } catch(e){} }
  };
  var memory = null;
  function getTheme(){ return memory || store.get(KEY) || 'auto'; }
  function setTheme(t){ memory = t; store.set(KEY, t); }
  function applyTheme(t){
    if(t === 'auto'){ root.removeAttribute('data-theme'); }
    else { root.setAttribute('data-theme', t); }
  }
  applyTheme(getTheme());
  var themeBtn = document.getElementById('themetoggle');
  function label(){ themeBtn.title = 'Theme: ' + getTheme() + ' (click to change)'; }
  label();
  themeBtn.addEventListener('click', function(){
    var order = ['auto','light','dark'];
    var next = order[(order.indexOf(getTheme()) + 1) % order.length];
    setTheme(next); applyTheme(next); label();
  });

  /* mobile nav */
  var body = document.body;
  document.getElementById('navtoggle').addEventListener('click', function(){
    body.classList.toggle('navopen');
  });
  document.querySelector('.backdrop').addEventListener('click', function(){
    body.classList.remove('navopen');
  });

  /* collapsible groups */
  document.querySelectorAll('.grp').forEach(function(g){
    g.dataset.open = 'true';
    g.querySelector('.gbtn').addEventListener('click', function(e){
      var open = g.dataset.open === 'true';
      g.dataset.open = open ? 'false' : 'true';
      e.currentTarget.setAttribute('aria-expanded', String(!open));
    });
  });

  /* code copy buttons */
  document.querySelectorAll('.code').forEach(function(box){
    var btn = document.createElement('button');
    btn.className = 'copy'; btn.type = 'button'; btn.textContent = 'Copy';
    btn.addEventListener('click', function(){
      var txt = box.querySelector('code').innerText;
      var done = function(){ btn.textContent = 'Copied'; btn.classList.add('done');
        setTimeout(function(){ btn.textContent='Copy'; btn.classList.remove('done'); }, 1400); };
      if(navigator.clipboard && navigator.clipboard.writeText){
        navigator.clipboard.writeText(txt).then(done, function(){});
      } else {
        var ta = document.createElement('textarea'); ta.value = txt;
        ta.style.position='fixed'; ta.style.opacity='0'; document.body.appendChild(ta);
        ta.select(); try{ document.execCommand('copy'); done(); }catch(e){}
        document.body.removeChild(ta);
      }
    });
    box.appendChild(btn);
  });

  /* heading permalinks */
  document.querySelectorAll('main h1[id], main h2[id], main h3[id]').forEach(function(h){
    var a = document.createElement('a');
    a.className = 'hlink'; a.href = '#' + h.id; a.textContent = '#';
    a.setAttribute('aria-label', 'Link to this section');
    h.appendChild(a);
  });

  /* sections: h1 -> its h2/h3 list, for the rail and the active marker */
  var heads = Array.prototype.slice.call(document.querySelectorAll('main h1[id]'));
  var map = {};
  document.querySelectorAll('main h2[id], main h3[id]').forEach(function(h){
    var sec = null;
    for(var i=0;i<heads.length;i++){ if(heads[i].compareDocumentPosition(h) & Node.DOCUMENT_POSITION_FOLLOWING) sec = heads[i]; }
    if(!sec) return;
    (map[sec.id] = map[sec.id] || []).push({id:h.id, text:h.textContent.replace('#','').trim(), lvl:h.tagName === 'H3' ? 3 : 2});
  });

  var rail = document.getElementById('raillist');
  var railLabel = document.getElementById('railtitle');
  var railFor = null;
  function renderRail(id){
    if(id === railFor) return;
    railFor = id;
    rail.innerHTML = '';
    var items = map[id] || [];
    var head = document.getElementById(id);
    var label = 'In this section';
    if(head){
      var eb = head.querySelector('.eyebrow');
      var txt = '';
      head.childNodes.forEach(function(n){ if(n.nodeType === 3) txt += n.textContent; });
      txt = txt.replace('#','').trim();
      var combined = (eb ? eb.textContent.trim() + ' \u00b7 ' : '') + txt;
      label = combined.length > 44 && eb ? eb.textContent.trim() : combined;
      if(label.length > 52){ label = label.slice(0, 51).trim() + '\u2026'; }
    }
    railLabel.textContent = label;
    items.forEach(function(it){
      var li = document.createElement('li');
      var a = document.createElement('a');
      a.href = '#' + it.id; a.textContent = it.text;
      if(it.lvl === 3) a.className = 'h3';
      li.appendChild(a); rail.appendChild(li);
    });
  }

  var navPinned = false;
  document.querySelector('.navscroll').addEventListener('wheel', function(){ navPinned = true; }, {passive:true, once:true});
  var navLinks = Array.prototype.slice.call(document.querySelectorAll('.glink'));
  var byId = {};
  navLinks.forEach(function(a){ byId[a.getAttribute('href').slice(1)] = a; });
  var current = null, currentRail = null;

  function onScroll(){
    var y = window.scrollY || window.pageYOffset;
    var h = document.documentElement.scrollHeight - window.innerHeight;
    document.getElementById('progress').style.width = (h > 0 ? Math.min(1, y/h) : 0) * 100 + '%';
    document.querySelector('.totop').classList.toggle('show', y > 900);

    var active = heads[0], ai = 0;
    for(var i=0;i<heads.length;i++){
      if(heads[i].getBoundingClientRect().top <= 120) { active = heads[i]; ai = i; }
    }
    if(!active) return;
    if(current !== active.id){
      if(current && byId[current]) byId[current].removeAttribute('aria-current');
      current = active.id;
      if(byId[current]){
        byId[current].setAttribute('aria-current','true');
        var g = byId[current].closest('.grp');
        if(g && g.dataset.open === 'false'){ g.dataset.open = 'true'; }
        if(!navPinned){
          var box = document.querySelector('.navscroll');
          var r = byId[current].getBoundingClientRect(), br = box.getBoundingClientRect();
          if(r.top < br.top + 8 || r.bottom > br.bottom - 8){
            box.scrollTop += (r.top - br.top) - br.height * 0.38;
          }
        }
      }
      renderRail(active.id);
      currentRail = null;
    }
    /* highlight the section link in the rail */
    var subs = map[active.id] || [];
    var subActive = null;
    for(var j=0;j<subs.length;j++){
      var el = document.getElementById(subs[j].id);
      if(el && el.getBoundingClientRect().top <= 140) subActive = subs[j].id;
    }
    if(subActive !== currentRail){
      currentRail = subActive;
      rail.querySelectorAll('a').forEach(function(a){
        a.classList.toggle('active', a.getAttribute('href') === '#' + subActive);
      });
    }
  }
  var ticking = false;
  window.addEventListener('scroll', function(){
    if(!ticking){ ticking = true; requestAnimationFrame(function(){ onScroll(); ticking = false; }); }
  }, {passive:true});
  window.addEventListener('resize', onScroll);
  onScroll();

  /* filter */
  var filter = document.getElementById('filter');
  var nav = document.getElementById('nav');
  var empty = document.createElement('div');
  empty.className = 'empty'; empty.textContent = 'No chapter matches that filter.';
  nav.querySelector('.navscroll').appendChild(empty);
  filter.addEventListener('input', function(){
    var q = filter.value.trim().toLowerCase();
    nav.classList.toggle('isfiltered', q.length > 0);
    var any = false;
    document.querySelectorAll('.grp').forEach(function(g){
      var shown = 0;
      g.querySelectorAll('.glink').forEach(function(a){
        var hay = (a.dataset.text || '') + ' ' + a.textContent.toLowerCase();
        var hit = !q || hay.indexOf(q) > -1;
        a.parentElement.style.display = hit ? '' : 'none';
        if(hit) shown++;
      });
      var gh = g.querySelector('.gtitle');
      var gtext = (gh ? gh.textContent : '').toLowerCase();
      var ghit = q && gtext.indexOf(q) > -1;
      if(ghit && shown === 0){ g.querySelectorAll('.glink').forEach(function(a){ a.parentElement.style.display=''; shown++; }); }
      g.classList.toggle('hide', q.length > 0 && shown === 0);
      if(shown > 0 && q){ g.dataset.open = 'true'; any = true; }
    });
    empty.style.display = any || !q ? 'none' : 'block';
  });
  filter.addEventListener('keydown', function(e){
    if(e.key === 'Escape'){ filter.value=''; filter.dispatchEvent(new Event('input')); filter.blur(); }
    if(e.key === 'Enter'){
      var first = document.querySelector('.grp:not(.hide) .glink');
      if(first){ first.click(); body.classList.remove('navopen'); }
    }
  });
  document.addEventListener('keydown', function(e){
    var tag = (e.target.tagName || '').toLowerCase();
    if(tag === 'input' || tag === 'textarea') return;
    if(e.key === '/' || ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k')){
      e.preventDefault(); filter.focus(); filter.select();
      if(window.innerWidth <= 940) body.classList.add('navopen');
    }
  });

  /* back to top */
  document.querySelector('.totop').addEventListener('click', function(){
    window.scrollTo({top:0, behavior:'smooth'});
  });

  /* close the mobile drawer when a link is followed */
  document.querySelectorAll('.glink, .gtitle').forEach(function(a){
    a.addEventListener('click', function(){ body.classList.remove('navopen'); });
  });
})();
"""

CHEVRON = ('<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 18l-6-6 6-6" '
           'stroke-linecap="round" stroke-linejoin="round"/></svg>')
SUN = ('<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="4"/>'
       '<path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2'
       'M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" stroke-linecap="round"/></svg>')
UP = ('<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 19V5M5 12l7-7 7 7" '
      'stroke-linecap="round" stroke-linejoin="round"/></svg>')


def doc_version(text):
    """The only place the document version is written is the front-matter row."""
    m = re.search(r"\|\s*\*\*Document version\*\*\s*\|\s*([0-9]+\.[0-9]+)", text)
    return m.group(1) if m else "0.0"


def build_html(text):
    ver = doc_version(text)
    nch = len(re.findall(r"(?m)^# Chapter \d+\.", text))
    md = markdown.Markdown(
        extensions=["tables", "fenced_code", "sane_lists", "attr_list", "toc"],
        extension_configs={"toc": {"permalink": False, "slugify": lambda v, s: slug(v)}},
    )
    body = md.convert(FIG_RE.sub(figure_html, text))
    body = wrap_tables(body)
    body = code_labels(body)
    body = eyebrows(body)
    body = pagers(body)
    body = hero(body)
    groups = nav_tree(md.toc_tokens)
    nav = render_nav(groups)
    with open(os.path.join(REPO_ROOT, "brand", "mark-a.svg"), encoding="utf-8") as fh:
        mark = fh.read().strip()
    mark = re.sub(r'\swidth="96"\sheight="96"', ' ', mark)
    # the mark follows the reader's ink colour, so it survives the dark theme;
    # the accent square is part of the identity and keeps its own colour
    mark = mark.replace('fill="#16181d"', 'fill="currentColor"')

    doc = f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="light dark">
<title>BetterScript — The Language, End to End</title>
<style>{CSS.replace("__VARS__", DARKVARS)}</style>
</head>
<body>
<a class="skip" href="#content">Skip to content</a>
<div id="progress"></div>

<header class="top">
  <button id="navtoggle" class="tbtn" aria-label="Open contents">{CHEVRON}</button>
  <a class="brand" href="#betterscript">{mark}
    <span class="nm">BetterScript</span>
    <span class="ed">The Language, End to&nbsp;End<br>v{ver} · {nch} chapters</span>
  </a>
  <span class="spacer"></span>
  <a class="tbtn" id="pdfbtn" href="BetterScript-The-Language-End-to-End.pdf" title="Print edition (PDF)"><span class="long">Print edition</span>&nbsp;(PDF)</a>
  <button id="themetoggle" class="tbtn" aria-label="Change theme">{SUN}<span>Theme</span></button>
</header>

<div class="backdrop"></div>
<div class="shell">
{nav}
<main id="content">
{body}
<p class="endmark">End of book</p>
</main>
<aside id="rail" aria-label="On this page">
  <p class="rlabel" id="railtitle">In this section</p>
  <ul id="raillist"></ul>
</aside>
</div>
<button class="totop" aria-label="Back to top">{UP}</button>
<script>{JS}</script>
</body>
</html>
"""
    with open(OUT_HTML, "w", encoding="utf-8") as fh:
        fh.write(doc)
    return doc


if __name__ == "__main__":
    import sys

    text = build_markdown()
    words = len(re.findall(r"\S+", text))
    print(f"chapters: {len(re.findall(r'(?m)^# Chapter [0-9]+[.]', text))}")
    print(f"words: {words:,}")
    print(f"BOOK.md: {os.path.getsize(OUT_MD)/1024:.0f} KB")
    if "--html" in sys.argv[1:]:
        build_html(text)
        print(f"book.html: {os.path.getsize(OUT_HTML)/1024:.0f} KB")
        print("figures:", len(_figures))
