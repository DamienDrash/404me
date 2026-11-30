# Changelog

All notable changes. Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versions follow [SemVer](https://semver.org/) with release stages as in [docs/VERSIONING.md](docs/VERSIONING.md).

## [Unreleased]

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
