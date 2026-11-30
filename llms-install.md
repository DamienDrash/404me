# Installing the 404ME MCP server (instructions for AI agents)

404ME ("Person not found") is free, local software that asks data brokers to delete a person's data under the GDPR. `404me mcp` is a local MCP server over stdio. It opens no network connection, and no tool sends, deletes or gives legal assessments. Stage: alpha (v1.0.0-alpha.1). The letters are not legal advice.

## 1. Get the command line program

Download the archive for the user's platform from the release
<https://github.com/DamienDrash/404me/releases/tag/v1.0.0-alpha.1> (a pre-release, so "latest" does not point to it):

| Platform | Asset |
|---|---|
| macOS, Apple silicon | `404me-v1.0.0-alpha.1-aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `404me-v1.0.0-alpha.1-x86_64-apple-darwin.tar.gz` |
| Windows x86_64 | `404me-v1.0.0-alpha.1-x86_64-pc-windows-msvc.tar.gz` |
| Linux x86_64 | `404me-v1.0.0-alpha.1-x86_64-unknown-linux-gnu.tar.gz` |

Check the archive against `SHA256SUMS` from the same release, unpack it and put `404me` on the `PATH` (or note its absolute path).

Claude Desktop users can instead open `404me-mcp-1.0.0-alpha.1.mcpb` from the same release; it installs the server in one step.

## 2. One-time setup (the user does this)

```bash
404me init          # creates the encrypted local database
404me profile add   # the user's own details; they stay on the device
```

Do not invent or fill in personal details for the user.

## 3. Configure the MCP client

```json
{
  "mcpServers": {
    "404me": { "command": "404me", "args": ["mcp"] }
  }
}
```

- If `404me` is not on the client's `PATH`, use the binary's full path as `command`.
- `"args": ["mcp", "--read-only"]` offers only the reading tools.
- `"--lang", "en"` (or de, fr, es, it, ru, bg, tr) sets the language of status labels and next steps.

No API keys or environment variables are needed.

## 4. Verify

The server offers 12 tools: list_cases, get_case, list_brokers, get_dashboard, list_profiles, create_requests, check_deadlines, draft_reminder, draft_identity_reply, draft_complaint, set_status, record_finding.

## Privacy note

Whatever a tool returns goes to the AI provider behind the client; `get_case` returns full letter texts including the user's name and address. `--read-only` limits changes, not reading. Details: [docs/MCP.md](docs/MCP.md).
