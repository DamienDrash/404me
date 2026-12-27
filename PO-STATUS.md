# PO-STATUS · 404ME

**Phase:** 2 (Umsetzung)
**Fortschritt:** 97,5 % (belegt, siehe ROADMAP.md)
**Roadmap-Status:** Erstfassung (2026-11-30) — Übernahme durch Damien steht aus
**Version:** 1.0.0-rc.3 (veröffentlicht 2026-12-27 als Vorabversion; davor 1.0.0-rc.2, veröffentlicht 2026-12-26, 1.0.0-rc.1 und 1.0.0-beta.1, veröffentlicht 2026-12-03 als Vorabversion)
**Reifegrad:** release candidate — Ziel: stable ≥ 1.0.0; Kriterien und Belege siehe ROADMAP „Reifegrad“, Schema in docs/VERSIONING.md
**Vertrieb:** in Entwicklung
**Plattformen:** macOS, Windows, Linux (Desktop + CLI)

---

## Freigaben und Entscheidungen von Damien

- 2026-11-30: Name „404ME – Person not found“, eigenes Logo; kostenlos nutz- und veränderbar für alle → Code MIT OR Apache-2.0, Katalog CC0; Repo sofort öffentlich; Ordner `~/Projects/404me`; Ziel „production ready“.
- 2026-11-30: Versionierung nach SemVer mit Reifegrad (pre-alpha → alpha → beta → stable); Ziel stable ab 1.0.0, jeder Stufenwechsel nur mit Beleg.
- 2026-11-30: MCP-Server (`404me mcp`) bauen – ja; keine eingebauten LLM-Anbieter, kein ACP.
- 2026-11-30: Dashboard umsetzen mit den Defaults der Fragen 7–9: Nachprüfung nach 6 Monaten (einstellbar), Dashboard als Startbildschirm, „nicht gelistet“ zählt als Fortschritt („Bitte alles umsetzen was du umsetzen kannst bis stable“).
- 2026-11-30: README komplett englisch; Lizenzhinweis „© 2026 Damien Frigewski and the 404ME contributors“; Sponsoring über GitHub Sponsors (DamienDrash); Software in 8 Sprachen: DE, EN, FR, ES, IT, RU, BG, TR.

