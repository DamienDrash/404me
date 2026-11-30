# Security

404ME processes highly personal data. Please do **not** report vulnerabilities as a public issue, but via GitHub → *Security* → *Report a vulnerability* (private report).

## Threat model (summary)

The full threat model – assets, trust boundaries, STRIDE table with file references, residual risks and what is out of scope – is in [docs/THREAT-MODEL.md](docs/THREAT-MODEL.md).

| Threat | Protection |
|---|---|
| Stolen or shared device | Database encrypted with SQLCipher, key in the operating system's keychain; data folder with permissions 0700 |
| Leaked credentials | Mail passwords only in the keychain, never in files or logs |
| Tampered catalog (wrong recipient address) | Catalog embedded in the binary; online updates only with a valid minisign signature |
| Malicious template via pull request | Mandatory review for `templates/` and `catalog/` (CODEOWNERS) |
| Form assistant loads third-party pages | Separate window without access to app commands (Tauri capabilities) |
| AI assistant via MCP | Local stdio only; cannot send, delete or assess; `--read-only` mode; profile listings omit address and birth date. Tool output does reach the assistant's AI provider – see [docs/MCP.md](docs/MCP.md) |
| Telemetry / tracking | None. Network access: your mail server, optionally catalog updates from GitHub, optionally search on approved sites |
| Mail interception | SMTP and IMAP only over TLS (rustls); IMAP certificates checked against the operating system's trust store; IMAP access is read-only |

## Dependencies

- `Cargo.lock` is committed; release builds use `--locked`.
- `cargo audit` runs on every push and pull request (CI job *Security audit*). Known advisories that cannot be fixed yet are listed with a reason in [`.cargo/audit.toml`](.cargo/audit.toml) – nothing is ignored silently.

## Verifying a download

Every release carries a `SHA256SUMS` file over all assets and GitHub build-provenance attestations. How to check them (and how to reproduce a CLI build) is described in [docs/RELEASING.md](docs/RELEASING.md#verifying-a-release).
