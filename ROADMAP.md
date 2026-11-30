# ROADMAP · 404ME

**Stand:** 2026-12-01 · **Fortschritt: 94,5 %** (gewichtet, belegt; je Meilenstein Gewicht × erledigt/gesamt)

404ME – Person not found: freie, lokal laufende Software (CLI und Desktop-App), mit der Privatpersonen und Organisationen Datenbroker nach DSGVO zur Löschung auffordern, Fristen verfolgen und Beschwerden vorbereiten. „Fertig“ heißt: signierte Installer für macOS/Windows/Linux, juristisch geprüfte Vorlagen, gepflegter Katalog, öffentlich im Einsatz.

Referenzdokumente: [Konzept](docs/CONCEPT.md) · [Rechtsrahmen](docs/legal/LEGAL-FRAMEWORK.md) · [Katalog-Leitfaden](docs/CATALOG.md) · [Organisationen](docs/ORGANISATIONS.md) · [Release](docs/RELEASING.md)

## Reifegrad

**Aktuell: alpha (`1.0.0-alpha.1`, veröffentlicht 2026-11-30 22:27 UTC als Vorabversion: https://github.com/DamienDrash/404me/releases/tag/v1.0.0-alpha.1).** Nächste Stufe: beta (`1.0.0-beta.1`). Schema und Kriterien: [docs/VERSIONING.md](docs/VERSIONING.md). Ein Stufenwechsel braucht alle Haken der Zielstufe mit Beleg.

**Kriterien alpha**
- [x] **A1 Kernabläufe Ende zu Ende in CLI und App** — Beleg: Funktionslauf 2026-11-30 (PO-STATUS Tageslog), M1.9
- [x] **A2 Echter SMTP-Versand und IMAP-Abruf mit echtem Postfach** — Beleg: M1.8, M1.12; Live-Lauf 2026-11-30 mit Gmail (`crates/core/tests/live_mail.rs`, `cargo test -p four04me-core --test live_mail -- --ignored`; Passwort aus Vaultwarden „404ME Gmail App-Passwort“ nur per Umgebung): Anfrage 404ME-7U22N7 an die eigene Adresse (`+404me-broker`) gesendet, nach 8 s per IMAPS gefunden und dem Fall zugeordnet, zweiter Abruf ohne Dubletten; Protokolldetails zusätzlich durch `crates/core/src/e2e_tests.rs`
- [x] **A3 Installer macOS/Windows/Linux vom Release-Workflow gebaut und gestartet** — Release-Probelauf 46461928862 (Commit 7d7071c, `workflow_dispatch`, kein Tag) baut alle drei Installer grün. macOS lokal belegt 2026-11-30: `404ME_0.1.0_universal.dmg` (SHA-256 `d5f696d…a0aad0f`) eingehängt, App kopiert, universal (x86_64 + arm64), Bundle `org.404me.app` 0.1.0, ad-hoc signiert (Gatekeeper lehnt ab: ohne Zertifikat erwartbar, 👤 M5.2), startet in die Einrichtung (Bildschirmfoto geprüft), sauber beendet. Linux lokal belegt 2026-11-30: `404ME_0.1.0_amd64.deb` in amd64-`ubuntu:24.04`-Container installiert (`dpkg` ok, `/usr/bin/404me-app`), unter Xvfb gestartet, läuft und zeigt die Einrichtung (Bildschirmfoto) – fand unlesbare Auswahlfelder unter WebKitGTK, behoben. Nachtest mit Probelauf 46469159720 (Commit 1f2be9a, alle Jobs grün): Linux-.deb und macOS-DMG (SHA-256 `817459d…e0af93`) erneut installiert und gestartet, Auswahlfelder lesbar. Windows belegt 2026-11-30 in der UTM-VM (Windows 11 ARM, x64-Emulation): NSIS-Installer aus Probelauf 46478738667 (gehärtete Pipeline, alle Jobs grün, `SHA256SUMS` mit allen 14 Dateien) in der Sitzung des angemeldeten Nutzers still installiert (Exit 0, `%LOCALAPPDATA%\404ME`), App gestartet, Fenster „404ME“ zeigt die Einrichtung korrekt (Bildschirmfoto aus der Sitzung); Windows-CLI `404me.exe --version`/`--help` ok; WebView2 152 vorhanden. Laut docs/RELEASING.md ist der Probelauf genau der A3-Check ohne Release; vor dem Veröffentlichen von v1.0.0-alpha.1 erneut gestartet: Dateien aus Release-Lauf 46505822634 (Tag v1.0.0-alpha.1, Commit 746109d), bitgleich mit dem Entwurf – Linux-.deb in `ubuntu:24.04` (amd64) installiert und gestartet, CLI ok; Windows-NSIS in der VM über 0.1.0 installiert (Exit 0, App 1.0.0-alpha.1, Fenster „404ME“), CLI ok; signierte DMG mit Quarantäne-Markierung ohne Gatekeeper-Warnung gestartet, arm64-CLI ok (x86_64-CLI nicht gestartet: kein Rosetta auf dem Testrechner)
- [x] **A4 Automatischer Migrationstest der Datenbank** — Beleg: `crates/core/tests/migrations.rs` 6/6 grün (leere DB, v1→aktuell mit Daten, Abbruch mitten in Migration, neuere DB wird abgewiesen); jede Migration läuft in einer Transaktion (`crates/core/src/store.rs`)
- [x] **A5 Ungeprüfte Vorlagen in App und CLI gekennzeichnet** — Beleg: `templates/reviews.json` (leer = keine Sprache geprüft), Test `reviews_file_parses_and_lists_only_known_languages`; Hinweis in `404me show/draft/request` und in der Fallansicht über Entwürfen (Funktionslauf 2026-11-30)
- [x] **A6 Versionsprüfung in CI** — Beleg: `scripts/check-version.sh`, Job „Version und Reifegrad prüfen“ in `.github/workflows/ci.yml`

**Kriterien beta** (zusätzlich zu alpha)
- [ ] 👤 B1 Deutsche Vorlagen juristisch geprüft (schriftlich) — vorbereitet 2026-11-30: alle Klauseln mit veröffentlichten Musterbriefen abgeglichen (P1–P13, 8 Sprachen, Commit 63155f7), jede Klausel mit Quelle in [docs/legal/TEMPLATE-SOURCES.md](docs/legal/TEMPLATE-SOURCES.md), Quellen archiviert mit SHA-256 und Wayback-Schnappschuss ([docs/legal/sources/](docs/legal/sources/README.md)); Aufruf an die Community: [Issue #7](https://github.com/DamienDrash/404me/issues/7). Bis zur schriftlichen Prüfung gilt: keine Rechtsberatung, `templates/reviews.json` leer
- [ ] B2 ≥ 10 echte Fälle von Testenden abgeschlossen, Rückmeldungen als Issues
- [~] B3 Katalog ≤ 6 Monate geprüft, Signaturschlüssel erzeugt, Online-Updates aktiv — Katalog geprüft 2026-11-30 (48 Broker, 28 Behörden); Schlüssel erzeugt (M3.4); Release-Job „catalog“ signiert im Tag-Lauf 46505822634 grün. Offen: Online-Update gegen ein veröffentlichtes Release mit signiertem Katalog prüfen (`releases/latest` überspringt Vorabversionen, also frühestens mit beta)
- [x] B4 macOS-Installer signiert und notarisiert, Windows bewusst unsigniert (Entscheidung Damien 2026-11-30, kein kostenpflichtiges Zertifikat; SmartScreen-Hinweis in docs/USER-GUIDE.md) — M5.2. Beleg 2026-11-30: `scripts/release-macos.sh` mit der Developer ID aus dem lokalen Schlüsselbund, Probebau des Arbeitsstands: App und DMG bei Apple „Accepted“, gestapelt, `spctl` „Notarized Developer ID“ für App und DMG, Hardened Runtime, Zeitstempel, App aus dem DMG startet. Release: `404ME_1.0.0-alpha.1_macOS-signed.dmg` (SHA-256 `99c7225…2c5c189f`, gebaut aus 746109d) mit `.sha256` im Release v1.0.0-alpha.1; `spctl` und `stapler validate` ok
- [x] ⚙ **B5 Bedrohungsmodell dokumentiert, `cargo audit` in CI ohne Funde** — Beleg: [docs/THREAT-MODEL.md](docs/THREAT-MODEL.md), CI-Job „Security audit“ grün in Lauf 46439388440 (Commit 2418a83, alle Jobs grün); eine begründete Ausnahme in `.cargo/audit.toml` (RUSTSEC-2024-0429, glib über Tauri/GTK, nur Linux-App)
- [ ] B6 Screenreader-Test (VoiceOver, NVDA) — M6.3; vorbereitet: Prüfprotokoll [docs/ACCESSIBILITY.md](docs/ACCESSIBILITY.md); Vorprüfung 2026-11-30 am Bedienungshilfen-Baum der installierten macOS-App (Überschriften, Liste, beschriftete Auswahl/Kontrollkästchen/Knopf, `aria-current` am Schritt; behoben: Schreibmarken-Unterstrich wurde mit vorgelesen). Testabend 30.11. 20:00 eingeplant
- [~] B7 Kein offener Fehler mit Schweregrad „hoch“ — Stand 2026-12-01: keine offenen Issues; drei interne Sicherheits-Reviews ohne Befund „hoch“ (4a: 2 mittel, 7 niedrig; 4b: 2 mittel, 19 niedrig oder Hinweis; Agenten-Arena 4c: 9 niedrig – alle behoben, [docs/THREAT-MODEL.md](docs/THREAT-MODEL.md)). Beim Wechsel zu beta erneut prüfen, dann mit Testenden (B2)

**Kriterien stable 1.0.0** (zusätzlich zu beta)
- [ ] 👤 S1 Vorlagen aller angebotenen Briefsprachen juristisch geprüft (sonst Sprache für Schreiben abschalten) — M5.5
- [ ] S2 rc-Phase ohne kritischen Fehler, verkürzt durch interne Testläufe (Entscheidung Damien 2026-11-30, statt ≥ 4 Wochen): ≥ 7 Tage rc, in denen (a) der nächtliche CI-Lauf auf Linux, macOS und Windows jeden Tag grün ist (`ci.yml`, `schedule`; `ci-watch.yml` öffnet bei rotem Lauf ein Issue und schließt es nach einer grünen Nacht, vorher zusätzlich 7 manuelle Läufe in Folge), (b) ≥ 3 interne Testrunden ohne Fehler „kritisch“ dokumentiert sind (Agenten-Testlauf der Kernabläufe in CLI und App, Installer-Test auf allen drei Systemen, Testabend mit echten Fällen B2), (c) kein offener Fehler „hoch“ (B7)
- [x] S3 Markenprüfung „404ME“ — entfällt: Entscheidung Damien 2026-11-30, bewusst verzichtet (M5.4)
- [x] **S4 Release reproduzierbar, signiert, Prüfsummen veröffentlicht** — umgesetzt in `.github/workflows/release.yml`: `--locked`, `SOURCE_DATE_EPOCH`, Pfad-Remapping, deterministische Tarballs, buildinfo, `SHA256SUMS`, Build-Provenance; Prüfanleitung in docs/RELEASING.md. Lokal belegt 2026-11-30: zwei CLI-Builds (aarch64-apple-darwin) aus Klonen in verschiedenen Verzeichnissen bitgleich (SHA-256 `cb55836…a6ab1913`), nachdem der Build-Pfad festgelegt wurde (`CARGO_TARGET_DIR`; vorher wichen sie in eingebetteten OpenSSL-Pfaden ab). Gegenprobe gegen die CLI aus dem Release-Probelauf (gleicher Commit, gleiches Rust 1.100.1) lokal *nicht* bitgleich – erwartbar, da Xcode/Linker des Runners abweichen (in docs/RELEASING.md als Grenze genannt); für macOS gilt Nachbau nur auf gleichem Runner-Image. Unabhängiger Linux-Nachbau belegt 2026-11-30: x86_64-Linux-CLI des Probelaufs (Commit d232196) in `ubuntu:26.04`-Container (GCC 15.2.0, anderer Checkout-Pfad, anderes Cargo-Home) **bitgleich** (SHA-256 `166c26a1…acbf8c22a`); in `ubuntu:24.04` (GCC 13.3.0) nicht – nur der C-Compiler wich ab. Daher Linux-CLI jetzt auf festem Image `ubuntu-26.04`, buildinfo nennt den C-Compiler. Erster Tag-Lauf: Release-Lauf 46505822634 (Tag v1.0.0-alpha.1, Commit 746109d); alle 14 CI-Dateien in `SHA256SUMS` (`shasum -c` ok) und mit gültigem Herkunftsnachweis (`gh attestation verify --signer-workflow …/release.yml --source-ref refs/tags/v1.0.0-alpha.1`); Katalog-Signatur gegen den öffentlichen Schlüssel geprüft, manipulierte Kopie abgewiesen; signierte macOS-DMG (B4)
- [x] **S5 Nutzerdokumentation vollständig** — Beleg: [docs/USER-GUIDE.md](docs/USER-GUIDE.md) (Einrichtung, Anträge, Versand, Antworten, Fristen, Dashboard, Wiederfund, Dossier, Vollmacht, Sprachen, Daten, Barrierefreiheit, Fehlerbehebung), Befehle gegen `404me --help` geprüft; im README verlinkt

## M1 · Kernfunktionen · Gewicht 30 · erfüllt: 30

- [x] **M1.1 Katalog mit Validierung und Einbettung** — Beleg: `404me catalog validate` → 48 Broker, 28 Behörden gültig (2026-11-30)
- [x] **M1.2 Antragsvorlagen de/en (Bündel, Auskunft, Erinnerung, Identität, Beschwerde, Vollmacht)** — Beleg: `templates/`, Test `all_templates_render_in_all_languages` grün
- [x] **M1.3 Verschlüsselte lokale Datenbank inkl. Beweisen** — Beleg: SQLCipher, falscher Schlüssel wird abgewiesen (manueller Test 2026-11-30); Test `evidence_lives_in_the_database_and_exports` grün
- [x] **M1.4 Versand SMTP, .eml-Entwurf, Brief, Formular** — Beleg: `crates/core/src/mail.rs`, Test `builds_message_with_umlauts` grün; E2E-CLI-Lauf mit `.eml` (2026-11-30)
- [x] **M1.5 Fristen, Erinnerung, Beschwerde, Wiederfund** — Beleg: Test `full_case_lifecycle` grün
- [x] **M1.6 Kommandozeile `404me`** — Beleg: E2E-Lauf Profil-Import → 11 Entwürfe → Frist → Erinnerung (2026-11-30)
- [x] **M1.7 Desktop-App (Tauri 2 + Svelte), alle Kernabläufe** — Beleg: `npm run build` 0 Fehler/0 Warnungen, `cargo build -p four04me-app` grün, `404ME.app` gebaut
- [x] **M1.10 Mehrsprachig: Oberfläche, Kommandozeile und Schreiben in DE, EN, FR, ES, IT, RU, BG, TR; Briefsprache nach Sitzland des Empfängers** — Beleg: Tests `all_templates_render_in_all_languages`, `all_locales_complete_and_consistent`, `letter_language_follows_broker_country_unless_chosen` grün; `npm run check:i18n` 8×594 Schlüssel (2026-11-30)
- [x] **M1.8 IMAP-Abruf gegen echtes Postfach testen** — Beleg: Live-Lauf 2026-11-30 mit Gmail (`crates/core/tests/live_mail.rs`, `cargo test -p four04me-core --test live_mail -- --ignored`; Passwort aus Vaultwarden „404ME Gmail App-Passwort“ nur per Umgebung): Login an imap.gmail.com:993, Mail nach 8 s gefunden, als `mail_received` am Fall abgelegt, zweiter Abruf findet nichts neu. Zweiter Lauf (Anfrage 404ME-LYYJA7): echte Antwort eines fremden Kontos (impulscheck@frigew.ski über mail.frigew.ski:587, In-Reply-To der Anfrage) nach 8 s abgerufen, dem Fall zugeordnet und als „bestätigt“ vorgeschlagen, ohne Dublette. Protokollablauf zusätzlich belegt durch Test `e2e_tests::send_and_fetch_reply_end_to_end` (IMAPS gegen lokalen Server: Login, EXAMINE, Größen zuerst, nur Antworten behalten, keine Doppelabrufe, UIDVALIDITY); echter Login braucht ein Konto von Damien
- [x] **M1.9 Desktop-App komplett gegen echte (Test-)Datenbank durchgeklickt** — Beleg: Funktionslauf 2026-11-30 (Übersicht, Fall, Katalog → Antrag, Als versendet markieren, Profil bearbeiten, Sprachwechsel DE/FR, Hilfe, Neustart mit erhaltenen Daten)
- [x] **M1.13 MCP-Server für eigene KI-Assistenten (lesen, Entwürfe, keine Sendung)** — Beleg: Tests `mcp::tests::*` 3/3 grün; Client-Lauf gegen Testdatenbank 2026-11-30 (Handshake, 11 Werkzeuge, Schutzregeln, `--read-only`)
- [x] **M1.14 Dashboard: wo gelistet, Fortschritt, Verlauf** — Beleg: [docs/DASHBOARD.md](docs/DASHBOARD.md), Test `dashboard_shows_only_evidenced_states` grün, Funktionslauf CLI und App 2026-11-30
  - [x] D1 Antwortklasse `NoData`, Ergebnis `deleted`/`no_data` beim Abschluss, Muster in 8 Sprachen — Tests `no_data_is_not_a_deletion`, `replies_in_all_letter_languages`
  - [x] D2 `ListingState`, `Engine::dashboard()` mit Verlauf aus Ereignissen (ohne neue Tabelle) — `crates/core/src/dashboard.rs`, Tests `evidence_decides_the_state`, `weeks_start_on_monday`
  - [x] D3 `404me dashboard [--json]`, `history`, `outcome`, `recheck` — Funktionslauf 2026-11-30
  - [x] D4 MCP-Werkzeug `get_dashboard` (auch `--read-only`) — Test `mcp::tests::*`, docs/MCP.md
  - [x] D5 App-Bildschirm Dashboard als Startbildschirm (Kennzahlen, SVG-Verlauf mit Tabelle und Tastaturbedienung, Broker-Tabelle, Verlauf) — Funktionslauf App 2026-11-30
  - [x] D6 Nachprüf-Erinnerung nach Löschung, Intervall 1–24 Monate (Standard 6) — `tick` meldet fällige Nachprüfungen; Einstellungen und `404me recheck`
  - [x] D7 Zustandszeile im Dossier, Doku, Funktionslauf (HTML-Export bewusst gestrichen, siehe docs/DASHBOARD.md)
  - [x] D8 Insight-Instrumente statt Flächendiagramm (Hinweis Damien 2026-11-30): Verlauf je Phase mit Kennzahlen, Status-Heatmap Datenhändler × Woche, drehbarer 3D-Antwortraum; Kern liefert je Broker eine Spur (`tracks`); Farbskala mit Farbsehschwäche-Prüfung validiert, jede Grafik mit Tabelle; Gestaltungssprache §6.8 — Commits 1a62a24, 0672b15; in der Vorschau bei 1440, 1100 und 640 px geprüft
- [x] **M1.11 Freigegebene Suchseiten im Katalog eintragen** — Beleg: Commit f649463; Nutzungsbedingungen und robots.txt der 7 Personensuch-Seiten geprüft (2026-11-30): Das Örtliche freigegeben und voreingestellt; 11880 (unklare Einwilligungsklausel), Radaris und Spokeo aus, je Seite in den Einstellungen oder mit `404me search --allow` zuschaltbar (Entscheidung Damien 2026-11-30); robots.txt gilt immer
- [x] **M1.12 Echter SMTP-Versand an eigenes Postfach** — Beleg: Live-Lauf 2026-11-30 mit Gmail (`crates/core/tests/live_mail.rs`, `cargo test -p four04me-core --test live_mail -- --ignored`; Passwort aus Vaultwarden „404ME Gmail App-Passwort“ nur per Umgebung): Login an smtp.gmail.com:465 (TLS), Anfrage 404ME-7U22N7 mit eigener Message-ID zugestellt. Protokollablauf zusätzlich belegt durch Test `e2e_tests::send_and_fetch_reply_end_to_end` (STARTTLS, AUTH erst nach TLS, Message-ID) und `smtp_refuses_a_certificate_for_another_host`; echter Versand braucht ein Konto von Damien

## M2 · Stabilität und Qualität · Gewicht 15 · erfüllt: 15

- [x] **M2.1 Rechtliche Leitplanken im Kern erzwungen** — Beleg: Tests `full_case_lifecycle`, `invalid_transitions_are_rejected`, `drafts_can_be_discarded_but_sent_letters_stay` grün
- [x] **M2.2 Migrationen der Datenbank** — Beleg: `store.rs` Migrationsliste mit Transaktion je Schritt, Tests `crates/core/tests/migrations.rs` (A4)
- [x] **M2.3 Netzwerkaufrufe ohne gehaltene DB-Sperre (App)** — Beleg: Versand, Antwortabruf, Suche und Katalog-Update in Vorbereiten/Netz/Abschluss geteilt (`Engine::prepare_send`/`deliver`/`finish_send` u. a.), Netzteil per `spawn_blocking` ohne Sperre (`app/src-tauri/src/commands.rs`); Schutz gegen Doppelversand, Test `send_is_split_and_guarded` grün
- [x] **M2.4 Fehlercodes statt englischer Fehlertexte im Kern** — Beleg: `Msg { code, args, text }` in `crates/core/src/error.rs` (Tests `display_keeps_the_english_text`, `uncoded_messages_have_only_a_kind`), App-Befehle liefern `{code, kind, args, message}`, Übersetzung über `errors.<code>` (`app/src/lib/format.ts`); `npm run check:i18n` prüft, dass jeder im Rust-Code verwendete Code einen Text hat (39 Codes, 8 Sprachen); Gegenprobe in der Vorschau 2026-11-30
- [x] **M2.5 Ersatz für `imap` 2.4 (Future-Incompat-Warnung imap-proto)** — Beleg: `imap` 3.0.0-alpha.15 mit rustls 0.23 und Zertifikatsprüfung über den System-Truststore (`rustls-platform-verifier`), native-tls entfernt; Build ohne Future-Incompat-Warnung. Restrisiko: `imap` 3 ist eine Vorabversion (offene Frage 7)

## M3 · Sicherheit und Datenschutz · Gewicht 15 · erfüllt: 15

- [x] **M3.1 Schlüssel im OS-Schlüsselbund, Passwörter nie in Dateien** — Beleg: `crates/core/src/secrets.rs`
- [x] **M3.2 Formular-Fenster ohne IPC, strikte CSP** — Beleg: `app/src-tauri/capabilities/main.json`, `tauri.conf.json`
- [x] **M3.3 Keine Telemetrie, Suche nur mit robots.txt und Freigabe** — Beleg: `crates/core/src/search.rs`
- [x] **M3.4 Katalog-Signaturschlüssel erzeugen und hinterlegen** — Beleg: Commit de92af2 (öffentlicher minisign-Schlüssel im Code); privater Schlüssel und Passwort als GitHub-Secrets `CATALOG_MINISIGN_KEY`/`CATALOG_MINISIGN_PASSWORD`, Sicherung in Vaultwarden (Entscheidung Damien 2026-11-30)
- [x] **M3.5 Sicherheits-Review** — Entscheidung Damien 2026-11-30: zuerst intern (Damien + Kollektiv agentischer Expert:innen), extern als Aufgabe im Repo. Intern belegt: Review 1 (Abschnitt 4a) und Review 2 mit fünf Blickwinkeln und Gegenprüfung (Abschnitt 4b in [docs/THREAT-MODEL.md](docs/THREAT-MODEL.md)): 21 Funde, kein „hoch“, 2 „mittel“ (Release-Pipeline) – alle 21 behoben (R19–R21 mit Commits de92af2 und f649463). Externes Review als GitHub-Issue ausgeschrieben. Statt Damiens eigener Durchsicht (Entscheidung Damien 2026-11-30): **Agenten-Arena 2026-12-01** (Abschnitt 4c): fünf Angreifer je Angriffsfläche mit Proof-of-Concept in Wegwerf-Kopien, je ein Skeptiker versucht jeden Fund zu widerlegen und wiederholt die Beweise; 9 Funde bestätigt, alle „niedrig“, kein „hoch“ – alle behoben mit Regressionstests (Commit 4ac48f3)
- [x] **M3.6 Bedrohungsmodell und Abhängigkeitsprüfung** — Beleg: docs/THREAT-MODEL.md (STRIDE mit Dateiverweisen), CI-Job „Security audit“ (`cargo audit`), SECURITY.md

## M4 · Tests und CI · Gewicht 10 · erfüllt: 10

- [x] **M4.1 Unit- und Integrationstests** — Beleg: `cargo test --workspace` 51/51 grün (2026-11-30), darunter Ende-zu-Ende-Mailtest gegen lokale SMTP/IMAP-Server
- [x] **M4.2 CI-Workflow (Katalog, Tests 3 OS, Clippy, App-Build)** — Beleg: `.github/workflows/ci.yml`
- [x] **M4.3 Erster grüner CI-Lauf auf GitHub** — Beleg: Katalog, Tests macOS/Windows/Ubuntu, App-Build grün (2026-11-30)
- [x] **M4.4 Rechte-Test für App-Befehle** — Beleg: Test `every_command_is_permitted` (jeder registrierte Befehl steht in `build.rs` und `capabilities/main.json`), läuft in CI; gefunden durch den Funktionslauf (Dashboard-Befehle fehlten)

## M5 · Release und Vertrieb · Gewicht 15 · erfüllt: 12 (M5.4 entfällt, 4 von 5)

- [x] **M5.1 Release-Workflow (CLI-Binaries, Installer, Katalog)** — Beleg: `.github/workflows/release.yml`
- [x] **M5.6 Release-Integrität: Prüfsummen, Herkunftsnachweis, reproduzierbare CLI** — Beleg: Job „Checksums and provenance“, docs/RELEASING.md „Verifying a release“ und „Reproducing a build“; am ersten Tag geprüft: Release-Lauf 46505822634 (Tag v1.0.0-alpha.1, Commit 746109d), siehe S4
- [x] **M5.2 Code-Signing** — Entscheidung Damien 2026-11-30: macOS mit vorhandener Developer ID (lokal, `scripts/release-macos.sh`, Beleg unter B4), Windows unsigniert
- [x] **M5.3 Erstes Release `v1.0.0-alpha.1`** — GO-1 durch Damien 2026-11-30 („Alpha-Release jetzt“); veröffentlicht 2026-11-30 22:27 UTC als Vorabversion, 17 Dateien: https://github.com/DamienDrash/404me/releases/tag/v1.0.0-alpha.1 (Belege A3, B4, S4). macOS-CLI-Jobs brauchten vier Neustarts (GitHub-Kapazität macOS arm64)
- [ ] 👤 **M5.5 Juristisches Review der übersetzten Vorlagen (FR, ES, IT, RU, BG, TR)** — maschinell übersetzt, siehe Offene Frage 5
- [x] **M5.4 Markenprüfung „404ME“ (DPMA/EUIPO) und Domain** — entfällt: Entscheidung Damien 2026-11-30, bewusst verzichtet

## M6 · Barrierefreiheit und Gestaltung · Gewicht 10 · erfüllt: 7,5

- [x] **M6.1 Logo/App-Icon aus Vorlage in 1024 px** — Beleg: `assets/app-icon.png`, `assets/logo-*.png`
- [x] **M6.2 Tastaturbedienung, Fokus, Kontrast, Hell/Dunkel** — Beleg: App-Bericht, `app/src/app.css`
- [ ] **M6.3 Test mit Screenreader (VoiceOver/NVDA)** — Protokoll in docs/ACCESSIBILITY.md
- [x] **M6.4 Barrierefreiheit vorbereitet** — Beleg: Fokus auf Überschrift bei Bildschirmwechsel, Diagramm als Wochen-Regler per Pfeiltasten (Funktionslauf 2026-11-30), Farbfelder unter `forced-colors`, `svelte-check --fail-on-warnings` 0 Warnungen; axe-core 4: 0 Verstöße auf allen 6 Bildschirmen, Fallansicht und Dialog in hell und dunkel; Tastaturdurchlauf (Skip-Link, Tab-Reihenfolge, sichtbarer Fokus überall, ⌘1–6/⌘B/⌘K, Esc schließt Dialog) – Vorschau `npm run preview:mock`, 2026-11-30; docs/ACCESSIBILITY.md

## M7 · Dokumentation · Gewicht 5 · erfüllt: 5

- [x] **M7.1 README, CONTRIBUTING, SECURITY, Katalog-, Organisations- und Release-Doku** — Beleg: Dateien im Repo
- [x] **M7.2 Rechtsrahmen mit Quellen** — Beleg: `docs/legal/`
- [x] **M7.3 README englisch, Lizenzhinweis mit Klarnamen, GitHub Sponsors** — Beleg: `README.md`, `NOTICE`, `LICENSE-MIT`, `.github/FUNDING.yml`; 2026-11-30 (Hinweis Damien): Abschnitt „Support 404ME“ im README (Commit b9ca878), Repo-Funktion „Sponsorships“ eingeschaltet (Sponsor-Knopf und Seitenbox sichtbar), 404ME im Sponsors-Profil (Beschreibung, alle 9 Stufen, hervorgehobenes Projekt; per GraphQL geprüft)
- [x] **M7.4 Nutzerhandbuch** — Beleg: docs/USER-GUIDE.md (S5)

## Bewusst nicht im Umfang

- CAPTCHA-Automatik, automatische Rechtsbewertung von Ablehnungen, Ausweis-Speicherung, Schadensersatzforderungen, zentraler Server (siehe Rechtsrahmen).
- PDF-Erzeugung (Briefe werden als Text gespeichert oder gedruckt).
