# ROADMAP · 404ME

**Stand:** 2026-11-30 · **Fortschritt: 70 %** (gewichtet, belegt)

404ME – Person not found: freie, lokal laufende Software (CLI und Desktop-App), mit der Privatpersonen und Organisationen Datenbroker nach DSGVO zur Löschung auffordern, Fristen verfolgen und Beschwerden vorbereiten. „Fertig“ heißt: signierte Installer für macOS/Windows/Linux, juristisch geprüfte Vorlagen, gepflegter Katalog, öffentlich im Einsatz.

Referenzdokumente: [Konzept](docs/CONCEPT.md) · [Rechtsrahmen](docs/legal/LEGAL-FRAMEWORK.md) · [Katalog-Leitfaden](docs/CATALOG.md) · [Organisationen](docs/ORGANISATIONS.md) · [Release](docs/RELEASING.md)

## Reifegrad

**Aktuell: pre-alpha (0.1.0).** Nächste Stufe: alpha (`1.0.0-alpha.1`). Schema und Kriterien: [docs/VERSIONING.md](docs/VERSIONING.md). Ein Stufenwechsel braucht alle Haken der Zielstufe mit Beleg.

**Kriterien alpha**
- [x] **A1 Kernabläufe Ende zu Ende in CLI und App** — Beleg: Funktionslauf 2026-11-30 (PO-STATUS Tageslog), M1.9
- [ ] 👤 **A2 Echter SMTP-Versand und IMAP-Abruf mit echtem Postfach** — M1.8, M1.12
- [ ] ⚙ **A3 Installer macOS/Windows/Linux vom Release-Workflow gebaut und gestartet** — erst nach erstem Tag möglich
- [ ] ⚙ **A4 Automatischer Migrationstest der Datenbank**
- [ ] ⚙ **A5 Ungeprüfte Vorlagen in App und CLI gekennzeichnet**
- [x] **A6 Versionsprüfung in CI** — Beleg: `scripts/check-version.sh`, Job „Version und Reifegrad prüfen“ in `.github/workflows/ci.yml`

**Kriterien beta** (zusätzlich zu alpha)
- [ ] 👤 B1 Deutsche Vorlagen juristisch geprüft (schriftlich) — Offene Frage 5
- [ ] B2 ≥ 10 echte Fälle von Testenden abgeschlossen, Rückmeldungen als Issues
- [ ] 👤 B3 Katalog ≤ 6 Monate geprüft, Signaturschlüssel erzeugt, Online-Updates aktiv — M3.4
- [ ] 👤 B4 macOS- und Windows-Installer signiert — M5.2
- [ ] ⚙ B5 Bedrohungsmodell dokumentiert, `cargo audit` in CI ohne Funde
- [ ] B6 Screenreader-Test (VoiceOver, NVDA) — M6.3
- [ ] B7 Kein offener Fehler mit Schweregrad „hoch“

**Kriterien stable 1.0.0** (zusätzlich zu beta)
- [ ] 👤 S1 Vorlagen aller angebotenen Briefsprachen juristisch geprüft (sonst Sprache für Schreiben abschalten) — M5.5
- [ ] S2 ≥ 4 Wochen beta/rc ohne kritischen Fehler
- [ ] 👤 S3 Markenprüfung „404ME“ — M5.4
- [ ] S4 Release reproduzierbar, signiert, Prüfsummen veröffentlicht
- [ ] S5 Nutzerdokumentation vollständig

## M1 · Kernfunktionen · Gewicht 30 · erfüllt: 24

