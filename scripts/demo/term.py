# Renders a recorded terminal session (JSON) as an animated SVG window.
# usage: term.py session.json out.svg "title" [scene-break indexes, comma separated]
import html, json, sys

sess = json.load(open(sys.argv[1]))
out, title = sys.argv[2], sys.argv[3]
breaks = {int(x) for x in sys.argv[4].split(",")} if len(sys.argv) > 4 and sys.argv[4] else set()

CW, LH, FS = 8.4, 19, 14          # char width, line height, font size
PADX, TOP = 22, 62
COLS = max(max(len(l) for s in sess for l in ([s["cmd"]] + s["out"].splitlines())) + 2, 92)
W = int(PADX * 2 + COLS * CW)
MONO = "ui-monospace, SFMono-Regular, Menlo, Consolas, 'DejaVu Sans Mono', 'Liberation Mono', monospace"

# scenes
scenes, cur = [], []
for i, s in enumerate(sess):
    if i in breaks and cur:
        scenes.append(cur); cur = []
    cur.append(s)
scenes.append(cur)
ROWS = max(sum(1 + len(s["out"].splitlines()) + 1 for s in sc) for sc in scenes) + 1
H = int(TOP + ROWS * LH + 18)

TYPE, PAUSE, READ = 0.042, 0.45, 1.25
events = []   # (kind, text, row, t_start, t_type_end, scene_end)
t = 0.6
for sc in scenes:
    row, start_items = 0, []
    for s in sc:
        cmd = s["cmd"]
        t_type = t + len(cmd) * TYPE
        start_items.append(("cmd", cmd, row, t, t_type)); row += 1
        t = t_type + PAUSE
        lines = s["out"].splitlines()
        for k, l in enumerate(lines):
            start_items.append(("out", l, row, t + k * 0.025, None)); row += 1
        row += 1
        t += READ + min(len(lines), 12) * 0.12
    t += 1.6
    for it in start_items:
        events.append(it + (t,))
    t += 0.35
T = round(t + 0.4, 2)

def pct(x):
    return f"{100 * x / T:.3f}%"

css, body = [], []
kf = {}
def vis_class(a, b):
    key = (round(a, 3), round(b, 3))
    if key not in kf:
        n = f"v{len(kf)}"
        kf[key] = n
        css.append(f"@keyframes {n}{{0%,{pct(a)}{{opacity:0}}{pct(a + 0.001)},{pct(b)}{{opacity:1}}{pct(b + 0.001)},100%{{opacity:0}}}}")
        css.append(f".{n}{{animation:{n} {T}s linear infinite}}")
    return kf[key]

def color_for(line):
    if line.startswith("Note:"): return "#e8b86a"
    if line.startswith(("╭", "╰", "│", "╞")): return "#c9d4d8"
    return "#b7c3c9"

for i, (kind, text, row, a, te, b) in enumerate(events):
    y = TOP + row * LH
    cls = vis_class(a, b)
    if kind == "cmd":
        n = len(text)
        tl = f"{(n + 2) * CW:.1f}"
        clip = f"c{i}"
        steps = max(1, n)
        css.append(f"@keyframes t{i}{{0%,{pct(a)}{{transform:scaleX(0)}}{pct(te)},100%{{transform:scaleX(1)}}}}")
        css.append(f"#{clip} rect{{transform-box:fill-box;transform-origin:left;animation:t{i} {T}s steps({steps},end) infinite}}")
        body.append(f'<clipPath id="{clip}"><rect x="{PADX + 2 * CW:.1f}" y="{y - 15}" width="{n * CW:.1f}" height="{LH + 2}"/></clipPath>')
        body.append(f'<g class="{cls}"><text x="{PADX}" y="{y}" fill="#66d9bc" font-weight="700">$</text>'
                    f'<text x="{PADX + 2 * CW:.1f}" y="{y}" fill="#f2f6f7" textLength="{n * CW:.1f}" lengthAdjust="spacingAndGlyphs" clip-path="url(#{clip})">{html.escape(text)}</text></g>')
    else:
        if not text.strip():
            continue
        n = len(text)
        BOX = set("╭╮╰╯─┬┴╞╡═╪│┆")
        if any(ch in BOX for ch in text):
            g = []
            xs = lambda k: PADX + k * CW + CW / 2
            if text[0] in "╭╰╞":
                yy = y - 5
                stroke = "#5b6a72"
                if "═" in text:
                    g.append(f'<path d="M{xs(0):.1f} {yy-1.5:.1f}H{xs(n-1):.1f}M{xs(0):.1f} {yy+1.5:.1f}H{xs(n-1):.1f}" stroke="{stroke}" fill="none"/>')
                else:
                    g.append(f'<path d="M{xs(0):.1f} {yy:.1f}H{xs(n-1):.1f}" stroke="{stroke}" fill="none"/>')
                for k, ch in enumerate(text):
                    if ch in "╭╮┬╞╡╪":
                        g.append(f'<path d="M{xs(k):.1f} {yy:.1f}V{y + 5:.1f}" stroke="{stroke}"/>')
                    if ch in "╰╯┴╪╞╡":
                        g.append(f'<path d="M{xs(k):.1f} {y - LH + 4:.1f}V{yy:.1f}" stroke="{stroke}"/>')
                body.append(f'<g class="{cls}">' + "".join(g) + '</g>')
                continue
            for k, ch in enumerate(text):
                if ch in "│┆":
                    dash = ' stroke-dasharray="2 3"' if ch == "┆" else ""
                    g.append(f'<path d="M{xs(k):.1f} {y - LH + 4:.1f}V{y + 5:.1f}" stroke="#5b6a72"{dash}/>')
            plain = "".join(" " if ch in BOX else ch for ch in text)
            g.append(f'<text x="{PADX}" y="{y}" fill="{color_for(text)}" textLength="{n * CW:.1f}" lengthAdjust="spacingAndGlyphs" xml:space="preserve">{html.escape(plain)}</text>')
            body.append(f'<g class="{cls}">' + "".join(g) + '</g>')
            continue
        body.append(f'<text class="{cls}" x="{PADX}" y="{y}" fill="{color_for(text)}" textLength="{n * CW:.1f}" lengthAdjust="spacingAndGlyphs" xml:space="preserve">{html.escape(text)}</text>')

svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" aria-labelledby="tt">
<title id="tt">{html.escape(title)}</title>
<style>
text{{font-family:{MONO};font-size:{FS}px;white-space:pre}}
{chr(10).join(css)}
@media (prefers-reduced-motion: reduce){{ [class^=v]{{animation:none}} [id^=c] rect{{animation:none}} }}
</style>
<defs><linearGradient id="bgt" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#111821"/><stop offset="1" stop-color="#0b0f16"/></linearGradient></defs>
<rect width="{W}" height="{H}" rx="14" fill="url(#bgt)" stroke="#ffffff" stroke-opacity="0.12"/>
<rect x="1" y="1" width="{W - 2}" height="36" rx="13" fill="#ffffff" fill-opacity="0.035"/>
<circle cx="22" cy="19" r="6" fill="#ff5f57"/><circle cx="42" cy="19" r="6" fill="#febc2e"/><circle cx="62" cy="19" r="6" fill="#28c840"/>
<text x="{W / 2}" y="24" text-anchor="middle" fill="#8a989f" style="font-size:12.5px">{html.escape(title)}</text>
{chr(10).join(body)}
</svg>
'''
open(out, "w").write(svg)
print(f"{W}x{H}, loop {T}s, {len(svg)//1024} KB, scenes {len(scenes)}")
