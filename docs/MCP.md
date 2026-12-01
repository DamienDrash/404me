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
| Data leaks: list your leaks and show one (what leaked, the company, steps, letters); search the downloaded leak list | **Download** the leak list, **search HIBP** or **scan your mailbox** – the server opens no network connection |
| Match services you name against the downloaded leak list; tick off steps, record the company's contact or that it confirmed the leak; draft the access request and, for a confirmed leak, the separate compensation claim | Draft a compensation claim on its own initiative, for an unconfirmed leak or for someone else |

With `404me mcp --read-only` only the nine reading tools are offered (`list_cases`, `get_case`, `list_brokers`, `list_profiles`, `get_dashboard`, `list_leaks`, `get_leak`, `leak_check_results`, `search_breaches`).

Leak tools: `list_leaks`, `get_leak`, `leak_check_results`, `search_breaches` (reading); `check_leaks_by_domain`, `update_leak`, `draft_leak_request`, `draft_leak_damages` (writing); `draft_complaint` also accepts the reason `breach`. Background: [LEAKS.md](LEAKS.md).

## Privacy

The server runs on your device and opens no network connection. But **whatever a tool returns goes to the AI provider your assistant uses**:

- `get_case` returns the full letter texts of a case. They contain your name, postal address, email address and – when the broker identifies people by it, and in an identity reply – your **birth date**. This is also true with `--read-only`. `get_leak` and `list_leaks` show which leaks concern a person and what leaked (for example passwords or card data).
- Replies from brokers appear in the case history with sender and subject (cut to one line of at most 200 characters).
- Profile listings deliberately leave out address and birth date.

If that is too much, don't connect 404ME to an assistant. `--read-only` prevents changes by the assistant; it does not limit what it can read. One technical detail: when `get_case` is called on a draft, 404ME brings the deadline date in the letter up to date and saves it, exactly as opening the case in the app does.

Status changes by the assistant follow the same rules as in the app. In particular a draft never becomes "sent" by a status change: only sending it, or you recording that you sent it yourself, does that.

`create_requests` takes optional `objection_reasons` (from the release after v1.0.0-alpha.1; v1.0.0-alpha.1 has no such field and ignores it): your own grounds relating to your particular situation, which add an objection under Art. 21(1) GDPR. They should be your words; tell your assistant what they are rather than letting it phrase grounds for you, and read the draft before you send it.

## Setup

First set up 404ME normally (`404me init`, a profile). The server uses the same encrypted database and keychain key.

**Claude Code**

```bash
claude mcp add 404me -- 404me mcp
```

**Claude Desktop, one step** – download `404me-mcp-<version>.mcpb` from the [releases](https://github.com/DamienDrash/404me/releases) and open it. The MCP Bundle contains the command line program for macOS (Apple silicon and Intel), Windows and Linux (x86_64) and starts `404me mcp`. Set up 404ME first (app or `404me init`). The bundle is built from the release's own, checksum- and provenance-verified archives (`.github/workflows/mcp-bundle.yml`) and has its own provenance. The bundle is checked out and built from the release tag, and its attestation names that tag and the bundle workflow, so check both:

```bash
gh attestation verify 404me-mcp-<version>.mcpb -R DamienDrash/404me \
  --signer-workflow DamienDrash/404me/.github/workflows/mcp-bundle.yml \
  --source-ref refs/tags/v<version>
```

This holds from the release after v1.0.0-alpha.1. The v1.0.0-alpha.1 bundle was attested from a manual run on `main` (`mcp-bundle.yml@refs/heads/main`, 18 commits after the tag), so for it only the check without `--source-ref` passes; the programs inside it are the tag's checksum- and provenance-verified CLI archives either way. It is listed in the official MCP Registry as `io.github.DamienDrash/404me` (published with each release).

**Claude Desktop and other clients** – add to the client's MCP configuration (for Claude Desktop: Settings → Developer → Edit Config):

```json
{
  "mcpServers": {
    "404me": { "command": "404me", "args": ["mcp"] }
  }
}
```

Use the absolute path to `404me` (no `~`, no relative path) unless you know the client sees it on its `PATH`; apps started from the desktop usually do not see the shell's `PATH`. Add `"--read-only"` to `args` for reading only, and `"--lang", "de"` (or another of the 8 languages) for the language of status labels, categories and next steps; tool descriptions and errors stay English.

`404me init` and `404me profile add` are interactive and need a terminal; an assistant should hand them to you rather than run them. Step-by-step instructions for agents, with download and checksum commands: [llms-install.md](../llms-install.md).

**Without a keychain** (servers, containers, tests): `FOUR04ME_HOME` sets the data folder and `FOUR04ME_DB_KEY` (64 hex characters) supplies the database key instead of the keychain. Pass both in the client's `"env"` as well as to `404me init`.

## Protocol

JSON-RPC 2.0 over stdio, newline-delimited. Protocol revisions 2025-06-18, 2025-03-26 and 2024-11-05. Capabilities: `tools` only. Implementation: [`crates/cli/src/mcp.rs`](../crates/cli/src/mcp.rs).