- 2026-11-30 (Antwort auf Offene Frage 3 und Restpunkte): macOS-Download wird mit dem vorhandenen Developer-ID-Zertifikat signiert und notarisiert (lokal, wie bei Ferris IDEA); **Windows bleibt unsigniert** (kein kostenpflichtiges Zertifikat), SmartScreen-Hinweis wird dokumentiert. Windows-Tests in der vorhandenen UTM-VM. Sicherheits-Review (M3.5) zuerst intern durch Damien und ein Kollektiv agentischer Expert:innen, extern als Aufgabe im Repo (Issue). Testabend B2/B6 heute Abend. S2 statt ≥ 4 Wochen durch interne Testläufe verkürzen. **GO-1, wenn alle Kriterien erfüllt sind.**
- 2026-11-30: Katalog-Schlüssel als GitHub-Secret mit Sicherung in Vaultwarden (Frage 2); Markenprüfung entfällt (Frage 4); Suchseiten nur nach AGB-Prüfung, unklare Seiten aus und zuschaltbar (Frage 8); Vorlagen „so gut wie möglich“ aus belegten Musterbriefen, Quellen im Repo archiviert, offenes Issue für Jurist:innen, bis dahin keine Rechtsberatung (Frage 5, Issue #7); Agenten-Arena statt eigener Sicherheitsdurchsicht; S2 mit 7 manuellen CI-Läufen und nächtlichem Wächter; Dependabot-PRs einzeln mit Probelauf.
- 2026-11-30: **GO-1** – Damien: „Alpha-Release jetzt“. Alle alpha-Kriterien A1–A6 belegt; Release `v1.0.0-alpha.1` (Reifegrad alpha) wird getaggt, vor dem Veröffentlichen Installer aus dem Tag-Entwurf auf allen drei Systemen erneut gestartet.

- 2026-12-01: Der Agent merged jeden PR selbst, sobald alle Checks grün sind (Admin-Merge, `--squash`) – Generalvollmacht für das Projektziel. Cline-Marketplace erst ab stable; bis dahin Installationstest mit simulierten Nutzern (Einsteiger, Fortgeschritten, Profi). Testabdeckung über 80 %.
- 2026-12-02: **Merge über `/ship` und GitHub-Auto-Merge statt Admin-Merge** (ersetzt die Zeile davor beim Weg, nicht bei der Vollmacht). Jeder PR bekommt Auto-Merge (Squash), aber erst nachdem `/ship` ihn geprüft hat und die Funde behoben sind (PR #26 hatte Auto-Merge ab dem Öffnen und war schon gemerged, bevor der Review-Fix gepusht war); GitHub merged dann, sobald die sechs Pflicht-Checks grün und alle Konversationen aufgelöst sind. `/ship` prüft den PR in der Session und kümmert sich um rote Checks und Kommentare, merged aber nie selbst. Regel für main: kein Pflicht-Review mehr (0 Freigaben, kein Code-Owner-Review); Pflicht-Checks, Konversationen auflösen, kein Force-Push und kein Löschen bleiben. Repo: Auto-Merge an, Branch nach dem Merge löschen, „Update branch“ an. Preis: Scorecard-Wert für Code-Review/Branch-Protection sinkt.
- 2026-12-01: **Datenlecks vor stable**, „sofort komplett und vollständig im Goldstandard“ (Antwort auf Frage 9): wo, was, von welchem Unternehmen, dann die nächsten Schritte (Briefe Art. 15/17/82/77 und praktische Schritte) – ROADMAP M1.15.
- 2026-12-01 (Antwort auf Frage 10): HPI/Uni Bonn per Mail, „am besten aus der App heraus wegen der UX und der Immersion“; XposedOrNot optional mit Sicherheitshinweis; HIBP Pwned Passwords einbauen; bei HIBP wahlweise Ergebnisse übertragen und/oder einen kostenpflichtigen Schlüssel hinterlegen – ROADMAP M1.16.
- 2026-12-27: **rc.3.** VoiceOver-Runde RC/6 fand einen Fehler „hoch“ in rc.2 (Dashboard lädt mit genau einem Fall nicht); Damien: „merge PR #72 und veröffentliche rc.3“. Die 7 Tage zählen neu ab der Veröffentlichung.
- 2026-12-26: **rc.2 statt direkt 1.0.0.** Testrunde RC/1 fand fünf Fehler „hoch“; Damien: „veröffentliche rc.2 und warte die 7 Tage ab“.
- 2026-12-02: **Stufenkriterien angepasst, Weg zu stable freigegeben.** B1 (deutsche Vorlagen juristisch geprüft) und S1 (alle Briefsprachen geprüft) sind kein Gate mehr: Vorlagen bleiben als ungeprüft gekennzeichnet, keine Rechtsberatung, Issue #7 bleibt offen. B2 wird durch ≥ 3 interne Testrunden ersetzt (statt ≥ 10 Fälle von Testenden). B7 vor beta erneut prüfen, dann beta; danach rc und nach ≥ 7 Tagen grüner Nächte und 3 grünen internen Testrunden direkt 1.0.0 (S2). `imap` 3 als Vorabversion für stable akzeptiert (Frage 7). Screenreader-Test (B6) durch den Agenten: VoiceOver auf Damiens Mac, NVDA in der Windows-VM.

## Offene Fragen

1. **Roadmap übernehmen?** Erstfassung aus dem Aufbau am 2026-11-30. *Default:* übernehmen.
2. ~~**Katalog-Signaturschlüssel jetzt erzeugen?**~~ *Erledigt 2026-11-30 (M3.4).* Ohne Schlüssel sind Online-Katalog-Updates abgeschaltet (Nutzer bekommen neue Broker nur mit neuem Release). Ablauf in docs/RELEASING.md; Schlüssel gehört in Vaultwarden. *Default:* vor v0.1.0 erzeugen.
3. ~~**Code-Signing für macOS/Windows?**~~ *Entschieden 2026-11-30, siehe oben.* Ohne Signatur warnen Gatekeeper/SmartScreen; Apple Developer Program kostet jährlich. *Default:* v0.1.0 unsigniert als Vorabversion, Signatur vor v1.0.
4. ~~**Markenprüfung „404ME“?**~~ *Entfällt, Entscheidung Damien 2026-11-30.* Vor öffentlicher Bewerbung Register (DPMA, EUIPO) und Domain prüfen. *Default:* vor v1.0 prüfen.
5. **Juristisches Review der Vorlagen – wer?** CONTRIBUTING verlangt `legal-review` für `templates/`. Die Vorlagen in FR, ES, IT, RU, BG, TR sind maschinell übersetzt. Prüfpunkte: Vollmacht-Begriff (RU „доверенность“, TR „vekâletname“ klingen nach notarieller Vollmacht), RU „контролёр“ vs. „оператор“, Zitierweise RU/TR (keine amtliche Fassung), Vorbehalt Art. 21 Abs. 1 in FR/ES/IT nicht verengt. *Default:* Verbraucherzentrale oder Law Clinic für DE anfragen, für die übrigen Sprachen muttersprachliche Jurist:innen über die Community suchen; bis dahin als „ungeprüft“ kennzeichnen.
6. **„Broker“ auf Deutsch?** Die deutsche Oberfläche sagt „Datenhändler“. *Default:* so lassen.
7. ~~**`imap` 3 ist eine Vorabversion – für stable akzeptieren?**~~ *Akzeptiert 2026-12-02 (Damien: „ok“).* `imap` 3.0.0-alpha.15 bleibt, Version in `Cargo.lock` festgehalten; Restrisiko bei API-Änderungen.

8. ~~**Suchseiten freigeben (M1.11)?**~~ *Erledigt 2026-11-30, siehe ROADMAP M1.11.* Vorprüfung der robots.txt am 2026-11-30 für die Personensuch-/Verzeichnis-Broker im Katalog: *erlaubt* Such-/Eintragsseiten bei Das Örtliche (`dasoertliche.de`, robots.txt sperrt nichts), 11880 (`11880.com`, sperrt nur Formulare/PDF/AJAX) und Radaris (`radaris.de`); *gesperrt* bei Spokeo (`/search`) und BeenVerified (`/reports/`), also ausgeschlossen; Pipl sucht nur mit Konto. robots.txt allein reicht nicht – die Nutzungsbedingungen (automatisierte Abfragen) muss ein Maintainer prüfen und `robots_ok: true` setzen. *Default:* zuerst Das Örtliche und 11880 nach AGB-Prüfung, US-Anbieter nicht.

9. ~~**Datenlecks aufnehmen?**~~ *Entschieden 2026-12-01: vor stable, siehe oben und M1.15.* Vorschlag: Prüfung, ob die eigenen Adressen in bekannten Datenlecks stecken (Quelle Have I Been Pwned: Liste der Lecks frei, Abfrage pro E-Mail nur mit kostenpflichtigem Schlüssel des Nutzers, ab 4,39 $/Monat; Namensnennung nach CC BY 4.0), dazu je Leck die Folgebriefe (Auskunft Art. 15, Löschung Art. 17, Schadensersatz Art. 82, Beschwerde Art. 77) und praktische Schritte. Neue Briefe brauchen das juristische Review wie die übrigen Vorlagen. *Default:* nach stable als 1.1 planen, damit stable nicht wartet.

10. ~~**Kostenlose Lecksuche pro Adresse?**~~ *Entschieden 2026-12-01, siehe oben und M1.16.* HIBP verlangt für die Suche nach der eigenen Adresse einen bezahlten Schlüssel. Kostenlos ginge XposedOrNot (Adresse im Klartext an einen Einzelbetreiber in Indien, kein Angemessenheitsbeschluss) oder der Weg über HPI/Uni Bonn: Formular im Browser selbst abschicken, 404ME liest die Ergebnis-Mail per IMAP ein (braucht einmal Beispiel-Mails von Damien). *Default:* HPI/Uni-Bonn-Weg und Pwned Passwords bauen, XposedOrNot nur als ausgeschaltete Option mit Drittland-Einwilligung.

## ESKALIERT-Flags

- *(keine)*

## Abweichungen zwischen Plan und Code

- **Katalog im selben Repo.** Konzept §8 sah ein eigenes Katalog-Repo vor; umgesetzt als `catalog/` im Monorepo mit eigener CC0-Lizenz (einfachere Releases).
- **Keine PDF-Erzeugung.** Konzept §2 nannte typst/printpdf; umgesetzt als Text-/Druckausgabe.

## Tageslog

### 2026-11-30
- Rechtsrecherche (EU/DE) und Konzept erstellt; Projekt angelegt: Rust-Kern, CLI, Tauri-App, Katalog (48 Broker, 28 Behörden, quellengeprüft), Vorlagen de/en, Doku, CI/Release-Workflows. `cargo test` 20/20 grün, Clippy ohne Warnungen, App-Build grün.

- Mehrsprachigkeit: Kern (`crates/core/src/i18n.rs`, `locales/`), Kommandozeile (`--lang`, `FOUR04ME_LANG`), Vorlagen und App in 8 Sprachen; Briefsprache automatisch nach Sitzland des Empfängers, je Profil wählbar. README englisch, Lizenz mit Klarnamen, GitHub Sponsors. `cargo test` 23/23 grün, Clippy ohne Warnungen, `npm run build` und App-Build grün. Offen: Sichtprüfung der App in allen Sprachen (M1.9).

- Kompletter Funktionslauf (CLI und Desktop-App gegen isolierte Testdatenbank). Behoben: (1) nachträgliches „als versendet markieren“ schrieb den Brieftext um – Nachweis wich vom verschickten Schreiben ab; jetzt bleibt versendeter Text eingefroren, Entwürfe nennen die Frist ab Anzeige/Export; (2) Beschwerde-Zeitstrahl datierte Fristablauf und Antworten auf den Erfassungstag statt aufs echte Datum; (3) Anlagen in der Beschwerde mit internen Pfaden; (4) Dossier-Zeitstrahl war technisches JSON-Protokoll, jetzt lesbar plus Protokoll im Anhang; (5) selbst verschickte .eml fehlte als Nachweis; (6) `found` versprach neuen Antrag trotz offenem Fall; (7) `--profile` akzeptierte die angezeigte Kurz-ID nicht; (8) `search` ohne jede Ausgabe; (9) gesperrte Hauptknöpfe sahen aktiv aus. 24 Tests grün, Clippy sauber. Offen: echter SMTP/IMAP-Test (M1.8, M1.12), Suchseiten im Katalog (M1.11).

- Versionierung mit Reifegrad eingeführt (docs/VERSIONING.md, `scripts/check-version.sh` in CI); Stand: 0.1.0 pre-alpha, unveröffentlicht – neue Funktionen bleiben in `[Unreleased]`, da 0.1.0 nie getaggt wurde.
- MCP-Server `404me mcp`: 11 Werkzeuge (4 lesend), kein Versand/Löschen/Rechtsbewertung, Profile ohne Anschrift und Geburtsdatum; per Skript-Client und 3 Tests geprüft. Nicht geprüft: Anbindung an einen echten Client (Claude Desktop/Code) – braucht Eintrag in dessen Konfiguration.

- Repo-Auftritt nachgezogen (Hinweis Damien): GitHub-Beschreibung englisch, Topics bereinigt (unpassendes „incogni-nordvpn-value“ entfernt), Wiki aus; CONTRIBUTING, SECURITY, Issue-/PR-Vorlagen, CHANGELOG, docs/CATALOG, VERSIONING, RELEASING, ORGANISATIONS (umbenannt) englisch; CODE_OF_CONDUCT neu; Sponsoring sichtbar (Badge im README, `404me --help`, Issue-Auswahl); Reifegrad-Badge wird von `check-version.sh` geprüft. Bewusst deutsch: ROADMAP, PO-STATUS.
- Auf Wunsch auch Konzept und Rechtsrahmen englisch: docs/CONCEPT.md, docs/legal/LEGAL-FRAMEWORK.md, docs/legal/notes/* (umbenannt aus docs/KONZEPT.md, docs/recht/); alle Quellen-URLs unverändert (je Datei per Diff geprüft), Gesetzeszitate im Original mit englischer Wiedergabe. Deutsch geblieben: Musterbrief im Konzept (ist der echte Brieftext) und wörtliche Zitate. App-Link auf den Rechtsrahmen angepasst. Hinweis: englische Fassung ist eine Übersetzung, maßgeblich bleibt die juristische Prüfung (offene Frage 5).

- Auf Wunsch geplant: Dashboard mit „wo gelistet“, Fortschritt und Verlauf (docs/DASHBOARD.md, ROADMAP M1.14 mit D1–D7). Grundsatz: Status „gelistet“, „gelöscht“, „nicht gelistet“ nur mit gespeichertem Beleg (Fund oder Broker-Antwort), sonst „unbekannt“. Lücke gefunden: „keine Daten gespeichert“ und „gelöscht“ enden heute beide als *Completed* → D1. Gehört vor alpha (alle 1.0-Funktionen). Fortschritt 73 % → 70 %, weil M1 um ein offenes Paket wächst.

- „Bis stable“ umgesetzt, was ohne Damien geht:
  - **Dashboard (M1.14, D1–D7):** Startbildschirm, Zustände nur mit Beleg, Verlauf je Woche, Chronik, Nachprüfung; CLI `dashboard/history/outcome/recheck`; MCP `get_dashboard`.
  - **Alpha:** A4 (Migrationstest; dabei echten Fehler behoben: Absturz mitten in einer Migration konnte die DB unbrauchbar machen) und A5 (Hinweis auf ungeprüfte Vorlagen).
  - **Stabilität:**
    - M2.3: Netzwerk ohne DB-Sperre, Schutz gegen Doppelversand.
    - M2.5: IMAP über rustls.
    - `rust-version` 1.85 → 1.89, weil rusqlite und zip 1.89 brauchen.
  - **Sicherheit und Release:** Bedrohungsmodell, `cargo audit` in CI, Prüfsummen, Herkunftsnachweis, reproduzierbare CLI-Builds.
  - **Doku und Barrierefreiheit:** Nutzerhandbuch, Barrierefreiheit vorbereitet.
- **Funktionslauf CLI und App** gegen Testdatenbank mit nachgetragenen Sendedaten ab September. Gefunden und behoben:
  1. App: alle vier neuen Befehle von Tauri abgewiesen („not allowed“) – kein Build-Schritt fängt das. Jetzt Test `every_command_is_permitted` in CI.
  2. Verlauf begann erst am Erfassungstag, obwohl Versand nachgetragen auf September datiert war.
  3. Hinweis „ungeprüfte Vorlage … bevor du es sendest“ stand auch bei bereits versendeten Briefen.
  4. Herkunft des Ergebnisses blieb „aus der Antwort übernommen“, nachdem man es selbst geändert hatte.
  5. CLI: „Vorschlag: NoData“ unübersetzt, `tick` gab Listen als `["…"]` aus, „1 Monate“.
- Stand der Prüfungen: `cargo test --workspace` 42/42 grün, Clippy `-D warnings` sauber, `npm run build` 0 Fehler/0 Warnungen.
- Nicht prüfbar ohne Damien:
  - echter SMTP-/IMAP-Login (M1.8, M1.12),
  - erster Tag und damit Installer und Prüfsummen im echten Lauf (A3, S4),
  - Signaturen (M3.4, M5.2),
  - juristische Prüfung (B1, S1),
  - Markenprüfung (S3),
  - Testende (B2, B6).

- Designsprache aus vier Referenzaufnahmen festgelegt ([docs/DESIGN-LANGUAGE.md](docs/DESIGN-LANGUAGE.md), verbindlich) und die App umgebaut: Glas-Seitenleiste mit flüssigem Tab, Kontextleiste und ⌘B-Icon-Leiste; Seitenkopf mit Mono-Breadcrumb; Status-Pillen, Fristbalken, Tabs mit Zählern, „Braucht dich“-Warteschlange, Schritt-Zeitleisten; Glas-Dialoge, -Toasts und -Einrichtung; Erfolgs-Animation nach Versand/Anlegen. Schriften Manrope + JetBrains Mono lokal (Kyrillisch für RU/BG), Icons Lucide; Lizenztexte in `app/public/licenses/`. Kontraste und Diagrammpalette gegen die neuen Flächen geprüft (Validator grün). `npm run build` ohne Fehler/Warnungen von svelte-check, Sichtprüfung im Dunkelmodus mit Testdatenbank. Nicht geprüft: heller Modus und erzwungene Farben in der echten App, Screenreader (B6).
- B5 abgehakt: CI-Lauf 46439388440 komplett grün (der ältere Lauf 46434130314 scheiterte nur am fehlenden macOS-Runner).
- „Alles bis stable, inkl. Handtests ohne Damien“:
  - **UI-Handtests** in einer Browser-Vorschau mit erfundenen Beispieldaten (`npm run preview:mock`, nicht im Produktiv-Build): axe-core 0 Verstöße auf allen Bildschirmen, Fallansicht und Dialog, hell und dunkel (behoben: gleichnamige Such-Landmarks); Tastaturdurchlauf ohne Befund; schmale Breite 900 px geprüft. Nicht emulierbar: erzwungene Farben, reduzierte Bewegung – Regeln vorhanden, Sichtprüfung am echten System offen.
  - **M2.4 erledigt:** Fehler tragen stabile Codes; die App übersetzt per Code statt englische Sätze per Regex zu erkennen. `check:i18n` prüft alle 39 Codes in 8 Sprachen.
  - **Internes Sicherheits-Review** (Vorstufe zu M3.5): kein Befund „hoch“, 2 mittel (Entwurf per Statuswechsel als „versendet“ markierbar – auch durch einen KI-Assistenten; IMAP lud das ganze Postfach in den Speicher), 7 niedrig. Alle behoben mit Regressionstests, Übersicht in docs/THREAT-MODEL.md Abschnitt 4a.
  - **Ende-zu-Ende-Mailtest** gegen lokale SMTP-/IMAP-Server mit eigenem Zertifikat: Versand mit STARTTLS und Anmeldung, Antwortabruf, Zuordnung zum Fall, Newsletter verworfen, Übergroßes nur als Kopf. Fand eine eigene Regression (IMAP versuchte nur die erste Adresse, z. B. nur IPv6) – behoben. Der Lauf mit echtem Konto (A2/M1.8/M1.12) bleibt bei Damien.
  - `sha2 0.11.2` wurde zurückgezogen (yanked) und hätte das CI-Audit rot gemacht → 0.11.3.
  - **Release-Probelauf** vorbereitet: `release.yml` lässt sich von Hand starten, baut alles wie beim Tag, veröffentlicht nichts (Artefakte am Lauf). Intel-macOS-CLI wird jetzt auf dem Apple-Silicon-Runner gebaut (macos-13 eingestellt).
  - **Reproduzierbarkeit (S4) geprüft:** zwei CLI-Builds aus verschiedenen Verzeichnissen waren *nicht* gleich – das mitgebaute OpenSSL (SQLCipher) speichert seinen absoluten Build-Pfad. Behoben durch festen `CARGO_TARGET_DIR` in `release.yml` und in der Nachbau-Anleitung; danach bitgleich.
  - **Unabhängiger Linux-Nachbau (S4):** eigene Docker-VM (Lima `404me-docker`). Die Linux-CLI aus dem Release-Probelauf ist in `ubuntu:26.04` bitgleich nachgebaut; in `ubuntu:24.04` nicht (anderer GCC). Deshalb baut `release.yml` die Linux-CLI jetzt auf festem `ubuntu-26.04` statt `ubuntu-latest`.
  - **Installer aus dem Probelauf gestartet (A3):** macOS-DMG (universal, ad-hoc signiert) installiert und gestartet; Linux-.deb in einem amd64-Container installiert und unter Xvfb gestartet. Dabei gefunden und behoben: Auswahlfelder waren unter Linux unlesbar (natives weißes GTK-Feld mit heller Schrift). Windows-Installer nicht getestet (kein Windows hier).
  - **Windows (A3):** NSIS-Installer aus Probelauf 46478738667 in Damiens Windows-VM (UTM, Windows 11 ARM) als angemeldeter Nutzer installiert und gestartet; Einrichtung wird korrekt angezeigt, CLI ok.
  - **Echter Mail-Lauf (A2, M1.8, M1.12) erledigt:** Gmail-App-Passwort über sicheren Dialog direkt in Vaultwarden („404ME Gmail App-Passwort“). Live-Test `crates/core/tests/live_mail.rs` (standardmäßig ignoriert) schickte Anfrage 404ME-7U22N7 nur an Damiens eigene Adresse (`+404me-broker`), fand sie nach 8 s per IMAPS und ordnete sie dem Fall zu; zweiter Abruf ohne Dubletten. Zweiter Lauf mit Antwort eines fremden Kontos (impulscheck@frigew.ski, auf Damiens Hinweis): nach 8 s abgerufen, Fall 404ME-LYYJA7 zugeordnet, Vorschlag „bestätigt“. Nebenbefund: parallele tresor-mcp-Prozesse entwerten sich gegenseitig die `bw`-Sitzung (Vorschlag fürs Wissen).
  - Suchseiten (M1.11): robots.txt-Vorprüfung, Freigabe als offene Frage 8.
  - Stand: `cargo test --workspace` 51/51 grün, Clippy `-D warnings` sauber, svelte-check 0/0, `check:i18n` ok, `cargo audit` ohne Fehler.

- 2026-11-30 (Abend, „road to stable“):
  - Release-Lauf 46505822634 für `v1.0.0-alpha.1`: alle Jobs grün außer den beiden macOS-CLI-Jobs, die GitHub zweimal nach ~15 min ohne verfügbaren macOS-Runner abbrach (kein Codefehler; ebenso der macOS-Testjob im CI-Lauf auf `main` und im Dependabot-PR). Neu gestartet.
  - Dashboard: Insight-Instrumente (ROADMAP D8) nach Damiens Gestaltungshinweis, schmale Karten nachgebessert.
  - Sponsoring sichtbar gemacht (M7.3), Sponsors-Profil mit 404ME aktualisiert.
  - Vorlagen nach Musterbrief-Abgleich überarbeitet (P1–P13), Quellen archiviert, Issue #7 für juristische Mitarbeit.
  - R19–R21 behoben, Katalog-Schlüssel, Suchseiten mit AGB-Prüfung, nächtlicher CI-Wächter (Branch `next`, noch nicht auf `main`).
  - **Release v1.0.0-alpha.1 veröffentlicht** (22:27 UTC, Vorabversion): macOS-CLI-Jobs nach vier Neustarts gebaut; Installer aus dem Lauf auf Linux, Windows und macOS gestartet; Prüfsummen, Herkunftsnachweise und Katalogsignatur geprüft; signierte DMG ergänzt (ROADMAP M5.3, B4, S4).
  - README-Banner als SVG (`assets/banner.svg`).
  - Stand `next`: `cargo test --workspace` grün (Kern 32 + Engine 18 u. a.), Clippy sauber, `check:i18n` 8×752 Schlüssel.

### 2026-12-01
- README: Abschnitte Desktop-App, Kommandozeile und KI-Assistent (MCP), je mit Animation (`assets/demo/`, neu erzeugbar mit `scripts/demo/record.sh`); dabei gefunden und behoben: CLI-Tabellen mit Trennlinien, Hinweis „the Deutsch letter template“, Sortierung nach Groß-/Kleinschreibung, Mock zeigte „pre-alpha“.
- Eigene Gründe für den Widerspruch (Art. 21 Abs. 1) jetzt auch in der App (Broker-Katalog, aufklappbares Feld) und per MCP; Hinweis bei gesperrten Suchseiten sagt, wo man sie einschaltet.
- **Agenten-Arena (M3.5 erledigt):** 5 Angreifer, 5 Skeptiker, 9 bestätigte Funde, alle „niedrig“ – alle behoben (docs/THREAT-MODEL.md 4c, Commit 4ac48f3). Wichtigste: Assistent konnte einen erledigten Fall ohne Beleg auf „wieder aufgetaucht“ setzen; Absenderprüfung (R19) ließ sich mit einem Kommentar im From-Feld umgehen; Katalog-Korrekturen kamen online nie an (jetzt `catalog/VERSION`).
- Dependabot-PRs einzeln mit Release-Probelauf (Reihenfolge checkout, setup-node, download-artifact, attest-build-provenance, tauri-action).
- **Verbreitung:** im offiziellen MCP-Registry als `io.github.DamienDrash/404me` (1.0.0-alpha.1, MCP-Bundle `.mcpb` am Release, reproduzierbar). Badges für Scorecard, REUSE, MCP-Registry. PR bei TensorBlock/awesome-mcp-servers offen (#7494, Kategorie Security). Nicht eingereicht, weil Regeln es ausschließen: appcypher (archiviert), awesome-tauri (keine Apps mehr), Big-Ass Data Broker List (US-Fokus, Tool-PRs abgelehnt), pluja/awesome-privacy (≥ 6 Monate, stabile Version), Lissy93/awesome-privacy (stabil ≥ 4 Monate, nur von Menschen geschrieben). Cline-Marktplatz vorbereitet (`llms-install.md`, Logo 400×400), braucht Damiens Cline-Test und seine Entscheidung zum Häkchen „stable“. punkpeye/awesome-mcp-servers braucht vorher den Glama-Eintrag (Damiens Login).
- Scorecard 5.4: serde_with-Warnung behoben (3.25), SECURITY.md mit Meldeweg und Fristen.
- **Paketmanager:** Homebrew-Tap `damiendrash/tap` (Formel `four04me` für CLI/MCP, Cask `404me` für die notarisierte App) und Scoop-Bucket `DamienDrash/scoop-bucket` angelegt; Installation aus beiden auf echten Runnern grün (macOS arm64/Intel, Linux, Windows). winget-Manifest validiert, Installer still installiert – Einreichung bei microsoft/winget-pkgs vorbereitet, noch nicht gestellt. Erzeugt per Release mit `scripts/packaging/generate.py`, getestet im Workflow `Packages` (docs/PACKAGING.md).
- Dependabot: alle 5 Action-Updates einzeln mit Release-Probelauf gemergt.
- **CI-Serie S2(a):** 7 manuelle CI-Läufe in Folge grün (Linux, macOS, Windows, jeweils erster Versuch).
- **Scorecard (5.8 am Morgen):** Fuzzing (3 cargo-fuzz-Ziele, wöchentlich mit AddressSanitizer, lokal ~530.000 Eingaben ohne Absturz), Provenance-Datei an jedem Release (für alpha.1 nachgereicht und offline geprüft), `osv-scanner.toml` für die 12 dokumentierten Hinweise (CI gleicht mit `cargo audit` ab), Regelwerk für main (kein Force-Push/Löschen, PR mit Review und grüner CI; Admin ausgenommen). Beim Fuzzen gefunden: Absenderprüfung kompilierte ihre Muster bei jedem Aufruf (jetzt ~12× schneller). Wirkt nach Merge von PR #9 und dem nächsten Scorecard-Lauf.
- **Installer-Test** auf macOS (notarisierte DMG, Gatekeeper ok), Windows (NSIS still, Deinstallation) und Linux (deb, AppImage) mit Bildschirmfotos – alle drei zeigen die App. Unter Linux erscheint das Fenster ohne D-Bus-Sitzung erst nach ~25 s (GTK-Timeout); auf Desktops gibt es immer eine Sitzung.
- **Listen:** 10 weitere PRs offen (MobinX/awesome-mcp-list, habitoai/awesome-mcp-servers, awesome-rust-apps, awesome-rust-tools, KevinColemanInc/awesome-privacy, paulaime/awesome-privacy, awesome-svelte, awesome-cli-apps-in-a-csv, awesome-tauri-apps, bundestag/awesome-germany); 13 Listen nach ihren Regeln ausgelassen (Alter, Sterne, stabile Version, keine KI-PRs).
- Wartet auf Damien: Merge von PR #9 und #10 (das neue Regelwerk verlangt ein Review; den Admin-Merge habe ich bewusst nicht selbst gemacht), winget-Einreichung (Microsoft-CLA), OpenSSF-Best-Practices-Badge, Glama und Web-Formulare (mcpservers.org, mcp.so).
- Nicht erledigt, braucht Damien: Wiederholung des echten Mail-Laufs nach R21 – der Zugriff auf das App-Passwort in Vaultwarden wurde von der Rechteprüfung abgelehnt.

### 2026-12-01 (Nachmittag)
- **OpenSSF Best Practices „passing“** (Projekt 17349, alle Kriterien mit Beleg); Badge in der README; Testregel in CONTRIBUTING.md. Scorecard 5,8 → 7,1; osv-scanner-Ausnahmen jetzt auch für `fuzz/Cargo.lock`.
- **Testabdeckung** gemessen und ausgebaut: 68,6 % → 93,2 % der Zeilen (Kern 95 %, `mcp.rs` 99 %, CLI `main.rs` 76 %); CI-Job „Test coverage“ (cargo-llvm-cov). Die neuen Tests fanden 3 Fehler, behoben: `status --profile <Kurz-ID>` zeigte 0 Fälle; `request` versuchte einen Broker doppelt; robots.txt wurde ohne Port der Seite geholt.
- **Installationstest mit drei simulierten Nutzern** (Einsteiger, Fortgeschritten, Profi; Sandbox, Testdaten, keine Mail): alle drei richteten den MCP-Server allein aus README und llms-install.md ein; Netz-Behauptung bestätigt (keine Verbindung, auch unter Netzsperre); Prüfsummen, Provenance und MCP-Bundle stimmen. Doku-Lücken behoben (PR #15). Fehler im Produkt gefunden, behoben in PR #20: Erinnerung/Beschwerde/Identitätsantwort ließen sich für nie versandte Anträge erzeugen (Briefe mit unwahren Aussagen); MCP-Server beendet sich bei ungültigem UTF-8; Linux-Programm braucht glibc ≥ 2.39 (läuft nicht auf Debian 12/Ubuntu 22.04); `.mcpb` nicht aus dem Tag gebaut; Datenbankdatei 0644.
- **Glama:** freigegeben, beansprucht, Dockerfile hinterlegt, Build-Test grün, Bewertung B; Container-Image `packaging/docker` mit CI-Handshake-Test. Danach Eintrag in punkpeye/awesome-mcp-servers beantragt (#21305).
- Merges heute: #11–#20.

### 2026-12-01 (Abend)
- **Datenlecks (M1.15)**: Leck-Liste von Have I Been Pwned (≈ 1.000 Lecks, CC BY 4.0, ohne persönliche Daten geladen); drei Wege zum eigenen Leck – genannte Dienste (lokal), Postfach-Absender (nur Umschläge der neuesten 20.000 Mails, lesend), HIBP-Kontosuche nur mit eigenem Schlüssel und Einwilligung. Je Leck: was geleakt wurde (in 8 Sprachen), welches Unternehmen, Schritte nach Datenart, Briefe als normale Fälle (Fristen, Erinnerung, Dossier). Schutzregeln: Auskunftsantrag nennt nie Geld (EuGH C-526/24), Schadensersatz nur als eigener Brief für ein bestätigtes Leck nach versandtem Antrag, nie für Vollmacht-Profile (RDG), nie im Sammelversand. CLI `404me leaks`, MCP-Werkzeuge, App-Bildschirm „Datenlecks“. Neue Briefe in `docs/legal/TEMPLATE-SOURCES.md` 2.8–2.10, brauchen das juristische Review (Issue #7). Echte HIBP-Suche braucht Damiens eigenen Schlüssel – nur gegen einen nachgebauten Server getestet.

### 2026-12-01 (Datenleck-Briefe)
- **Leck-Briefe abgeglichen wie die übrigen Vorlagen** (Issue #7): 22 neue Quellen archiviert (SHA-256, Wayback, Lizenz; 17 als Kopie im Repo) – EDPB-Leitlinien 9/2022 und 01/2021 zu Datenpannen, Musterbrief von datenanfragen.de nach einem Datenleck, ICO, Verbraucherzentralen, Stiftung Warentest, die amtlichen Texte von EuGH C-300/21, C-340/21, C-456/22, C-687/21, C-741/21, C-590/22, C-200/23, C-526/24 und BGH VI ZR 10/24. Vorschläge P14–P24 übernommen (Art und Ursache des Vorfalls, Schutzempfehlungen, Ausnahme nach Art. 34 Abs. 3, spätere Erkenntnisse, Art.-15-Liste wie `access`, Dokumentation Art. 33 Abs. 5 in der Beschwerde). Fehler gefunden und behoben: Art. 82 Abs. 3 war im deutschen Schadensersatzbrief sinngemäß falsch wiedergegeben. Nicht abgleichbar: Mustertext der Stiftung Warentest (Serverfehler), Brief-Tool der Verbraucherzentralen.
- **Kostenlose HIBP-Alternativen geprüft:** XposedOrNot (kostenlos, ohne Schlüssel, aber Klartext-Adresse an Einzelperson in Indien), LeakCheck (UK), HPI und Uni Bonn (keine API; Bonn sperrt `/submit.php` per robots.txt, HPI erkennt automatisierte Anfragen – kein eigener Client). Entscheidung zu Einbau steht aus (Damien).

### 2026-12-01 (Kostenlose Lecksuche, M1.16)
- **Gebaut:** Passwort-Prüfung (Pwned Passwords, nur 5 Zeichen des SHA-1-Hashes, gepolsterte Antwort, nichts gespeichert); HPI- und Uni-Bonn-Checker öffnen sich im Formularfenster der App, die Person schickt selbst ab, 404ME holt die Ergebnis-Mails per IMAP (Server wählt nur Mails von hpi.de, uni-bonn.de, identeco.de, haveibeenpwned.com; lesend) und liest sie; Treffer werden der HIBP-Liste zugeordnet und nur bei vom Mail-Anbieter bestätigtem Absender als bestätigt erfasst. HIBP: kostenlose Website-Suche im Formularfenster, Ergebnis kopieren, 404ME findet die Lecknamen und erfasst nur die angehakten; Benachrichtigungs-Mails werden mit abgeholt; eigener Schlüssel bleibt. XposedOrNot nur nach eigener Einwilligung (Klartext, Indien), widerrufbar. CLI `leaks service|results|import|password|xon`, `leaks check --results/--xon`; MCP nur `leak_check_results` (lesend, kein Passwort, kein Netz).
- **Format der HPI-Mail** aus einer echten Ergebnis-Mail in Damiens Postfach von 2018 übernommen (nur der Aufbau, keine Inhalte im Repo; Testdaten synthetisch). Das HPI hat inzwischen eine neue Seite (ilc.hpi.de); ob das Mail-Format gleich blieb, zeigt erst eine neue Ergebnis-Mail – der Parser fällt sonst auf den Abgleich der Lecknamen zurück. Das Format der Uni-Bonn-Mail ist nicht veröffentlicht: dort nur Abgleich der Lecknamen und Domains.
- **Live geprüft:** Pwned Passwords („password“ 52.373.976-mal, zufälliges Passwort 0-mal); XposedOrNot mit test@example.com: 215 Lecks, 202 der HIBP-Liste zugeordnet, 13 ohne Firma angezeigt. Nicht live geprüft: Abholen echter HPI/Bonn-Ergebnis-Mails per IMAP (braucht eine neue Prüfung durch Damien).

### 2026-12-03 (B2: interne Testrunden)
- B2/1 Agenten-Testlauf der CLI-Kernabläufe in einem isolierten Test-Home: 3 Fehler „hoch“ (Beschwerde an die Behörde eines anderen Bundeslands, wenn das Profil kein Bundesland hat; Daten und Fristen in UTC statt Ortszeit; Absturz bei geschlossener Pipe), dazu mittlere und niedrige Funde. Hoch und drei mittlere behoben in PR #33 mit Regressionstest, übrige als Issues #34–#37.
- B2/2 Installer-Test: `installers.yml` kann jetzt Installer eines Release-Probelaufs prüfen (PR #32); Probelauf von `main` auf macOS, Windows und Linux grün, Bildschirmfotos zeigen die laufende App.
- B2/3 Screenreader- und Bedienungsrunde = B6 (2026-12-02).
- Damit ist B2 erfüllt, sobald PR #33 gemergt ist. Protokoll: docs/TEST-ROUNDS.md.

### 2026-12-03 (Wechsel auf beta vorbereitet)
- B7 vor beta erneut geprüft: kein offener Fehler „hoch“ (Belege in ROADMAP B7). Damit sind B1–B7 erfüllt.
- Version auf `1.0.0-beta.1` gehoben (Cargo, App, CLI-Abhängigkeit, README-Status und Abzeichen, CHANGELOG-Abschnitt), `scripts/check-version.sh v1.0.0-beta.1` grün. Nächste Schritte nach dem Merge: Tag `v1.0.0-beta.1`, signierte macOS-DMG mit `scripts/release-macos.sh --upload`, Release veröffentlichen, Paketmanifeste und llms-install.md auf die neue Version, Glama-Release (Aufgabe A).

### 2026-12-03 (Wechsel auf release candidate vorbereitet)
- Alle Funde aus B2/1 behoben: #34 (PR #39), #35 (PR #40), #36 (PR #44), #37 (PR #45). Offen sind nur #7 und #1 (Community, kein Fehler).
- B7 erneut geprüft: kein offener Fehler „hoch“.
- Version auf `1.0.0-rc.1` gehoben (Cargo, App, CLI-Abhängigkeit, README-Status und Abzeichen, CHANGELOG-Abschnitt). Ab dem Release zählt S2: ≥ 7 Tage rc ohne kritischen Fehler, nächtliche CI jeden Tag grün, drei interne Testrunden auf rc.1.

### 2026-12-03 (Verbreitung auf rc.1)
- Glama: Release 0.1.3 aus Commit 24d516d mit dem geprüften Linux-Programm von v1.0.0-rc.1 (Build-Test grün, Boost aus).
- winget: Einreichung gestellt, microsoft/winget-pkgs#496214 (`DamienDrash.404ME` 1.0.0-rc.1); CLA von Damien unterschrieben, Prüfung durch Microsoft läuft.

### 2026-12-06 (Listen)
- **MobinX/awesome-mcp-list:** 404ME am 2026-12-04 vom Maintainer aufgenommen (Commit c613b92, Abschnitt „Legal & Compliance“; unser PR #1603 dafür geschlossen). README zeigt jetzt ein Badge dafür.
- **ghcr.io:** Image `1.0.0-rc.1` neu als Einzel-Manifest veröffentlicht (#50); Paketseite zeigt Beschreibung, kein `unknown/unknown` mehr.

## WORKER-ENDE

- *(kein Watchdog — App-Projekt)*
