# Mitmachen bei 404ME

Danke! Am meisten hilft ein **aktueller Katalog**.

## Broker melden oder korrigieren

- Ohne Git: Issue mit der Vorlage „Broker melden“ öffnen.
- Mit Git: Datei unter `catalog/brokers/<land>/<id>.yaml` anlegen – Schema und Regeln in [docs/CATALOG.md](docs/CATALOG.md). Danach `cargo run -p four04me-cli -- catalog validate`.

Pflicht: Jede Kontaktangabe stammt von der **eigenen Website des Unternehmens** (Datenschutzerklärung, Impressum) und steht mit URL in `source.url`. Keine Namen von Mitarbeitenden, nur Funktionsadressen. Keine Vermutungen.

## Vorlagen ändern

Änderungen unter `templates/` brauchen ein Review durch eine juristisch qualifizierte Person aus dem Maintainer-Kreis (Label `legal-review`). Bitte Quelle (Norm, Urteil, Leitlinie) im PR nennen.

## Code

```bash
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo fmt --all
cd app && npm install && npm run build
```

Regeln aus dem Rechtsrahmen (keine CAPTCHA-Umgehung, keine automatische Rechtsbewertung, keine Ausweis-Speicherung, kein zentraler Server) sind **nicht verhandelbar** – sie stehen im Kern (`crates/core/src/engine.rs`) und gelten für jede Oberfläche.

## Verhalten

Wir erwarten respektvollen Umgang miteinander, angelehnt an den [Contributor Covenant 2.1](https://www.contributor-covenant.org/version/2/1/code_of_conduct/). Verstöße bitte über die Kontaktwege in [SECURITY.md](SECURITY.md) melden.

Mit einem Beitrag stimmst du zu, dass Code unter MIT OR Apache-2.0 und Katalogdaten unter CC0-1.0 veröffentlicht werden.
