# Threat model

404ME – Person not found helps one person send GDPR requests (Art. 15/17/21) to data brokers from their own computer and their own mailbox. It handles exactly the data an attacker or a data broker would most like to have: who the user is, where they live, which brokers hold what, and the mail account that speaks for them. This document lists what we protect, where the trust boundaries are, what can go wrong (STRIDE), what the code does about it, and what remains.

It describes the code as of the current `main` branch. Report vulnerabilities privately, see [SECURITY.md](../SECURITY.md).

## 1. Assets

| # | Asset | Where it lives |
|---|---|---|
| A1 | Profile data: name, former names, addresses, birth date, e-mail addresses, phone numbers | SQLCipher database `404me.db` in the data folder |
| A2 | Case history: which broker, which request, replies, findings, deadlines, complaints | same database; evidence files in `evidence/` |
| A3 | Database key (32 bytes) | OS keychain (`crates/core/src/secrets.rs`) |
| A4 | Mail password (SMTP/IMAP) | OS keychain, never in config, files or logs |
| A5 | Integrity of recipients and letters: broker addresses in the catalog, letter templates | binary (embedded catalog), optional signed catalog update in the data folder |
| A6 | The user's reputation and legal position: letters sent in their name, the "own data only" guard rail | outgoing mail, `docs/legal/` |
| A7 | Release artefacts: CLI binaries, installers, `catalog.json` | GitHub Releases |

## 2. Trust boundaries

```
 ┌──────────────────────────── user's device (trusted, single user) ───────────────────────────┐
 │  Desktop app (Tauri main webview, CSP)   CLI `404me`   MCP server (`404me mcp`, stdio)       │
 │              │                              │                  │                             │
 │              └────────── four04me-core ─────┴──────────────────┘                             │
 │                 SQLCipher DB · OS keychain · data folder (0700)                              │
 │  Form-assistant webview (remote https page, no IPC)                                          │
 └──────┬──────────────────┬──────────────────────┬──────────────────────┬─────────────────────┘
   B1 mail server     B2 catalog update      B3 approved search sites    B4 MCP client → AI provider
   (SMTP/IMAP, TLS)   (GitHub, minisign)     (https, robots.txt)         (outside our control)
                         B5 GitHub releases / CI (build and distribution)
                         B7 Have I Been Pwned (leak list; optional address search)
                         B8 Free leak checks (Pwned Passwords, HPI/Uni Bonn result mails,
                            copied HIBP results, XposedOrNot opt-in)
```

- **B0 – Device.** The operating system account is trusted. Other local users and someone who obtains the disk or a backup are not.
- **B1 – Mail server.** The user's own provider. Trusted to deliver mail, not trusted with anything beyond what the user already gives it. Replies arriving via IMAP come from untrusted third parties (data brokers).
- **B2 – Catalog update channel.** Downloaded from GitHub over HTTPS; HTTPS alone is not trusted – the minisign signature is what counts.
- **B3 – Search on approved sites.** Remote pages are untrusted input.
- **B4 – MCP client and AI provider.** The assistant is a separate program; whatever 404ME returns to it can reach its AI provider.
- **B5 – GitHub (source, CI, releases).** Trusted for building, but users should be able to check what they downloaded.
- **B6 – Form-assistant webview.** Displays a broker's remote web form inside the app; that page is untrusted.
- **B7 – Have I Been Pwned.** The public leak list (HTTPS, not signed) is untrusted input. The optional account search sends the user's email addresses there with the user's own API key; HIBP is trusted with those addresses only to the extent the user consented.
- **B8 – Free leak checks.** Pwned Passwords (receives five characters of a SHA-1 hash), the HPI and Uni Bonn leak checkers (the user submits the address on their own pages; their result mails are untrusted input), text the user copies from HIBP's website (untrusted input), and XposedOrNot (opt-in; receives addresses in plain text).

## 3. Threats and mitigations (STRIDE)

