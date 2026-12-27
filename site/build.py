#!/usr/bin/env python3
"""Builds the 404ME website (German and English) from catalog/, templates/ and docs/COMPARISON.md.

  python3 site/build.py                 preview build in dist/site (placeholders allowed, noindex)
  python3 site/build.py --production    build for deployment; fails while the legal notice is empty
  python3 site/build.py --out DIR --base-url https://example.org/

Settings: site/config.json; every value can be overridden by an environment variable
(SITE_BASE_URL, SITE_IMPRINT_NAME, SITE_IMPRINT_ADDRESS, SITE_IMPRINT_EMAIL,
SITE_IMPRINT_PHONE, SITE_IMPRINT_EDITOR, SITE_VERIFY_GOOGLE, SITE_VERIFY_BING). See site/README.md.
"""
import argparse
import datetime as dt
import json
import os
import pathlib
import re
import shutil
import sys
from urllib.parse import urlsplit
from xml.sax.saxutils import escape as xml_escape

import jinja2
import yaml
from markupsafe import Markup, escape

SITE = pathlib.Path(__file__).resolve().parent
ROOT = SITE.parent
LANGS = ("de", "en")
GITHUB_PRIVACY = "https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement"
REGIONS = {
    "BW": "Baden-Württemberg", "BY": "Bayern", "BE": "Berlin", "BB": "Brandenburg", "HB": "Bremen",
    "HH": "Hamburg", "HE": "Hessen", "MV": "Mecklenburg-Vorpommern", "NI": "Niedersachsen",
    "NW": "Nordrhein-Westfalen", "RP": "Rheinland-Pfalz", "SL": "Saarland", "SN": "Sachsen",
    "ST": "Sachsen-Anhalt", "SH": "Schleswig-Holstein", "TH": "Thüringen",
}
# Same mapping as letter_language_for() in crates/core/src/i18n.rs (compared in test_site.py).
LETTER_LANG = {
    "DE": "de", "AT": "de", "CH": "de", "LI": "de", "FR": "fr", "BE": "fr", "LU": "fr", "MC": "fr",
    "ES": "es", "IT": "it", "SM": "it", "VA": "it", "BG": "bg", "TR": "tr", "RU": "ru", "BY": "ru",
}
# Placeholders in the letters: name, address, birthdate, email, phone, deadline, reference.
PLACEHOLDERS = {
    "de": ["Vor- und Nachname", "Straße, PLZ, Ort", "Geburtsdatum", "E-Mail-Adresse", "Telefonnummer",
           "Datum in einem Monat", "eigenes Zeichen"],
    "en": ["first and last name", "street, postcode, town", "date of birth", "email address", "phone number",
           "date in one month", "your own reference"],
    "fr": ["prénom et nom", "rue, code postal, ville", "date de naissance", "adresse e-mail",
           "numéro de téléphone", "date dans un mois", "votre référence"],
    "es": ["nombre y apellidos", "calle, código postal, ciudad", "fecha de nacimiento",
           "correo electrónico", "número de teléfono", "fecha dentro de un mes", "su referencia"],
    "it": ["nome e cognome", "via, CAP, città", "data di nascita", "indirizzo e-mail",
           "numero di telefono", "data tra un mese", "proprio riferimento"],
    "bg": ["име и фамилия", "улица, пощенски код, град", "дата на раждане", "имейл адрес",
           "телефонен номер", "дата след един месец", "собствен номер"],
    "ru": ["имя и фамилия", "улица, индекс, город", "дата рождения", "адрес эл. почты",
           "номер телефона", "дата через месяц", "ваш номер"],
    "tr": ["ad ve soyad", "sokak, posta kodu, şehir", "doğum tarihi", "e-posta adresi",
           "telefon numarası", "bir ay sonraki tarih", "kendi referansınız"],
}
LEGAL_FORMS = re.compile(
    r"(,?\s+(GmbH( & Co\. KG)?|AG|SE|KG|e\.\s?V\.|Inc\.?|LLC|Ltd\.?|Limited|plc|PLC|S\.?A\.?S?\.?|SA/NV|NV|"
    r"B\.V\.|BV|S\.r\.l\.|S\.p\.A\.|S\.L\.U?\.?|AB|A/S|AS|Oy|ApS|Sp\. z o\.o\.|S\.A\.))+$")


