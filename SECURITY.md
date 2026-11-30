# Security

404ME processes highly personal data. Please do **not** report vulnerabilities as a public issue, but via GitHub → *Security* → *Report a vulnerability* (private report).

## Threat model (summary)

| Threat | Protection |
|---|---|
| Stolen or shared device | Database encrypted with SQLCipher, key in the operating system's keychain; data folder with permissions 0700 |
| Leaked credentials | Mail passwords only in the keychain, never in files or logs |
| Tampered catalog (wrong recipient address) | Catalog embedded in the binary; online updates only with a valid minisign signature |
| Malicious template via pull request | Mandatory review for `templates/` and `catalog/` (CODEOWNERS) |
| Form assistant loads third-party pages | Separate window without access to app commands (Tauri capabilities) |
| AI assistant via MCP | Local stdio only; cannot send, delete or assess; `--read-only` mode; profile listings omit address and birth date. Tool output does reach the assistant's AI provider – see [docs/MCP.md](docs/MCP.md) |
| Telemetry / tracking | None. Network access: your mail server, optionally catalog updates from GitHub, optionally search on approved sites |
