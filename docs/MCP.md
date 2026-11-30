# Using 404ME with your AI assistant (MCP)

`404me mcp` starts a local [Model Context Protocol](https://modelcontextprotocol.io) server. Any MCP-capable assistant you already use (Claude Desktop, Claude Code, other MCP clients) can then read your cases and prepare drafts – through the same core functions and legal guard rails as the app and the command line.

## What the assistant can and cannot do

| Can | Cannot |
|---|---|
| List cases with status, next step and due date; show where you are listed and the progress | **Send** anything – you review and send drafts in the app or with `404me send` |
| Show a case: letters and a dated history | **Delete** anything |
| List brokers and profiles (name, country, languages only) | **Assess** a rejection legally – 404ME offers a complaint or hand-over instead |
| Create request drafts | Bypass the rules: one open case per broker, new request only after a re-finding, allowed status changes only |
| Check deadlines; draft reminders, identity replies and complaints | |
| Record a status you decided, or a re-finding | |

With `404me mcp --read-only` only the five reading tools are offered (`list_cases`, `get_case`, `list_brokers`, `list_profiles`, `get_dashboard`).

## Privacy

The server runs on your device and opens no network connection. But **whatever a tool returns goes to the AI provider your assistant uses** – for example the letter text of a case, which contains your name and address. Profile listings deliberately leave out address and birth date. Use `--read-only`, or don't connect 404ME to an assistant, if that is too much.

## Setup

First set up 404ME normally (`404me init`, a profile). The server uses the same encrypted database and keychain key.

**Claude Code**

```bash
claude mcp add 404me -- 404me mcp
```

**Claude Desktop and other clients** – add to the client's MCP configuration (for Claude Desktop: Settings → Developer → Edit Config):

```json
{
  "mcpServers": {
    "404me": { "command": "404me", "args": ["mcp"] }
  }
}
```

Use the full path to `404me` if it is not on the client's `PATH`. Add `"--read-only"` to `args` for reading only, and `"--lang", "en"` (or another of the 8 languages) for the language of status labels and next steps.

## Protocol

JSON-RPC 2.0 over stdio, newline-delimited. Protocol revisions 2025-06-18, 2025-03-26 and 2024-11-05. Capabilities: `tools` only. Implementation: [`crates/cli/src/mcp.rs`](../crates/cli/src/mcp.rs).