class BuildError(Exception):
    pass


# ---------------------------------------------------------------- input

def load_yaml(path):
    return yaml.safe_load(path.read_text(encoding="utf-8"))


def load_config(base_url=None):
    cfg = json.loads((SITE / "config.json").read_text(encoding="utf-8"))
    cfg["base_url"] = base_url or os.environ.get("SITE_BASE_URL") or cfg["base_url"]
    if not re.fullmatch(r"https?://[^/\s?#]+(/[^\s?#]*)?", cfg["base_url"]):
        raise BuildError(f"base_url must be an absolute http(s) URL: {cfg['base_url']!r}")
    cfg["base_url"] = cfg["base_url"].rstrip("/") + "/"
    for key in cfg["imprint"]:
        cfg["imprint"][key] = (os.environ.get(f"SITE_IMPRINT_{key.upper()}") or cfg["imprint"][key]).strip()
    for key in cfg["verification"]:
        cfg["verification"][key] = (os.environ.get(f"SITE_VERIFY_{key.upper()}") or cfg["verification"][key]).strip()
    return cfg


def imprint_problems(imprint):
    problems = []
    if not imprint["name"]:
        problems.append("imprint.name (SITE_IMPRINT_NAME): full name of the provider")
    if len(imprint["address"].split(",")) < 2 or not re.search(r"\d", imprint["address"]):
        problems.append("imprint.address (SITE_IMPRINT_ADDRESS): postal address, parts separated by commas")
    if not re.fullmatch(r"[^@\s]+@[^@\s]+\.[^@\s]+", imprint["email"]):
        problems.append("imprint.email (SITE_IMPRINT_EMAIL): contact email address")
    return problems


def load_brokers(countries, categories):
    brokers = []
    for path in sorted((ROOT / "catalog/brokers").glob("*/*.y*ml")):
        b = load_yaml(path)
        if b["id"] != path.stem:
            raise BuildError(f"{path}: file name must equal id")
        if b["jurisdiction"] not in countries:
            raise BuildError(f"{path}: country {b['jurisdiction']} is missing in site/texts/countries.yaml")
        for c in b["categories"]:
            if c not in categories:
                raise BuildError(f"{path}: category {c} has no text in site/texts/*.yaml")
        contacts = b["contacts"]
        email = contacts.get("privacy_email") or contacts.get("dpo_email")
        # Same order as Engine::channel_for in crates/core/src/engine.rs.
        b["email"] = email
        b["channel"] = "email" if email else "form" if contacts.get("web_form") else "letter"
        b["credit"] = "credit-agency" in b["categories"]
        b["publishes"] = bool({"people-search", "directory"} & set(b["categories"]))
        b["fields"] = (b.get("identity") or {}).get("matching_fields") or ["name", "address"]
        b["short"] = short_name(b["name"])
        brokers.append(b)
    if not brokers:
        raise BuildError("no brokers found in catalog/brokers")
    # Same short name: use the full name; same full name: add the country code.
    for other in (lambda b: b["name"], lambda b: f"{b['name']} ({b['jurisdiction']})"):
        names = [b["short"].casefold() for b in brokers]
        for b, name in zip(brokers, names):
            if names.count(name) > 1:
                b["short"] = other(b)
    return sorted(brokers, key=lambda b: fold(b["short"]))


def short_name(name):
    """`SCHUFA Holding AG` → `SCHUFA Holding`, `pdm solutions GmbH (Das Örtliche)` → `Das Örtliche`."""
    m = re.fullmatch(r"(.+?)\s*\(([^)]+)\)", name)
    if m:
        main, brand = m.groups()
        if brand[0].isupper() and ":" not in brand and LEGAL_FORMS.search(main):
            return brand
        name = main
    name = re.sub(r"(?<= GmbH), [a-z].*", "", name)  # "GfK GmbH, an NIQ company"
    legal = LEGAL_FORMS.sub("", name)
    if legal != name:  # only in front of a legal form: "SCHUFA Holding AG", "Acxiom Deutschland GmbH"
        legal = re.sub(r"(?<=\w) (Holding|Deutschland|Germany)$", "", legal)
    return legal or name


