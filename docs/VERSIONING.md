# Versioning and release stages

404ME uses [Semantic Versioning 2.0.0](https://semver.org/). Every version has exactly one **release stage**. It follows from the version number, so number and stage can never disagree. It is shown in the app, on the command line (`404me --version`), in the README and in PO-STATUS.

| Stage | Versions | Meaning |
|---|---|---|
| **pre-alpha** | `0.y.z` | In development. Features and data format may change without migration. Not meant for real cases. |
| **alpha** | `1.0.0-alpha.N` | All features for 1.0 exist and work end to end. For testers with real cases; bugs are expected. |
| **beta** | `1.0.0-beta.N` | Feature freeze: bug fixes only. Legally reviewed German templates, signed installers. |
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
2. German templates legally reviewed (written feedback archived).
3. At least 10 real cases completed by testers, feedback recorded as issues.
4. Catalog: every entry checked within the last 6 months; signing key created, online updates active.
5. Installers for macOS and Windows signed.
6. Security review: documented threat model and `cargo audit` without open findings in CI.
7. Screen reader test (VoiceOver and NVDA).
8. No open bug of severity "high".

### Criteria for stable (`1.0.0`)

1. All beta criteria.
2. Templates legally reviewed in all offered letter languages. Unreviewed languages are not offered for letters.
3. At least 4 weeks of beta or release candidate without a critical bug.
4. Trademark check for "404ME" completed.
5. Release built reproducibly, signed, checksums published.
6. User documentation complete.
