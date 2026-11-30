<script lang="ts">
  // Response space (R5): a 3D scatter with three real axes –
  //   x = when the request was sent, z = kind of broker, y = days until the
  //   first reply (hollow points: no reply yet, the height is the wait so far).
  // A dashed plane marks the one-month deadline of Art. 12(3) GDPR. Drag or
  // use the arrow keys to turn it; the numbers are also in the table below.
  import { fmtDate } from "../../lib/format";
  import { t } from "../../lib/i18n.svelte";
  import { daysBetween, phaseVar } from "../../lib/phases";
  import type { BrokerTrack, Phase } from "../../lib/types";

  let { tracks, now }: { tracks: BrokerTrack[]; now: number } = $props();

  let width = $state(420);
  /** Below this width the side labels give way to the chart (the table has them). */
  const narrow = $derived(width < 400);
  let yaw = $state(-0.62);
  const PITCH = 0.5;
  let drag = $state<{ x: number; yaw: number } | null>(null);
  let hover = $state<number | null>(null);
  const DEADLINE = 30;

  interface Pt {
    tr: BrokerTrack;
    sent: number;
    days: number;
    open: boolean;
    phase: Phase;
    cat: string;
  }
  const pts = $derived(
    tracks
      .filter((tr) => tr.sent_at)
      .map((tr): Pt => {
        const open = !tr.replied_at;
        const until = tr.replied_at ?? tr.done_at ?? null;
        return {
          tr,
          sent: new Date(tr.sent_at!).getTime(),
          days: until ? daysBetween(tr.sent_at!, until) : daysBetween(tr.sent_at!, now),
          open: open && !tr.done_at,
          phase: tr.phases[tr.phases.length - 1] ?? "requested",
          cat: tr.category || "other",
        };
      }),
  );
  const cats = $derived([...new Set(pts.map((p) => p.cat))].sort());
  const t0 = $derived(Math.min(now - 28 * 86_400_000, ...pts.map((p) => p.sent)));
  const yMax = $derived(Math.max(40, Math.ceil(Math.max(0, ...pts.map((p) => p.days)) / 10) * 10));

  // Normalised model space [-1, 1]; y from 0 (floor) to 1.
  const nx = (sent: number) => -1 + (2 * (sent - t0)) / Math.max(1, now - t0);
  const ny = (d: number) => d / yMax;
  const nz = (cat: string) => (cats.length < 2 ? 0 : -1 + (2 * cats.indexOf(cat)) / (cats.length - 1));

  const scale = $derived(narrow ? width * 0.32 : Math.min(width * 0.27, 124));
  const H = $derived(Math.round(Math.max(220, Math.min(330, scale * 2.5 + 40))));
  const cx = $derived(narrow ? width / 2 : width / 2 + 28);
  const cy = $derived(H * 0.6);
  function project(x: number, y: number, z: number) {
    const c = Math.cos(yaw);
    const s = Math.sin(yaw);
    const x1 = x * c - z * s;
    const z1 = x * s + z * c;
    const y2 = y * Math.cos(PITCH) - z1 * Math.sin(PITCH);
    return { x: cx + scale * x1, y: cy - scale * y2, depth: z1 };
  }
  const line = (a: [number, number, number], b: [number, number, number]) => {
    const p = project(...a);
    const q = project(...b);
    return `M${p.x},${p.y} L${q.x},${q.y}`;
  };
  // The two walls that face away from the viewer.
  const wallZ = $derived(project(0, 0, 1).depth < project(0, 0, -1).depth ? 1 : -1);
  const wallX = $derived(project(1, 0, 0).depth < project(-1, 0, 0).depth ? 1 : -1);
  const YT = $derived((narrow ? [0, 0.5, 1] : [0, 0.25, 0.5, 0.75, 1]).map((f) => Math.round(f * yMax)));
  const grid = $derived.by(() => {
    const d: string[] = [];
    for (let i = -1; i <= 1; i += 0.5) {
      d.push(line([i, 0, -1], [i, 0, 1]), line([-1, 0, i], [1, 0, i]));
    }
    for (const v of YT) {
      const y = ny(v);
      d.push(line([-1, y, wallZ], [1, y, wallZ]), line([wallX, y, -1], [wallX, y, 1]));
    }
    for (let i = -1; i <= 1; i += 0.5) {
      d.push(line([i, 0, wallZ], [i, ny(yMax), wallZ]), line([wallX, 0, i], [wallX, ny(yMax), i]));
    }
    return d.join(" ");
  });
  const deadline = $derived.by(() => {
    const y = ny(DEADLINE);
    if (y > 1) return null;
    const c = [project(-1, y, -1), project(1, y, -1), project(1, y, 1), project(-1, y, 1)];
    return c.map((p) => `${p.x},${p.y}`).join(" ");
  });
  const drawn = $derived(
    pts
      .map((p, i) => {
        const x = nx(p.sent);
        const z = nz(p.cat);
        const top = project(x, ny(p.days), z);
        const foot = project(x, 0, z);
        return { i, p, top, foot };
      })
      .sort((a, b) => a.top.depth - b.top.depth),
  );
  const yLabel = $derived(project(wallX, ny(yMax) + 0.12, wallZ));
  const catLabels = $derived(narrow ? [] : cats.map((c) => ({ c, at: project(-wallX * 1.08, 0, nz(c)) })));
  const xLabels = $derived([
    ...(narrow ? [] : [{ text: fmtDate(new Date(t0).toISOString()), at: project(-0.85, 0, -wallZ * 1.2) }]),
    { text: t("dashboard.today"), at: project(1, 0, -wallZ * 1.2) },
  ]);

  function down(e: PointerEvent) {
    drag = { x: e.clientX, yaw };
    (e.currentTarget as Element).setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent) {
    if (drag) {
      yaw = drag.yaw + (e.clientX - drag.x) / 160;
      return;
    }
    const r = (e.currentTarget as SVGSVGElement).getBoundingClientRect();
    const mx = e.clientX - r.left;
    const my = e.clientY - r.top;
    let best: number | null = null;
    let bd = 18 * 18;
    for (const d of drawn) {
      const dd = (d.top.x - mx) ** 2 + (d.top.y - my) ** 2;
      if (dd < bd) {
        bd = dd;
        best = d.i;
      }
    }
    hover = best;
  }
  function key(e: KeyboardEvent) {
    if (e.key === "ArrowLeft") yaw -= 0.17;
    else if (e.key === "ArrowRight") yaw += 0.17;
    else if (e.key === "Home") yaw = -0.62;
    else return;
    e.preventDefault();
  }
  const summary = $derived(
    t("insights.spaceSummary", {
      answered: pts.filter((p) => !p.open).length,
      waiting: pts.filter((p) => p.open).length,
      late: pts.filter((p) => p.days > DEADLINE).length,
    }),
  );