def fold(s):
    s = s.casefold()
    for a, b in (("ä", "a"), ("ö", "o"), ("ü", "u"), ("ß", "ss")):
        s = s.replace(a, b)
    return s


def same_keys(a, b, path=""):
    if type(a) is not type(b):
        raise BuildError(f"site/texts: {path or 'root'} has a different shape in de.yaml and en.yaml")
    if isinstance(a, dict):
        if set(a) != set(b):
            raise BuildError(f"site/texts: keys differ in {path or 'root'}: {sorted(set(a) ^ set(b))}")
        for k in a:
            same_keys(a[k], b[k], f"{path}.{k}".lstrip("."))
    elif isinstance(a, list) and len(a) != len(b):
        raise BuildError(f"site/texts: {path} has a different length in de.yaml and en.yaml")


# ---------------------------------------------------------------- letters

def letter(env, broker, lang):
    """The letter 404ME writes to this broker, with placeholders instead of a profile."""
    name, address, birth, email, phone, deadline, ref = (f"[{p}]" for p in PLACEHOLDERS[lang])
    fields = broker["fields"]
    text = env.get_template(f"{lang}/bundle.j2").render(
        broker={"name": broker["name"], "postal": broker["contacts"].get("postal") or "",
                "credit_agency": broker["credit"], "publishes": broker["publishes"],
                "matching_fields": fields},
        profile={"full_name": name, "primary_address": address, "previous_addresses": [],
                 "birthdate": birth, "emails": [email] if "email" in fields or broker["channel"] != "email" else [],
                 "phones": [phone] if "phone" in fields else []},
        sender={"name": name, "email": email}, agent=None, mandate=False,
        request={"ref": ref, "deadline": deadline}, with_access=False, objection_reasons=None)
    head, body = text.split("\n", 1)
    subject = head.split(":", 1)[1].strip()
    body = re.sub(r"\n{3,}", "\n\n", body).strip()
    return {"lang": lang, "subject": subject, "body": body}


# ---------------------------------------------------------------- docs/COMPARISON.md

NUMBER = re.compile(r"(?<![\w.,])(?:\d+\.\d+\.\d+[\w.-]*\w|\d+(?:,\d{3})*(?:\.\d+)?(?!\w))")
LINK_TARGET = re.compile(r"(?<=\]\()[^)\s]+(?=\))")


def inline(text, repo):
    """Inline Markdown as used in COMPARISON.md: links, bold, italic, code."""
    out = str(escape(text))
    out = re.sub(r"`([^`]+)`", r"<code>\1</code>", out)

    def link(m):
        href = m.group(2)
        if not href.startswith("https://"):
            path, _, frag = href.partition("#")
            full = os.path.normpath("docs/" + path)
            href = f"{repo}/blob/main/{full}" + (f"#{frag}" if frag else "")
        return f'<a href="{href}">{m.group(1)}</a>'
    out = re.sub(r"\[([^\]]+)\]\(([^)\s]+)\)", link, out)
    out = re.sub(r"\*\*(.+?)\*\*", r"<strong>\1</strong>", out)
    return re.sub(r"\*(.+?)\*", r"<em>\1</em>", out)


def translate(text, table, missing):
    """German text for a piece of COMPARISON.md. In the key, link targets become 1, 2, … and
    numbers {0}, {1}, …, so a changed price or link needs no new translation. Changed wording
    does; the build then fails and prints the missing keys."""
    links = LINK_TARGET.findall(text)
    count = iter(range(1, len(links) + 1))
    text = LINK_TARGET.sub(lambda m: f"L{next(count)}", text)
    nums = NUMBER.findall(text)
    count = iter(range(len(nums)))
    key = NUMBER.sub(lambda m: "{%d}" % next(count), text)
    if key and key not in table["unchanged"] and key not in table["texts"]:
        missing[key] = ""
        return ""
    # {0}: German number format; {0r}: as written (versions)
    de = [n.replace(",", " ").replace(".", ",").replace(" ", ".") for n in nums]
    out = re.sub(r"\{(\d+)(r?)\}", lambda m: (nums if m[2] else de)[int(m[1])], table["texts"].get(key, key))
    out = re.sub(r"(?<=\d) (?=[€$%])", "\u00a0", out)
    return re.sub(r"\]\(L(\d+)\)", lambda m: f"]({links[int(m[1]) - 1]})", out)


