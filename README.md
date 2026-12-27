<!-- mcp-name: io.github.DamienDrash/404me -->
<p align="center">
  <img src="assets/banner.svg" width="100%" alt="404ME – Person not found. Get your data deleted by data brokers – for free. 48 brokers, 28 authorities, 8 languages, your own mailbox, no subscription.">
</p>

<p align="center">
  Free software that lets anyone have their personal data deleted by data brokers, address traders and people-search sites –<br>
  running locally on your own device, no subscription, no server, no data collection.
</p>

<p align="center">
  <a href="https://github.com/DamienDrash/404me/actions/workflows/ci.yml"><img src="https://github.com/DamienDrash/404me/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/DamienDrash/404me/releases"><img src="https://img.shields.io/github/v/release/DamienDrash/404me?include_prereleases&label=release&color=66d9bc" alt="Latest release"></a>
  <a href="docs/VERSIONING.md"><img src="https://img.shields.io/badge/stage-release%20candidate-blueviolet" alt="Stage: release candidate"></a>
  <a href="https://github.com/DamienDrash/404me/releases"><img src="https://img.shields.io/github/downloads/DamienDrash/404me/total?label=downloads&color=66d9bc" alt="Downloads"></a>
  <a href="docs/MCP.md"><img src="https://img.shields.io/badge/MCP-server-7c5cff" alt="MCP server"></a>
  <a href="https://registry.modelcontextprotocol.io/v0/servers?search=io.github.DamienDrash/404me"><img src="https://img.shields.io/badge/MCP%20Registry-io.github.DamienDrash%2F404me-7c5cff" alt="Official MCP Registry"></a>
  <a href="https://glama.ai/mcp/servers/DamienDrash/404me"><img src="https://glama.ai/mcp/servers/DamienDrash/404me/badges/score.svg" alt="404ME MCP server on Glama" height="20"></a>
  <a href="https://mcpservers.org/servers/damiendrash/404me"><img src="https://mcpservers.org/badge.svg" alt="Listed on mcpservers.org" height="20"></a>
  <a href="https://github.com/MobinX/awesome-mcp-list#%EF%B8%8F-legal--compliance"><img src="https://img.shields.io/badge/Awesome%20MCP%20List-listed-fc60a8?logo=awesomelists&logoColor=white" alt="Listed in Awesome MCP List"></a>
  <a href="#installation"><img src="https://img.shields.io/badge/platforms-macOS%20%7C%20Windows%20%7C%20Linux-0b1020" alt="Platforms: macOS, Windows, Linux"></a>
  <a href="#desktop-app"><img src="https://img.shields.io/badge/languages-8-66d9bc" alt="8 languages"></a>
  <br>
  <a href="https://scorecard.dev/viewer/?uri=github.com/DamienDrash/404me"><img src="https://api.scorecard.dev/projects/github.com/DamienDrash/404me/badge" alt="OpenSSF Scorecard"></a>
  <a href="https://www.bestpractices.dev/projects/17349"><img src="https://www.bestpractices.dev/projects/17349/badge" alt="OpenSSF Best Practices"></a>
  <a href="REUSE.toml"><img src="https://img.shields.io/badge/REUSE-compliant-66d9bc" alt="REUSE compliant"></a>
  <a href="docs/RELEASING.md"><img src="https://img.shields.io/badge/builds-reproducible%20%C2%B7%20attested-66d9bc" alt="Reproducible, attested builds"></a>
  <img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue" alt="License: MIT OR Apache-2.0">
  <a href="https://github.com/sponsors/DamienDrash"><img src="https://img.shields.io/github/sponsors/DamienDrash?label=Sponsor&logo=GitHub" alt="Sponsor"></a>
</p>

<p align="center">
  <a href="https://damiendrash.github.io/404me/">Website</a> ·
  <a href="#installation">Installation</a> ·
  <a href="#desktop-app">Desktop app</a> ·
  <a href="#command-line">Command line</a> ·
  <a href="#with-your-ai-assistant-mcp">AI assistant</a> ·
  <a href="docs/USER-GUIDE.md">User guide</a> ·
  <a href="docs/legal/LEGAL-FRAMEWORK.md">Legal framework</a> ·
  <a href="docs/COMPARISON.md">Comparison</a> ·
  <a href="CONTRIBUTING.md">Contributing</a> ·
  <a href="#support-404me"><b>Sponsor</b></a>
</p>

