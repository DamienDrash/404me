# PO-STATUS · 404ME

**Phase:** 2 (Umsetzung)
**Fortschritt:** 64 % (belegt, siehe ROADMAP.md)
**Roadmap-Status:** Erstfassung (2026-11-30) — Übernahme durch Damien steht aus
**Version:** 0.1.0 (unveröffentlicht)
**Vertrieb:** in Entwicklung
**Plattformen:** macOS, Windows, Linux (Desktop + CLI)

---

## Freigaben und Entscheidungen von Damien

- 2026-11-30: Name „404ME – Person not found“, eigenes Logo; kostenlos nutz- und veränderbar für alle → Code MIT OR Apache-2.0, Katalog CC0; Repo sofort öffentlich; Ordner `~/Projects/404me`; Ziel „production ready“.

## Offene Fragen

1. **Roadmap übernehmen?** Erstfassung aus dem Aufbau am 2026-11-30. *Default:* übernehmen.
2. **Katalog-Signaturschlüssel jetzt erzeugen?** Ohne Schlüssel sind Online-Katalog-Updates abgeschaltet (Nutzer bekommen neue Broker nur mit neuem Release). Ablauf in docs/RELEASING.md; Schlüssel gehört in Vaultwarden. *Default:* vor v0.1.0 erzeugen.
3. **Code-Signing für macOS/Windows?** Ohne Signatur warnen Gatekeeper/SmartScreen; Apple Developer Program kostet jährlich. *Default:* v0.1.0 unsigniert als Vorabversion, Signatur vor v1.0.
4. **Markenprüfung „404ME“?** Vor öffentlicher Bewerbung Register (DPMA, EUIPO) und Domain prüfen. *Default:* vor v1.0 prüfen.
5. **Juristisches Review der Vorlagen – wer?** CONTRIBUTING verlangt `legal-review` für `templates/`. *Default:* Verbraucherzentrale oder Law Clinic anfragen, bis dahin als „ungeprüft“ kennzeichnen.

## ESKALIERT-Flags

- *(keine)*

## Abweichungen zwischen Plan und Code

- **Katalog im selben Repo.** Konzept §8 sah ein eigenes Katalog-Repo vor; umgesetzt als `catalog/` im Monorepo mit eigener CC0-Lizenz (einfachere Releases).
- **Keine PDF-Erzeugung.** Konzept §2 nannte typst/printpdf; umgesetzt als Text-/Druckausgabe.

## Tageslog

### 2026-11-30
- Rechtsrecherche (EU/DE) und Konzept erstellt; Projekt angelegt: Rust-Kern, CLI, Tauri-App, Katalog (48 Broker, 28 Behörden, quellengeprüft), Vorlagen de/en, Doku, CI/Release-Workflows. `cargo test` 20/20 grün, Clippy ohne Warnungen, App-Build grün.

## WORKER-ENDE

- *(kein Watchdog — App-Projekt)*