</script>

<div
  class="space"
  bind:clientWidth={width}
  role="slider"
  aria-roledescription={t("insights.space3d")}
  aria-label={t("insights.spaceTitle")}
  aria-valuemin={-180}
  aria-valuemax={180}
  aria-valuenow={Math.round(((((yaw * 180) / Math.PI + 180) % 360) + 360) % 360 - 180)}
  aria-valuetext={`${summary} ${t("insights.spaceKeys")}`}
  tabindex="0"
  onkeydown={key}
>
  {#if pts.length === 0}
    <p class="empty small">{t("insights.spaceEmpty")}</p>
  {:else}
    <svg
      {width}
      height={H}
      aria-hidden="true"
      class:dragging={drag !== null}
      onpointerdown={down}
      onpointermove={move}
      onpointerup={() => (drag = null)}
      onpointerleave={() => {
        drag = null;
        hover = null;
      }}
    >
      <defs>
        <radialGradient id="rs-floor" cx="50%" cy="60%" r="60%">
          <stop offset="0" stop-color="#9cfcde" stop-opacity="0.16" />
          <stop offset="1" stop-color="#9cfcde" stop-opacity="0" />
        </radialGradient>
        <filter id="rs-glow" x="-150%" y="-150%" width="400%" height="400%">
          <feGaussianBlur stdDeviation="3" result="b" />
          <feMerge><feMergeNode in="b" /><feMergeNode in="SourceGraphic" /></feMerge>
        </filter>
        {#each ["found", "requested", "answered", "done", "stuck", "refound"] as ph (ph)}
          <radialGradient id="rs-ball-{ph}" cx="35%" cy="32%" r="70%">
            <stop offset="0" stop-color="#ffffff" stop-opacity="0.85" />
            <stop offset="0.35" stop-color={phaseVar(ph as Phase)} />
            <stop offset="1" stop-color={phaseVar(ph as Phase)} stop-opacity="0.55" />
          </radialGradient>
        {/each}
      </defs>
      <ellipse cx={cx} cy={cy} rx={scale * 1.5} ry={scale * 0.7} fill="url(#rs-floor)" />
      <path class="grid" d={grid} />
      {#if deadline}
        <polygon class="deadline" points={deadline} />
        {@const lab = project(wallX, ny(DEADLINE), -wallZ)}
        {#if !narrow}<text class="dl-label" x={lab.x} y={lab.y - 6} text-anchor="middle">{t("insights.deadline30")}</text>{/if}
      {/if}
      {#each YT as v (v)}
        {@const at = project(wallX, ny(v), wallZ)}
        <text class="axis" x={at.x + (wallX > 0 ? 8 : -8)} y={at.y} text-anchor={wallX > 0 ? "start" : "end"} dominant-baseline="middle">{v}</text>
      {/each}
      <text class="axis strong" x={yLabel.x} y={yLabel.y} text-anchor="middle">{t("insights.daysAxis")}</text>
      {#each catLabels as l (l.c)}
        <text class="axis cat" x={l.at.x - 6} y={l.at.y + 3} text-anchor="end">{t(`category.${l.c}`)}</text>
      {/each}
      {#each xLabels as l (l.text)}
        <text class="axis" x={l.at.x} y={l.at.y + 12} text-anchor="middle">{l.text}</text>
      {/each}
      {#each drawn as d (d.i)}
        <line class="drop" class:open={d.p.open} x1={d.foot.x} y1={d.foot.y} x2={d.top.x} y2={d.top.y} stroke={phaseVar(d.p.phase)} />
        <ellipse class="shadow" cx={d.foot.x} cy={d.foot.y} rx="5" ry="2" />
        {#if d.p.open}
          <circle class="ring" cx={d.top.x} cy={d.top.y} r={hover === d.i ? 8 : 6} stroke={phaseVar(d.p.phase)} />
        {:else}
          <circle cx={d.top.x} cy={d.top.y} r={hover === d.i ? 8.5 : 6.5} fill="url(#rs-ball-{d.p.phase})" filter="url(#rs-glow)" />
        {/if}
      {/each}
    </svg>
    {#if hover !== null}
      {@const d = drawn.find((x) => x.i === hover)}
      {#if d}
        <div class="tip small" style:left={`${Math.min(d.top.x + 12, width - 210)}px`} style:top={`${Math.max(0, d.top.y - 30)}px`}>
          <strong>{d.p.tr.broker_name}</strong>
          <div class="muted-i">{t(`category.${d.p.cat}`)} · {t("insights.sentOn", { date: fmtDate(d.p.tr.sent_at) })}</div>
          <div>
            <span class="sw" style:background={phaseVar(d.p.phase)} aria-hidden="true"></span>
            {d.p.open ? t("insights.waitingDays", { days: d.p.days }) : t("insights.answeredDays", { days: d.p.days })}
          </div>
        </div>
      {/if}
    {/if}
    {#if narrow}<p class="hint dl"><span class="dash" aria-hidden="true"></span>{t("insights.deadline30")}</p>{/if}
    <p class="hint">{t("insights.spaceHint")}</p>
  {/if}
</div>

<style>
  .space {
    position: relative;
    width: 100%;
    border-radius: 12px;
    outline-offset: 4px;
  }
  svg {
    display: block;
    cursor: grab;
    touch-action: none;
    overflow: visible;
  }
  svg.dragging {
    cursor: grabbing;
  }
  .grid {
    fill: none;
    stroke: rgba(156, 252, 222, 0.13);
    stroke-width: 1;
  }
  .deadline {
    fill: rgba(224, 112, 63, 0.07);
    stroke: var(--ph-stuck);
    stroke-width: 1;
    stroke-dasharray: 4 4;
  }
  .dl-label {
    fill: var(--ph-stuck);
    font: 500 10px var(--mono);
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .axis {
    fill: var(--inst-muted);
    font: 500 10.5px var(--mono);
  }
  .axis.cat {
    font-size: 10px;
  }
  .axis.strong {
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }
  .drop {
    stroke-width: 1.2;
    stroke-opacity: 0.7;
  }
  .drop.open {
    stroke-dasharray: 2 3;
  }
  .shadow {
    fill: rgba(0, 0, 0, 0.45);
  }
  .ring {
    fill: var(--inst);
    stroke-width: 2;
  }
  circle {
    transition: r var(--t-fast) var(--ease-spring);
  }
  .tip {
    position: absolute;
    min-width: 190px;
    padding: 10px 12px;
    border-radius: 14px;
    background: rgba(21, 27, 37, 0.9);
    backdrop-filter: blur(16px) saturate(140%);
    border: 1px solid rgba(255, 255, 255, 0.12);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.4);
    color: var(--inst-ink);
    pointer-events: none;
  }
  .tip div {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .muted-i {
    color: var(--inst-muted);
    font-size: 11px;
  }
  .sw {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex: none;
  }
  .hint {
    margin: 4px 0 0;
    font: 500 10.5px var(--mono);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--inst-muted);
    text-align: center;
  }
  .hint.dl {
    color: var(--ph-stuck);
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
  }
  .dash {
    width: 18px;
    border-top: 1px dashed var(--ph-stuck);
  }
  .empty {
    color: var(--inst-muted);
    margin: 0;
    padding: 40px 0;
    text-align: center;
  }
  @media (prefers-reduced-motion: reduce) {
    circle {
      transition: none;
    }
  }
</style>
