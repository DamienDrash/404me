<p align="center">
  <img src="assets/logo-black.png#gh-light-mode-only" width="140" alt="404ME">
  <img src="assets/logo-white.png#gh-dark-mode-only" width="140" alt="404ME">
</p>

<h1 align="center">404ME – Person not found</h1>

<p align="center">
  Free software that lets anyone have their personal data deleted by data brokers, address traders and people-search sites –<br>
  running locally on your own device, no subscription, no server, no data collection.
</p>

<p align="center">
  <a href="https://github.com/DamienDrash/404me/actions/workflows/ci.yml"><img src="https://github.com/DamienDrash/404me/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/stage-alpha-yellow" alt="Stage: alpha">
  <img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue" alt="License: MIT OR Apache-2.0">
  <a href="https://github.com/sponsors/DamienDrash"><img src="https://img.shields.io/github/sponsors/DamienDrash?label=Sponsor&logo=GitHub" alt="Sponsor"></a>
</p>

<p align="center">
  <a href="#installation">Installation</a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="docs/USER-GUIDE.md">User guide</a> ·
  <a href="docs/legal/LEGAL-FRAMEWORK.md">Legal framework</a> ·
  <a href="CONTRIBUTING.md">Contributing</a> ·
  <a href="#support-404me"><b>Sponsor</b></a>
</p>

> [!TIP]
> **404ME is free and stays free – no subscription, no ads, no tracking.** Commercial removal services charge a yearly subscription for the same job. If 404ME saves you that, consider [sponsoring the project](https://github.com/sponsors/DamienDrash): it pays for keeping the broker catalog correct, for signed installers and for a legal review of the letters. [What your support pays for ↓](#support-404me)

> Status: **alpha** · version 1.0.0-alpha.1. All features for 1.0 work end to end; meant for testers with real cases – bugs are expected. The translated letter templates have not been legally reviewed. What is needed for beta and stable (1.0.0) is listed in [docs/VERSIONING.md](docs/VERSIONING.md), progress with evidence in [ROADMAP.md](ROADMAP.md).

---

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

## What 404ME deliberately does not do

| Not | Why |
|---|---|
| Solve CAPTCHAs or bypass bot protection | Criminal-law status unclear (§ 202a German Criminal Code), risky under competition law – and unnecessary, because requests can be made informally by email (Art. 12(2) GDPR) |
| Collect data on a server | Everything stays on your device, encrypted (SQLCipher), key in the OS keychain |
| Assess rejections legally | That would be a regulated legal service in Germany (§ 2 RDG). 404ME hands such cases to you, a consumer protection organisation or a lawyer |
| Store copies of ID documents | Usually disproportionate (Art. 12(6) GDPR, EDPB Guidelines 01/2022) |
| Claim damages | Tying requests to money claims can make them abusive (CJEU C-526/24) |
| Repeat requests en masse | One request per broker; a new one only after a documented re-finding |

The reasoning is documented in [docs/legal/LEGAL-FRAMEWORK.md](docs/legal/LEGAL-FRAMEWORK.md). **404ME is not legal advice.**

## About the letters

> **The letter templates are not legal advice and have not been reviewed by a lawyer.** They are derived from documented, published model letters (data protection authorities, consumer advice centres, datenanfragen.de) and official guidance (GDPR text, EDPB guidelines). Every clause and its source is listed in [docs/legal/TEMPLATE-SOURCES.md](docs/legal/TEMPLATE-SOURCES.md). Read each letter before you send it and adapt it to your case.
>
> **Lawyers in the community are invited to improve them** – see [issue #7](https://github.com/DamienDrash/404me/issues/7).

## Installation

**Desktop app** (macOS, Windows, Linux): installers under [Releases](https://github.com/DamienDrash/404me/releases).

**Command line** from source (Rust ≥ 1.89):

```bash
cargo install --git https://github.com/DamienDrash/404me four04me-cli
```

## How it works

```bash
404me init                                   # create the encrypted database
404me profile add                            # your details (stay local)
404me mail setup                             # your mail account (app password recommended)
404me request --category address-broker      # drafts for all address brokers
404me send --all-drafts                      # send through your mailbox
404me status                                 # cases, deadlines, next steps
404me dashboard                              # where you are listed, progress, re-checks
404me tick                                   # check deadlines, prepare reminders/complaints
404me mcp                                    # local MCP server for your AI assistant
```

Step by step: [docs/USER-GUIDE.md](docs/USER-GUIDE.md). More commands: `404me --help`. Without a mail account: `404me draft <ref>` writes an `.eml` file, then `404me mark-sent <ref> --channel draft`.

## With your AI assistant (MCP)

`404me mcp` lets an AI assistant you already use (Claude Desktop, Claude Code or any MCP client) read your cases and prepare drafts. It cannot send, delete or give legal assessments; sending stays with you. Setup and privacy notes: [docs/MCP.md](docs/MCP.md).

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
