# Concept: 404ME – Person not found

**Name:** 404ME – Person not found (check the trade mark in the DPMA/EUIPO registers before the public launch)
**Licence:** Code MIT OR Apache-2.0, catalogue CC0-1.0 – free to use and modify for individuals and organisations
**Status:** 30.11.2026 · **Basis:** [legal framework](legal/LEGAL-FRAMEWORK.md)
**Note:** This concept turns the legal research into a technical design. It is not legal advice. Before any hosted or paid operation, it must be reviewed by a lawyer.

---

## 1. Goal and scope

**Goal:** With an app that runs locally, people in the EU, with a focus on Germany, should be able to ask data brokers and address traders to delete their data in a few clicks, and be guided until the matter is closed: request, deadline, reminder, complaint, reappearance.

**Guiding idea from the law:** The user is the sender; the tool is a tool. It follows that:

- The household exemption applies to the users; the project itself does not become a controller.
- As with Smartlaw, this is a generator and not a legal service.
- No central data store is created.

### Non-goals (deliberate and enforced in code)

| Non-goal | Reason (report, design recommendation #) |
|---|---|
| CAPTCHA solvers, fingerprint spoofing, proxy rotation | § 202a StGB unresolved, UWG, § 202c if distributed (#3) |
| Central server holding user data (in the core project) | Controller role, DPIA, DGA question (#1, #12) |
| Automatically assessing refusals in legal terms or generating counter-arguments | Individual case assessment under § 2(1) RDG (Legal Services Act) (#11) |
| Damages claims coupled with requests, automatic claims, settlement offers | Risk of abuse under CJEU C-526/24 (#9). After a confirmed data leak, a separate compensation claim the person decides on is possible (see [LEAKS.md](LEAKS.md)) |
| Storing or uploading ID documents | Art. 12(6) GDPR, EDPB 01/2022 section 3.3 (#6) |
| Mass repeat requests without cause | Art. 12(5) GDPR (#9) |

---

## 2. Architecture

```mermaid
flowchart LR
  subgraph User device
    UI[Desktop app<br/>Tauri + web UI] --> Core[Core library<br/>Rust]
    Core --> DB[(Local DB<br/>SQLite, encrypted)]
    Core --> Mail[Mail adapter<br/>SMTP/IMAP or draft]
    Core --> WV[Embedded browser<br/>form assistant]
    Core --> Search[Search module<br/>optional]
    CLI[CLI] --> Core
  end
  Repo[(Broker database<br/>separate GitHub repo, YAML)] -- signed release download --> Core
  Mail --> Broker[Data broker]
  Core -- pre-filled, user submits --> DPA[Supervisory authority]
```

### Technology (proposal)

| Component | Choice | Rationale |
|---|---|---|
| Core | **Rust** crate (`core`) | Runs on all platforms, easy to test. CLI and GUI use the same logic |
| GUI | **Tauri 2** (web UI, e.g. Svelte) | Small binaries for macOS, Windows and Linux. The form assistant needs the webview anyway |
| Local data | SQLite + **SQLCipher**, key in the OS keychain | Replies, evidence and profile are stored only locally and encrypted (#10) |
| Mail | `lettre` (SMTP), `async-imap` (matching replies); fallback: `.eml` draft or `mailto:` | Sent from the user's own mailbox (#1) |
| Broker DB | YAML files + JSON Schema, CI validation, signed releases | Open, auditable, moderated (#14) |
| PDF | `typst` or `printpdf` | Authorisations, letters, complaint attachments |

Alternative for a faster MVP: core in TypeScript with Electron, or as a pure web app (local, PWA). Rust and Tauri are the better long-term choice for security and distribution.

---

## 3. Components

### 3.1 Profile (local)
- Required: name and current address. Optional: previous addresses, email addresses, phone numbers, date of birth (only sent if the broker demonstrably already has it).
- **No ID document data.** The profile has no field for it (#6).

### 3.2 Broker catalogue
- Synchronised from the broker repo and verified by signature.
- Filters by country, category (address trading, credit agency, people search, lettershop, data marketplace) and "known to delay".
- The user picks a selection, for example "Top 50 DE" or "all address traders".

### 3.3 Request generator
- Template engine (see section 6), German and English, more EU languages later.
- One **bundled request** per broker (#4): Art. 21(2) + Art. 17 + permission for a suppression entry + Art. 19. Access under Art. 15 optional.
- One request per user and broker (#9). A new request is only possible after the matter is closed **and** a reappearance has been logged.

### 3.4 Sending
- **Mode A (default):** SMTP via the user's account, copy in "Sent", the `Message-ID` is stored.
- **Mode B:** The app creates drafts (`.eml` or the IMAP drafts folder); the user sends them personally.
- **Mode C:** Letter as PDF for brokers without email (registered post recommended; the tool records the tracking number).
- Sending is throttled, e.g. at most 20 per hour, so that the provider does not block the mailbox.

### 3.5 Reply matching (IMAP, optional)
- Matches replies via `In-Reply-To`/`References`, the sender domain and the request ID in the subject.
- **Rough classification** as a suggestion that the user confirms: `confirmed`, `identity query`, `refusal`, `auto-reply`, `unclear`.
- For a `refusal` there is **no** counter-argument. The app shows the escalation options (#11).

### 3.6 Deadline engine (#8)
| Event | Action |
|---|---|
| Sent (T0) | Deadline T0 + 1 month (Art. 12(3) GDPR) |
| Broker announces an extension | Deadline up to T0 + 3 months at most |
| Deadline + 7 days without completion | Reminder (template) |
| Reminder + 14 days | **Draft complaint** to the state authority for the place of residence (Art. 77(1) GDPR). The user submits it personally, with all attachments |
| Complaint + 3 months without news | Note on Art. 78(2) GDPR (inaction), referral to advice services |

### 3.7 Form assistant (fallback, #2/#3)
- Only for brokers that publish no email address or do not respond to emails.
- Opens the form in the embedded browser and pre-fills **visible** fields from the profile.
- **The user handles CAPTCHA, login and submission personally.** The tool detects CAPTCHAs and pauses.
- After submission: timestamped screenshot as evidence.
- In addition, the app offers a complaint template "Broker obstructs the exercise of rights (Art. 12(2) GDPR)".

### 3.8 Search module (optional, #7)
- Searches only for the user's own profile. The search URL templates come from the broker catalogue.
- Respects `robots.txt`, at most 1 request per broker per minute, no circumvention of logins or blocks.
- Stores only `URL + timestamp + hash of the match snippet`. Third-party data is discarded immediately.
- A match after a closed request is a **reappearance**. It allows a new request and is preserved as evidence (#10).

### 3.9 Evidence preservation (#10)
The following data is archived locally and encrypted: sent mail (raw), replies, screenshots, registered-post numbers and a timeline per broker. The export is a **complaint file as PDF/ZIP**.

### 3.10 Add-on modules (#13)
Checklists with templates for routes outside data brokers:
- Population register: objection under § 50(5) BMG, note on the information block under § 51 BMG.
- Removal from the phone book.
- Removal request to search engines (delisting).
- Notice under Art. 16 DSA.
- Objection to advertising with Deutsche Post and lettershops.

GPC/ADPC will follow later in a separate browser extension and will be marked "legal effect open".

---

## 4. Data model

### 4.1 Broker entry (repo, YAML)

```yaml
id: beispiel-adress-gmbh            # stable, kebab-case
name: Beispiel Adress GmbH
jurisdiction: DE                    # registered seat
categories: [address-broker, lettershop]
eu_establishment: true
art27_representative: null          # required field for non-EU brokers, or "missing"
contacts:
  privacy_email: datenschutz@beispiel.example
  dpo_email: dsb@beispiel.example
  postal: "Beispiel Adress GmbH, Datenschutz, Musterstr. 1, 12345 Musterstadt"
  web_form: null
source:                             # required: where do the contact details come from?
  url: https://beispiel.example/datenschutz
  retrieved: 2026-11-28
identity:
  matching_fields: [name, address]  # what the broker typically knows
  known_id_demand: false            # regularly demands ID?
search:                             # optional, for the search module
  url_template: null
  robots_ok: null
behaviour:
  avg_response_days: null
  known_tactics: []                 # e.g. [id-demand, form-only, no-reply]
supervisory_authority: LDI-NRW      # competent for the registered seat (info for complaints)
verified_by: [github-handle]
last_verified: 2026-11-28
```

**Rules in CI:**
- Validation against the schema.
- `source.url` and `last_verified` are required.
- Entries older than 12 months are marked "outdated".
- No personal data of employees: only role addresses, no names except the DPO's, if published.

### 4.2 Local database (SQLite, encrypted)

```text
profile(id, full_name, addresses_json, emails_json, phones_json, birthdate?, created_at)
request(id, broker_id, kind[bundle|access|reminder|complaint|form],
        legal_basis_json, channel[smtp|draft|letter|form], status, sent_at,
        message_id, deadline_at, extended_until?, parent_request_id?)
event(id, request_id, at, type, payload_json)        -- immutable event log
evidence(id, request_id, kind[mail_raw|screenshot|pdf|receipt], path, sha256, at)
finding(id, broker_id, at, url, snippet_hash, after_request_id?)  -- reappearance
mandate(id, broker_id, pdf_path, signed_at, valid_until)          -- representation mode only
```

### 4.3 Request status

```mermaid
stateDiagram-v2
  [*] --> Draft
  Draft --> Sent
  Sent --> Query: identity/authorisation
  Query --> Sent: user replies
  Sent --> Done: confirmation
  Sent --> Refused
  Sent --> Overdue: deadline expired
  Overdue --> Reminded
  Reminded --> Done
  Reminded --> Complaint: + 14 days
  Refused --> Escalation: handover to user/consumer centre/law firm
  Complaint --> Done
  Done --> Reappearance: search module or user
  Reappearance --> Draft: new request allowed
```

---

## 5. Operating modes

| Mode | Who sends | Legal position | Phase |
|---|---|---|---|
| **Self-service** (default) | User from their own mailbox | Low risk (household exemption, Smartlaw) | MVP |
| **Representation within the family** | User on behalf of relatives, with an authorisation per broker | Free of charge within the family (§ 6(1) RDG); authorisation module | v0.3 |
| **Association (hosted)** | Non-profit association for its members | §§ 6/7 RDG with legal supervision, DPIA, Art. 80 mandates; DGA review with the BNetzA | later, separate |

The GitHub project stays in self-service mode. A possible association would run its own instance under its own responsibility.

---

## 6. Templates

### 6.1 Bundled request (core, abridged)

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

(The template above is the German-language letter sent to brokers. In English: objection to processing for direct marketing including address trading (Art. 21(2) GDPR) and to any other processing based on Art. 6(1)(f) GDPR (Art. 21(1) GDPR); erasure of all stored data without undue delay (Art. 17(1)(c) and (d) GDPR); notification of recipients and disclosure of who they are (Art. 19 GDPR); consent to keeping only the strictly necessary data (e.g. hashed) in a suppression list; identification data; confirmation within the deadline of Art. 12(3) GDPR; optionally, access under Art. 15 GDPR, in particular about the source of the data.)

### 6.2 Further templates
- Reminder after the deadline has passed.
- Reply to an identity query: matching data instead of ID, reference to EDPB 01/2022 section 3.3.
- Complaint under Art. 77, following the EDPB model, with a list of attachments from evidence preservation.
- Notice of obstruction of the exercise of rights (Art. 12(2)), e.g. for "form only".
- Authorisation following the CNIL model: per broker; rights, purpose, duration, recipient of the reply.

All templates are versioned in the repo under `templates/` (Mustache). **Every change to templates needs a review** by a legally qualified person from the maintainer group (label `legal-review`).

---

## 7. Security and data protection of the tool itself

- No telemetry. The update check and the catalogue download go to GitHub Releases without any user data.
- Local DB encrypted with SQLCipher, key in the OS keychain. Export only encrypted (age).
- SMTP and IMAP passwords only in the OS keychain; app passwords or OAuth preferred.
- Catalogue releases signed with minisign or Sigstore. The app loads only signed catalogues.
- Reproducible builds and SBOM in the release.
- Threat model as `SECURITY.md`: stolen laptop, compromised catalogue, malicious template via pull request.

---

## 8. Repo structure

```text
404me/                 # App (code)
  core/                        # Rust crate: model, templates, deadlines, mail
  cli/
  app/                         # Tauri + UI
  templates/{de,en}/
  docs/                        # User manual, legal basis, ADRs
  LICENSE-MIT, LICENSE-APACHE   # MIT OR Apache-2.0
404me-brokers/         # Catalogue (data), separate repo
  brokers/{de,at,eu,us}/*.yaml
  schema/broker.schema.json
  LICENSE                      # CC0-1.0
```

On Datenanfragen.de: **Before building our own catalogue, check** whether their company database, whose licence still needs to be checked, can be used or extended. Contributions there are often more effective than a parallel dataset.

---

## 9. MVP and roadmap

### MVP (v0.1): "Send requests and keep deadlines under control"
- [ ] Create a profile (local, encrypted)
- [ ] Catalogue with 30–50 German address traders and credit agencies (researched manually, with source)
- [ ] Bundled request DE, sent via SMTP or as a draft
- [ ] Deadline engine with reminder
- [ ] Status overview per broker
- [ ] CLI and simple GUI
- **Acceptance:** A test person sends 30 requests in under 10 minutes. Deadlines and reminders are generated correctly. Not a single byte of user data leaves the device apart from the emails themselves.

### v0.2: "Enforce"
- IMAP matching with classification suggestion
- Complaint generator (Art. 77) with mapping of the postcode of residence to the state authority
- Evidence archive and export of the complaint file
- Form assistant in the embedded browser (without CAPTCHA automation)

### v0.3: "Reappearance and extension"
- Search module for selected people-search sites
- Reappearance logic
- Authorisation module (family)
- Add-on modules (population register, phone book, delisting)
- EU-wide catalogue, English templates

### Later (separate)
- GPC/ADPC browser extension
- Concept for an association (articles of association, legal supervision, Art. 80 mandates, DPIA)
- Public, anonymous statistics per broker (response rate, duration) as a basis for collective complaints, only with the users' explicit consent

---

## 10. Open decisions

| # | Question | Recommendation |
|---|---|---|
| 1 | Stack | **decided:** Rust + Tauri 2 + Svelte |
| 2 | Own catalogue or Datenanfragen.de | Own, verified catalogue; datenanfragen/data is CC0 and can be used as a source of candidates (re-check entries before adopting them) |
| 3 | Licence code / data | **decided:** MIT OR Apache-2.0 / CC0-1.0 |
| 4 | Name and trade mark | Check the DPMA and EUIPO registers and the domain before the first public release |
| 5 | Who does the legal review of the templates | Clarify before v0.1 (law firm, consumer centre, university law clinic) |
| 6 | Will an association be founded later | Only after user feedback on the MVP |

---

## 11. Mapping to the design recommendations from the report

| Recommendation | Implemented in |
|---|---|
| #1 Local-first | §2, §5, §7 |
| #2 Email before form | §3.4, §3.7 |
| #3 No CAPTCHA solver | §1, §3.7 |
| #4 Bundled request | §3.3, §6.1 |
| #5 Authorisation module | §5, §6.2, `mandate` table |
| #6 No ID documents | §3.1, §6.2 |
| #7 Search only for the user | §3.8 |
| #8 Deadline engine | §3.6 |
| #9 Anti-abuse | §1, §3.3 |
| #10 Evidence preservation | §3.9 |
| #11 Escalation limit | §3.5 |
| #12 Hosted only via an organisation | §5 |
| #13 Add-on modules | §3.10 |
| #14 Open catalogue | §4.1, §8 |

---

## 12. Use by organisations (addendum)

404ME may be used, modified and distributed free of charge by any person or organisation (MIT OR Apache-2.0). For organisations:

- **Multiple profiles** are built in (family, association members, clients).
- **Representation** works via the "Representation" field in the profile and a written authorisation per broker (`404me mandate`).
- **Legal responsibility** lies with whoever operates 404ME for others: their own GDPR obligations (controller, DPIA where applicable) and RDG limits (§§ 6–8 RDG; no individual case assessment without authorisation). See `docs/legal/LEGAL-FRAMEWORK.md` and `docs/ORGANISATIONS.md`.