| ID | Boundary | STRIDE | Threat | Mitigation (file) | Residual |
|---|---|---|---|---|---|
| T1 | B0 | Information disclosure | Stolen laptop, copied backup, other local user reads profile and case data | Database encrypted with SQLCipher, random 32-byte key in the OS keychain (`crates/core/src/store.rs` `Store::open`, `crates/core/src/secrets.rs`); data folder created with mode 0700 (`crates/core/src/paths.rs` `ensure`) | Malware running as the user can read the keychain and the open database. Exports (`dossier` zip, `.eml` drafts in `outbox/`, `export/`) are **not** encrypted once written. |
| T2 | B0 | Information disclosure | Mail password leaks via config file, logs, crash output | Password only in the keychain; `MailConfig` has no password field (`crates/core/src/mail.rs`); errors carry server messages, not credentials | Provider app-passwords are as strong as the provider makes them. |
| T3 | B1 | Spoofing / Information disclosure | Man-in-the-middle on SMTP or IMAP captures credentials or mails | SMTP via lettre with rustls (implicit TLS or STARTTLS, no plaintext option); IMAP over implicit TLS with rustls, certificates checked against the OS trust store via `rustls-platform-verifier` (`crates/core/src/mail.rs` `tls_stream`) | A CA the OS trusts (e.g. corporate TLS interception) is trusted too – same as the system mail client. |
| T4 | B1 | Tampering / Elevation | Malicious reply mail (HTML, scripts, huge or malformed MIME) attacks the app | IMAP is read-only (`EXAMINE`, `BODY.PEEK[]`); mail is parsed by `mailparse`, HTML reduced to text (`strip_html`), never rendered as HTML; main webview CSP forbids remote scripts, frames and objects (`app/src-tauri/tauri.conf.json`) | Memory is bounded: sizes are fetched first, messages over 25 MB are read as headers only, and mail that answers none of our requests is dropped right after parsing; 60 s socket timeouts; UIDVALIDITY is tracked (internal review 2026-11-30, M2). Sender and subject are reduced to one line of at most 200 characters before they reach the complaint timeline, dossier or MCP (L3). Classification of replies (`crates/core/src/classify.rs`) can be fooled by wording; the user decides. |
| T5 | B2 | Tampering | Tampered catalog sends the user's data to an attacker-controlled "broker" address | Catalog embedded in the binary; online update accepted only with a valid minisign signature against `CATALOG_PUBLIC_KEY` (`crates/core/src/catalog.rs`, `crates/core/src/engine.rs`); updates disabled while no key is configured; only the maintainer can merge, and reviews outside pull requests to `/catalog/` and `/templates/` before merging (not enforced by the branch rules since 2026-12-02) | Compromise of the minisign secret key (GitHub secret `CATALOG_MINISIGN_KEY`) or of a maintainer account. No key rotation/revocation mechanism yet. Rollback to an older validly signed catalog is not prevented. |
| T6 | B2 / repo | Tampering | Malicious template (e.g. letter text that discloses more data than needed, or a wrong legal basis) via pull request | Only the maintainer can merge and reviews outside pull requests before merging (not enforced by the branch rules since 2026-12-02); templates rendered with minijinja from typed data (`crates/core/src/templates.rs`); drafts are shown before sending | Review quality; a compromised maintainer account merges without a second person. |
| T7 | B6 | Elevation of privilege | Broker web form page in the form assistant calls app commands, reads the database | Form assistant is a separate window that is not listed in any capability – only window `main` gets permissions (`app/src-tauri/capabilities/main.json`); navigation restricted to `https` (`app/src-tauri/src/commands.rs` `open_form_assistant`); the user fills in and submits forms themselves | The remote page sees whatever the user types or pastes into it, and can fingerprint the webview. |
| T8 | B3 | Information disclosure / Repudiation | Search leaks who is looking for whom, or is used to look up other people | Only the user's own profile is searched, only on maintainer-approved sites, robots.txt respected (`crates/core/src/search.rs`, `docs/legal/LEGAL-FRAMEWORK.md`) | The searched site learns the user's IP and the name searched – unavoidable for a search. |
| T9 | B4 | Information disclosure | MCP tool output (profiles, cases) reaches the AI provider | Local stdio only, no network listener; profile listings omit address and birth date; `--read-only` mode (`crates/cli/src/mcp.rs`); documented in `docs/MCP.md` | Anything the user lets the assistant read can be stored by its provider under the provider's terms. |
| T10 | B4 | Elevation / Tampering | Prompt injection (e.g. text in a broker reply) makes the assistant act against the user | MCP tools cannot send mail, delete data or assess replies; write tools are absent in `--read-only` and refused by the server even if called (`crates/cli/src/mcp.rs`, `call`) | In non-read-only mode an injected assistant can create drafts or change statuses; nothing leaves the device without the user sending it. A status change can no longer turn a draft into "sent" (`Status::can_set_manually`, internal review M1), so the record cannot claim a request went out that never did. |
| T11 | B1 | Repudiation / abuse | 404ME used to harass a broker (mass mails) or to send requests for someone else | Anti-abuse rule: one open case per person and broker, bulk creation skips blocked brokers (`crates/core/src/engine.rs`); per-hour send limit (`MailConfig::max_per_hour`); requests only for profiles the user maintains and signs as themselves; mandate text for representation (`docs/legal/`) | A user can still lie about their identity – as with any letter. |
| T12 | B1 | Denial of service | Provider blocks the account for spam-like volume | Rate limit as T11; mails sent one by one, from the user's own address | Provider policies vary. |
| T13 | B5 | Tampering / Spoofing | Compromised dependency or build injects code into the release | `Cargo.lock` committed and enforced with `--locked` / `cargo fetch --locked` in `.github/workflows/release.yml`; `cargo audit` in CI with documented exceptions (`.cargo/audit.toml`); reproducible-build settings (`SOURCE_DATE_EPOCH`, `--remap-path-prefix`, deterministic tarballs) | Dependencies are not vendored or reviewed line by line; GitHub Actions are pinned by major tag, not commit SHA. |
| T14 | B5 | Tampering / Spoofing | Download replaced (mirror, compromised release, MITM) | `SHA256SUMS` over all release assets and GitHub build-provenance attestations (`actions/attest-build-provenance`), verification steps in `docs/RELEASING.md`; code signing for the desktop app when certificates are configured | Users who do not verify. Unsigned installers trigger OS warnings that users learn to click away. |
| T15 | B0 | Tampering | Data folder edited behind the app's back (e.g. evidence swapped) | Data folder permissions; each evidence file stored with its SHA-256 in the encrypted database (`crates/core/src/engine.rs`, `crates/core/src/store.rs`) | Same-user malware can change both. |
| T16 | B7 | Tampering / Information disclosure | Tampered or malicious leak list (compromised HIBP, TLS interception) injects text into letters, the app or the MCP, or invents leaks | Names checked against a strict pattern, duplicates dropped; titles, descriptions and data classes reduced to one line of plain text and cut (`crates/core/src/leaks.rs` `parse_list`); size cap 20 MB, 30 s timeout, no redirects; letters use only name, title, date, domain and data classes, and every letter is a draft the user reviews; the company's contact is entered by the user, never taken from the list | A forged list can show leaks that never happened; the user sees HIBP's link for every leak. The list is not signed (HIBP offers no signature). |
| T17 | B7 | Information disclosure | Email addresses reach HIBP | Only on the user's explicit consent (stored with a timestamp) and with the user's own key from the keychain; only the profile's own addresses; the request carries nothing else (`crates/core/src/engine/leak_ops.rs` `prepare_hibp_check`); the MCP server cannot run it | HIBP learns which addresses were searched from the user's IP. |
| T18 | B1 | Information disclosure | Mailbox scan for leaks reads more of the mailbox than needed | Read-only (`EXAMINE`), only IMAP envelopes (`UID ENVELOPE`), never bodies, newest 20,000 messages; sender domains stay in memory, only matches with the leak list are stored (`crates/core/src/mail.rs` `fetch_sender_domains`) | The envelope also carries subjects and recipients over the user's own TLS connection; 404ME discards them. |
| T19 | B8 | Spoofing / Tampering | A forged "result mail" (sender spoofed as hpi.de, uni-bonn.de or haveibeenpwned.com) or a crafted pasted text invents leaks, injects text, or exhausts memory | The server selects mails by sender domain, the sender is re-checked per RFC 5322 on the device (look-alike domains do not count); results count only for the profile's own addresses (recipient); leaks from a mail count as confirmed only when the user's provider confirmed the sender (DMARC pass, or DKIM/SPF pass for the service's domain); only leaks of the HIBP list are recorded, names cut and cleaned, at most 500 entries, 50 mails of at most 2 MB, pasted text at most 200,000 characters; pasted leaks are recorded only after the user ticks them (`crates/core/src/leak_services.rs`, `mail.rs` `fetch_from_domains`) | A forged mail can still add unconfirmed leaks, which the user sees with a warning. |
| T20 | B8 | Information disclosure | A password or an address reaches a third party | Passwords: only five hex characters of the SHA-1 hash leave the device, answers padded, the password is neither stored nor logged, and no MCP tool accepts one. HPI/Bonn: 404ME never sends anything to them – the user submits the form in the separate window (no IPC, private session). XposedOrNot: only after explicit, revocable consent that names plain text and India; the MCP server cannot run it | XposedOrNot and the checkers learn the addresses the user checks. |

## 4. Residual risks (summary)

1. **Same-user malware** defeats local protections (keychain access, open database, keylogging). Out of reach for an application.
2. **Unencrypted exports**: dossier zips, `.eml` drafts and exported files are plain files – users must store and delete them deliberately.
3. **Catalog signing key** is a single point of trust; no rotation, revocation or anti-rollback yet.
4. **AI provider** sees whatever the user lets the MCP client read.
5. **Supply chain**: hundreds of transitive crates (Tauri, GTK on Linux). Known unmaintained/unsound crates are tracked in `.cargo/audit.toml`; none is a known exploitable vulnerability in 404ME's use.
6. **IMAP client** is `imap` 3.0.0-alpha (the maintained line of the crate); pinned exactly and only used read-only.

## 4a. Internal security review 2026-11-30

A read-only review of the code (not the independent external review M3.5) found no high-severity issue. Findings and their status:

| # | Finding | Status |
|---|---|---|
| M1 | A status change could mark a draft as "sent" without sending (also via MCP) | Fixed: `Status::can_set_manually`, error `draftNotSent`; test `draft_cannot_be_marked_sent_by_status_change` |
| M2 | IMAP sync loaded the whole INBOX into memory, no socket timeout, UIDVALIDITY ignored | Fixed: sizes first, 25 MB cap (headers only above), non-replies dropped at once (`ReplyFilter`), 60 s timeouts, UIDVALIDITY stored |
| L1 | Dossier export failed for two evidence files with the same name | Fixed: numbered entries; covered in `evidence_lives_in_the_database_and_exports` |
| L2 | Search followed redirects to any host or plain http; bodies unbounded | Fixed: redirects only https and same host (max 3), 5 MB cap. Search is still off for every broker (no `robots_ok`) |
| L3 | Reply sender/subject could inject lines into complaint, dossier and MCP | Fixed: one line, control characters removed, 200 characters; Markdown cells escaped |
| L4 | MCP returns more personal data than documented | Documented in [MCP.md](MCP.md) (letter texts incl. birth date where used) |
| L5 | MCP `record_finding` took any string as URL | Fixed in the core for every caller (http/https only) |
| L6 | Stored mail password followed a changed server | Fixed: password must be entered again when SMTP/IMAP host or user name changes (`check_host_change`) |
| L7 | Catalog download without timeout, size cap or validation | Fixed: 30 s timeout, 10 MB cap, https-only redirects, `validate()` after the signature check (online updates stay off without a key) |
| – | Pop-ups in the form assistant | Now explicit: https pop-ups open in the system browser, nothing else opens |

## 4b. Second internal review 2026-11-30 (agent panel)

Five reviewers with one lens each (mail and network, storage and secrets, desktop app, MCP/catalog/templates, supply chain and release) read the code; every finding was then checked by an independent reviewer who tried to refute it. 21 findings survived, none high, two medium. This is still an internal review; the independent external review (M3.5) is tracked as a GitHub issue.

| # | Finding | Severity | Status |
|---|---|---|---|
| R1 | Release build jobs kept a write-enabled `GITHUB_TOKEN` in `.git/config` while running third-party build code | medium | Fixed: workflow default `contents: read`, `persist-credentials: false` on every checkout, only the final publishing job can write |
| R2 | Third-party actions pinned by moving tags in jobs that see signing secrets | medium | Fixed: every action pinned to a commit SHA, Dependabot keeps the pins current |
| R3 | Provenance attested whatever was in the draft release, not what CI built | low | Fixed: build jobs hand over artifacts; the publishing job hashes, attests and uploads exactly those (this also fixed installers missing from `SHA256SUMS` in dry runs) |
| R4 | Dry runs signed the catalog from any branch | low | Fixed: no catalog signing in dry runs |
| R5 | `github.ref_name` interpolated into shell scripts | info | Fixed: passed through `env` |
| R6 | Local signing script replaced the attested DMG and `SHA256SUMS` | low | Fixed: the signed DMG is added under its own name with its own `.sha256`, only to a draft release whose tag on GitHub matches HEAD |
| R7 | EHLO sent the device's hostname (copied into `Received:` headers brokers see) | low | Fixed: EHLO `localhost`, lettre `hostname` feature removed |
| R8 | Replies that carry a known reference were kept without limit (memory), progress saved only on success | low | Fixed: at most 100 replies / 100 MB per sync, the rest is fetched next time; attachments are no longer decoded as text |
| R9 | After a UIDVALIDITY change, replies were stored again | info | Fixed: a reply with the same SHA-256 is not stored twice for a case |
| R10 | Only the first reference in a reply was tried | low | Fixed: the first reference that belongs to a case is used |
| R11 | `test_smtp` sent the stored password to any host while no database was open | low | Fixed: without an open database the password must be typed |
| R12 | A keychain password left from an earlier installation could go to a new host on first setup; old user names kept their passwords | low | Fixed: first setup asks for the password if one is stored; passwords of a replaced user name are deleted |
| R13 | CLI `mail setup` changed the IMAP host without asking for the IMAP password | low | Fixed: a separate IMAP password for the old host is removed, IMAP then uses the newly entered password |
| R14 | Deleted profiles stayed recoverable in freed database pages and the WAL | low | Fixed: `secure_delete`, checkpoint and `VACUUM` after deleting a profile |
| R15 | Evidence file names were not normalised (backslashes, control characters) | info | Fixed in the core for every caller (`safe_file_name`), test `evidence_names_are_plain` |
| R16 | Form assistant used the shared, persistent web profile (tracker cookies, typed data shared across brokers) | low | Fixed: private (incognito) profile, a fresh window per form |
| R17 | Form assistant showed no address while following any https navigation | low | Mitigated: the window title always names the host actually shown |
| R18 | An assistant could be talked by reply text into closing a case or recording a complaint (MCP) | low | Fixed: MCP refuses `completed`, `rejected`, `complaint_filed`, `escalated`; the person sets them |
| R19 | Replies are matched to a case without any sender check (From/DKIM) | low | Fixed: a reply whose sender domain is none of the broker's, or whose DMARC/DKIM result at the user's provider failed (`Authentication-Results`), is kept but marked with a warning in the timeline and on the command line |
| R20 | Broker pages can open https links in the system browser (pop-ups) | info | Fixed: the form window navigates freely only within the broker's domain; links and pop-ups to other sites ask first (open here, in the browser, or not at all) |
| R21 | SMTP (bundled roots) and IMAP (OS verifier) use different certificate trust | info | Fixed: SMTP verifies certificates with the operating system, like IMAP; test `smtp_refuses_a_certificate_for_another_host` |

## 4c. Agent arena 2026-12-01 (adversarial review)

Instead of a further read-through by the maintainer (decision 2026-11-30), five attackers – one per attack surface (MCP server, mail in and out, Tauri boundary and frontend, local storage and files, network/catalog/release pipeline) – tried to break the current code with proofs of concept in throwaway copies; for each attacker an independent skeptic tried to refute every finding and reran the proofs. 9 findings survived, all low (the catalog finding was claimed as medium and rated low by its skeptic); none was high. The attackers found nothing in: CSP and IPC of the main window, the form window's missing IPC access, profile import, zip/dossier paths, people search (redirects, size cap, robots.txt), catalog signature check, workflow injection. This is still an internal review; the independent external review remains a GitHub issue.

| # | Finding | Severity | Status |
|---|---|---|---|
| A1 | MCP `set_status` could move a completed case to "found again" without a recorded finding – irreversible, and it reopened new requests to the broker | low | Fixed: the core refuses "found again" without a finding for that case (`refoundNeedsFinding`); MCP no longer offers it |
| A2 | `record_finding` stored the raw address; line breaks (dropped by the URL parser) injected paragraphs into the complaint | low | Fixed: the parsed address is stored (max. 2,000 characters); the timeline text is one line |
| A3 | "Overdue" could be set right after sending, and a "no response" complaint drafted before the deadline | low | Fixed: both are refused before the deadline (`notOverdueYet`); MCP no longer offers "overdue" (the deadline check sets it) |
| A4 | macOS reports frame loads in the form window like page changes: captcha frames raised the "leaves the broker's site" question before any click | low | Fixed: captcha widgets (reCAPTCHA, hCaptcha, Cloudflare Turnstile) and `about:blank` frames load without asking; other third-party frames stay blocked. Residual: a page embedding other third-party frames still shows the question |
| A5 | Catalog version was the newest `last_verified`: signed corrections or removals were refused, a future date blocked all later catalogs | low | Fixed: explicit `catalog/VERSION`, compared numerically; CI requires a raise with every catalog change (`scripts/check-catalog-version.sh`); `last_verified` may not lie in the future |
| A6 | Broker-controlled subjects went unescaped into the dossier Markdown (images, links, HTML) | low | Fixed: table cells and subjects are escaped |
| A7 | Discarding a draft left its plaintext evidence exports and dossier zip on disk | low | Fixed: discarding removes them, like deleting a person |
| A8 | Sender check (R19) read an address inside a From comment or a second mailbox | low | Fixed: From is parsed per RFC 5322; exactly one mailbox is required |
| A9 | Sender check (R19) ignored SPF failures without DMARC, counted a DKIM pass of any domain, and was missing for replies added by hand | low | Fixed: without DMARC only a pass for the From domain verifies; if the provider checked and nothing passed for it, the reply is marked; replies added by hand get the same check |

## 5. Out of scope

- Security of the user's mail provider, operating system, keychain implementation and browser.
- Behaviour of data brokers after receiving a request (e.g. ignoring it, re-collecting data) – handled by deadlines, reminders and complaints, not by security controls.
- Physical coercion, legal compulsion of the user.
- Anonymity: requests are sent in the user's name by design; 404ME does not hide the user from brokers or from their mail provider.
- Third-party MCP clients and AI providers and what they do with data handed to them.
- Forks and unofficial builds.

## 6. Maintaining this document

Update it when a new network connection, a new window/webview, a new MCP tool, a new storage location or a new release artefact is added. Review `.cargo/audit.toml` and this document before every stable release.
