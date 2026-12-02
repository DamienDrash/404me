# Contributing to 404ME

Thank you! What helps most is an **up-to-date catalog**.

## Report or correct a broker

- Without Git: open an issue with the "Report a broker" template.
- With Git: add a file at `catalog/brokers/<country>/<id>.yaml` – schema and rules in [docs/CATALOG.md](docs/CATALOG.md). Then run `cargo run -p four04me-cli -- catalog validate`.

Required: every contact detail comes from the **company's own website** (privacy policy, imprint) and is referenced by URL in `source.url`. No names of employees, only role addresses. No guesses.

## Changing letter templates

Changes under `templates/` need a review by a legally qualified person from the maintainer group (label `legal-review`). Please cite the source (provision, judgment, guideline) in the pull request.

## Translations

The app, command line and letters are available in German, English, French, Spanish, Italian, Russian, Bulgarian and Turkish. UI strings live in `crates/core/locales/<lang>.json` (core and command line) and `app/src/locales/<lang>.json` (desktop app), letters in `templates/<lang>/`. For the core files, `cargo test` checks that every language has the same keys and placeholders. Letter translations count as template changes (see above).

## Code

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
cd app && npm install && npm run build
```

To look at or test the interface without the Rust backend, `cd app && npm run preview:mock` serves it at http://localhost:1430 with invented sample data (`app/src/mock/`). It is meant for layout, accessibility (e.g. axe-core) and keyboard checks; actions that need the backend report that they are not available. The mock is not part of production builds.

### Tests

New functionality and bug fixes come with tests in the same pull request: unit tests next to the code, integration tests in `crates/*/tests/`, and for parsers of untrusted input a fuzz target or seed in `fuzz/`. CI runs the whole suite on Linux, macOS and Windows for every pull request; a pull request is merged only when it is green. Maintainer pull requests get GitHub auto-merge (squash) after their review is done: it merges once the required checks pass and every review conversation is resolved. Warnings count as errors (`clippy -D warnings`).

Test coverage is measured with [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) (`cargo llvm-cov -p four04me-core -p four04me-cli --summary-only`); CI reports it for every pull request. On 2026-12-01 core and command line together were at 93.2 % of lines (core library 95 %, MCP server 99 %, command line 76 %). Not covered: paths that need a terminal, the network or the OS keychain.

App errors carry a stable code (`errors.<code>` in `app/src/locales/`). A new error that users can see gets a code in Rust (`Msg::new`/`Msg::code` in the core, `AppError::coded` in the app) and a text in all languages; `npm run check:i18n` fails otherwise.

The rules from the legal framework (no CAPTCHA solving, no automatic legal assessment, no storage of ID documents, no central server) are **not negotiable** – they live in the core (`crates/core/src/engine.rs`) and apply to every interface, including the MCP server.

## Conduct

See [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

## Supporting the project

If you can't contribute code or catalog entries, you can support development and catalog maintenance via [GitHub Sponsors](https://github.com/sponsors/DamienDrash).

By contributing you agree that code is published under MIT OR Apache-2.0 and catalog data under CC0-1.0.
