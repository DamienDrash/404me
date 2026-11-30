# Konzept: 404ME – Person not found

**Name:** 404ME – Person not found (Marke vor öffentlichem Launch in DPMA/EUIPO prüfen)
**Lizenz:** Code MIT OR Apache-2.0, Katalog CC0-1.0 – frei nutzbar und veränderbar für Privatpersonen und Organisationen
**Stand:** 30.11.2026 · **Grundlage:** `reports/Rechtsrahmen Datenbroker Löschdienst.md`
**Hinweis:** Das Konzept setzt die Rechtsrecherche technisch um. Es ist keine Rechtsberatung. Vor einem gehosteten oder bezahlten Betrieb muss es anwaltlich geprüft werden.

---

## 1. Ziel und Abgrenzung

**Ziel:** Mit einer lokal laufenden App sollen Menschen in der EU, mit Schwerpunkt Deutschland, Datenbroker und Adresshändler mit wenigen Klicks zur Löschung auffordern können und dabei bis zur Erledigung begleitet werden: Antrag, Frist, Erinnerung, Beschwerde, Wiederfund.

**Leitidee aus dem Recht:** Der Nutzer ist Absender, das Tool ist Werkzeug. Daraus folgt:

- Auf die Nutzer ist die Haushaltsausnahme anwendbar, das Projekt selbst wird nicht Verantwortlicher.
- Wie bei Smartlaw liegt ein Generator vor und keine Rechtsdienstleistung.
- Es entsteht kein zentraler Datenbestand.

### Nicht-Ziele (bewusst und im Code erzwungen)

