# Records the 404ME app (mock data) with Chrome's screencast and writes frames + timings.
import base64, json, os, sys, pathlib
from playwright.sync_api import sync_playwright

OUT = pathlib.Path(sys.argv[1]); OUT.mkdir(parents=True, exist_ok=True)
for f in OUT.glob("f*.jpg"): f.unlink()
W, H = 1280, 800

CURSOR = """
(() => {
  const c = document.createElement('div');
  c.id = '__cursor';
  c.innerHTML = '<svg width="22" height="22" viewBox="0 0 24 24"><path d="M4 2l15 9-7 1.6L8.5 20z" fill="#fff" stroke="#0b0f16" stroke-width="1.6" stroke-linejoin="round"/></svg>';
  Object.assign(c.style, {position:'fixed', left:'0', top:'0', zIndex: 2147483647, pointerEvents:'none',
    transform:'translate(-100px,-100px)', filter:'drop-shadow(0 2px 4px rgba(0,0,0,.5))'});
  const r = document.createElement('div');
  Object.assign(r.style, {position:'fixed', width:'34px', height:'34px', marginLeft:'-14px', marginTop:'-14px', borderRadius:'50%',
    border:'2px solid #a6fde2', opacity:'0', zIndex: 2147483646, pointerEvents:'none', transition:'opacity .35s, transform .35s'});
  const add = () => { document.body.appendChild(c); document.body.appendChild(r); };
  document.body ? add() : addEventListener('DOMContentLoaded', add);
  addEventListener('mousemove', e => { c.style.transform = `translate(${e.clientX-3}px,${e.clientY-2}px)`; }, true);
  addEventListener('mousedown', e => { r.style.left = e.clientX+'px'; r.style.top = e.clientY+'px';
    r.style.transition='none'; r.style.opacity='1'; r.style.transform='scale(.4)';
    requestAnimationFrame(() => { r.style.transition='opacity .45s, transform .45s'; r.style.opacity='0'; r.style.transform='scale(1.4)'; }); }, true);
})();
"""

frames = []
with sync_playwright() as p:
    b = p.chromium.launch(channel="chrome")
    ctx = b.new_context(viewport={"width": W, "height": H}, locale="en-US", color_scheme="dark")
    ctx.add_init_script(CURSOR)
    pg = ctx.new_page()
    pg.goto(os.environ.get("DEMO_URL", "http://localhost:1432/"))
    pg.wait_for_timeout(1500)
    pg.mouse.move(700, 420)

    cdp = ctx.new_cdp_session(pg)
    def on_frame(ev):
        i = len(frames)
        (OUT / f"f{i:04d}.jpg").write_bytes(base64.b64decode(ev["data"]))
        frames.append(ev["metadata"]["timestamp"])
        cdp.send("Page.screencastFrameAck", {"sessionId": ev["sessionId"]})
    cdp.on("Page.screencastFrame", on_frame)

    def glide(x, y, steps=28):
        pg.mouse.move(x, y, steps=steps)
    def click(loc, pause=500):
        bb = loc.bounding_box()
        glide(bb["x"] + bb["width"] / 2, bb["y"] + bb["height"] / 2)
        pg.wait_for_timeout(180)
        loc.click()
        pg.wait_for_timeout(pause)
    def wheel(dy, n=12, pause=40):
        for _ in range(n):
            pg.mouse.wheel(0, dy / n); pg.wait_for_timeout(pause)

    # reload so the dashboard entrance animations are recorded
    cdp.send("Page.startScreencast", {"format": "jpeg", "quality": 92, "everyNthFrame": 1})
    pg.reload(); pg.wait_for_timeout(1800)

    # 1. Dashboard -> scroll to the insight instruments
    glide(820, 520)
    wheel(900, n=30, pause=35); pg.wait_for_timeout(2200)
    # hover the flow chart
    flow = pg.locator(".instrument.wide svg").first
    bb = flow.bounding_box()
    if bb:
        for fx in (0.25, 0.5, 0.75, 0.92):
            glide(bb["x"] + bb["width"] * fx, bb["y"] + bb["height"] * 0.55, steps=22); pg.wait_for_timeout(350)
    wheel(520, n=20, pause=35); pg.wait_for_timeout(1200)
    # heatmap hover, then turn the 3D space
    mat = pg.locator(".matrix svg").first
    bb = mat.bounding_box()
    if bb:
        glide(bb["x"] + bb["width"] * 0.6, bb["y"] + 30); pg.wait_for_timeout(400)
        glide(bb["x"] + bb["width"] * 0.92, bb["y"] + 74); pg.wait_for_timeout(700)
    space = pg.locator("[role=slider]").last
    bb = space.bounding_box()
    if bb:
        cx, cy = bb["x"] + bb["width"] / 2, bb["y"] + bb["height"] / 2
        glide(cx - 60, cy); pg.mouse.down()
        pg.mouse.move(cx + 120, cy, steps=40); pg.mouse.move(cx - 20, cy, steps=30)
        pg.mouse.up(); pg.wait_for_timeout(700)

    # 2. Cases -> open one case
    pg.mouse.wheel(0, -3000); pg.wait_for_timeout(300)
    click(pg.get_by_role("button", name="Cases", exact=True).first, pause=1200)
    row = pg.get_by_text("Datenhaus Muster AG").first
    click(row, pause=1800)
    wheel(500, n=18, pause=45); pg.wait_for_timeout(1500)

    # 3. Broker catalog -> pick brokers
    click(pg.get_by_role("button", name="Broker catalog").first, pause=1400)
    boxes = pg.locator("input[type=checkbox]")
    for i in range(min(3, boxes.count())):
        try:
            click(boxes.nth(i), pause=300)
        except Exception:
            pass
    pg.wait_for_timeout(1500)

    cdp.send("Page.stopScreencast")
    pg.wait_for_timeout(300)
    b.close()

(OUT / "times.json").write_text(json.dumps(frames))
print(len(frames), "frames", round(frames[-1] - frames[0], 1), "s")
