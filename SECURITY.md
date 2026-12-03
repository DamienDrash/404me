# Security

404ME processes highly personal data. Please do **not** report vulnerabilities as a public issue, but privately via [GitHub → Security → Report a vulnerability](https://github.com/DamienDrash/404me/security/advisories/new).

## Reporting and disclosure

- **Where:** [private vulnerability report](https://github.com/DamienDrash/404me/security/advisories/new). Published advisories are listed at <https://github.com/DamienDrash/404me/security/advisories>.
- **What to include:** affected version (`404me --version`), platform, steps to reproduce, and the impact you expect.
- **Response:** acknowledgement within 7 days; an assessment and a fix plan within 30 days.
- **Disclosure:** coordinated. We publish a GitHub security advisory with a fixed release, credit the reporter if they wish, and ask you to wait up to 90 days or until the fix is released, whichever comes first.
- **Supported versions:** the latest release only (currently the 1.0.0 pre-releases).

## Threat model (summary)

The full threat model – assets, trust boundaries, STRIDE table with file references, residual risks and what is out of scope – is in [docs/THREAT-MODEL.md](docs/THREAT-MODEL.md).

| Threat | Protection |
|---|---|
| Stolen or shared device | Database encrypted with SQLCipher, key in the operating system's keychain; data folder with permissions 0700 |
| Leaked credentials | Mail passwords only in the keychain, never in files or logs |
| Tampered catalog (wrong recipient address) | Catalog embedded in the binary; online updates only with a valid minisign signature |
| Malicious template via pull request | Only the maintainer can merge; outside pull requests to `templates/` and `catalog/` are reviewed by the maintainer before merging (the branch rules no longer enforce a review: since 2026-12-02 maintainer pull requests merge by auto-merge, switched on after their review, once the required checks pass) |
| Form assistant loads third-party pages | Separate window without access to app commands (Tauri capabilities) |
| AI assistant via MCP | Local stdio only; cannot send, delete or assess; `--read-only` mode; profile listings omit address and birth date. Tool output does reach the assistant's AI provider – see [docs/MCP.md](docs/MCP.md) |
| Telemetry / tracking | None. Network access: your mail server, optionally catalog updates from GitHub, optionally search on approved sites |
| Mail interception | SMTP and IMAP only over TLS (rustls); IMAP certificates checked against the operating system's trust store; IMAP access is read-only |

## Dependencies

- `Cargo.lock` is committed; release builds use `--locked`.
- `cargo audit` runs on every push and pull request (CI job *Security audit*). Known advisories that cannot be fixed yet are listed with a reason in [`.cargo/audit.toml`](.cargo/audit.toml) – nothing is ignored silently.

## Continuity

404ME has one maintainer. So that the project, its releases and the catalog do not become orphaned if the maintainer can no longer act, a successor is designated for the maintainer's GitHub account ([account successor](https://docs.github.com/en/account-and-profile/setting-up-and-managing-your-personal-account-on-github/managing-access-to-your-personal-repositories/maintaining-ownership-continuity-of-your-personal-accounts-repositories)). The successor can archive the repository or transfer it to a new owner. Until then they have no access to the repository. Everything needed to rebuild a release is in the repository and [docs/RELEASING.md](docs/RELEASING.md), except the signing keys, which a new owner replaces with their own.

## Verifying a download

Every release carries a `SHA256SUMS` file over all assets and GitHub build-provenance attestations. How to check them (and how to reproduce a CLI build) is described in [docs/RELEASING.md](docs/RELEASING.md#verifying-a-release).
