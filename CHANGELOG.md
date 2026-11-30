# Changelog

Alle nennenswerten Änderungen. Format nach [Keep a Changelog](https://keepachangelog.com/de/1.1.0/), Versionen nach [SemVer](https://semver.org/lang/de/).

## [Unreleased]

### Behoben (Funktionslauf 2026-11-30)
- Versendete Schreiben werden nicht mehr nachträglich umgeschrieben; Entwürfe nennen die Frist ab dem Tag, an dem der Text 404ME verlässt.
- Beschwerde und Dossier datieren Fristablauf und Antworten auf das tatsächliche Datum; Anlagen mit Dateinamen wie im Dossier.
- Dossier-Zeitstrahl lesbar; selbst verschickte .eml wird als Nachweis gespeichert.
- Kommandozeile: Kurz-IDs für `--profile`, ehrliche Meldung bei `found`, Hinweis bei `search` ohne Suchseiten.
- App: gesperrte Hauptknöpfe sind als inaktiv erkennbar.

### Hinzugefügt
- Rust-Kern `four04me-core`: Katalog (eingebettet, signierte Updates vorbereitet), Antragsvorlagen, verschlüsselte lokale Datenbank (SQLCipher, Schlüssel im OS-Schlüsselbund), SMTP-Versand, `.eml`-Entwürfe, IMAP-Abruf mit Zuordnung und Statusvorschlag, Fristen nach Art. 12 Abs. 3 DSGVO, Erinnerungen, Beschwerden nach Art. 77, Wiederfund, Suche (nur freigegebene Seiten, robots.txt), Beweis-Archiv und Dossier-Export.
- Rechtliche Leitplanken im Kern: ein offener Vorgang je Broker, neuer Antrag nur nach Wiederfund, Fristverlängerung max. 3 Monate, keine CAPTCHA-Automatik, keine automatische Rechtsbewertung, keine Ausweis-Speicherung.
- Kommandozeile `404me`.
- MCP-Server `404me mcp` (stdio, lokal): Fälle lesen, Entwürfe vorbereiten, Fristen prüfen – ohne Versand, Löschen oder Rechtsbewertung; `--read-only` (docs/MCP.md).
- Versionierung mit Reifegrad (pre-alpha, alpha, beta, stable) nach docs/VERSIONING.md; Anzeige in `404me --version` und in der App; Prüfung in CI und beim Release.
- Acht Sprachen (DE, EN, FR, ES, IT, RU, BG, TR) für Oberfläche, Kommandozeile und Schreiben. Schreiben gehen standardmäßig in der Sprache des Landes, in dem der Empfänger sitzt; je Profil wählbar. Übersetzte Vorlagen sind juristisch noch ungeprüft.
- Unterstützung über GitHub Sponsors; Lizenzhinweis mit Namen des Urhebers (NOTICE).
- Desktop-App (Tauri 2 + Svelte).
- Katalog: 48 Broker (DE, EU, GB, US) und 28 Aufsichtsbehörden, jeweils mit Quelle und Prüfdatum (CC0-1.0).
- Dokumentation: Konzept, Rechtsrahmen mit Recherchenotizen, Katalog-Leitfaden, Hinweise für Organisationen, Release-Prozess.