def comparison(lang, counts, repo):
    """docs/COMPARISON.md as a list of blocks; 404ME's own counts come from the catalog."""
    md = (ROOT / "docs/COMPARISON.md").read_text(encoding="utf-8")
    for pattern, value in ((r"\d+(?= brokers incl\.)", counts["brokers"]),
                           (r"\d+(?= verified brokers)", counts["brokers"]),
                           (r"(?<=404ME has )\d+", counts["brokers"]),
                           (r"\d+(?= data protection authorities)", counts["authorities"])):
        md, n = re.subn(pattern, str(value), md)
        if n != 1:
            raise BuildError(f"docs/COMPARISON.md: expected one match for {pattern!r}, found {n}; adapt site/build.py")
    table = load_yaml(SITE / "texts/comparison.de.yaml") if lang == "de" else None
    missing = {}

    def tr(text):
        text = text.strip()
        return Markup(inline(translate(text, table, missing) if table is not None else text, repo))

    blocks = []
    for chunk in re.split(r"\n\s*\n", md.strip()):
        lines = chunk.split("\n")
        if m := re.match(r"(#+) (.+)", lines[0]):
            blocks.append({"type": f"h{len(m.group(1))}", "text": tr(m.group(2))})
        elif lines[0].startswith("|"):
            rows = [[tr(c) for c in l.strip().strip("|").split("|")] for l in lines if not re.fullmatch(r"[|\-: ]+", l)]
            blocks.append({"type": "table", "head": rows[0], "rows": rows[1:]})
        elif lines[0].startswith("- "):
            blocks.append({"type": "ul", "items": [tr(l[2:]) for l in lines]})
        else:
            blocks.append({"type": "p", "text": tr(" ".join(lines))})
    if missing:
        raise BuildError("docs/COMPARISON.md changed. Add German text to site/texts/comparison.de.yaml for:\n"
                         + "\n".join(f"  {json.dumps(m, ensure_ascii=False)}: \"\"" for m in missing))
    return blocks


# ---------------------------------------------------------------- site

