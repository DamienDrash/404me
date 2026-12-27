# Website

Static website in German and English, generated from `catalog/`, the letter templates in `templates/` and `docs/COMPARISON.md`. The output (`dist/site`) is not committed. No tracking, no cookies, no requests to other hosts; a Content-Security-Policy on every page enforces this.

## Build and look at it

```bash
python3 -m venv .venv && . .venv/bin/activate   # Python 3.12
pip install --require-hashes -r site/requirements.txt
python3 site/build.py                            # preview build: dist/site, marked noindex
python3 site/check.py dist/site                  # links, both pages per broker, hreflang, HTML
python3 -m unittest discover -s site             # generator tests

mkdir -p /tmp/www && ln -sfn "$PWD/dist/site" /tmp/www/404me
python3 -m http.server 8404 --bind 127.0.0.1 --directory /tmp/www   # http://127.0.0.1:8404/404me/
```

## Settings

`site/config.json`, or an environment variable (in CI: a repository variable) that takes precedence:

| Setting | Variable | |
|---|---|---|
| `base_url` | `SITE_BASE_URL` | public address, default `https://damiendrash.github.io/404me/`; subpaths work |
| `imprint.name` | `SITE_IMPRINT_NAME` | **required for deployment** |
| `imprint.address` | `SITE_IMPRINT_ADDRESS` | **required for deployment**; parts separated by commas |
| `imprint.email` | `SITE_IMPRINT_EMAIL` | **required for deployment** |
| `imprint.phone` | `SITE_IMPRINT_PHONE` | optional |
| `imprint.editor` | `SITE_IMPRINT_EDITOR` | optional: person responsible under § 18 Abs. 2 MStV |
| `verification.google` | `SITE_VERIFY_GOOGLE` | optional: code from Google Search Console (HTML tag) |
| `verification.bing` | `SITE_VERIFY_BING` | optional: code from Bing Webmaster Tools (meta tag) |

To go live: set the values above, enable Pages (Settings → Pages → Source: GitHub Actions) and set the
repository variable `SITE_DEPLOY` to `true`. Until then the workflow only builds and checks.

`site/build.py --production` (used for the deployment) stops with a clear message while a required value is empty.

## Search engines

After the first deployment, add `https://damiendrash.github.io/404me/` in Google Search Console (type "URL prefix", method "HTML tag") and in Bing Webmaster Tools, then submit `https://damiendrash.github.io/404me/sitemap.xml` in both. Submitting it matters: crawlers read `robots.txt` only at the root of a host, so they do not see the one under `/404me/` that names the sitemap.

## What needs a hand

- **Changed behaviour of the app:** the pages "How it works" and "Contribute" are written by hand (`deepdive` and `contribute` in `texts/*.yaml`). Connections, limits and deadlines there must match the code.

- **New broker or authority:** nothing, the pages follow the catalog.
- **New country or category:** a line in `texts/countries.yaml`, or a text in `texts/de.yaml` and `texts/en.yaml`. The build says what is missing.
- **Changed wording in `docs/COMPARISON.md`:** the German text in `texts/comparison.de.yaml`. The build prints the missing keys. Changed prices and links need nothing.
- The catalog's `notes` are English and appear on English pages only.
- App pictures (`static/app-*.webp`) are single frames of `assets/demo/desktop.webp`.

The design follows the tokens in [docs/DESIGN-LANGUAGE.md](../docs/DESIGN-LANGUAGE.md), with one exception: the site uses system fonts instead of Manrope and JetBrains Mono, so that it ships no font files.
