# Versionierung und Reifegrad

404ME nutzt [Semantic Versioning 2.0.0](https://semver.org/lang/de/). Jede Version hat genau einen **Reifegrad**. Er ergibt sich aus der Versionsnummer, damit Nummer und Reifegrad nie auseinanderlaufen. Angezeigt wird er in App, Kommandozeile (`404me --version`), README und PO-STATUS.

| Reifegrad | Versionen | Bedeutung |
|---|---|---|
| **pre-alpha** | `0.y.z` | In Entwicklung. Funktionen und Datenformat können sich ohne Übergang ändern. Nicht für echte Fälle gedacht. |
| **alpha** | `1.0.0-alpha.N` | Alle Funktionen für 1.0 sind vorhanden und laufen Ende zu Ende. Für Testerinnen und Tester mit echten Fällen, Fehler sind zu erwarten. |
| **beta** | `1.0.0-beta.N` | Funktionsstopp: nur noch Fehlerbehebungen. Rechtlich geprüfte deutsche Vorlagen, signierte Installer. |
| **release candidate** | `1.0.0-rc.N` | Kandidat für stable. Ändert sich nur bei kritischen Fehlern. |
| **stable** | `1.0.0` und höher | Für alle empfohlen. Danach gilt SemVer streng: inkompatible Änderung → neue Hauptversion. |

Die Reihenfolge ist auch nach SemVer korrekt: `0.9.3 < 1.0.0-alpha.1 < 1.0.0-beta.1 < 1.0.0-rc.1 < 1.0.0`.

Innerhalb von pre-alpha steigt die **Minor**-Stelle bei neuen Funktionen oder geändertem Datenformat (`0.1.0 → 0.2.0`), die **Patch**-Stelle bei reinen Fehlerbehebungen (`0.2.0 → 0.2.1`).

## Wo die Version steht

Eine Quelle: `[workspace.package] version` in `Cargo.toml`. Kern, Kommandozeile und App erben sie; die Desktop-App übernimmt sie von dort (in `tauri.conf.json` steht bewusst keine). Zusätzlich müssen übereinstimmen:

- `app/package.json` → `version`
- `crates/cli/Cargo.toml` → Abhängigkeit `four04me-core = { version = … }`
- `PO-STATUS.md` → Zeile `**Version:**`
- `CHANGELOG.md` → Abschnitt `[Unreleased]` oder `[<version>]`
- Git-Tag beim Release: `v<version>`

`scripts/check-version.sh` prüft das in jeder CI-Ausführung und beim Release-Tag.

## Stufenwechsel – nur mit Beleg

Ein Wechsel des Reifegrads ist erst erlaubt, wenn **alle** Kriterien der Zielstufe erfüllt und in `ROADMAP.md` mit Beleg (Test, CI-Lauf, Protokoll, Datum) abgehakt sind. Die Kriterien stehen dort im Abschnitt „Reifegrad“. Ohne Beleg kein Haken, ohne alle Haken kein Wechsel.

### Kriterien für alpha (`1.0.0-alpha.1`)

1. Alle Kernabläufe laufen Ende zu Ende in Kommandozeile und App (dokumentierter Funktionslauf).
2. Echter Versand über SMTP und Abruf über IMAP mit einem echten Postfach getestet.
3. Installer für macOS, Windows und Linux vom Release-Workflow gebaut und auf jedem System gestartet.
4. Automatischer Test für Datenbank-Migrationen (alte Datenbank öffnet ohne Datenverlust).
5. Nicht juristisch geprüfte Vorlagen sind in App und Kommandozeile als solche gekennzeichnet.
6. Versionsprüfung läuft in CI.

### Kriterien für beta (`1.0.0-beta.1`)

1. Alle alpha-Kriterien.
2. Deutsche Vorlagen juristisch geprüft (schriftliche Rückmeldung archiviert).
3. Mindestens 10 echte Fälle von Testerinnen und Testern abgeschlossen, Rückmeldungen als Issues erfasst.
4. Katalog: jeder Eintrag in den letzten 6 Monaten geprüft; Signaturschlüssel erzeugt, Online-Updates aktiv.
5. Installer für macOS und Windows signiert.
6. Sicherheitsprüfung: dokumentiertes Bedrohungsmodell und `cargo audit` ohne offene Funde in CI.
7. Test mit Screenreader (VoiceOver und NVDA).
8. Kein offener Fehler mit Schweregrad „hoch“.

### Kriterien für stable (`1.0.0`)

1. Alle beta-Kriterien.
2. Vorlagen in allen angebotenen Briefsprachen juristisch geprüft. Ungeprüfte Sprachen werden für Schreiben nicht angeboten.
3. Mindestens 4 Wochen beta bzw. release candidate ohne kritischen Fehler.
4. Markenprüfung „404ME“ abgeschlossen.
5. Release reproduzierbar gebaut, signiert, Prüfsummen veröffentlicht.
6. Nutzerdokumentation vollständig.