- [x] **M1.1 Katalog mit Validierung und Einbettung** — Beleg: `404me catalog validate` → 48 Broker, 28 Behörden gültig (2026-11-30)
- [x] **M1.2 Antragsvorlagen de/en (Bündel, Auskunft, Erinnerung, Identität, Beschwerde, Vollmacht)** — Beleg: `templates/`, Test `all_templates_render_in_all_languages` grün
- [x] **M1.3 Verschlüsselte lokale Datenbank inkl. Beweisen** — Beleg: SQLCipher, falscher Schlüssel wird abgewiesen (manueller Test 2026-11-30); Test `evidence_lives_in_the_database_and_exports` grün
- [x] **M1.4 Versand SMTP, .eml-Entwurf, Brief, Formular** — Beleg: `crates/core/src/mail.rs`, Test `builds_message_with_umlauts` grün; E2E-CLI-Lauf mit `.eml` (2026-11-30)
- [x] **M1.5 Fristen, Erinnerung, Beschwerde, Wiederfund** — Beleg: Test `full_case_lifecycle` grün
- [x] **M1.6 Kommandozeile `404me`** — Beleg: E2E-Lauf Profil-Import → 11 Entwürfe → Frist → Erinnerung (2026-11-30)
- [x] **M1.7 Desktop-App (Tauri 2 + Svelte), alle Kernabläufe** — Beleg: `npm run build` 0 Fehler/0 Warnungen, `cargo build -p four04me-app` grün, `404ME.app` gebaut
- [x] **M1.10 Mehrsprachig: Oberfläche, Kommandozeile und Schreiben in DE, EN, FR, ES, IT, RU, BG, TR; Briefsprache nach Sitzland des Empfängers** — Beleg: Tests `all_templates_render_in_all_languages`, `all_locales_complete_and_consistent`, `letter_language_follows_broker_country_unless_chosen` grün; `npm run check:i18n` 8×594 Schlüssel (2026-11-30)
- [ ] ⚙ **M1.8 IMAP-Abruf gegen echtes Postfach testen** — bisher nur Parser-Test
- [x] **M1.9 Desktop-App komplett gegen echte (Test-)Datenbank durchgeklickt** — Beleg: Funktionslauf 2026-11-30 (Übersicht, Fall, Katalog → Antrag, Als versendet markieren, Profil bearbeiten, Sprachwechsel DE/FR, Hilfe, Neustart mit erhaltenen Daten)
- [x] **M1.13 MCP-Server für eigene KI-Assistenten (lesen, Entwürfe, keine Sendung)** — Beleg: Tests `mcp::tests::*` 3/3 grün; Client-Lauf gegen Testdatenbank 2026-11-30 (Handshake, 11 Werkzeuge, Schutzregeln, `--read-only`)
- [ ] ⚙ **M1.14 Dashboard: wo gelistet, Fortschritt, Verlauf** — Plan: [docs/DASHBOARD.md](docs/DASHBOARD.md) (2026-11-30); Arbeitspakete:
  - [ ] ⚙ D1 Antwortklasse „keine Daten gespeichert“ (`NoData`) und Ergebnis `deleted`/`no_data` beim Abschluss, Muster in 8 Sprachen
  - [ ] ⚙ D2 `ListingState` und `Engine::dashboard()` mit Verlauf aus Ereignissen (ohne neue Tabelle)
  - [ ] ⚙ D3 `404me status [--json]` und `404me history`
  - [ ] ⚙ D4 MCP-Werkzeug `get_dashboard` (auch `--read-only`)
  - [ ] ⚙ D5 App-Bildschirm Dashboard (Kennzahlen, SVG-Verlauf mit Tabellenalternative, Broker-Tabelle, Verlauf)
  - [ ] ⚙ D6 Nachprüf-Erinnerung nach Löschung (Intervall einstellbar)
  - [ ] ⚙ D7 Dossier-Übersicht, optionaler HTML-Export, Doku, Funktionslauf
- [ ] ⚙ **M1.11 Freigegebene Suchseiten im Katalog eintragen** — derzeit hat kein Broker `search`, `404me search` findet daher nichts (Meldung vorhanden)
- [ ] 👤 **M1.12 Echter SMTP-Versand an eigenes Postfach** — lokal nicht prüfbar (TLS mit gültigem Zertifikat nötig); braucht ein Konto von Damien

## M2 · Stabilität und Qualität · Gewicht 15 · erfüllt: 9