> [!TIP]
> **404ME is free and stays free – no subscription, no ads, no tracking.** Commercial removal services that cover Germany cost about €60–180 a year ([comparison](docs/COMPARISON.md)) and need your personal data, an account and often a power of attorney. If 404ME saves you that, consider [sponsoring the project](https://github.com/sponsors/DamienDrash): it pays for keeping the broker catalog correct, for signed installers and for a legal review of the letters. [What your support pays for ↓](#support-404me)

> Status: **release candidate** · version 1.0.0-rc.3. Candidate for stable 1.0.0: from here on, only critical bugs are fixed before 1.0.0. Meant for real cases; tell us about every bug. The letter templates have not been legally reviewed and are marked as such – nothing in 404ME is legal advice. What is needed for stable (1.0.0) is listed in [docs/VERSIONING.md](docs/VERSIONING.md), progress with evidence in [ROADMAP.md](ROADMAP.md).

---

## Why 404ME

| | 404ME | Incogni | DeleteMe | Datenputzer | Optery | datenanfragen.de |
|---|---|---|---|---|---|---|
| Price | **free** | €11.98/month or €71.88/year (Unlimited €143.88/year) | $129–180/year | €5–7/month | $39–249/year | free |
| 5 years | **€0** | €359–719 | $645 | about €195–300 | $195 and up | €0 |
| Covers Germany / EU | **yes** | yes | selected countries | yes | no | yes |
| Who sends the requests | you, from your own mailbox | Incogni, in your name | DeleteMe | Datenputzer | Optery, as your agent | you |
| Your personal data goes to | **nobody – stays on your device** | Incogni | DeleteMe | Datenputzer | Optery | nobody |
| Power of attorney / account | **none** | authorisation form, account | account | account | optional power of attorney, account | none |
| Open source | **MIT or Apache-2.0** | not stated | not stated | not stated | not stated | MIT |
| Deadlines, reminders, complaint to the authority | **yes** | repeat requests | rescans | unknown | rescans | no |
| Brokers | 48, verified by hand | 420+ | not stated | over 100 | 375–620+ | company database |

Cheapest plans for one person, as the vendors published them on 3 December 2026; Incogni's yearly price is shown as a 50 % discount. The paid services cover far more brokers and send and follow up for you; 404ME keeps everything on your device and costs nothing. More services (Kanary, Onerep, Privacy Bee, Aura, Norton), what each one does and does not do, and every source: **[docs/COMPARISON.md](docs/COMPARISON.md)**.

## What 404ME does

404ME is available in **eight languages**: English, German, French, Spanish, Italian, Russian, Bulgarian and Turkish – for the app interface, the command line and the request letters. By default, letters are written in the language of the country where the broker is based; you can choose another language.

1. **Catalog:** 48 verified data brokers (address trading, credit agencies, directories, ad tech, US people-search sites) and 28 data protection authorities – open, with source and verification date.
2. **Requests:** one bundled GDPR request per broker – objection (Art. 21), erasure (Art. 17), suppression list, notification of recipients (Art. 19), optionally access (Art. 15). Credit agencies receive an adapted version.
3. **Sending through your own mailbox** (SMTP) – or as an `.eml` draft, a printed letter, or with the web-form assistant.
4. **Deadlines:** one month from sending (Art. 12(3)), extensions capped at three months, automatic reminder, then a pre-filled **complaint to your data protection authority** (Art. 77).
5. **Replies:** fetched via IMAP, matched to the case, with a suggested status – you decide.
6. **Evidence:** sent and received mails, screenshots and a timeline, encrypted locally; export as a complaint dossier (ZIP).
7. **Dashboard:** where you are listed, progress over time and what needs attention – only states backed by evidence (a finding or the broker's reply).
8. **Re-finding:** a reminder to search again after a deletion (default 6 months); if an entry reappears, a new request becomes possible.
9. **Data leaks:** which companies that hold your data had a leak, what leaked and what to do now – from the public [Have I Been Pwned](https://haveibeenpwned.com) list (CC BY 4.0), matched against services you name or the senders in your mailbox on your device; whether your own address or password was in a leak via free checks (HPI and Uni Bonn leak checkers by mail, HIBP's website, Pwned Passwords with only five hash characters sent, XposedOrNot only if you switch it on) or your own paid HIBP key. Steps depend on what leaked; letters to the company (access, erasure, a separate compensation claim for a confirmed leak) and a complaint to your authority. Details: [docs/LEAKS.md](docs/LEAKS.md).

## Desktop app

<p align="center">
  <img src="assets/demo/desktop.webp" width="100%" alt="404ME desktop app: the dashboard with progress and the 'Needs you' queue, insight charts (flow per phase, status heatmap per broker and week, a turnable 3D response chart), a case with its letter and history, and the broker catalog where brokers are selected for new requests.">
</p>

The app does everything the command line does, with a guided setup and no commands to remember:

- **Dashboard** – progress backed by evidence, a *Needs you* queue with the next step per case, and insight charts: brokers per phase over time, a status heatmap (one row per broker, one column per week) and a turnable 3D view of how long brokers take to reply against the one-month deadline. Every chart has a table view.
- **Cases** – each request with its letter, deadline bar, replies and a step-by-step history; reminders, identity replies and complaints are drafted from here.
- **Broker catalog** – search, filter by category or channel (email, web form, letter), pick brokers and create the requests in one go.
- **Form assistant** – for brokers that only take web forms: opens the broker's form in a private window and keeps you on its site; you fill it in yourself.
- **Data leaks** – leaks that concern you, what leaked, the company behind it, steps to tick off and the letters to send.
- **Profiles** – yourself, family members or clients with a written mandate.
- Eight languages, light and dark, full keyboard control (`⌘K` / `Ctrl+K` search, `⌘1–7` / `Ctrl+1–7` screens), prepared for screen readers.

Download for macOS, Windows and Linux: [Installation](#installation). *The recording uses invented sample data.*

## Command line

<p align="center">
  <img src="assets/demo/cli.svg" width="100%" alt="Terminal session: 404me init, profile import, request for four brokers, draft as .eml, mark-sent with a deadline one month later, status and dashboard tables.">
</p>

```bash
404me init                                   # create the encrypted database
404me profile add                            # your details (stay local)
404me mail setup                             # your mail account (app password recommended)
404me request --category address-broker      # drafts for all address brokers
404me send --all-drafts                      # send through your mailbox
404me status                                 # cases, deadlines, next steps
404me dashboard                              # where you are listed, progress, re-checks
404me tick                                   # check deadlines, prepare reminders/complaints
404me leaks check --mailbox                  # data leaks of companies that write to you
404me mcp                                    # local MCP server for your AI assistant
```

Step by step: [docs/USER-GUIDE.md](docs/USER-GUIDE.md). More commands: `404me --help`. Without a mail account: `404me draft <ref>` writes an `.eml` file, then `404me mark-sent <ref> --channel draft`.

## With your AI assistant (MCP)

<p align="center">
  <img src="assets/demo/mcp.svg" width="100%" alt="An AI assistant calls get_dashboard and create_requests on the 404me MCP server; asked to send, it explains that 404ME offers no send tool.">
</p>

`404me mcp` lets an AI assistant you already use (Claude Desktop, Claude Code or any MCP client) read your cases and prepare drafts. It cannot send, delete or give legal assessments; sending stays with you. Setup and privacy notes: [docs/MCP.md](docs/MCP.md).

- **Claude Desktop:** download `404me-mcp-<version>.mcpb` from the [releases](https://github.com/DamienDrash/404me/releases) and open it – Claude Desktop installs the server in one step (MCP Bundle).
- **Any MCP client:** run `404me mcp` (stdio), e.g. `claude mcp add 404me -- 404me mcp`; use the absolute path if `404me` is not on the client's `PATH`. Add `--read-only` to allow reading only and `--lang de` (or en, fr, es, it, ru, bg, tr) for the language. Instructions for AI agents such as Cline: [llms-install.md](llms-install.md).
- Listed in the official [MCP Registry](https://registry.modelcontextprotocol.io/v0/servers?search=io.github.DamienDrash/404me) as `io.github.DamienDrash/404me`, and on [mcpservers.org](https://mcpservers.org/servers/damiendrash/404me).

*Tool calls and results in the recording are real output of `404me mcp` on a test database; the assistant's wording is an example.*

## What 404ME deliberately does not do

| Not | Why |
|---|---|
| Solve CAPTCHAs or bypass bot protection | Criminal-law status unclear (§ 202a German Criminal Code), risky under competition law – and unnecessary, because requests can be made informally by email (Art. 12(2) GDPR) |
| Collect data on a server | Everything stays on your device, encrypted (SQLCipher), key in the OS keychain |
| Assess rejections legally | That would be a regulated legal service in Germany (§ 2 RDG). 404ME hands such cases to you, a consumer protection organisation or a lawyer |
| Store copies of ID documents | Usually disproportionate (Art. 12(6) GDPR, EDPB Guidelines 01/2022) |
| Put money claims in requests, or claim damages from brokers | Tying requests to money claims can make them abusive (CJEU C-526/24). The only compensation letter is a separate one for a data leak that is confirmed and affects you yourself (Art. 82 GDPR); 404ME never drafts it on its own or judges the amount |
| Repeat requests en masse | One request per broker; a new one only after a documented re-finding |

The reasoning is documented in [docs/legal/LEGAL-FRAMEWORK.md](docs/legal/LEGAL-FRAMEWORK.md). **404ME is not legal advice.**

## About the letters

> **The letter templates are not legal advice and have not been reviewed by a lawyer.** They are derived from documented, published model letters (data protection authorities, consumer advice centres, datenanfragen.de) and official guidance (GDPR text, EDPB guidelines). Every clause and its source is listed in [docs/legal/TEMPLATE-SOURCES.md](docs/legal/TEMPLATE-SOURCES.md). Read each letter before you send it and adapt it to your case.
>
> **Lawyers in the community are invited to improve them** – see [issue #7](https://github.com/DamienDrash/404me/issues/7).

## Installation

**Desktop app** (macOS, Windows, Linux): installers under [Releases](https://github.com/DamienDrash/404me/releases), or on macOS with Homebrew:

```bash
brew install --cask damiendrash/tap/404me
```

**Command line and MCP server** with a package manager:

```bash
brew install damiendrash/tap/four04me      # macOS, Linux (Homebrew formula names cannot start with a digit)
```

```powershell
scoop bucket add 404me https://github.com/DamienDrash/scoop-bucket
scoop install 404me/404me                    # Windows
```

If Homebrew asks you to trust the tap: `brew trust damiendrash/tap`. Prebuilt archives for every platform are also on the releases page; the Linux archive is for Linux x86_64 with glibc 2.35 or newer (v1.0.0-alpha.1 needed 2.39).

**Command line** from source (Rust ≥ 1.89):

```bash
cargo install --git https://github.com/DamienDrash/404me four04me-cli
```

## For organisations

Associations, advice centres, families and companies may use, adapt and redistribute 404ME free of charge. Multiple profiles and representation with a written mandate are built in. Anyone running 404ME **for other people** takes on their own legal obligations – see [docs/ORGANISATIONS.md](docs/ORGANISATIONS.md).

## Project layout

```text
crates/core   Rust library: catalog, templates, encrypted database, mail, deadlines, legal rules
crates/cli    Command line `404me`
app/          Desktop app (Tauri 2 + Svelte)
catalog/      Brokers and authorities as YAML (CC0-1.0)
templates/    Request letter templates (8 languages)
docs/         Concept, legal framework, catalog guide, MCP, versioning, release process
site/         Website generator (German and English pages from the catalog)
```

## Support 404ME

<p align="center">
  <a href="https://github.com/sponsors/DamienDrash"><img src="https://img.shields.io/badge/Sponsor%20404ME-GitHub%20Sponsors-ea4aaa?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Sponsor 404ME on GitHub Sponsors"></a>
</p>

404ME does what paid removal services do, but on your own device and without a subscription. It stays free for everyone, and **sponsoring unlocks nothing in the app**: no paid features, no early builds, no priority. Sponsoring keeps it that way.

**Why it needs support.** A removal tool is only as good as its broker data. Brokers change addresses, forms and contacts all the time, new ones appear, and every letter has to stay legally sound in eight languages. That is ongoing work, not a one-off.

**What your support pays for:**

| | |
|---|---|
| **Catalog maintenance** | Checking all 48 brokers and 28 authorities regularly, adding new brokers, fixing contacts that changed |
| **Legal review** | A paid review of the letter templates by a data protection lawyer, so the unreviewed-template notice in the app can go |
| **Signed installers** | Apple Developer Program for the signed and notarized macOS app; a code-signing certificate for Windows (still missing) |
| **Test devices** | Macs, Windows and Linux machines for testing installers and mail providers on real systems |
| **AI quotas** | Most of the code is written and reviewed with AI agents |

**Transparency.** Every quarter I publish what came in and what it paid for.

**Not able to sponsor?** Just as valuable: [report or correct a broker](CONTRIBUTING.md), translate, or [improve the letters](docs/legal/LEGAL-FRAMEWORK.md) if you work in data protection law. And tell people about 404ME – a star helps others find it.

## License

© 2026 Damien Frigewski and the 404ME contributors.

- Code: [MIT](LICENSE-MIT) **or** [Apache-2.0](LICENSE-APACHE), at your option – free to use, modify and redistribute, including for organisations and commercial use.
- Catalog (`catalog/`): [CC0-1.0](catalog/LICENSE) – public domain.
- Notices: [NOTICE](NOTICE).
