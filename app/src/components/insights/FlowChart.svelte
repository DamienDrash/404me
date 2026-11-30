<script lang="ts">
  // Flow (R5): brokers per phase at the end of each week, as smooth stacked
  // bands with glowing edges. Hover or arrow keys pick a week; the same text is
  // announced to screen readers (B6).
  import { fmtDate } from "../../lib/format";
  import { t } from "../../lib/i18n.svelte";
  import { FLOW_ORDER, PHASES, phaseCounts, phaseVar, smoothPath } from "../../lib/phases";
  import type { BrokerTrack, Phase } from "../../lib/types";

  let { tracks, weeks, from }: { tracks: BrokerTrack[]; weeks: string[]; from: number } = $props();

  let width = $state(720);
  const H = 230;
  const PAD = { l: 34, r: 14, t: 18, b: 26 };
  let hover = $state<number | null>(null);
  const uid = `flow-${Math.random().toString(36).slice(2, 8)}`;

  const idx = $derived(weeks.map((_, i) => from + i));
  const series = $derived(idx.map((w) => phaseCounts(tracks, w)));
  const yMax = $derived.by(() => {
    const m = Math.max(1, ...series.map((c) => PHASES.reduce((a, p) => a + c[p], 0)));
    const step = m <= 5 ? 1 : m <= 20 ? 5 : 10;
    return Math.ceil(m / step) * step;
  });
  const x = (i: number) => PAD.l + (weeks.length > 1 ? (i * (width - PAD.l - PAD.r)) / (weeks.length - 1) : 0);
  const y = (v: number) => PAD.t + (H - PAD.t - PAD.b) * (1 - v / yMax);

  /** Bands bottom-up; only phases that occur in the range are drawn. */
  const bands = $derived.by(() => {
    const base = series.map(() => 0);
    return FLOW_ORDER.filter((p) => series.some((c) => c[p] > 0)).map((p) => {
      const lower = [...base];
      series.forEach((c, i) => (base[i] += c[p]));
      const upper = [...base];
      const top = smoothPath(upper.map((v, i) => [x(i), y(v)]));
      const bottomPts = lower.map((v, i) => [x(i), y(v)] as [number, number]).reverse();
      const bottom = smoothPath(bottomPts).replace(/^M/, "L");
      return { p, area: `${top} ${bottom} Z`, edge: top };
    });
  });
  const ticks = $derived([0, Math.round(yMax / 2), yMax]);

  function onMove(e: PointerEvent) {
    const r = (e.currentTarget as SVGSVGElement).getBoundingClientRect();
    if (weeks.length < 2) return;
    const px = ((e.clientX - r.left) / r.width) * width;
    const step = (width - PAD.l - PAD.r) / (weeks.length - 1);
    hover = Math.max(0, Math.min(weeks.length - 1, Math.round((px - PAD.l) / step)));
  }
  function onKey(e: KeyboardEvent) {
    const last = weeks.length - 1;
    const cur = hover ?? last;
    const next =
      e.key === "ArrowLeft" || e.key === "ArrowDown" ? cur - 1
      : e.key === "ArrowRight" || e.key === "ArrowUp" ? cur + 1
      : e.key === "Home" ? 0
      : e.key === "End" ? last
      : null;
    if (next === null) return;
    e.preventDefault();
    hover = Math.max(0, Math.min(last, next));
  }
  const shown = (c: Record<Phase, number>) => PHASES.filter((p) => c[p] > 0);
  const valueText = $derived.by(() => {
    if (weeks.length === 0) return "";
    const i = hover ?? weeks.length - 1;
    const c = series[i];
    const parts = shown(c).map((p) => `${t(`phase.${p}`)}: ${c[p]}`);
    return `${t("dashboard.weekOf", { date: fmtDate(weeks[i]) })} – ${parts.join(", ") || "0"}`;
  });
</script>

<div
  class="flow"
  bind:clientWidth={width}
  role="slider"
  tabindex="0"
  aria-label={t("insights.flowTitle")}
  aria-valuemin={0}
  aria-valuemax={Math.max(0, weeks.length - 1)}
  aria-valuenow={hover ?? weeks.length - 1}
  aria-valuetext={valueText}
  onkeydown={onKey}
  onfocus={() => (hover ??= weeks.length - 1)}
  onblur={() => (hover = null)}
