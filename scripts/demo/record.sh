#!/usr/bin/env bash
# Re-creates the README animations in assets/demo/ from the current code.
#
#   scripts/demo/record.sh
#
# Needs: Rust, Node (app deps installed), Google Chrome, Python 3 with `pillow` and
# `playwright` (e.g. in a venv: `pip install pillow playwright`; Chrome is used via
# channel "chrome", no browser download). PYTHON can point at that venv's python.
#
# - desktop.webp: the app in mock mode (invented sample data, `vite --mode mock`),
#   recorded with Chrome's screencast and encoded as animated WebP.
# - cli.svg / mcp.svg: a real 404me session against a throwaway database
#   (random FOUR04ME_DB_KEY, no keychain), rendered as animated SVG.
#   The assistant's wording in mcp.svg is an example; tool calls and results are real.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
py=${PYTHON:-python3}
work=$(mktemp -d)
port=${DEMO_PORT:-1432}
trap 'kill ${vite:-} 2>/dev/null; pkill -f "vite --mode mock --port $port" 2>/dev/null; rm -rf "$work"' EXIT

cargo build --release --locked -p four04me-cli --manifest-path "$root/Cargo.toml"
"$py" "$root/scripts/demo/session.py" "$root/target/release/404me" "$work/session" "$work/cli.json" "$work/mcp.json"
"$py" "$root/scripts/demo/term.py" "$work/cli.json" "$root/assets/demo/cli.svg" "404me — Terminal" "3,6"
"$py" "$root/scripts/demo/mcpsvg.py" "$work/mcp.json" "$root/assets/demo/mcp.svg"

# Vite allows one dev server per project: stop `npm run preview:mock` first.
(cd "$root/app" && npx vite --mode mock --port "$port" --strictPort >"$work/vite.log" 2>&1) & vite=$!
up=
for _ in $(seq 1 60); do curl -fs "http://localhost:$port/" >/dev/null && { up=1; break; }; sleep 0.5; done
[ -n "$up" ] || { cat "$work/vite.log" >&2; echo "mock preview did not start" >&2; exit 1; }
DEMO_URL="http://localhost:$port/" "$py" "$root/scripts/demo/desktop.py" "$work/frames"
"$py" "$root/scripts/demo/towebp.py" "$work/frames" "$root/assets/demo/desktop.webp" 1280 15 72
echo "assets/demo updated"
