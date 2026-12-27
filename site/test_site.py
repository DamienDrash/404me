"""Tests for the website generator: python3 -m unittest discover -s site"""
import contextlib
import io
import os
import pathlib
import re
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import build  # noqa: E402
import check  # noqa: E402

IMPRINT = {"SITE_IMPRINT_NAME": "Erika Beispiel", "SITE_IMPRINT_ADDRESS": "Musterweg 1, 12345 Musterstadt",
           "SITE_IMPRINT_EMAIL": "kontakt@example.org"}


def run(*args, env=None):
    clean = {k: v for k, v in os.environ.items() if not k.startswith("SITE_") and k != "GITHUB_ACTIONS"}
    err = io.StringIO()
    with mock.patch.dict(os.environ, {**clean, **(env or {})}, clear=True), \
            contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(err):
        return build.main([str(a) for a in args]), err.getvalue()


class Website(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.out = pathlib.Path(tmp.name) / "site"

    def read(self, path):
        return (self.out / path).read_text(encoding="utf-8")

    def test_preview_is_complete_and_not_indexed(self):
        self.assertEqual(run("--out", self.out)[0], 0)
        self.assertEqual(check.check(self.out)[0], [])
        self.assertIn('content="noindex"', self.read("de/index.html"))
        self.assertIn("MISSING: imprint.name", self.read("de/impressum/index.html"))

    def test_production_needs_a_legal_notice(self):
        for missing in IMPRINT:
            env = {**IMPRINT, missing: ""}
            with mock.patch.object(build, "load_config", self.config_from_env):
                code, err = run("--production", "--out", self.out, env=env)
            self.assertEqual(code, 1)
            self.assertIn(missing, err)
            self.assertFalse(self.out.exists())

    @staticmethod
    def config_from_env(url):
        """Settings without the values in config.json, so the test also holds once they are filled in."""
        return {"base_url": "https://damiendrash.github.io/404me/", "repo_url": "https://github.com/DamienDrash/404me",
                "imprint": {k: os.environ.get(f"SITE_IMPRINT_{k.upper()}", "")
                            for k in ("name", "address", "email", "phone", "editor")}}

    def test_production_on_another_domain(self):
        self.assertEqual(run("--production", "--out", self.out, "--base-url", "https://example.org", env=IMPRINT), (0, ""))
        self.assertEqual(check.check(self.out)[0], [])
        home = self.read("de/index.html")
        self.assertIn('<link rel="canonical" href="https://example.org/de/">', home)
        self.assertNotIn("noindex", home)
        self.assertNotIn("/404me/static", home)
        for page in ("de/impressum", "en/legal-notice", "de/datenschutz", "en/privacy"):
            self.assertIn("Erika Beispiel", self.read(f"{page}/index.html"))
            self.assertNotIn("<mark>", self.read(f"{page}/index.html"))

    def test_verification_codes_are_on_every_start_page(self):
        run("--out", self.out, env={"SITE_VERIFY_GOOGLE": "g-code", "SITE_VERIFY_BING": "b-code"})
        for page in ("index.html", "de/index.html", "en/index.html"):
            self.assertIn('<meta name="google-site-verification" content="g-code">', self.read(page))
            self.assertIn('<meta name="msvalidate.01" content="b-code">', self.read(page))

    def test_broker_pages_carry_the_catalog_facts(self):
        run("--out", self.out)
        site = build.Site(build.load_config(), False)
        for b in site.brokers:
            for lang in build.LANGS:
                page = self.read(site.path(f"broker:{b['id']}", lang) + "index.html")
                for value in [*b["contacts"].values(), b["source"]["url"], b["name"]]:
                    if value:
                        self.assertIn(str(build.escape(value)), page, b["id"])
                self.assertIn(f'datetime="{b["last_verified"]}"', page)
                self.assertEqual(site.texts[lang]["broker"]["credit_h"] in page, b["credit"], b["id"])
                self.assertEqual(site.texts[lang]["broker"]["noneu_h"] in page, not b.get("eu_establishment"), b["id"])
                if lang == "de" and b.get("notes"):
                    self.assertNotIn(str(build.escape(b["notes"])), page, "English note on a German page")

    def test_check_finds_problems(self):
        run("--out", self.out)
        page = self.out / "de/index.html"
        page.write_text(page.read_text(encoding="utf-8").replace("</main>", '<p><a href="/404me/nope/">x</a>'
                        '<img src="https://example.org/x.png"></main>'), encoding="utf-8")
        (self.out / "en/data-brokers/schufa/index.html").unlink()
        found = "\n".join(check.check(self.out)[0])
        for text in ("broken link /404me/nope/", "loads from another host", "img without alt", "unexpected </main>",
                     "schufa: no page in en/data-brokers"):
            self.assertIn(text, found)

    def test_foreign_folder_is_not_wiped(self):
        self.out.mkdir()
        (self.out / "keep.txt").write_text("x")
        self.assertEqual(run("--out", self.out)[0], 1)
        self.assertTrue((self.out / "keep.txt").exists())


class Rules(unittest.TestCase):
    def test_letter_language_matches_the_app(self):
        rust = (build.ROOT / "crates/core/src/i18n.rs").read_text(encoding="utf-8")
        body = rust[rust.index("fn letter_language_for"):]
        arms = re.findall(r'((?:"[A-Z]{2}"(?: \| )?)+) => "(\w+)"', body[:body.index("\n}")])
        self.assertEqual({c: l for cs, l in arms for c in re.findall("[A-Z]{2}", cs)}, build.LETTER_LANG)

    def test_letters_have_no_gaps(self):
        site = build.Site(build.load_config(), False)
        for lang in build.PLACEHOLDERS:
            for b in site.brokers[:12]:
                l = build.letter(site.letters, b, lang)
                self.assertTrue(l["subject"] and "[" in l["body"])
                self.assertNotRegex(l["body"] + l["subject"], r"None|\{\{|\{%")

    def test_short_names(self):
        for name, short in {"SCHUFA Holding AG": "SCHUFA", "pdm solutions GmbH (Das Örtliche)": "Das Örtliche",
                            "Capaneo GmbH (formerly Schober)": "Capaneo", "Deutsche Post Direkt GmbH": "Deutsche Post Direkt",
                            "LiveRamp (EU: LiveRamp France)": "LiveRamp", "GfK GmbH, an NIQ company": "GfK",
                            "Radaris": "Radaris", "YouGov plc": "YouGov"}.items():
            self.assertEqual(build.short_name(name), short)

    def test_changed_numbers_need_no_translation(self):
        table = {"unchanged": [], "texts": {"about ${0} [x](L1)": "etwa {0} $ [x](L1)"}}
        missing = {}
        self.assertEqual(build.translate("about $1,250.50 [x](https://a.b/9)", table, missing), "etwa 1.250,50\u00a0$ [x](https://a.b/9)")
        build.translate("roughly $5", table, missing)
        self.assertEqual(list(missing), ["roughly ${0}"])


if __name__ == "__main__":
    unittest.main()
