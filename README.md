<p align="center">
  <img src="assets/logo-black.png#gh-light-mode-only" width="140" alt="404ME">
  <img src="assets/logo-white.png#gh-dark-mode-only" width="140" alt="404ME">
</p>

<h1 align="center">404ME – Person not found</h1>

<p align="center">
  Freie Software, mit der jede Person ihre Daten bei Datenbrokern, Adresshändlern und Personensuchdiensten löschen lassen kann –<br>
  lokal auf dem eigenen Gerät, ohne Abo, ohne Server, ohne Datensammlung.
</p>

<p align="center">
  <a href="#installation">Installation</a> ·
  <a href="#so-funktioniert-es">So funktioniert es</a> ·
  <a href="docs/recht/Rechtsrahmen.md">Rechtsrahmen</a> ·
  <a href="CONTRIBUTING.md">Mitmachen</a> ·
  <a href="#english">English</a>
</p>

---

## Was 404ME macht

1. **Katalog:** 48 geprüfte Datenbroker (Adresshandel, Auskunfteien, Verzeichnisse, Werbetechnik, US-Personensuchen) und 28 Datenschutzbehörden – offen, mit Quelle und Prüfdatum.
2. **Anträge:** Pro Broker ein Bündelantrag nach DSGVO – Widerspruch (Art. 21), Löschung (Art. 17), Sperrvermerk, Empfängerbenachrichtigung (Art. 19), optional Auskunft (Art. 15). Auskunfteien erhalten eine angepasste Fassung.
3. **Versand über dein eigenes Postfach** (SMTP) – oder als `.eml`-Entwurf, Brief oder mit dem Formular-Assistenten.
4. **Fristen:** Ein Monat ab Versand (Art. 12 Abs. 3), Verlängerung höchstens auf drei Monate, automatische Erinnerung, danach eine vorausgefüllte **Beschwerde bei deiner Datenschutzbehörde** (Art. 77).
5. **Antworten:** Abruf per IMAP, Zuordnung zum Vorgang, Vorschlag für den Status – du entscheidest.
6. **Beweise:** Versendete und empfangene Mails, Screenshots und ein Zeitstrahl, lokal verschlüsselt; Export als Beschwerde-Mappe (ZIP).
7. **Wiederfund:** Taucht ein Eintrag nach der Löschung wieder auf, ist ein neuer Antrag möglich.

## Was 404ME bewusst nicht macht

| Nicht | Warum |
|---|---|
| CAPTCHAs lösen, Bot-Schutz umgehen | Strafrechtlich ungeklärt (§ 202a StGB), wettbewerbsrechtlich riskant – und unnötig, weil Anträge formfrei per E-Mail gestellt werden können (Art. 12 Abs. 2 DSGVO) |
| Daten auf einem Server sammeln | Alles bleibt auf deinem Gerät, verschlüsselt (SQLCipher), Schlüssel im System-Schlüsselbund |
| Ablehnungen rechtlich bewerten | Das wäre Rechtsdienstleistung (§ 2 RDG). 404ME übergibt solche Fälle an dich, die Verbraucherzentrale oder eine Kanzlei |
| Ausweiskopien speichern | Meist unverhältnismäßig (Art. 12 Abs. 6, EDSA-Leitlinien 01/2022) |
| Schadensersatz fordern | Kopplung an Geldforderungen kann Anträge missbräuchlich machen (EuGH C-526/24) |
| Massenhaft wiederholen | Ein Antrag je Broker; neu erst nach belegtem Wiederfund |

Die Herleitung steht in [docs/recht/Rechtsrahmen.md](docs/recht/Rechtsrahmen.md). **404ME ist keine Rechtsberatung.**

## Installation

**Desktop-App** (macOS, Windows, Linux): Installer unter [Releases](https://github.com/DamienDrash/404me/releases).

**Kommandozeile** aus dem Quellcode (Rust ≥ 1.85):

```bash
cargo install --git https://github.com/DamienDrash/404me four04me-cli
```

## So funktioniert es

```bash
404me init                                   # verschlüsselte Datenbank anlegen
404me profile add                            # deine Angaben (bleiben lokal)
404me mail setup                             # dein Mailkonto (App-Passwort empfohlen)
404me request --category address-broker      # Entwürfe für alle Adresshändler
404me send --all-drafts                      # über dein Postfach versenden
404me status                                 # Übersicht, Fristen, nächste Schritte
404me tick                                   # Fristen prüfen, Erinnerungen/Beschwerden vorbereiten
```

Weitere Befehle: `404me --help`. Ohne Mailkonto: `404me draft <Ref>` erzeugt eine `.eml`-Datei, danach `404me mark-sent <Ref> --channel draft`.

## Für Organisationen

Vereine, Beratungsstellen, Familien und Unternehmen dürfen 404ME kostenlos nutzen, anpassen und weitergeben. Mehrere Profile und Vertretung mit Vollmacht sind eingebaut. Wer 404ME **für andere** betreibt, trägt eigene Pflichten – siehe [docs/ORGANISATIONEN.md](docs/ORGANISATIONEN.md).

## Projektaufbau

```text
crates/core   Rust-Bibliothek: Katalog, Vorlagen, verschlüsselte Datenbank, Mail, Fristen, Regeln
crates/cli    Kommandozeile `404me`
app/          Desktop-App (Tauri 2 + Svelte)
catalog/      Broker und Behörden als YAML (CC0-1.0)
templates/    Antragsvorlagen (de, en)
docs/         Konzept, Rechtsrahmen, Katalog-Leitfaden, Release-Prozess
```

## Lizenz

- Code: [MIT](LICENSE-MIT) **oder** [Apache-2.0](LICENSE-APACHE), nach deiner Wahl.
- Katalog (`catalog/`): [CC0-1.0](catalog/LICENSE) – gemeinfrei.

---

## English

**404ME – Person not found** is free, local-first software that helps anyone ask data brokers to delete their personal data under the GDPR: a verified broker catalog, ready-made request letters (Art. 21/17/19/15 GDPR), sending through your own mailbox, deadline tracking, reminders and pre-filled complaints to the data protection authority. Nothing leaves your device except the emails you send. No CAPTCHA solving, no automated legal argumentation, no ID storage. Code is MIT OR Apache-2.0, the catalog is CC0. Not legal advice.