- [x] **M2.1 Rechtliche Leitplanken im Kern erzwungen** — Beleg: Tests `full_case_lifecycle`, `invalid_transitions_are_rejected`, `drafts_can_be_discarded_but_sent_letters_stay` grün
- [x] **M2.2 Migrationen der Datenbank** — Beleg: `store.rs` Schema v2 (Beweise in DB)
- [ ] ⚙ **M2.3 Netzwerkaufrufe ohne gehaltene DB-Sperre (App)** — Empfehlung aus App-Review
- [ ] ⚙ **M2.4 Fehlercodes statt englischer Fehlertexte im Kern** — erleichtert Übersetzung in der App
- [ ] ⚙ **M2.5 Ersatz für `imap` 2.4 (Future-Incompat-Warnung imap-proto)**

## M3 · Sicherheit und Datenschutz · Gewicht 15 · erfüllt: 11

- [x] **M3.1 Schlüssel im OS-Schlüsselbund, Passwörter nie in Dateien** — Beleg: `crates/core/src/secrets.rs`
- [x] **M3.2 Formular-Fenster ohne IPC, strikte CSP** — Beleg: `app/src-tauri/capabilities/main.json`, `tauri.conf.json`
- [x] **M3.3 Keine Telemetrie, Suche nur mit robots.txt und Freigabe** — Beleg: `crates/core/src/search.rs`
- [ ] 👤 **M3.4 Katalog-Signaturschlüssel erzeugen und hinterlegen** — Entscheidung/Handlung Damien (siehe Offene Frage 2)
- [ ] **M3.5 Externes Sicherheits-Review**

## M4 · Tests und CI · Gewicht 10 · erfüllt: 10

- [x] **M4.1 Unit- und Integrationstests** — Beleg: `cargo test` 20/20 grün (2026-11-30)
- [x] **M4.2 CI-Workflow (Katalog, Tests 3 OS, Clippy, App-Build)** — Beleg: `.github/workflows/ci.yml`
- [x] **M4.3 Erster grüner CI-Lauf auf GitHub** — Beleg: Katalog, Tests macOS/Windows/Ubuntu, App-Build grün (2026-11-30)

## M5 · Release und Vertrieb · Gewicht 15 · erfüllt: 3

- [x] **M5.1 Release-Workflow (CLI-Binaries, Installer, Katalog)** — Beleg: `.github/workflows/release.yml`
- [ ] 👤 **M5.2 Apple-/Windows-Code-Signing-Zertifikate** — Entscheidung Damien (Offene Frage 3)
- [ ] **M5.3 Erstes Release v0.1.0** — nach M4.3 und GO-1
- [ ] 👤 **M5.5 Juristisches Review der übersetzten Vorlagen (FR, ES, IT, RU, BG, TR)** — maschinell übersetzt, siehe Offene Frage 5
- [ ] 👤 **M5.4 Markenprüfung „404ME“ (DPMA/EUIPO) und Domain** — Offene Frage 4

## M6 · Barrierefreiheit und Gestaltung · Gewicht 10 · erfüllt: 6

- [x] **M6.1 Logo/App-Icon aus Vorlage in 1024 px** — Beleg: `assets/app-icon.png`, `assets/logo-*.png`
- [x] **M6.2 Tastaturbedienung, Fokus, Kontrast, Hell/Dunkel** — Beleg: App-Bericht, `app/src/app.css`
- [ ] **M6.3 Test mit Screenreader (VoiceOver/NVDA)**

## M7 · Dokumentation · Gewicht 5 · erfüllt: 5

- [x] **M7.1 README, CONTRIBUTING, SECURITY, Katalog-, Organisations- und Release-Doku** — Beleg: Dateien im Repo
- [x] **M7.2 Rechtsrahmen mit Quellen** — Beleg: `docs/legal/`
- [x] **M7.3 README englisch, Lizenzhinweis mit Klarnamen, GitHub Sponsors** — Beleg: `README.md`, `NOTICE`, `LICENSE-MIT`, `.github/FUNDING.yml`

## Bewusst nicht im Umfang

- CAPTCHA-Automatik, automatische Rechtsbewertung von Ablehnungen, Ausweis-Speicherung, Schadensersatzforderungen, zentraler Server (siehe Rechtsrahmen).
- PDF-Erzeugung (Briefe werden als Text gespeichert oder gedruckt).
