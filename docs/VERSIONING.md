# Versioning and release stages

404ME uses [Semantic Versioning 2.0.0](https://semver.org/). Every version has exactly one **release stage**. It follows from the version number, so number and stage can never disagree. It is shown in the app, on the command line (`404me --version`), in the README and in PO-STATUS.

| Stage | Versions | Meaning |
|---|---|---|
| **pre-alpha** | `0.y.z` | In development. Features and data format may change without migration. Not meant for real cases. |
| **alpha** | `1.0.0-alpha.N` | All features for 1.0 exist and work end to end. For testers with real cases; bugs are expected. |
| **beta** | `1.0.0-beta.N` | Feature freeze: bug fixes only. Signed macOS installer, online catalog updates. |
| **release candidate** | `1.0.0-rc.N` | Candidate for stable. Changes only for critical bugs. |
| **stable** | `1.0.0` and later | Recommended for everyone. From then on SemVer applies strictly: incompatible change → new major version. |

The order is also correct under SemVer: `0.9.3 < 1.0.0-alpha.1 < 1.0.0-beta.1 < 1.0.0-rc.1 < 1.0.0`.

Within pre-alpha the **minor** number goes up for new features or a changed data format (`0.1.0 → 0.2.0`), the **patch** number for pure bug fixes (`0.2.0 → 0.2.1`).

## Where the version lives

One source: `[workspace.package] version` in `Cargo.toml`. Core, command line and app inherit it; the desktop app takes it from there (`tauri.conf.json` deliberately has none). These must match as well:

- `app/package.json` → `version`
- `crates/cli/Cargo.toml` → dependency `four04me-core = { version = … }`
- `PO-STATUS.md` → line `**Version:**` and `**Reifegrad:**` (stage)
- `README.md` → status line `Status: **<stage>**`
- `CHANGELOG.md` → section `[Unreleased]` or `[<version>]`
- Git tag at release: `v<version>`

`scripts/check-version.sh` checks this on every CI run and on the release tag.

## Changing stage – only with evidence

A stage change is only allowed when **all** criteria of the target stage are met and ticked off in `ROADMAP.md` with evidence (test, CI run, protocol, date). The criteria are listed there in the section "Reifegrad". No evidence, no tick; not all ticks, no change.

### Criteria for alpha (`1.0.0-alpha.1`)

1. All core flows work end to end on the command line and in the app (documented functional run).
2. Real sending via SMTP and fetching via IMAP tested with a real mailbox.
3. Installers for macOS, Windows and Linux built by the release workflow and started on each system.
4. Automated test for database migrations (an old database opens without data loss).
5. Templates that have not been legally reviewed are marked as such in the app and on the command line.
6. Version check runs in CI.

### Criteria for beta (`1.0.0-beta.1`)

1. All alpha criteria.
2. ~~German templates legally reviewed~~ — dropped on 2026-12-02 (maintainer decision): templates stay marked as not legally reviewed, and nothing in 404ME is legal advice.
3. At least 3 internal test rounds without an open bug of severity "high", findings recorded as issues (replaces "10 real cases by testers", 2026-12-02).
4. Catalog: every entry checked within the last 6 months; signing key created, online updates active.
5. macOS installer signed and notarized; Windows deliberately unsigned (no paid certificate, SmartScreen note in the user guide).
6. Security review: documented threat model and `cargo audit` without open findings in CI.
7. Screen reader test (VoiceOver and NVDA).
8. No open bug of severity "high".

### Criteria for stable (`1.0.0`)

1. All beta criteria.
2. ~~Templates legally reviewed in all offered letter languages~~ — dropped on 2026-12-02 (maintainer decision): all letter languages stay, each marked as not legally reviewed.
3. At least 7 days of release candidate without a critical bug, with the nightly CI green on Linux, macOS and Windows on at least 7 nights in a row and at least 3 documented internal test rounds (shortened from 4 weeks, 2026-11-30). How nights count (maintainer decision, 2026-12-26):
   - A night counts when the tests ran and passed on all three systems and the app built. A red *Security audit* job caused only by a newly published advisory for a dependency does not undo that; the advisory must be fixed or documented as an exception before the release.
   - A night in which tests did not run for a reason outside 404ME (GitHub assigned no runner, a new lint in a new Rust version stopped the job) neither counts nor breaks the row.
   - A failing test or build breaks the row and the count starts again.
4. ~~Trademark check for "404ME"~~ — dropped on 2026-11-30 (maintainer decision).
5. Release built reproducibly, signed, checksums published.
6. User documentation complete.
