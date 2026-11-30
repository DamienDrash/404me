"""Builds the MCP Bundle (.mcpb) of the 404ME MCP server from released CLI archives.

    python3 scripts/mcpb/build.py <dir with 404me-v<version>-<target>.tar.gz> <version> <out dir>

The bundle holds the command line program for macOS (universal: arm64 + x86_64, joined
with `lipo` or `llvm-lipo`), Windows (x86_64) and Linux (x86_64), and starts `404me mcp`.
Clients such as Claude Desktop install it in one step; the official MCP Registry lists it
(server.json, registryType "mcpb"). Spec: https://github.com/modelcontextprotocol/mcpb
"""
import hashlib, json, os, shutil, stat, subprocess, sys, tarfile, tempfile, zipfile, pathlib

src, version, out = pathlib.Path(sys.argv[1]), sys.argv[2], pathlib.Path(sys.argv[3])
root = pathlib.Path(__file__).resolve().parents[2]
work = pathlib.Path(tempfile.mkdtemp())
server = work / "server"
server.mkdir()


def unpack(target: str, name: str) -> pathlib.Path:
    arc = src / f"404me-v{version}-{target}.tar.gz"
    d = work / target
    d.mkdir()
    with tarfile.open(arc) as t:
        # Only the program itself, as a plain file (no links, no paths from the archive).
        m = t.getmember(name)
        if not m.isfile():
            sys.exit(f"{arc}: {name} is not a regular file")
        (d / name).write_bytes(t.extractfile(m).read())
    return d / name


def lipo() -> str:
    for c in ("lipo", "llvm-lipo") + tuple(f"llvm-lipo-{v}" for v in range(22, 14, -1)):
        if shutil.which(c):
            return c
    sys.exit("lipo or llvm-lipo is needed for the universal macOS binary")


subprocess.run([lipo(), "-create", "-output", server / "404me-macos",
                unpack("aarch64-apple-darwin", "404me"), unpack("x86_64-apple-darwin", "404me")], check=True)
shutil.copy(unpack("x86_64-unknown-linux-gnu", "404me"), server / "404me-linux")
shutil.copy(unpack("x86_64-pc-windows-msvc", "404me.exe"), server / "404me.exe")
for f in server.iterdir():
    f.chmod(f.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)

# The tool list comes from the server itself (Linux binary, if it runs here).
tools = []
try:
    p = subprocess.run(
        [server / "404me-linux" if sys.platform.startswith("linux") else shutil.which("404me") or "false", "mcp"],
        input='{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"mcpb-build","version":"0"}}}\n'
              '{"jsonrpc":"2.0","id":2,"method":"tools/list"}\n',
        capture_output=True, text=True, timeout=30,
        env=dict(os.environ, FOUR04ME_HOME=str(work / "data"), FOUR04ME_DB_KEY="00" * 32))
    for line in p.stdout.splitlines():
        m = json.loads(line)
        if m.get("id") == 2:
            tools = [{"name": t["name"], "description": t["description"]} for t in m["result"]["tools"]]
except Exception as e:  # noqa: BLE001 – the list is informative only
    print("tool list not read:", e, file=sys.stderr)

shutil.copy(root / "assets" / "icon-512.png", work / "icon.png")
for lic in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    shutil.copy(root / lic, work / lic)

manifest = {
    "manifest_version": "0.3",
    "name": "404me",
    "display_name": "404ME – Person not found",
    "version": version,
    "description": "Your data-broker deletion requests under the GDPR: read cases, deadlines and where you are listed; prepare drafts. Nothing is ever sent by the assistant.",
    "long_description": (
        "404ME is free, local software that asks data brokers to delete your data under the GDPR "
        "(objection and erasure, Art. 21 and 17), tracks the one-month deadlines and prepares reminders "
        "and complaints to the supervisory authority.\n\n"
        "This extension starts the 404ME MCP server (`404me mcp`) on your device. Your assistant can read "
        "your cases and the dashboard, and prepare drafts – it has no tool to send, delete or assess "
        "anything legally. You review and send every letter yourself in the 404ME app or with `404me send`.\n\n"
        "Set up 404ME first (app or `404me init`). Whatever a tool returns goes to the AI provider your "
        "assistant uses: read https://github.com/DamienDrash/404me/blob/main/docs/MCP.md before connecting."
    ),
    "author": {"name": "Damien Frigewski and the 404ME contributors", "url": "https://github.com/DamienDrash"},
    "repository": {"type": "git", "url": "https://github.com/DamienDrash/404me"},
    "homepage": "https://github.com/DamienDrash/404me",
    "documentation": "https://github.com/DamienDrash/404me/blob/main/docs/MCP.md",
    "support": "https://github.com/DamienDrash/404me/issues",
    "icon": "icon.png",
    "server": {
        "type": "binary",
        "entry_point": "server/404me-linux",
        "mcp_config": {
            "command": "${__dirname}/server/404me-linux",
            "args": ["mcp"],
            "platform_overrides": {
                "darwin": {"command": "${__dirname}/server/404me-macos"},
                "win32": {"command": "${__dirname}/server/404me.exe"},
            },
        },
    },
    "tools": tools,
    "keywords": ["gdpr", "privacy", "data-broker", "erasure", "dsgvo", "personal-data", "opt-out"],
    "license": "MIT OR Apache-2.0",
    "compatibility": {"platforms": ["darwin", "win32", "linux"]},
}
(work / "manifest.json").write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n")

out.mkdir(parents=True, exist_ok=True)
bundle = out / f"404me-mcp-{version}.mcpb"
# Reproducible zip: sorted entries, fixed time stamps, explicit permissions.
with zipfile.ZipFile(bundle, "w", zipfile.ZIP_DEFLATED) as z:
    for f in sorted(p for p in work.rglob("*") if p.is_file() and "data" not in p.relative_to(work).parts
                    and p.relative_to(work).parts[0] in ("server", "manifest.json", "icon.png", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE")):
        rel = f.relative_to(work).as_posix()
        zi = zipfile.ZipInfo(rel, date_time=(1980, 1, 1, 0, 0, 0))
        zi.external_attr = ((0o755 if rel.startswith("server/") else 0o644) | stat.S_IFREG) << 16
        zi.compress_type = zipfile.ZIP_DEFLATED
        z.writestr(zi, f.read_bytes())
sha = hashlib.sha256(bundle.read_bytes()).hexdigest()
(out / (bundle.name + ".sha256")).write_text(f"{sha}  {bundle.name}\n")
shutil.rmtree(work)
print(f"{bundle} {sha} tools={len(tools)}")