>
  <svg {width} height={H} aria-hidden="true" onpointermove={onMove} onpointerleave={() => (hover = null)}>
    <defs>
      <filter id="{uid}-glow" x="-10%" y="-40%" width="120%" height="180%">
        <feGaussianBlur stdDeviation="3.2" result="b" />
        <feMerge><feMergeNode in="b" /><feMergeNode in="SourceGraphic" /></feMerge>
      </filter>
      {#each bands as b (b.p)}
        <linearGradient id="{uid}-{b.p}" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stop-color={phaseVar(b.p)} stop-opacity="0.55" />
          <stop offset="1" stop-color={phaseVar(b.p)} stop-opacity="0.06" />
        </linearGradient>
      {/each}
    </defs>
    {#each ticks as v (v)}
      <line class="grid" x1={PAD.l} x2={width - PAD.r} y1={y(v)} y2={y(v)} />
      <text class="axis" x={PAD.l - 8} y={y(v)} text-anchor="end" dominant-baseline="middle">{v}</text>
    {/each}
    {#each bands as b (b.p)}
      <path class="band" d={b.area} fill="url(#{uid}-{b.p})" />
    {/each}
    {#each bands as b (b.p)}
      <path class="edge" d={b.edge} stroke={phaseVar(b.p)} filter="url(#{uid}-glow)" pathLength="1" />
    {/each}
    <text class="axis" x={x(0)} y={H - 6} text-anchor="start">{fmtDate(weeks[0])}</text>
    <line class="now" x1={x(weeks.length - 1)} x2={x(weeks.length - 1)} y1={PAD.t - 6} y2={y(0)} />
    {#if hover !== null}
      <line class="cross" x1={x(hover)} x2={x(hover)} y1={PAD.t - 6} y2={y(0)} />
      {#each bands as b (b.p)}
        {@const top = FLOW_ORDER.slice(0, FLOW_ORDER.indexOf(b.p) + 1).reduce((a, p) => a + series[hover!][p], 0)}
        {#if series[hover][b.p] > 0}
          <circle class="dot" cx={x(hover)} cy={y(top)} r="4" fill={phaseVar(b.p)} />
        {/if}
      {/each}
    {/if}
  </svg>
  <span class="today" aria-hidden="true">{t("dashboard.today")}</span>
  {#if hover !== null}
    {@const c = series[hover]}
    <div class="tip small" style:left={`${Math.max(0, Math.min(x(hover) + 14, width - 210))}px`}>
      <strong>{t("dashboard.weekOf", { date: fmtDate(weeks[hover]) })}</strong>
      {#each shown(c) as p (p)}
        <div><span class="sw" style:background={phaseVar(p)} aria-hidden="true"></span>{t(`phase.${p}`)}<span class="mono">{c[p]}</span></div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .flow {
    position: relative;
    width: 100%;
    border-radius: 12px;
    outline-offset: 4px;
  }
  svg {
    display: block;
    touch-action: none;
    overflow: visible;
  }
  .grid {
    stroke: var(--inst-line);
  }
  .axis {
    fill: var(--inst-muted);
    font: 500 11px var(--mono);
  }
  .edge {
    fill: none;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-dasharray: 1;
    stroke-dashoffset: 0;
    animation: draw 900ms var(--ease-out) both;
  }
  .band {
    animation: fade 600ms var(--ease-in-out) both;
  }
  @keyframes draw {
    from {
      stroke-dashoffset: 1;
    }
  }
  @keyframes fade {
    from {
      opacity: 0;
    }
  }
  .now {
    stroke: var(--inst-muted);
    stroke-dasharray: 2 3;
  }
  .cross {
    stroke: var(--inst-ink);
    stroke-opacity: 0.6;
  }
  .dot {
    stroke: var(--inst);
    stroke-width: 2;
  }
  .today {
    position: absolute;
    top: -2px;
    right: 0;
    font: 500 10px var(--mono);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--inst);
    background: var(--inst-ink);
    border-radius: 999px;
    padding: 2px 8px;
  }
  .tip {
    position: absolute;
    top: 6px;
    min-width: 190px;
    padding: 10px 12px;
    border-radius: 14px;
    background: rgba(21, 27, 37, 0.86);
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
  .tip .mono {
    margin-left: auto;
    padding-left: 12px;
  }
  .sw {
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }
  @media (prefers-reduced-motion: reduce) {
    .edge,
    .band {
      animation: fade 120ms linear both;
    }
  }
</style>
