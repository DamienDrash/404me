# Changelog

All notable changes. Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versions follow [SemVer](https://semver.org/) with release stages as in [docs/VERSIONING.md](docs/VERSIONING.md).

## [Unreleased]

### Changed (dashboard)
- The weekly chart is replaced by three **insight instruments** on dark cards (docs/DESIGN-LANGUAGE.md §6.8):
  - **Flow:** brokers per phase each week, as smooth bands with glowing edges, with the counts below (removed, in progress, stuck), the median time to the first reply, the fastest reply and the longest wait.
  - **Status heatmap:** one row per broker and one column per week; colour and dot size show the phase (found, requested, answered, removed, stuck, back again).
  - **Response space (3D):** when a request was sent, the kind of broker and the days until the first reply, with the one-month deadline as a plane. Drag or use the arrow keys to turn it.
  - Every instrument has a table view; the palette is checked for contrast and colour-vision deficiency.
- The core dashboard has per-broker `tracks` (phase per week, sent, first reply, completion) next to the weekly counts.

## [1.0.0-alpha.1] – 2026-11-30

First release, stage alpha: all features for 1.0 work end to end (docs/VERSIONING.md). For testers with real cases; bugs are expected.

- Windows is offered as an NSIS installer (`setup.exe`) only; the MSI format cannot carry pre-release versions such as `1.0.0-alpha.1`.

### Changed
- **New design language** ([docs/DESIGN-LANGUAGE.md](docs/DESIGN-LANGUAGE.md)): a dark glass sidebar with a liquid active tab, a context rail with the actions of each screen and a collapsible icon rail (`⌘B`, search with `⌘K`); calm content cards with mono metadata, status pills, deadline bars, tabs with counts, a "Needs you" queue and step timelines; glass dialogs, toasts and onboarding; a success animation after sending and creating. Every animation has a reduced-motion path; glass falls back to solid under reduced transparency and forced colours.
- Fonts Manrope and JetBrains Mono (OFL) and Lucide icons (ISC) are bundled locally; licence texts ship in `licenses/`.

### Added (towards alpha)
- **Dashboard** as the start screen (app), `404me dashboard`, `history`, `outcome`, `recheck` (CLI) and the MCP tool `get_dashboard`. It shows where you are listed, progress and history, using only states backed by evidence (a finding or the broker's reply). The history is replayed from the event log ([docs/DASHBOARD.md](docs/DASHBOARD.md)).
- Reply class "no data held", recorded separately from "deleted" as the outcome of a completed case; can be corrected by the user.
- Re-check reminder after a deletion (default 6 months, 1–24).
- Notice on letters whose template has not been legally reviewed yet (app and CLI); reviews are tracked in `templates/reviews.json`.
- User guide ([docs/USER-GUIDE.md](docs/USER-GUIDE.md)), threat model ([docs/THREAT-MODEL.md](docs/THREAT-MODEL.md)), accessibility notes and screen reader test protocol ([docs/ACCESSIBILITY.md](docs/ACCESSIBILITY.md)).
- Release integrity: `--locked` builds, `SOURCE_DATE_EPOCH`, deterministic CLI tarballs, buildinfo, `SHA256SUMS` and build-provenance attestations; `cargo audit` in CI.
- Accessibility:
  - focus moves to the heading on screen change,
  - the chart can be operated with arrow keys,
  - swatches stay visible in forced-colours mode.

### Changed
- Database migrations run in a transaction each and are tested; a database from a newer version is refused instead of being opened.
- The app no longer holds the database lock during network calls (sending, fetching replies, search, catalog update); a draft cannot be sent twice at the same time.
- IMAP uses rustls and the operating system's trust store (`imap` 3, native-tls removed).
- Minimum Rust version 1.89 (was wrongly stated as 1.85).

### Fixed
- Every app command is now permitted for the main window. A test checks this, so a new command can no longer be rejected at runtime.
- The dashboard history starts at the recorded send date, also when the send was recorded later.
- CLI: reply suggestions are translated, and `tick` prints readable lists.
- Linux: drop-down lists were unreadable (light text on the native white GTK control). They now use their own arrow and the app's colours on every platform.
- Release: the Linux CLI is built on a fixed runner image (`ubuntu-26.04`), and the build info records the C compiler, because it is part of the build result.

### Security (internal review 2026-11-30)
- A draft can no longer be marked as sent by a status change (also not by an AI assistant via MCP); only sending or recording a self-sent letter does that.
- Fetching replies keeps memory bounded: sizes first, messages over 25 MB as headers only, unrelated mail dropped right away; socket timeouts; a renumbered mailbox (UIDVALIDITY) is detected.
- Sender and subject of replies become a single short line before they reach the complaint, dossier or MCP.
- A stored mail password is not used for a changed server or user name; it must be entered again.
- Search and catalog downloads have size caps, timeouts and https-only redirects (search stays on its host); a downloaded catalog is validated after its signature check.
- Two evidence files with the same name no longer break the dossier export; findings accept web addresses only.
- Pop-ups in the form assistant open in the system browser (https only).
- [docs/MCP.md](docs/MCP.md) now says which personal data the assistant can read (letter texts incl. birth date where used).

### Security (second internal review 2026-11-30, agent panel)
- Release pipeline: build jobs run with read-only access and keep no token in the checkout; one final job hashes, attests and publishes exactly the files CI built; every action is pinned to a commit SHA (Dependabot keeps them current); dry runs never sign the catalog. This also fixes installers missing from `SHA256SUMS` in dry runs.
- SMTP no longer sends the device name in EHLO (it ended up in `Received:` headers brokers see).
- Reply fetching keeps at most 100 replies / 100 MB per sync and continues next time; attachments are no longer decoded as text; a reply already stored is not stored again.
- Stored mail passwords: never sent to a host while the account is unknown, removed when the user name changes; CLI `mail setup` drops a separate IMAP password of an old host.
- Deleted profiles are overwritten in the database file (`secure_delete`, `VACUUM`).
- Evidence file names are normalised.
- Form assistant: private browsing profile, a fresh window per form, the window title names the site actually shown.
- MCP: an assistant can no longer set `completed`, `rejected`, `complaint_filed` or `escalated`; the person does.
- Details and the three open low/info items: [docs/THREAT-MODEL.md](docs/THREAT-MODEL.md) section 4b.

### Added (release)
- `scripts/release-macos.sh`: signed and notarized macOS download (Developer ID from the maintainer's keychain), added to the draft release under its own name.
- Nightly CI run on Linux, macOS and Windows (evidence for the internal test phase S2).

### Fixed (accessibility)
- Screen readers no longer read the decorative cursor after "Person not found".

### Changed (translation)
- Errors carry stable codes; the app translates them instead of matching English sentences (M2.4). `check:i18n` fails if a code has no text.

### Added (development)
- Live mail test against a real mailbox (`crates/core/tests/live_mail.rs`, ignored by default): sends one request to the account's own address and finds it again over IMAPS; optionally a second account answers like a broker and the reply must be attached and classified. Passwords only from the environment.
- `npm run preview:mock` shows the interface in a browser with invented sample data, for UI and accessibility tests without the backend.

### Fixed (functional run 2026-11-30)
- Sent letters are no longer rewritten afterwards; drafts state the deadline from the day the text leaves 404ME.
- Complaint and dossier date the deadline expiry and replies with the actual date; attachments use the same file names as in the dossier.
- Dossier timeline is readable; a self-sent .eml is stored as evidence.
- Command line: short IDs for `--profile`, honest message for `found`, notice for `search` without search pages.
- App: disabled primary buttons are recognisable as inactive.

### Added
- Rust core `four04me-core`: catalog (embedded, signed updates prepared), request templates, encrypted local database (SQLCipher, key in the OS keychain), SMTP sending, `.eml` drafts, IMAP fetching with matching and status suggestion, deadlines under Art. 12(3) GDPR, reminders, complaints under Art. 77, re-findings, search (approved sites only, robots.txt), evidence archive and dossier export.
- Legal guard rails in the core: one open case per broker, new request only after a re-finding, deadline extension max. 3 months, no CAPTCHA automation, no automatic legal assessment, no storage of ID documents.
- Command line `404me`.
- MCP server `404me mcp` (stdio, local): read cases, prepare drafts, check deadlines – without sending, deleting or legal assessment; `--read-only` ([docs/MCP.md](docs/MCP.md)).
- Versioning with release stages (pre-alpha, alpha, beta, stable) according to docs/VERSIONING.md; shown in `404me --version` and in the app; checked in CI and on release.
- Eight languages (DE, EN, FR, ES, IT, RU, BG, TR) for the interface, command line and letters. By default letters are written in the language of the country where the recipient is based; selectable per profile. Translated templates have not yet been legally reviewed.
- Support via GitHub Sponsors; licence notice with the author's name (NOTICE).
- Desktop app (Tauri 2 + Svelte).
- Catalog: 48 brokers (DE, EU, GB, US) and 28 supervisory authorities, each with source and verification date (CC0-1.0).
- Documentation: concept, legal framework with research notes, catalog guide, notes for organisations, release process, contributor guide and code of conduct.
