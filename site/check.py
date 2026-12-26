#!/usr/bin/env python3
"""Checks a built website: python3 site/check.py dist/site

Links and fragments, both pages for every broker, hreflang and canonical, sitemap, well-formed
HTML, alt texts, headings, and that no page loads anything from another host. No network access."""
import html.parser
import json
import pathlib
import re
import sys
import xml.etree.ElementTree as ET
from urllib.parse import unquote, urljoin, urlsplit

ROOT = pathlib.Path(__file__).resolve().parent.parent
VOID = {"area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr"}
BLOCK = {"address", "article", "dl", "div", "figure", "footer", "h1", "h2", "h3", "h4", "header", "main", "nav", "ol", "p",
         "section", "table", "ul", "details"}
PARENTS = {"li": {"ul", "ol"}, "dt": {"dl", "div"}, "dd": {"dl", "div"}, "tr": {"thead", "tbody"}, "td": {"tr"},
           "th": {"tr"}, "figcaption": {"figure"}, "summary": {"details"}}
# Elements whose attribute makes the browser load something (links with rel are handled apart).
LOADS = {"img": ("src", "srcset"), "script": ("src",), "iframe": ("src",), "source": ("src", "srcset"), "video": ("src", "poster"),
         "audio": ("src",), "object": ("data",), "embed": ("src",), "form": ("action",)}


class Page(html.parser.HTMLParser):
    def __init__(self, text):
        super().__init__(convert_charrefs=True)
        self.errors, self.stack, self.ids, self.links, self.loads = [], [], [], [], []
        self.headings, self.lang, self.title, self.meta, self.canonical, self.alternates = [], None, "", {}, None, {}
        self.ld, self.refs, self.csp = [], [], None
        if not text.startswith("<!DOCTYPE html>") and "<!DOCTYPE html>" not in text[:20]:
            self.errors.append("no doctype")
        self.feed(text)
        self.close()
        if self.stack:
            self.errors.append(f"unclosed: {self.stack}")

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if len(a) != len(attrs):
            self.errors.append(f"duplicate attribute in <{tag}>")
        if tag in BLOCK and "p" in self.stack:
            self.errors.append(f"<{tag}> inside <p>")
        if tag in ("a", "button") and {"a", "button"} & set(self.stack):
            self.errors.append(f"<{tag}> inside a link or button")
        if tag in PARENTS and (not self.stack or self.stack[-1] not in PARENTS[tag]):
            self.errors.append(f"<{tag}> inside <{self.stack[-1] if self.stack else '-'}>")
        if self.stack and self.stack[-1] in ("ul", "ol") and tag != "li":
            self.errors.append(f"<{tag}> directly in a list")
        if "style" in a or any(k.startswith("on") for k in a):
            self.errors.append(f"inline style or handler on <{tag}>")
        if "id" in a:
            self.ids.append(a["id"])
        for k in ("for", "aria-labelledby", "aria-describedby"):
            self.refs += a.get(k, "").split()
        if tag == "html":
            self.lang = a.get("lang")
        elif tag == "a":
            if not a.get("href"):
                self.errors.append("link without target")
            self.links.append(a.get("href") or "")
        elif tag == "img" and "alt" not in a:
            self.errors.append(f"img without alt: {a.get('src')}")
        elif tag == "meta":
            self.meta[a.get("name") or a.get("property") or a.get("http-equiv") or "charset"] = a.get("content", "")
        elif tag == "link":
            if a.get("rel") == "canonical":
                self.canonical = a["href"]
            elif a.get("rel") == "alternate":
                self.alternates[a["hreflang"]] = a["href"]
            else:
                self.loads.append(a["href"])
        if re.fullmatch(r"h[1-6]", tag):
            self.headings.append(int(tag[1]))
        for k in LOADS.get(tag, ()):
            if a.get(k):
                self.loads.append(a[k])
        if tag not in VOID:
            self.stack.append(tag)

    def handle_endtag(self, tag):
        if tag in VOID or not self.stack or self.stack[-1] != tag:
            self.errors.append(f"unexpected </{tag}>, open: {self.stack[-3:]}")
            if tag in self.stack:
                while self.stack.pop() != tag:
                    pass
        else:
            self.stack.pop()

    def handle_data(self, data):
        if self.stack and self.stack[-1] == "title":
            self.title += data
        elif self.stack and self.stack[-1] == "script" and data.strip():
            self.ld.append(data)


