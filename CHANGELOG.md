# Changelog

All notable changes. Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versions follow [SemVer](https://semver.org/) with release stages as in [docs/VERSIONING.md](docs/VERSIONING.md).

## [Unreleased]

## [1.0.0-rc.3] – 2026-12-27

Third release candidate. It fixes a high-severity error of rc.2 in the desktop app, found in the screen reader round (docs/TEST-ROUNDS.md, RC/6). The command line program has no functional change. The seven days without a critical bug count again from this release.

### Fixed
- **Dashboard stayed on "loading"** when exactly one broker was in the chart and the history covered at least two calendar weeks, for example one request sent last week. The app opens on the dashboard, so it looked stuck; cases, catalog and settings kept working and no data was affected.
- **Data leaks and the form assistant** no longer fail to show when the same email address, phone number or earlier address is entered twice in a profile.

## [1.0.0-rc.2] – 2026-12-26

Second release candidate. Internal test rounds found high-severity errors in deadlines, extensions and follow-up letters of rc.1; they are fixed here (docs/TEST-ROUNDS.md, RC/1 to RC/4). Please update before you send a reminder or a complaint. The seven days without a critical bug count again from this release.

### Added
- Container image on GitHub's registry for every release: `ghcr.io/damiendrash/404me` (docs/PACKAGING.md).
- Website generator (`site/`): German and English pages for every broker, with contact, letter and steps, built from the catalog, plus "How it works" (a close look at the app) and "Contribute". Published at <https://damiendrash.github.io/404me/>.

### Fixed
- **Deadlines follow EU rules:** a deadline includes its last day. If it ends on a Saturday, Sunday or a public holiday kept in most EU countries, it runs until the next working day (EDPB Guidelines 01/2022, paras 160–161). Purely national holidays are not covered. Until now a reminder or complaint could say too early that the deadline had passed.
- **Deadline one to three days off** for requests sent shortly after midnight around the turn of a month: counted in local calendar days.
- **Extensions:** recording one discards unsent reminders and "no answer" complaints that state the old deadline, also those left by rc.1, and the case waits for an answer again; the new deadline gets its own reminder before a complaint. The history keeps the date of the deadline that was missed. An exported letter stays on record but cannot be sent or exported again.
- **Extensions recorded with 1.0.0-alpha.1** end on the day you entered, no longer a day later.
- **Deadline text in drafts:** only the deadline sentence is brought up to date; dates in your own words stay as you wrote them.
- **Found again:** a complaint about it can be recorded as filed. The three-month watch on the authority runs per complaint. A reminder sent before `tick` noticed the missed deadline now moves the case on.
- **`tick` no longer stops** at a case without a known supervisory authority; it names that case and processes all others.
- **Complaints:** written in the language of the person's country, as documented; no stray "None" under the authority's name; a reply from an unconfirmed sender is marked neutrally instead of with a note addressed to you; "after confirmed erasure" is no longer claimed when the broker said it held no data (all eight languages, not legally reviewed). Marking a complaint as sent starts the three-month watch on the authority.
- **Mandates** are written in the language of the person's country and always cover access for credit agencies, whose letter asks for it.
- **Reminders:** asking for one again, also over MCP, returns the open draft instead of a second one.
- **Letter on record:** showing a draft after its .eml was exported no longer changes the stored text; without an export, the text states the deadline of the date you enter. A send date of tomorrow is refused.
- **`send`** ends with an error when something was not sent, and gives the reason in your language. The dossier's "Time (UTC)" column shows UTC.
- Container: the image no longer carries a demo key and a database made with it. A new `/data` volume used to receive that database, and your own key could not open it; now the database is created with your key on the first start.

## [1.0.0-rc.1] – 2026-12-03

Release candidate for 1.0.0: from now on only critical bugs are fixed. Stable follows after at least 7 days without a critical bug, with the nightly CI green every day and three internal test rounds on this candidate (ROADMAP S2). All findings of internal test round B2/1 (#34–#37) are fixed.

### Fixed
- **Deadline in letters from the send date** (#34): a printed letter or form text marked as sent on an earlier day states the deadline from that day, like the stored deadline, so letter and reminder agree. An exported .eml stays exactly as it was exported.
- **Letters for a represented person** (#35): they end with the representative's address and email (all eight languages), and CLI and app say to enclose the mandate signed by the person and attach it to the case.
- **Letter and web-form cases export as text** (#36): `404me draft <ref>` saves their text (recipient or form address, subject, letter) to print or copy into the form and names the `mark-sent` channel; after `request`, the hint says how each draft goes out instead of always suggesting `send --all-drafts`.
- **Command line polish from test round B2/1** (#37): a mandate cannot end in the past and names the recipient once; `remind` shows the reminder `tick` already drafted instead of a second one; `escalate --to ""` is refused; `complaint-filed` with a case reference points to the case's complaint; the hint after `found` names `--profile`; without a terminal, `request`, `leaks import` and `profile add` name the flag or command to use instead of "not a terminal"; `set-status` lists the valid statuses; `dashboard` of several people shows a person column; an empty `brokers --search` says so; French "néant" instead of "aucun".
- **Command line in your language** (#37): errors from the core are shown in the interface language (kind and message, as in the app; where the app points to a screen, the CLI names its command), "not found" errors for requests, people and leaks carry a code; `broker <id>` shows labelled fields instead of raw YAML (`--yaml` keeps the catalog entry); `send` without `--yes` and any other question without a terminal say what to do.

### Documentation
- README compares 404ME with paid removal services, cost first; the full comparison with sources is in docs/COMPARISON.md.
- SECURITY.md: continuity – a successor is designated for the maintainer's GitHub account.

## [1.0.0-beta.1] – 2026-12-03

First beta: feature freeze, bug fixes only until 1.0.0. Beta criteria and their evidence: ROADMAP "Reifegrad" (B1 and S1 dropped by maintainer decision on 2026-12-02; B2 met by three internal test rounds, see docs/TEST-ROUNDS.md).

### Changed (stage)
- **Stage beta.** Signed and notarized macOS installer, online catalog updates proven, screen reader tests with VoiceOver and NVDA, three internal test rounds. The installer test can now also test a release dry run before a tag.

### Added
- **Free leak checks for your own address and passwords** ([docs/LEAKS.md](docs/LEAKS.md#free-searches)): the HPI Identity Leak Checker and the Uni Bonn Leak Checker open on their own pages inside the app (you submit the form yourself, as both forbid automated requests); 404ME picks up their result mails over IMAP (only mails from those services, read-only), reads them, matches the leaks to the HIBP list and records them – confirmed only if your mail provider confirmed the sender. HIBP's free website search can be copied into 404ME (you pick the leaks to record), HIBP's free notification mails are picked up too, the paid HIBP key stays available. Password check through Pwned Passwords (k-anonymity: five characters of the SHA-1 hash, padded answers; the password is never stored). XposedOrNot as an opt-in with a warning (plain-text address to a service run from India). New in the CLI (`leaks service`, `leaks results`, `leaks import`, `leaks password`, `leaks xon`, `leaks check --results/--xon`), the MCP server (`leak_check_results`, read-only; no password or network tool) and the app.
- **Data leaks** ([docs/LEAKS.md](docs/LEAKS.md)): which known data leaks concern a person, what leaked, which company it leaked from, and what to do next. The public leak list comes from Have I Been Pwned (CC BY 4.0, shown with attribution). Leaks are found by matching services the person names or the senders in their mailbox on the device, or – with the person's own paid key and explicit consent – by searching their email addresses at HIBP. Each leak gets steps that fit what leaked (passwords, two-factor sign-in, payments, identity theft, phishing) and letters to the company that run as ordinary cases with deadlines and reminders: an access request about the leak (Art. 15, optional erasure under Art. 17; it never mentions money), a separate compensation claim under Art. 82 (only for a confirmed leak, after the access request, for one's own profile, never part of a bulk send) and a complaint with the new reason `breach`. New in the command line (`404me leaks …`), the MCP server (offline: matching, drafts, no network) and the app (screen *Data leaks*). Letters in all eight languages; not legally reviewed yet. Database schema v3 (tables `leaks`, `leak_controllers`), migration tested.
- **Install instructions tested by agents:** three simulated users (beginner, intermediate, expert) set up the MCP server from the docs alone. llms-install.md now gives checksum commands, absolute paths, the Gatekeeper note, client configuration locations, the read-only tool list, and says that `init` and `profile add` need a terminal; MCP.md documents `FOUR04ME_HOME` and `FOUR04ME_DB_KEY`; RELEASING.md shows truly offline provenance checks.
- **Container image:** `packaging/docker/Dockerfile` runs the MCP server from the released, checksum-verified program; a CI job builds it and checks the MCP handshake. Used for Glama's automated checks.
- **Test coverage is measured:** a CI job reports line and region coverage of core and command line (cargo-llvm-cov); 68.6 % of lines on 2026-12-01, core library about 81 %.
- **OpenSSF Best Practices:** the project is registered (project 17349, level passing) with a badge in the README; `fuzz/osv-scanner.toml` repeats the documented exceptions for the fuzzing lockfile; CONTRIBUTING.md states the test policy (tests with every change, CI on three systems, warnings as errors).
- **Online catalog updates are signed:** the public minisign key ships with the app; an update takes the newest published release whose catalog carries a valid signature.
- **People search with terms check:** the terms of use and robots.txt of the seven people-search sites were checked. Das Örtliche is on by default; sites with unclear or restrictive terms are off and can be switched on per site (settings, `404me search --allow`) by users who have the site's permission. robots.txt always applies.
- **Nightly CI watch:** a failed nightly run opens (or updates) an issue, a green night closes it.
- **Source archive for the letters** (`docs/legal/sources/`): SHA-256 and Wayback Machine snapshot for every model letter the templates were compared with, unmodified copies where the licence allows (CC0, EDPB, CNIL CC BY-ND, ICO OGL v3). Lawyers are invited to review the letters in issue #7.

### Security
- **Agent arena (docs/THREAT-MODEL.md section 4c):** nine low-severity findings fixed. An assistant can no longer mark a case "found again" without a recorded finding, or "overdue" before the deadline; a "no response" complaint needs a passed deadline. Finding addresses are stored normalised. The dossier escapes text from brokers. Discarding a draft removes its exports. The sender check parses From per RFC 5322, counts only a pass for the sender's own domain, also flags SPF failures without DMARC, and also runs for replies added by hand. The form window loads captcha frames without asking.
- **Catalog version** is an explicit `catalog/VERSION`, compared numerically; CI requires a raise with every catalog change, so signed corrections and removals reach users.
- **Sender check for replies (R19):** a reply from a domain that is none of the broker's, or whose DMARC/DKIM check failed at the user's provider, is kept but marked with a warning.
- **Form window stays on the broker's site (R20):** links and pop-ups to other sites ask first.
- **SMTP checks certificates with the operating system (R21),** like IMAP.
- **Fuzzing:** cargo-fuzz targets for broker replies, the sender check and the online catalog (`fuzz/`), run weekly with AddressSanitizer (`.github/workflows/fuzz.yml`); about 530,000 inputs locally without a crash. The sender check now compiles its patterns once (about 12× faster).
- `osv-scanner.toml` lists the 12 known unmaintained/unsound notices from Tauri, keyring and YAML dependencies with reasons and an expiry date, for OSV-Scanner and the OpenSSF Scorecard; CI checks that each is explained in `.cargo/audit.toml` and that `cargo audit` finds no vulnerability.
- Every release carries its signed provenance bundle `404me-<tag>.intoto.jsonl` for offline verification; added to v1.0.0-alpha.1 afterwards.
- `serde_with` 3.17 → 3.25 (GHSA-7gcf-g7xr-8hxj, build-time dependency of Tauri). SECURITY.md states response times and coordinated disclosure.

### Changed (sponsoring)
- README section "Support 404ME" (what sponsoring pays for, that it unlocks nothing); the app's support text says where the money goes, in all eight languages.

### Added (distribution)
- **MCP Bundle** `404me-mcp-<version>.mcpb` for one-step installation in Claude Desktop and other MCPB clients (macOS universal, Windows, Linux x86_64), built after each release from the release's own verified CLI archives, with its own provenance, and published to the official **MCP Registry** as `io.github.DamienDrash/404me` (`.github/workflows/mcp-bundle.yml`, `scripts/mcpb/build.py`).
- OpenSSF Scorecard and CodeQL (Rust, TypeScript, workflows); REUSE compliance (`REUSE.toml`, `LICENSES/`, CI check); `glama.json`; more README badges.
- `llms-install.md` (installation steps for AI agents such as Cline) and a 400×400 logo `assets/icon-400.png` for MCP marketplaces.
- Package manifests for Homebrew (formula and cask), winget and Scoop in `packaging/`, generated per release by `scripts/packaging/generate.py` and installed on macOS, Linux and Windows by the `Packages` workflow (docs/PACKAGING.md). Published: Homebrew tap `damiendrash/tap` (formula `four04me`, cask `404me`) and Scoop bucket `DamienDrash/scoop-bucket`; the winget submission is prepared.

### Changed (README and CLI output)
- **Own grounds for the objection in the app and over MCP:** the broker catalog has an optional field *Add your own reasons*; the MCP tool `create_requests` takes `objection_reasons`. As with `--objection-reasons`, only then does the letter add the Art. 21(1) objection.
- When a search site is off because its terms are unclear, the app says why and where to switch it on.
- README has sections for the **desktop app**, the **command line** and the **AI assistant (MCP)**, each with an animation (`assets/demo/`): the app in mock mode with invented sample data, and real `404me` / `404me mcp` output from a throwaway database. `scripts/demo/record.sh` re-creates them from the current code.
- CLI tables are compact (rounded frame, no lines between rows).
- The note about unreviewed letter templates names the language in parentheses instead of inside the sentence.

### Fixed
- **Complaint to the right authority:** a German profile without a federal state got its complaint addressed to another state's authority. A German profile now needs its federal state (the app form requires it); an older profile without it gets a clear message instead of a wrong letter (internal test round B2/1).
- **Dates in local time:** dates were shown and read in UTC, so a letter marked sent just after midnight showed the previous day and its deadline came one day early. Dates are now shown and typed in local time.
- The CLI no longer panics when its output goes into a program that stops reading early (`404me show X | head`).
- A send date in the future, an extension that ends before the deadline, and a mistyped broker id (`request --broker`) are refused.
- **Screen readers** (VoiceOver and NVDA runs, B6): the skip link works in WebKit; a new onboarding step and an opened case are announced; the people-search switches carry the site name; the letter text carries its language, so screen readers use the right voice; zoom with `Ctrl`/`⌘` + `=` and `-` works.
- **No follow-up letters with false statements:** a reminder, an identity reply or a complaint could be drafted for a request that was never sent (app, CLI and MCP), with sentences such as "despite a reminder … did not respond" and blank dates ("On  I sent you …"). They now need a sent request (new error code `caseNotSent`); a reminder and a "no response" complaint also need an expired deadline (`notOverdueYet`), a "rejected" complaint a recorded rejection (new code `complaintNeedsRejection`), a "found again" complaint a finding after the request (`refoundNeedsFinding`). A finding recorded while only an unsent draft exists is kept, but no longer tied to the draft.
- **MCP server robustness:** a line with invalid UTF-8 ended the server; it now gets a parse error (-32700) and the server keeps running. Messages that are not JSON objects (`42`, `"hello"`, an empty batch) get "invalid request" (-32600). Tool `arguments` that are not an object, or that contain a property the tool's schema does not declare, are refused with -32602 naming the property. Error messages quote client input only up to 200 characters.
- `--lang` (or `FOUR04ME_LANG`) with an unsupported value prints a one-line warning listing the valid languages instead of switching to English silently (CLI and `404me mcp`).
- The database file `404me.db` and its WAL files are owner-only (0600) on Unix, like the folders around them; an existing file is tightened on the next start.
- A reply without a declared charset lost its umlauts, so "gelöscht" was not recognised and the reply was classified "unknown". Such replies are now read as UTF-8, or as Windows-1252 if they are not valid UTF-8.
- `.eml` export for a represented person: the From line paired the agent's name with the person's or the mail account's address; it now carries the agent's name and address, as the letter does.
- A core test read the real OS keychain; it now runs without it.
- MCP `create_requests` created duplicates when a broker was named twice or both by id and by category.
- Dashboard rows are sorted by broker name without regard to case.
- The app's mock data showed the stage "pre-alpha" instead of "alpha".

### Changed (release)
- **Linux CLI runs on older systems:** it is built on the fixed image `ubuntu-22.04` instead of `ubuntu-26.04`, so from the next release it needs glibc 2.35 or newer (Debian 12, Ubuntu 22.04) instead of 2.39; v1.0.0-alpha.1 did not start on Debian 12 ("GLIBC_2.38 not found"). docs/RELEASING.md: rebuild in `ubuntu:22.04`; the bit-for-bit check is repeated at the next release dry run (the earlier result applies to v1.0.0-alpha.1).
- **MCP bundle provenance names the release tag:** the bundle workflow checks out and builds from the release tag, and publishes only from a run on that tag, so the attestation reads `mcp-bundle.yml@refs/tags/v<version>`. The v1.0.0-alpha.1 bundle was attested from a manual run on `main`. docs/MCP.md shows the check with `--signer-workflow` and `--source-ref`.


### Changed (dashboard)
- The weekly chart is replaced by three **insight instruments** on dark cards (docs/DESIGN-LANGUAGE.md §6.8):
  - **Flow:** brokers per phase each week, as smooth bands with glowing edges, with the counts below (removed, in progress, stuck), the median time to the first reply, the fastest reply and the longest wait.
  - **Status heatmap:** one row per broker and one column per week; colour and dot size show the phase (found, requested, answered, removed, stuck, back again).
  - **Response space (3D):** when a request was sent, the kind of broker and the days until the first reply, with the one-month deadline as a plane. Drag or use the arrow keys to turn it.
  - Every instrument has a table view; the palette is checked for contrast and colour-vision deficiency.
- The core dashboard has per-broker `tracks` (phase per week, sent, first reply, completion) next to the weekly counts.

### Changed (letters)
Derived from published model letters (data protection authorities, Verbraucherzentralen, datenanfragen.de, CNIL) and the GDPR/EDPB texts – **not** from a lawyer's review; `templates/reviews.json` stays empty. Every clause and its source: [docs/legal/TEMPLATE-SOURCES.md](docs/legal/TEMPLATE-SOURCES.md). Applied in all eight languages; EU languages use the terms of the official GDPR text.
- Objection letter: covers profiling linked to direct marketing and names the consequence of Art. 21(3); fundraising and market research only insofar as they serve direct marketing; precautionary withdrawal of consent (Art. 7(3)); erasure based on Art. 17(1)(c) (and (b)) instead of a blanket claim of unlawful processing; reasons on refusal (Art. 12(4), 17(3)); no further direct marketing even on refusal; the suppression list is no longer worded as consent.
- The Art. 21(1) objection is only included with the person's own grounds (new `objection_reasons` option, CLI `--objection-reasons`), together with restriction while it is assessed (Art. 18(1)(d)); without grounds the letter objects under Art. 21(2) only.
- People-search sites and directories: Art. 17(2) request to inform search engines and other controllers.
- Access letter: free copy, categories, named recipients and third-country safeguards, retention criteria, automated decisions (Art. 15(1)(h)); legal basis asked for voluntarily; deadline "without undue delay, at the latest one month after receipt"; all brands of the controller. Credit agencies: recipients of scores in the last twelve months.
- Reminder: names an extended deadline when one was recorded, otherwise says no extension notice is on record.
- Identity reply: no longer claims the deadline runs unchanged (EDPB Guidelines 01/2022, 5.3); birthdate only for brokers that match on it; offers a confirmation link or code and a redacted ID copy as fallback; representative branch.
- Complaint: states the requested remedy; "despite a reminder" only when one was sent; obstruction worded as the complainant's view; representative branch with the mandate as attachment.
- Mandate: restriction and withdrawal of consent, which data the representative may provide (no ID copy), duty to report progress and to inform the controller on revocation (after the CNIL model).
- English letters close with "Yours faithfully".
- README: notice that the letters are not legal advice and not reviewed by a lawyer, with an invitation to lawyers to improve them.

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
