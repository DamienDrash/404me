# Installing the 404ME MCP server (instructions for AI agents)

404ME ("Person not found") is free, local software that asks data brokers to delete a person's data under the GDPR. `404me mcp` is a local MCP server over stdio. It opens no network connection, and no tool sends, deletes or gives legal assessments. Stage: alpha (v1.0.0-alpha.1). The letters are not legal advice.

## 1. Get the command line program

Download the archive for the user's platform from the release
<https://github.com/DamienDrash/404me/releases/tag/v1.0.0-alpha.1> (a pre-release, so "latest" does not point to it):

| Platform | Asset |
|---|---|
| macOS, Apple silicon (`uname -m` prints `arm64`) | `404me-v1.0.0-alpha.1-aarch64-apple-darwin.tar.gz` |
| macOS, Intel (`uname -m` prints `x86_64`) | `404me-v1.0.0-alpha.1-x86_64-apple-darwin.tar.gz` |
| Windows x86_64 | `404me-v1.0.0-alpha.1-x86_64-pc-windows-msvc.tar.gz` (contains `404me.exe`; unpack with `tar -xzf` in PowerShell) |
| Linux x86_64 with glibc 2.35 or newer (from the next release; v1.0.0-alpha.1 needs 2.39 – check with `ldd --version`) | `404me-v1.0.0-alpha.1-x86_64-unknown-linux-gnu.tar.gz` |

Download it together with `SHA256SUMS` from the same release and check it. `--ignore-missing` skips the other files listed in `SHA256SUMS`:

```bash
shasum -a 256 -c --ignore-missing SHA256SUMS     # macOS
sha256sum -c --ignore-missing SHA256SUMS         # Linux
```

On Windows compare `(Get-FileHash <archive>).Hash` with the line in `SHA256SUMS`.

Unpack the archive into a folder of its own, e.g. `~/404me/`. It contains just the program `404me`. **Use its absolute path** (e.g. `/Users/<name>/404me/404me`) in the steps below. Relative paths and `~` do not work in client configurations, and AI apps started from the desktop usually do not see the shell's `PATH`.

macOS: downloads with `curl` or `gh` run directly. A file downloaded in a browser is quarantined and Gatekeeper refuses to open it; remove the flag with `xattr -d com.apple.quarantine <path>/404me` or allow it under System Settings → Privacy & Security → Open Anyway.

Claude Desktop users can instead open `404me-mcp-1.0.0-alpha.1.mcpb` from the same release (checksum in `404me-mcp-1.0.0-alpha.1.mcpb.sha256`); it installs the server in one step.

## 2. One-time setup (the user does this)

These commands are interactive. Do not run them for the user: give them the exact commands with the absolute path and ask them to run them in a terminal (macOS: Terminal app; Windows: PowerShell):

```bash
/Users/<name>/404me/404me init          # creates the encrypted local database
/Users/<name>/404me/404me profile add   # the user's own details; they stay on the device
```

`profile add` asks for: full name; current address **on one line** ("Street 1, 12345 Town"); earlier addresses; email addresses; phone numbers; date of birth; country (default DE); for Germany the state code (e.g. `NW`, `BY`, `BE`; it selects the supervisory authority; leave it empty outside Germany); app language; letter language; and whether someone acts for the person with a written mandate.

Do not invent or fill in personal details for the user. Alternatively the desktop app guides through the same setup.

The database key is kept in the operating system's keychain. The first time the AI app starts `404me`, macOS may ask whether it may use the key: choose "Always Allow".

## 3. Configure the MCP client

```json
{
  "mcpServers": {
    "404me": { "command": "/Users/<name>/404me/404me", "args": ["mcp"] }
  }
}
```

On Windows write the path with double backslashes: `"C:\\Users\\<name>\\404me\\404me.exe"`.

Where clients keep this file:

| Client | Configuration |
|---|---|
| Cline | `cline_mcp_settings.json` (Cline → MCP Servers → Configure) |
| Claude Desktop | `claude_desktop_config.json` (Settings → Developer → Edit Config) |
| Claude Code | `claude mcp add 404me -- /Users/<name>/404me/404me mcp` |

Options, added to `args`:

- `"args": ["mcp", "--read-only"]` offers only the reading tools.
- `"args": ["mcp", "--lang", "de"]` sets the language of status labels, categories and next steps (de, en, fr, es, it, ru, bg, tr). Tool descriptions and error messages stay English.

No API keys are needed. Advanced, for setups without a keychain (servers, containers, tests): `FOUR04ME_HOME` sets the data folder, `FOUR04ME_DB_KEY` (64 hex characters) supplies the database key instead of the keychain. If you use them, pass both to the server in the client's `"env"` and to `404me init`.

## 4. Verify

The server offers 20 tools: list_cases, get_case, list_brokers, get_dashboard, list_profiles, list_leaks, get_leak, leak_check_results, search_breaches, create_requests, check_deadlines, draft_reminder, draft_identity_reply, draft_complaint, set_status, record_finding, check_leaks_by_domain, update_leak, draft_leak_request, draft_leak_damages. The leak tools work on the leak list downloaded with `404me leaks update`; the server itself does not download it.

With `--read-only` it offers 9: list_cases, get_case, list_brokers, get_dashboard, list_profiles, list_leaks, get_leak, leak_check_results, search_breaches. The writing tools then answer with an error.

A quick test: ask the assistant "Which data brokers does 404ME know?". It calls `list_brokers` and lists about 50 companies.

## Privacy note

Whatever a tool returns goes to the AI provider behind the client. `get_case` returns full letter texts including the user's name, address and email address, and, in an identity reply or for brokers that match by it, the date of birth. `--read-only` limits changes, not reading. Details: <https://github.com/DamienDrash/404me/blob/main/docs/MCP.md>.