| Nicht-Ziel | Grund (Bericht, Designempfehlung #) |
|---|---|
| CAPTCHA-Solver, Fingerprint-Spoofing, Proxy-Rotation | § 202a StGB ungeklärt, UWG, § 202c bei Verbreitung (#3) |
| Zentraler Server mit Nutzerdaten (im Kernprojekt) | Verantwortlichenrolle, DSFA, DGA-Frage (#1, #12) |
| Ablehnungen automatisch rechtlich bewerten oder Gegenargumente erzeugen | Einzelfallprüfung nach § 2 Abs. 1 RDG (#11) |
| Schadensersatzforderungen oder Vergleichsangebote | Missbrauchsrisiko nach EuGH C-526/24 (#9) |
| Ausweise speichern oder hochladen | Art. 12 Abs. 6, EDPB 01/2022 Abschn. 3.3 (#6) |
| Massenhafte Wiederholungsanträge ohne Anlass | Art. 12 Abs. 5 (#9) |

---

## 2. Architektur

```mermaid
flowchart LR
  subgraph Nutzer-Gerät
    UI[Desktop-App<br/>Tauri + Web-UI] --> Core[Core-Bibliothek<br/>Rust]
    Core --> DB[(Lokale DB<br/>SQLite, verschlüsselt)]
    Core --> Mail[Mail-Adapter<br/>SMTP/IMAP oder Entwurf]
    Core --> WV[Eingebetteter Browser<br/>Formular-Assistent]
    Core --> Search[Such-Modul<br/>optional]
    CLI[CLI] --> Core
  end
  Repo[(Broker-Datenbank<br/>eigenes GitHub-Repo, YAML)] -- signierter Release-Download --> Core
  Mail --> Broker[Datenbroker]
  Core -- vorausgefüllt, Nutzer reicht ein --> DPA[Aufsichtsbehörde]
```

### Technologie (Vorschlag)

| Baustein | Wahl | Begründung |
|---|---|---|
| Core | **Rust**-Crate (`core`) | Läuft auf allen Plattformen, gut testbar. CLI und GUI nutzen dieselbe Logik |
| GUI | **Tauri 2** (Web-UI, z. B. Svelte) | Kleine Binaries für macOS, Windows und Linux. Den Webview braucht der Formular-Assistent ohnehin |
| Lokale Daten | SQLite + **SQLCipher**, Schlüssel im OS-Schlüsselbund | Antworten, Nachweise und Profil liegen nur lokal und verschlüsselt (#10) |
| Mail | `lettre` (SMTP), `async-imap` (Antworten zuordnen); Fallback: `.eml`-Entwurf bzw. `mailto:` | Versand über das eigene Postfach des Nutzers (#1) |
| Broker-DB | YAML-Dateien + JSON-Schema, CI-Validierung, signierte Releases | Offen, prüfbar, moderiert (#14) |
| PDF | `typst` oder `printpdf` | Vollmachten, Briefe, Beschwerde-Anlagen |

Alternative für ein schnelleres MVP: Core in TypeScript mit Electron oder als reine Web-App (lokal, PWA). Rust und Tauri sind für Sicherheit und Verteilung die bessere Langfristwahl.

---

## 3. Komponenten

### 3.1 Profil (lokal)
- Pflicht: Name und aktuelle Anschrift. Optional: frühere Anschriften, E-Mail-Adressen, Telefonnummern, Geburtsdatum (nur senden, wenn der Broker es nachweislich kennt).
- **Keine Ausweisdaten.** Das Profil enthält kein Feld dafür (#6).

### 3.2 Broker-Katalog
- Wird aus dem Broker-Repo synchronisiert und per Signatur geprüft.
- Filter nach Land, Kategorie (Adresshandel, Auskunftei, People-Search, Lettershop, Datenmarktplatz) und „bekannt verzögernd“.
- Der Nutzer wählt eine Auswahl, zum Beispiel „Top 50 DE“ oder „alle Adresshändler“.

### 3.3 Antragsgenerator
- Vorlagen-Engine (siehe Abschnitt 6), deutsch und englisch, später weitere EU-Sprachen.
- Ein **Bündelantrag** je Broker (#4): Art. 21 Abs. 2 + Art. 17 + Erlaubnis eines Sperrvermerks + Art. 19. Auskunft nach Art. 15 optional.
- Ein Antrag je Nutzer und Broker (#9). Ein neuer Antrag ist erst nach Erledigung **und** protokolliertem Wiederfund möglich.

### 3.4 Versand
- **Modus A (Standard):** SMTP über das Konto des Nutzers, Kopie in „Gesendet“, `Message-ID` wird gespeichert.
- **Modus B:** Die App erzeugt Entwürfe (`.eml` oder IMAP-Entwurfsordner), der Nutzer schickt sie selbst ab.
- **Modus C:** Brief als PDF für Broker ohne E-Mail (Einschreiben empfohlen; das Tool erfasst die Sendungsnummer).
- Versand gedrosselt, z. B. höchstens 20 pro Stunde, damit der Anbieter das Postfach nicht sperrt.

### 3.5 Antwort-Zuordnung (IMAP, optional)
- Ordnet Antworten über `In-Reply-To`/`References`, die Absenderdomain und die Antrags-ID im Betreff zu.
- **Grobe Klassifikation** als Vorschlag, den der Nutzer bestätigt: `bestätigt`, `Rückfrage Identität`, `Ablehnung`, `Auto-Reply`, `unklar`.
- Bei `Ablehnung` gibt es **keine** Gegenargumentation. Die App zeigt die Eskalationsoptionen (#11).

### 3.6 Fristenautomat (#8)
| Ereignis | Aktion |
|---|---|
| Versand (T0) | Frist T0 + 1 Monat (Art. 12 Abs. 3) |
| Broker kündigt Verlängerung an | Frist bis höchstens T0 + 3 Monate |
| Frist + 7 Tage ohne Erledigung | Erinnerung (Vorlage) |
| Erinnerung + 14 Tage | **Beschwerde-Entwurf** an die Landesbehörde am Wohnort (Art. 77 Abs. 1). Der Nutzer reicht selbst ein, mit allen Anlagen |
| Beschwerde + 3 Monate ohne Nachricht | Hinweis auf Art. 78 Abs. 2 (Untätigkeit), Verweis auf Beratung |

### 3.7 Formular-Assistent (Fallback, #2/#3)
- Nur für Broker, die keine E-Mail-Adresse veröffentlichen oder auf E-Mails nicht reagieren.
- Öffnet das Formular im eingebetteten Browser und füllt **sichtbare** Felder aus dem Profil vor.
- **CAPTCHA, Login und Absenden erledigt der Nutzer selbst.** Das Tool erkennt CAPTCHAs und pausiert.
- Nach dem Absenden: Screenshot mit Zeitstempel als Nachweis.
- Zusätzlich bietet die App eine Beschwerde-Vorlage „Broker erschwert Rechtsausübung (Art. 12 Abs. 2)“ an.

### 3.8 Such-Modul (optional, #7)
- Sucht nur nach dem eigenen Profil. Die Such-URL-Vorlagen kommen aus dem Broker-Katalog.
- Respektiert `robots.txt`, höchstens 1 Anfrage je Broker und Minute, keine Login- oder Sperrumgehung.
- Speichert nur `URL + Zeitstempel + Hash des Treffer-Snippets`. Fremddaten werden sofort verworfen.
- Ein Treffer nach erledigtem Antrag ist ein **Wiederfund**. Er erlaubt einen neuen Antrag und wird als Nachweis gesichert (#10).

### 3.9 Beweissicherung (#10)
Diese Daten werden lokal verschlüsselt archiviert: versendete Mail (roh), Antworten, Screenshots, Einschreiben-Nummern und ein Zeitstrahl je Broker. Als Export gibt es eine **Beschwerde-Akte als PDF/ZIP**.

### 3.10 Zusatzmodule (#13)
Checklisten mit Vorlagen für Wege außerhalb der Datenbroker:
- Melderegister: Widerspruch nach § 50 Abs. 5 BMG, Hinweis auf die Auskunftssperre nach § 51 BMG.
- Telefonbuch-Austrag.
- Löschantrag bei Suchmaschinen (Delisting).
- Meldung nach Art. 16 DSA.
- Werbewiderspruch bei Deutsche Post und Lettershops.

GPC/ADPC folgt später in einer separaten Browsererweiterung und wird als „Rechtswirkung offen“ gekennzeichnet.

---

## 4. Datenmodell

### 4.1 Broker-Eintrag (Repo, YAML)

```yaml
id: beispiel-adress-gmbh            # stabil, kebab-case
name: Beispiel Adress GmbH
jurisdiction: DE                    # Sitz
categories: [adresshandel, lettershop]
eu_establishment: true
art27_representative: null          # bei Nicht-EU-Brokern Pflichtfeld oder "fehlt"
contacts:
  privacy_email: datenschutz@beispiel.example
  dpo_email: dsb@beispiel.example
  postal: "Beispiel Adress GmbH, Datenschutz, Musterstr. 1, 12345 Musterstadt"
  web_form: null
source:                             # Pflicht: woher stammen die Kontaktdaten?
  url: https://beispiel.example/datenschutz
  retrieved: 2026-11-28
identity:
  matching_fields: [name, address]  # was der Broker typischerweise kennt
  known_id_demand: false            # verlangt regelmäßig Ausweis?
search:                             # optional, für Such-Modul
  url_template: null
  robots_ok: null
behaviour:
  avg_response_days: null
  known_tactics: []                 # z. B. [ausweis-forderung, nur-formular, keine-antwort]
supervisory_authority: LDI-NRW      # zuständig am Sitz (Info für Beschwerden)
verified_by: [github-handle]
last_verified: 2026-11-28
```

**Regeln im CI:**
- Validierung gegen das Schema.
- `source.url` und `last_verified` sind Pflicht.
- Einträge, die älter als 12 Monate sind, werden als „veraltet“ markiert.
- Keine personenbezogenen Daten von Mitarbeitenden: nur Funktionsadressen, keine Namen außer dem DSB, wenn dieser veröffentlicht ist.

### 4.2 Lokale Datenbank (SQLite, verschlüsselt)

```text
profile(id, full_name, addresses_json, emails_json, phones_json, birthdate?, created_at)
request(id, broker_id, kind[bundle|access|reminder|complaint|form],
        legal_basis_json, channel[smtp|draft|letter|form], status, sent_at,
        message_id, deadline_at, extended_until?, parent_request_id?)
event(id, request_id, at, type, payload_json)        -- unveränderliches Ereignisprotokoll
evidence(id, request_id, kind[mail_raw|screenshot|pdf|receipt], path, sha256, at)
finding(id, broker_id, at, url, snippet_hash, after_request_id?)  -- Wiederfund
mandate(id, broker_id, pdf_path, signed_at, valid_until)          -- nur Vertretungsmodus
```

### 4.3 Status eines Antrags

```mermaid
stateDiagram-v2
  [*] --> Entwurf
  Entwurf --> Versendet
  Versendet --> Rückfrage: Identität/Vollmacht
  Rückfrage --> Versendet: Nutzer antwortet
  Versendet --> Erledigt: Bestätigung
  Versendet --> Abgelehnt
  Versendet --> Überfällig: Frist abgelaufen
  Überfällig --> Erinnert
  Erinnert --> Erledigt
  Erinnert --> Beschwerde: + 14 Tage
  Abgelehnt --> Eskalation: Übergabe an Nutzer/VZ/Kanzlei
  Beschwerde --> Erledigt
  Erledigt --> Wiederfund: Such-Modul oder Nutzer
  Wiederfund --> Entwurf: neuer Antrag erlaubt
```

---

## 5. Betriebsmodi

| Modus | Wer sendet | Rechtliche Lage | Phase |
|---|---|---|---|
| **Self-Service** (Standard) | Nutzer aus eigenem Postfach | Geringes Risiko (Haushaltsausnahme, Smartlaw) | MVP |
| **Vertretung im Familienkreis** | Nutzer für Angehörige, mit Vollmacht je Broker | Unentgeltlich im Familienkreis (§ 6 Abs. 1 RDG); Vollmachtsmodul | v0.3 |
| **Verein (gehostet)** | Gemeinnütziger Verein für Mitglieder | §§ 6/7 RDG mit juristischer Anleitung, DSFA, Art.-80-Mandate; DGA-Prüfung bei der BNetzA | später, separat |

Das GitHub-Projekt bleibt im Self-Service-Modus. Ein möglicher Verein betreibt eine eigene Instanz unter eigener Verantwortung.

---

## 6. Vorlagen

### 6.1 Bündelantrag (Kern, gekürzt)

> **Betreff:** Widerspruch (Art. 21 DSGVO), Löschung (Art. 17 DSGVO) – Ref. {{request_id}}
>
> Sehr geehrte Damen und Herren,
>
> ich widerspreche hiermit der Verarbeitung meiner personenbezogenen Daten für Zwecke der Direktwerbung einschließlich des Adresshandels (Art. 21 Abs. 2 DSGVO) sowie jeder sonstigen Verarbeitung auf Grundlage von Art. 6 Abs. 1 lit. f DSGVO (Art. 21 Abs. 1 DSGVO).
>
> Ich verlange die unverzügliche Löschung aller zu meiner Person gespeicherten Daten (Art. 17 Abs. 1 lit. c und d DSGVO). Soweit Sie meine Daten an Dritte übermittelt haben, teilen Sie diesen die Löschung mit und nennen mir die Empfänger (Art. 19 DSGVO).
>
> Damit mein Widerspruch dauerhaft beachtet wird, bin ich damit einverstanden, dass Sie die hierfür zwingend erforderlichen Daten (z. B. in gehashter Form) ausschließlich in einer Sperrliste führen.
>
> Zur Identifizierung: {{name}}, {{address}}{{#prev_addresses}}, frühere Anschrift: {{.}}{{/prev_addresses}}.
>
> Bitte bestätigen Sie die Umsetzung innerhalb der Frist des Art. 12 Abs. 3 DSGVO an diese E-Mail-Adresse.
>
> {{#with_access}}Zugleich bitte ich um Auskunft nach Art. 15 DSGVO, insbesondere über die Herkunft meiner Daten.{{/with_access}}
>
> Mit freundlichen Grüßen
> {{name}}

### 6.2 Weitere Vorlagen
- Erinnerung nach Fristablauf.
- Antwort auf eine Identitätsrückfrage: Abgleichsdaten statt Ausweis, Verweis auf EDPB 01/2022 Abschn. 3.3.
- Beschwerde nach Art. 77, nach dem EDPB-Muster, mit Anlagenliste aus der Beweissicherung.
- Hinweis auf erschwerte Rechtsausübung (Art. 12 Abs. 2), z. B. bei „nur Formular“.
- Vollmacht nach CNIL-Muster: je Broker; Rechte, Zweck, Dauer, Empfänger der Antwort.

Alle Vorlagen liegen versioniert im Repo unter `templates/` (Mustache). **Jede Änderung an Vorlagen braucht ein Review** durch eine juristisch qualifizierte Person aus dem Maintainer-Kreis (Label `legal-review`).

---

## 7. Sicherheit und Datenschutz des Tools selbst

- Keine Telemetrie. Der Update-Check und der Katalog-Download gehen ohne Nutzerdaten an GitHub Releases.
- Lokale DB mit SQLCipher verschlüsselt, Schlüssel im OS-Schlüsselbund. Export nur verschlüsselt (age).
- SMTP- und IMAP-Passwörter nur im OS-Schlüsselbund, bevorzugt App-Passwörter bzw. OAuth.
- Katalog-Releases mit minisign oder Sigstore signiert. Die App lädt nur signierte Kataloge.
- Reproduzierbare Builds und SBOM im Release.
- Bedrohungsmodell als `SECURITY.md`: gestohlener Laptop, kompromittierter Katalog, bösartige Vorlage per Pull Request.

---

## 8. Repo-Struktur

```text
404me/                 # App (Code)
  core/                        # Rust-Crate: Modell, Vorlagen, Fristen, Mail
  cli/
  app/                         # Tauri + UI
  templates/{de,en}/
  docs/                        # Nutzerhandbuch, Rechtsgrundlagen, ADRs
  LICENSE-MIT, LICENSE-APACHE   # MIT OR Apache-2.0
404me-brokers/         # Katalog (Daten), eigenes Repo
  brokers/{de,at,eu,us}/*.yaml
  schema/broker.schema.json
  LICENSE                      # CC0-1.0
```

Zu Datenanfragen.de: **Vor einem eigenen Katalog prüfen**, ob ihre Unternehmensdatenbank, deren Lizenz noch zu prüfen ist, genutzt oder ergänzt werden kann. Beiträge dorthin sind oft wirksamer als ein Parallelbestand.

---

## 9. MVP und Roadmap

### MVP (v0.1): „Anträge verschicken und Fristen im Griff“
- [ ] Profil anlegen (lokal, verschlüsselt)
- [ ] Katalog mit 30–50 deutschen Adresshändlern und Auskunfteien (manuell recherchiert, mit Quelle)
- [ ] Bündelantrag DE, Versand per SMTP oder als Entwurf
- [ ] Fristenautomat mit Erinnerung
- [ ] Statusübersicht je Broker
- [ ] CLI und einfache GUI
- **Akzeptanz:** Eine Testperson verschickt 30 Anträge in unter 10 Minuten. Fristen und Erinnerungen werden korrekt erzeugt. Es verlässt kein Byte Nutzerdaten das Gerät außer den Mails selbst.

### v0.2: „Durchsetzen“
- IMAP-Zuordnung mit Klassifikationsvorschlag
- Beschwerde-Generator (Art. 77) mit Zuordnung von Wohnort-PLZ zur Landesbehörde
- Beweis-Archiv und Export der Beschwerde-Akte
- Formular-Assistent im eingebetteten Browser (ohne CAPTCHA-Automatik)

### v0.3: „Wiederfund und Erweiterung“
- Such-Modul für ausgewählte People-Search-Seiten
- Wiederfund-Logik
- Vollmachtsmodul (Familienkreis)
- Zusatzmodule (Melderegister, Telefonbuch, Delisting)
- Katalog EU-weit, englische Vorlagen

### Später (separat)
- Browsererweiterung GPC/ADPC
- Konzept für einen Verein (Satzung, juristische Anleitung, Art.-80-Mandate, DSFA)
- Öffentliche, anonyme Statistik je Broker (Antwortquote, Dauer) als Grundlage für gesammelte Beschwerden, nur mit ausdrücklicher Freigabe der Nutzer

---

## 10. Offene Entscheidungen

| # | Frage | Empfehlung |
|---|---|---|
| 1 | Stack | **entschieden:** Rust + Tauri 2 + Svelte |
| 2 | Eigener Katalog oder Datenanfragen.de | Eigener, geprüfter Katalog; datenanfragen/data ist CC0 und als Quelle für Kandidaten nutzbar (Einträge vor Übernahme neu prüfen) |
| 3 | Lizenz Code / Daten | **entschieden:** MIT OR Apache-2.0 / CC0-1.0 |
| 4 | Name und Marke | Vor dem ersten öffentlichen Release in DPMA- und EUIPO-Register sowie Domain prüfen |
| 5 | Wer übernimmt das juristische Review der Vorlagen | Vor v0.1 klären (Kanzlei, Verbraucherzentrale, Hochschul-Law-Clinic) |
| 6 | Wird später ein Verein gegründet | Erst nach Nutzerfeedback zum MVP |

---

## 11. Bezug zu den Designempfehlungen aus dem Bericht

| Empfehlung | Umgesetzt in |
|---|---|
| #1 Local-first | §2, §5, §7 |
| #2 E-Mail vor Formular | §3.4, §3.7 |
| #3 Kein CAPTCHA-Solver | §1, §3.7 |
| #4 Bündelantrag | §3.3, §6.1 |
| #5 Vollmachtsmodul | §5, §6.2, `mandate`-Tabelle |
| #6 Keine Ausweise | §3.1, §6.2 |
| #7 Suche nur nach dem Nutzer | §3.8 |
| #8 Fristenautomat | §3.6 |
| #9 Anti-Missbrauch | §1, §3.3 |
| #10 Beweissicherung | §3.9 |
| #11 Eskalationsgrenze | §3.5 |
| #12 Hosted nur über Organisation | §5 |
| #13 Zusatzmodule | §3.10 |
| #14 Offener Katalog | §4.1, §8 |

---

## 12. Nutzung durch Organisationen (Ergänzung)

404ME darf von jeder Person und Organisation kostenlos genutzt, verändert und weitergegeben werden (MIT OR Apache-2.0). Für Organisationen gilt:

- **Mehrere Profile** sind eingebaut (Familie, Vereinsmitglieder, Mandanten).
- **Vertretung** läuft über das Feld „Vertretung“ im Profil und eine schriftliche Vollmacht je Broker (`404me mandate`).
- **Rechtliche Verantwortung** trägt, wer 404ME für andere betreibt: eigene DSGVO-Pflichten (Verantwortlicher, ggf. DSFA) und RDG-Grenzen (§§ 6–8 RDG; keine Einzelfallprüfung ohne Befugnis). Siehe `docs/recht/Rechtsrahmen.md` und `docs/ORGANISATIONEN.md`.
