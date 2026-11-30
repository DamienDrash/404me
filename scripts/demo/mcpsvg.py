# Animated SVG of an MCP conversation. Tool calls/results come from mcp.json (real server output).
import html, json, sys

d = json.load(open(sys.argv[1])); out = sys.argv[2]
calls = {c["tool"]: c for c in d["calls"]}
dash = calls["get_dashboard"]["result"]["brokers"]
cr = calls["create_requests"]

def short(b):
    due = (b["due"] or "")[:10]
    s = f'{{"broker": "{b["broker"]}", "next_step": "{b["next_step"]}"'
    return s + (f', "due": "{due}"}}' if due else "}")

W = 940
SANS = "Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif"
MONO = "ui-monospace, SFMono-Regular, Menlo, Consolas, 'DejaVu Sans Mono', monospace"

scenes = [
    [
        ("user", ["Where do I stand with the data brokers?"]),
        ("tool", "get_dashboard", "{}", [short(b) for b in dash[:4]]),
        ("ai", ["You have contacted 1 of 4 brokers: Acxiom has until 30 December 2026 to reply.",
                "The requests to AZ Direct, Regis24 and yourdata are ready as drafts –",
                "review and send them in 404ME."]),
    ],
    [
        ("user", ["Also ask Deutsche Post Adress to delete my data."]),
        ("tool", "create_requests", json.dumps({"profile": cr["args"]["profile"], "brokers": cr["args"]["brokers"]}),
         [json.dumps(cr["result"]["drafts"][0], ensure_ascii=False), '"note": "' + cr["result"]["note"] + '"']),
        ("ai", [f'Draft {cr["result"]["drafts"][0]["reference"]} is ready. You review and send it yourself.']),
        ("user", ["Just send them all for me."]),
        ("ai", ["I can't: 404ME gives assistants no tool to send, delete or assess anything legally.",
                "Sending stays with you – in the app or with `404me send --all-drafts`."]),
    ],
]

TOP = 62
def h_of(it):
    if it[0] == "user": return 22 + 20 * len(it[1]) + 14
    if it[0] == "ai": return 14 + 21 * len(it[1]) + 14
    return 44 + 18 * len(it[3]) + 18
H = TOP + max(sum(h_of(i) for i in sc) for sc in scenes) + 30

css, body = [], []
t = 0.5; T_items = []
for sc in scenes:
    y, items = TOP, []
    for it in sc:
        dur = 1.0 if it[0] == "user" else (1.4 if it[0] == "tool" else 0.6 + 0.05 * sum(len(l) for l in it[1]) / 10)
        items.append((it, y, t)); y += h_of(it); t += dur + 0.5
    t += 2.6
    for it, y, a in items:
        T_items.append((it, y, a, t))
    t += 0.4
T = round(t + 0.2, 2)
pct = lambda x: f"{100 * x / T:.3f}%"

for k, (it, y, a, b) in enumerate(T_items):
    css.append(f"@keyframes k{k}{{0%,{pct(a)}{{opacity:0;transform:translateY(8px)}}{pct(a + 0.35)},{pct(b)}{{opacity:1;transform:none}}{pct(b + 0.25)},100%{{opacity:0;transform:none}}}}")
    css.append(f".k{k}{{animation:k{k} {T}s ease-out infinite}}")
    g = []
    if it[0] == "user":
        lines = it[1]; wbox = max(len(l) for l in lines) * 7.6 + 36; x = W - 28 - wbox
        g.append(f'<rect x="{x:.0f}" y="{y}" width="{wbox:.0f}" height="{h_of(it) - 14}" rx="16" fill="#2fae94" fill-opacity="0.22" stroke="#66d9bc" stroke-opacity="0.45"/>')
        for i, l in enumerate(lines):
            g.append(f'<text x="{x + 18:.0f}" y="{y + 26 + 20 * i}" font-family="{SANS}" font-size="14.5" fill="#f2fffb">{html.escape(l)}</text>')
    elif it[0] == "ai":
        g.append(f'<circle cx="40" cy="{y + 20}" r="11" fill="#ffffff" fill-opacity="0.08" stroke="#ffffff" stroke-opacity="0.18"/>')
        g.append(f'<path d="M35 {y+20}h10M40 {y+15}v10" stroke="#cfe9e2" stroke-width="1.6" stroke-linecap="round"/>')
        for i, l in enumerate(it[1]):
            parts = l.split("`")
            spans = "".join(f'<tspan font-family="{MONO}" fill="#a6fde2">{html.escape(p)}</tspan>' if j % 2 else html.escape(p) for j, p in enumerate(parts))
            g.append(f'<text x="62" y="{y + 25 + 21 * i}" font-family="{SANS}" font-size="14.5" fill="#dfe7ea">{spans}</text>')
    else:
        _, name, args, res = it
        hh = h_of(it) - 14
        g.append(f'<rect x="62" y="{y}" width="{W - 90}" height="{hh}" rx="12" fill="#0b1117" stroke="#ffffff" stroke-opacity="0.12"/>')
        g.append(f'<rect x="76" y="{y + 12}" width="{len(name) * 8.4 + 60:.0f}" height="22" rx="11" fill="#66d9bc" fill-opacity="0.14"/>')
        g.append(f'<text x="88" y="{y + 27}" font-family="{MONO}" font-size="12.5" fill="#a6fde2">⚙ {html.escape(name)}</text>')
        g.append(f'<text x="{76 + len(name) * 8.4 + 72:.0f}" y="{y + 27}" font-family="{MONO}" font-size="12" fill="#6f8189">{html.escape(args)}</text>')
        g.append(f'<text x="{W - 42}" y="{y + 27}" text-anchor="end" font-family="{SANS}" font-size="11.5" fill="#6f8189">404me mcp · result</text>')
        for i, l in enumerate(res):
            l = l if len(l) <= 104 else l[:101] + "…"
            g.append(f'<text x="80" y="{y + 54 + 18 * i}" font-family="{MONO}" font-size="12" fill="#b7c3c9">{html.escape(l)}</text>')
    body.append(f'<g class="k{k}">' + "".join(g) + "</g>")

svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" aria-labelledby="tt dd">
<title id="tt">404ME with an AI assistant (MCP)</title>
<desc id="dd">The assistant reads the dashboard with get_dashboard and prepares a draft with create_requests. Asked to send, it explains that 404ME gives assistants no send tool.</desc>
<style>
{chr(10).join(css)}
@media (prefers-reduced-motion: reduce){{ [class^=k]{{animation:none}} }}
</style>
<defs><linearGradient id="bgm" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#121a23"/><stop offset="1" stop-color="#0b0f16"/></linearGradient></defs>
<rect width="{W}" height="{H}" rx="16" fill="url(#bgm)" stroke="#ffffff" stroke-opacity="0.12"/>
<rect x="1" y="1" width="{W - 2}" height="38" rx="15" fill="#ffffff" fill-opacity="0.035"/>
<circle cx="24" cy="20" r="5" fill="#66d9bc"/>
<text x="38" y="25" font-family="{SANS}" font-size="13" font-weight="600" fill="#dfe7ea">Your AI assistant</text>
<text x="{W - 22}" y="25" text-anchor="end" font-family="{MONO}" font-size="12" fill="#6f8189">MCP server: {html.escape(d["server"]["name"])} {html.escape(d["server"]["version"])} · {len(d["tools"])} tools · no send tool</text>
{chr(10).join(body)}
</svg>
'''
open(out, "w").write(svg)
print(f"{W}x{H}, loop {T}s, {len(svg)//1024} KB")