def check(out):
    out = pathlib.Path(out)
    errors = []
    err = lambda where, msg: errors.append(f"{where}: {msg}")
    pages = {p.relative_to(out).as_posix(): Page(p.read_text(encoding="utf-8")) for p in sorted(out.rglob("*.html"))}
    if "index.html" not in pages:
        return [f"{out}: no index.html"], 0
    base_url = pages["index.html"].canonical
    base = urlsplit(base_url)

    def target(url, page_url):
        """File below out for an internal URL, None for other hosts."""
        u = urlsplit(urljoin(page_url, url))
        if (u.scheme, u.netloc) != (base.scheme, base.netloc) or not u.path.startswith(base.path):
            return None, u.fragment
        rel = unquote(u.path[len(base.path):])
        return rel + "index.html" if rel == "" or rel.endswith("/") else rel, u.fragment

    titles = {}
    for name, p in pages.items():
        page_url = base_url + re.sub(r"index\.html$", "", name)
        for e in p.errors:
            err(name, e)
        for i in {i for i in p.ids if p.ids.count(i) > 1}:
            err(name, f"duplicate id {i}")
        for r in p.refs:
            if r not in p.ids:
                err(name, f"reference to missing id {r}")
        if not p.lang:
            err(name, "no lang")
        if p.headings.count(1) != 1 or p.headings[0] != 1:
            err(name, "needs exactly one h1, first")
        if any(b > a + 1 for a, b in zip(p.headings, p.headings[1:])):
            err(name, "skipped heading level")
        if "default-src 'none'" not in p.meta.get("Content-Security-Policy", ""):
            err(name, "no Content-Security-Policy")
        for x in p.ld:
            try:
                json.loads(x)
            except ValueError as e:
                err(name, f"structured data: {e}")
        for url in p.links + p.loads:
            if url in p.loads and target(url, page_url)[0] is None:
                err(name, f"loads from another host: {url}")
            if urlsplit(url).scheme in ("mailto",):
                continue
            if urlsplit(url).scheme == "http":
                err(name, f"insecure link {url}")
            rel, frag = target(url, page_url)
            if rel is None:
                if not urlsplit(url).scheme:
                    err(name, f"link leaves the base path: {url}")
                continue
            if not (out / rel).is_file():
                err(name, f"broken link {url}")
            elif frag and frag not in pages[rel].ids:
                err(name, f"missing anchor {url}")
        if name == "404.html":
            continue
        if not p.title or not p.meta.get("description"):
            err(name, "title or description missing")
        if p.canonical != page_url:
            err(name, f"canonical is {p.canonical}")
        if p.title in titles and name.split("/")[0] == titles[p.title].split("/")[0]:
            err(name, f"same title as {titles[p.title]}")
        titles[p.title] = name
        if set(p.alternates) != {"de", "en", "x-default"}:
            err(name, "hreflang incomplete")
        elif name != "index.html" and p.alternates[p.lang] != page_url:
            err(name, "hreflang does not name the page itself")
        for l, href in p.alternates.items():
            rel, _ = target(href, page_url)
            if rel not in pages:
                err(name, f"hreflang {l} → missing page {href}")
            elif pages[rel].alternates != p.alternates:
                err(name, f"hreflang {l} is not mutual")
        if not (out / (target(p.meta.get("og:image", ""), page_url)[0] or "-")).is_file():
            err(name, "og:image missing")

    for path in sorted((ROOT / "catalog/brokers").glob("*/*.y*ml")):
        for folder in ("de/datenhaendler", "en/data-brokers"):
            if f"{folder}/{path.stem}/index.html" not in pages:
                err(path.stem, f"no page in {folder}")

    ns = "{http://www.sitemaps.org/schemas/sitemap/0.9}"
    listed = {e.text for e in ET.parse(out / "sitemap.xml").iter(ns + "loc")}
    wanted = {p.canonical for n, p in pages.items() if n != "404.html"}
    for u in listed ^ wanted:
        err("sitemap.xml", f"{'unknown' if u in listed else 'missing'}: {u}")
    if f"Sitemap: {base_url}sitemap.xml" not in (out / "robots.txt").read_text():
        err("robots.txt", "no sitemap line")
    for css in out.glob("static/*.css"):
        if re.search(r"@import|url\(", css.read_text(encoding="utf-8")):
            err(css.name, "stylesheet loads a file")
    for svg in out.glob("static/*.svg"):
        if re.search(r"<script|(?:href|src)=\"(?!#)|url\((?!#)", svg.read_text(encoding="utf-8")):
            err(svg.name, "picture loads a file or runs a script")
    return errors, len(pages)


if __name__ == "__main__":
    problems, count = check(sys.argv[1] if len(sys.argv) > 1 else ROOT / "dist/site")
    for p in problems:
        print(p, file=sys.stderr)
    print(f"✗ {len(problems)} problems" if problems else f"✓ {count} pages checked")
    sys.exit(1 if problems else 0)
