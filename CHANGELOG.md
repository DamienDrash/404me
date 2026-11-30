# Changelog

Alle nennenswerten Änderungen. Format nach [Keep a Changelog](https://keepachangelog.com/de/1.1.0/), Versionen nach [SemVer](https://semver.org/lang/de/).

## [Unreleased]

### Hinzugefügt
- Rust-Kern `four04me-core`: Katalog (eingebettet, signierte Updates vorbereitet), Antragsvorlagen de/en, verschlüsselte lokale Datenbank (SQLCipher, Schlüssel im OS-Schlüsselbund), SMTP-Versand, `.eml`-Entwürfe, IMAP-Abruf mit Zuordnung und Statusvorschlag, Fristen nach Art. 12 Abs. 3 DSGVO, Erinnerungen, Beschwerden nach Art. 77, Wiederfund, Suche (nur freigegebene Seiten, robots.txt), Beweis-Archiv und Dossier-Export.
- Rechtliche Leitplanken im Kern: ein offener Vorgang je Broker, neuer Antrag nur nach Wiederfund, Fristverlängerung max. 3 Monate, keine CAPTCHA-Automatik, keine automatische Rechtsbewertung, keine Ausweis-Speicherung.
- Kommandozeile `404me`.
- Desktop-App (Tauri 2 + Svelte).
- Katalog: 48 Broker (DE, EU, GB, US) und 28 Aufsichtsbehörden, jeweils mit Quelle und Prüfdatum (CC0-1.0).
- Dokumentation: Konzept, Rechtsrahmen mit Recherchenotizen, Katalog-Leitfaden, Hinweise für Organisationen, Release-Prozess.