class Site:
    def __init__(self, cfg, production):
        self.cfg, self.production = cfg, production
        self.base = urlsplit(cfg["base_url"]).path
        self.origin = cfg["base_url"][: -len(self.base)]
        self.texts = {l: load_yaml(SITE / f"texts/{l}.yaml") for l in LANGS}
        same_keys(self.texts["de"], self.texts["en"])
        self.countries = load_yaml(SITE / "texts/countries.yaml")
        self.brokers = load_brokers(self.countries, self.texts["de"]["categories"])
        auth = load_yaml(ROOT / "catalog/authorities/authorities.yaml")
        self.authorities, self.auth_date = auth["authorities"], auth["retrieved"]
        self.catalog_version = (ROOT / "catalog/VERSION").read_text().strip()
        cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
        self.version = re.search(r'^version = "([^"]+)"', cargo, re.M).group(1)
        self.counts = {"brokers": len(self.brokers), "authorities": len(self.authorities),
                       "languages": len(list((ROOT / "crates/core/locales").glob("*.json")))}
        self.today = dt.date.today()
        self.pages, self.sitemap = {}, []
        self.letters = jinja2.Environment(loader=jinja2.FileSystemLoader(ROOT / "templates"),
                                          undefined=jinja2.StrictUndefined, keep_trailing_newline=True)
        self.env = jinja2.Environment(loader=jinja2.FileSystemLoader(SITE / "templates"), autoescape=True,
                                      undefined=jinja2.StrictUndefined, trim_blocks=True, lstrip_blocks=True)

    # URLs: every page has a key; path(key, lang) is its path below the base URL.
    def path(self, key, lang):
        kind, _, arg = key.partition(":")
        p = self.texts[lang]["paths"]
        tail = {
            "home": "", "index": f"{p['brokers']}/", "broker": f"{p['brokers']}/{arg}/",
            "comparison": f"{p['comparison']}/", "authorities": f"{p['authorities']}/",
            "deepdive": f"{p['deepdive']}/", "contribute": f"{p['contribute']}/",
            "imprint": f"{p['imprint']}/", "privacy": f"{p['privacy']}/",
        }.get(kind)
        if kind == "category":
            tail = f"{p['brokers']}/{p['category']}/{self.texts[lang]['categories'][arg]['slug']}/"
        return f"{lang}/{tail}"

    def write(self, rel, text):
        target = self.out / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")

    def page(self, template, key, lang, title, desc, crumbs=(), lastmod=None, ld=None, **ctx):
        t = self.texts[lang]
        url = {l: self.path(key, l) for l in LANGS}
        # x-default: the language choice for the home page, English elsewhere.
        alternates = [(l, self.cfg["base_url"] + url[l]) for l in LANGS]
        alternates.append(("x-default", self.cfg["base_url"] + ("" if key == "home" else url["en"])))
        trail = [(t["nav"]["home"], "home"), *crumbs]
        ld = list(ld or [])
        if crumbs:
            ld.append({"@context": "https://schema.org", "@type": "BreadcrumbList", "itemListElement": [
                {"@type": "ListItem", "position": i + 1, "name": name,
                 "item": self.cfg["base_url"] + self.path(k, lang)} for i, (name, k) in enumerate(trail)]})
        html = self.env.get_template(template).render(
            **self.common(lang), title=title, desc=desc, key=key, canonical=self.cfg["base_url"] + url[lang],
            alternates=alternates, other_url=self.base + url["en" if lang == "de" else "de"],
            crumbs=trail if crumbs else [], ld=[self.ld_json(x) for x in ld], **ctx)
        self.write(url[lang] + "index.html", html)
        self.sitemap.append((self.cfg["base_url"] + url[lang], alternates, lastmod))

    @staticmethod
    def ld_json(data):
        return Markup(json.dumps(data, ensure_ascii=False).replace("<", "\\u003c").replace("&", "\\u0026"))

    def common(self, lang):
        t, repo = self.texts[lang], self.cfg["repo_url"]

        def fmt(text, **kw):
            return Markup(text).format(**kw)

        def date(d):
            return t["date"].format(d=d.day, m=t["months"][d.month - 1], y=d.year)

        def join(items):
            items = list(items)
            return items[0] if len(items) == 1 else f"{', '.join(items[:-1])} {t['and']} {items[-1]}"
        col = 0 if lang == "de" else 2
        return dict(
            t=t, lang=lang, fmt=fmt, date=date, join=join, repo=repo, base=self.base, base_url=self.cfg["base_url"],
            u=lambda key: self.base + self.path(key, lang), static=self.base + "static/",
            country=lambda c: self.countries[c][col], in_country=lambda c: self.countries[c][col + 1],
            host=lambda url: urlsplit(url).hostname.removeprefix("www."), origin=lambda url: "https://" + urlsplit(url).netloc + "/",
            counts=self.counts, version=self.version, catalog_version=self.catalog_version,
            production=self.production, verification=self.cfg["verification"], issue_url=f"{repo}/issues/new?template=broker.yml", og=self.cfg["base_url"] + "static/og.png")

    def build(self, out):
        self.out = out
        if out.exists():
            # Never wipe a folder this script did not create.
            if any(out.iterdir()) and not (out / ".404me-site").exists():
                raise BuildError(f"{out} exists and was not created by this script")
            shutil.rmtree(out)
        out.mkdir(parents=True)
        (out / ".404me-site").touch()
        (out / ".nojekyll").touch()
        shutil.copytree(SITE / "static", out / "static")
        for src in ("assets/icon-512.png", "assets/demo/desktop.webp", "assets/demo/cli.svg"):
            shutil.copy(ROOT / src, out / "static")
        for lang in LANGS:
            self.build_lang(lang)
        self.build_root()

    def build_lang(self, lang):
        t = self.texts[lang]
        fmt = lambda s, **kw: s.format(**kw)
        used = [c for c in t["categories"] if any(c in b["categories"] for b in self.brokers)]
        cats = [(c, t["categories"][c]["many"], sum(c in b["categories"] for b in self.brokers)) for c in used]
        n = self.counts["brokers"]

        self.page("home.html", "home", lang, t["home"]["title"], fmt(t["home"]["desc"], n=n), cats=cats,
                  mb=round((ROOT / "assets/demo/desktop.webp").stat().st_size / 1e6, 1),
                  ld=[{"@context": "https://schema.org", "@type": "SoftwareApplication", "name": "404ME",
                       "description": fmt(t["home"]["desc"], n=n), "url": self.cfg["base_url"] + self.path("home", lang),
                       "applicationCategory": "UtilitiesApplication", "operatingSystem": "macOS, Windows, Linux",
                       "isAccessibleForFree": True,
                       "offers": {"@type": "Offer", "price": "0", "priceCurrency": "EUR"},
                       "downloadUrl": f"{self.cfg['repo_url']}/releases",
                       "license": f"{self.cfg['repo_url']}/blob/main/LICENSE-MIT"}])

        newest = max(b["last_verified"] for b in self.brokers)
        crumb = [(t["nav"]["brokers"], "index")]
        self.page("index.html", "index", lang, t["index"]["title"], fmt(t["index"]["desc"], n=n), crumb, newest,
                  groups=self.groups(self.brokers, lang), cats=cats, category=None, n=n)
        for c, many, count in cats:
            members = [b for b in self.brokers if c in b["categories"]]
            self.page("index.html", f"category:{c}", lang, fmt(t["index"]["cat_title"], many=many),
                      fmt(t["index"]["cat_desc"], many=many, n=count), crumb + [(many, f"category:{c}")],
                      max(b["last_verified"] for b in members), groups=self.groups(members, lang), cats=cats,
                      category=c, n=count)

        for b in self.brokers:
            s, credit = t["broker"], "_credit" if b["credit"] else ""
            native = LETTER_LANG.get(b["jurisdiction"], "en")
            day = t["date"].format(d=b["last_verified"].day, m=t["months"][b["last_verified"].month - 1],
                                   y=b["last_verified"].year)
            self.page("broker.html", f"broker:{b['id']}", lang, fmt(s["title" + credit], short=b["short"]),
                      fmt(s["desc" + credit], name=b["name"], date=day, channel=t["channels"][b["channel"]]),
                      crumb + [(b["short"], f"broker:{b['id']}")], b["last_verified"], b=b,
                      cat_names=[t["categories"][c]["one"] for c in b["categories"]],
                      field_names=[t["fields"][f] for f in b["fields"]],
                      letters=[letter(self.letters, b, l) for l in dict.fromkeys((native, lang))],
                      stale=(self.today - b["last_verified"]).days > 365, related=self.related(b),
                      # The catalog's English sentence, without the fixed credit agency remark.
                      note=re.split(r"\s*Deletion is limited by", b.get("notes") or "")[0] if lang == "en" else "")

        blocks = comparison(lang, self.counts, self.cfg["repo_url"])
        self.page("comparison.html", "comparison", lang, t["comparison"]["title"], t["comparison"]["desc"],
                  [(t["nav"]["comparison"], "comparison")], blocks=blocks)

        order = {c: i for i, c in enumerate(dict.fromkeys(a["country"] for a in self.authorities))}
        groups = {c: [a for a in self.authorities if a["country"] == c] for c in order}
        self.page("authorities.html", "authorities", lang, t["authorities"]["title"],
                  fmt(t["authorities"]["desc"], n=len(self.authorities)), [(t["nav"]["authorities"], "authorities")],
                  self.auth_date, groups=groups, regions=REGIONS, retrieved=self.auth_date)
        self.page("deepdive.html", "deepdive", lang, t["deepdive"]["title"], t["deepdive"]["desc"],
                  [(t["nav"]["deepdive"], "deepdive")],
                  ld=[{"@context": "https://schema.org", "@type": "TechArticle", "headline": t["deepdive"]["h1"],
                       "description": t["deepdive"]["desc"], "inLanguage": lang,
                       "url": self.cfg["base_url"] + self.path("deepdive", lang),
                       "image": self.cfg["base_url"] + "static/og.png",
                       "author": {"@type": "Person", "name": "Damien Frigewski", "url": "https://github.com/DamienDrash"},
                       "about": {"@type": "SoftwareApplication", "name": "404ME", "operatingSystem": "macOS, Windows, Linux",
                                 "applicationCategory": "UtilitiesApplication"}}])
        self.page("contribute.html", "contribute", lang, t["contribute"]["title"], t["contribute"]["desc"],
                  [(t["nav"]["contribute"], "contribute")])
        for kind in ("imprint", "privacy"):
            texts = t[f"{kind}_page"]
            self.page(f"{kind}.html", kind, lang, f"{texts['title']} – 404ME", texts["desc"],
                      [(texts["title"], kind)], imprint=self.cfg["imprint"],
                      github=GITHUB_PRIVACY)

    def groups(self, brokers, lang):
        col = 0 if lang == "de" else 2
        by = {}
        for b in brokers:
            by.setdefault(b["jurisdiction"], []).append(b)
        # Largest country first, then by name.
        return sorted(by.items(), key=lambda kv: (-len(kv[1]), fold(self.countries[kv[0]][col])))

    def related(self, b, limit=6):
        """The next companies of the same main type, same country first (stable for every build)."""
        i = self.brokers.index(b)
        ring = self.brokers[i + 1:] + self.brokers[:i]
        same = [o for o in ring if b["categories"][0] in o["categories"]]
        return sorted(same, key=lambda o: o["jurisdiction"] != b["jurisdiction"])[:limit]

    def build_root(self):
        ctx = {l: self.common(l) for l in LANGS}
        self.write("index.html", self.env.get_template("root.html").render(
            **ctx["en"], de=self.texts["de"], en=self.texts["en"], home={l: self.base + self.path("home", l) for l in LANGS},
            home_abs={l: self.cfg["base_url"] + self.path("home", l) for l in LANGS}, notfound=False))
        self.write("404.html", self.env.get_template("root.html").render(
            **ctx["en"], de=self.texts["de"], en=self.texts["en"],
            home={l: self.base + self.path("index", l) for l in LANGS}, home_abs={}, notfound=True))
        alternates = [(l, self.cfg["base_url"] + self.path("home", l)) for l in LANGS] + [("x-default", self.cfg["base_url"])]
        urls = [(self.cfg["base_url"], alternates, None), *self.sitemap]
        x = ['<?xml version="1.0" encoding="UTF-8"?>',
             '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">']
        for loc, alts, lastmod in urls:
            x.append(f"<url><loc>{xml_escape(loc)}</loc>" + (f"<lastmod>{lastmod}</lastmod>" if lastmod else "")
                     + "".join(f'<xhtml:link rel="alternate" hreflang="{h}" href="{xml_escape(a)}"/>' for h, a in alts)
                     + "</url>")
        self.write("sitemap.xml", "\n".join([*x, "</urlset>", ""]))
        rule = "Allow: /" if self.production else "Disallow: /"
        self.write("robots.txt", f"User-agent: *\n{rule}\n\nSitemap: {self.cfg['base_url']}sitemap.xml\n")


def main(argv=None):
    ap = argparse.ArgumentParser(description="Build the 404ME website")
    ap.add_argument("--out", type=pathlib.Path, default=ROOT / "dist/site")
    ap.add_argument("--base-url")
    ap.add_argument("--production", action="store_true", help="fail while the legal notice is incomplete")
    args = ap.parse_args(argv)
    try:
        cfg = load_config(args.base_url)
        problems = imprint_problems(cfg["imprint"])
        if args.production and problems:
            raise BuildError("the legal notice (Impressum, § 5 DDG) is incomplete, so the website must not be published.\n"
                             "Fill in site/config.json or set the repository variables:\n  - " + "\n  - ".join(problems))
        site = Site(cfg, args.production)
        site.build(args.out)
    except BuildError as e:
        print(f"::error title=Website::{str(e).replace(chr(10), '%0A')}" if os.environ.get("GITHUB_ACTIONS")
              else f"error: {e}", file=sys.stderr)
        return 1
    print(f"✓ {len(site.sitemap) + 2} pages, {site.counts['brokers']} brokers → {args.out} ({cfg['base_url']})")
    if problems:
        print("  preview build: legal notice is empty, pages are marked noindex")
    return 0


if __name__ == "__main__":
    sys.exit(main())
