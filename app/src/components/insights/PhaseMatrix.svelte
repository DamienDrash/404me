<script lang="ts">
  // Status heatmap (R5): one row per broker, one column per week, a dot per
  // cell. Colour and dot size both carry the phase (secondary encoding), the
  // current week glows. Row names open the case; the full data is in the table
  // under the card.
  import { fmtDate } from "../../lib/format";
  import { t } from "../../lib/i18n.svelte";
  import { PHASES, PHASE_SIZE, phaseVar } from "../../lib/phases";
  import type { BrokerTrack, Phase } from "../../lib/types";

  let {
    tracks,
    weeks,
    from,
    onopen,
  }: { tracks: BrokerTrack[]; weeks: string[]; from: number; onopen: (t: BrokerTrack) => void } = $props();

  const LIMIT = 8;
  let all = $state(false);
  let width = $state(460);
  let hover = $state<{ r: number; c: number } | null>(null);
  const ROW = 22;
  /** Name column shrinks on narrow cards; at least 10 px per week stay for the dots. */
  const LABEL = $derived(width < 340 ? 92 : width < 460 ? 112 : 128);
  const cols = $derived(Math.max(1, Math.min(weeks.length, Math.floor((width - LABEL) / 10))));
  /** Weeks that fit: the most recent ones (the table below has all of them). */
  const shift = $derived(weeks.length - cols);
  const vis = $derived(weeks.slice(shift));

  const RANK: Record<Phase, number> = { stuck: 0, refound: 1, found: 2, requested: 3, answered: 4, done: 5 };
  const sorted = $derived(
    [...tracks].sort((a, b) => {
      const pa = a.phases[a.phases.length - 1];
      const pb = b.phases[b.phases.length - 1];
      return (pa ? RANK[pa] : 9) - (pb ? RANK[pb] : 9) || a.broker_name.localeCompare(b.broker_name);
    }),
  );
  const rows = $derived(all ? sorted : sorted.slice(0, LIMIT));
  const cw = $derived(Math.max(6, Math.min(24, (width - LABEL) / Math.max(1, vis.length))));
  const cx = (c: number) => LABEL + cw * c + cw / 2;
  const cy = (r: number) => ROW * r + ROW / 2;
  const rad = (p: Phase) => Math.max(1.6, (Math.min(cw, ROW) / 2 - 1.5) * PHASE_SIZE[p]);
  const phaseAt = (tr: BrokerTrack, c: number) => tr.phases[from + shift + c] ?? null;
  const last = $derived(vis.length - 1);

  function onMove(e: PointerEvent) {
    const r = (e.currentTarget as SVGSVGElement).getBoundingClientRect();
    const px = e.clientX - r.left;
    const py = e.clientY - r.top;
    const c = Math.floor((px - LABEL) / cw);
    const row = Math.floor(py / ROW);
    hover = c >= 0 && c < vis.length && row >= 0 && row < rows.length ? { r: row, c } : null;
  }
</script>

<div class="matrix" bind:clientWidth={width}>
  <svg {width} height={rows.length * ROW + 22} aria-hidden="true" onpointermove={onMove} onpointerleave={() => (hover = null)}>
    <defs>
      <filter id="pm-glow" x="-100%" y="-100%" width="300%" height="300%">
        <feGaussianBlur stdDeviation="2.4" result="b" />
        <feMerge><feMergeNode in="b" /><feMergeNode in="SourceGraphic" /></feMerge>
      </filter>
    </defs>
    <rect class="nowcol" x={LABEL + cw * last} y="0" width={cw} height={rows.length * ROW} rx={cw / 2} />
    {#each rows as tr, r (tr.profile_id + tr.broker_id)}
      {#if hover?.r === r}<rect class="rowhi" x="0" y={r * ROW} width={width} height={ROW} rx="8" />{/if}
      {#each vis as _, c (c)}
        {@const p = phaseAt(tr, c)}
        {#if p}
          <circle
            class="cell"
            style:--d={`${(r * 0.6 + c) * 14}ms`}
            cx={cx(c)}
            cy={cy(r)}
            r={rad(p)}
            fill={phaseVar(p)}
            filter={c === last ? "url(#pm-glow)" : undefined}
          />
        {:else}
          <circle class="empty" cx={cx(c)} cy={cy(r)} r="1.2" />
        {/if}
      {/each}
    {/each}
    {#if width - LABEL >= 150}
      <text class="axis" x={LABEL} y={rows.length * ROW + 16}>{fmtDate(vis[0])}</text>
    {/if}
    <text class="axis" x={width} y={rows.length * ROW + 16} text-anchor="end">{t("dashboard.today")}</text>
  </svg>
  <ul class="names">
    {#each rows as tr, r (tr.profile_id + tr.broker_id)}
      <li style:top={`${r * ROW}px`} style:width={`${LABEL - 8}px`}>
        {#if tr.case_id}
          <button type="button" class="name" onclick={() => onopen(tr)} title={tr.broker_name}>{tr.broker_name}</button>
        {:else}
          <span class="name" title={tr.broker_name}>{tr.broker_name}</span>
        {/if}
      </li>
    {/each}
  </ul>
  {#if hover}
    {@const tr = rows[hover.r]}
    {@const p = phaseAt(tr, hover.c)}
    <div class="tip small" style:left={`${Math.max(0, Math.min(cx(hover.c) + 12, width - 190))}px`} style:top={`${cy(hover.r) + 10}px`}>
      <strong>{tr.broker_name}</strong>
      <div class="mono muted-i">{t("dashboard.weekOf", { date: fmtDate(vis[hover.c]) })}</div>
      <div>
        {#if p}<span class="sw" style:background={phaseVar(p)} aria-hidden="true"></span>{t(`phase.${p}`)}{:else}{t("insights.nothingYet")}{/if}
      </div>
    </div>
  {/if}
</div>
<div class="foot">
  <ul class="legend" aria-label={t("insights.legend")}>
    {#each PHASES as p (p)}
      <li><span class="sw" style:background={phaseVar(p)} style:transform={`scale(${0.55 + PHASE_SIZE[p] * 0.45})`} aria-hidden="true"></span>{t(`phase.${p}`)}</li>
    {/each}
  </ul>
  {#if tracks.length > LIMIT}
    <button type="button" class="more" onclick={() => (all = !all)} aria-expanded={all}>
      {all ? t("insights.showFewer") : t("insights.showAll", { count: tracks.length })}
    </button>
  {/if}
</div>

<style>
  .matrix {
    position: relative;
    width: 100%;
  }
  svg {
    display: block;
    overflow: visible;
  }
  .nowcol {
    fill: rgba(156, 252, 222, 0.06);
  }
  .rowhi {
    fill: rgba(255, 255, 255, 0.04);
  }
  .cell {
    transform-box: fill-box;
    transform-origin: center;
    animation: pop 420ms var(--ease-spring) both;
    animation-delay: var(--d);
  }
  @keyframes pop {
    from {
      transform: scale(0);
      opacity: 0;
    }
  }
  .empty {
    fill: rgba(255, 255, 255, 0.16);
  }
  .axis {
    fill: var(--inst-muted);
    font: 500 11px var(--mono);
  }
  .names {
    position: absolute;
    inset: 0 auto 0 0;
    margin: 0;
    padding: 0;
    list-style: none;
    pointer-events: none;
  }
  .names li {
    position: absolute;
    left: 0;
    height: 22px;
    display: flex;
    align-items: center;
  }
  .name {
    pointer-events: auto;
    display: block;
    width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 12px;
    color: var(--inst-ink);
    background: none;
    border: 0;
    box-shadow: none;
    padding: 0 4px 0 0;
    min-height: 0;
    border-radius: 6px;
    text-align: left;
    font-weight: 500;
  }
  button.name:hover {
    text-decoration: underline;
  }
  .tip {
    position: absolute;
    min-width: 180px;
    padding: 10px 12px;
    border-radius: 14px;
    background: rgba(21, 27, 37, 0.9);
    backdrop-filter: blur(16px) saturate(140%);
    border: 1px solid rgba(255, 255, 255, 0.12);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.4);
    color: var(--inst-ink);
    pointer-events: none;
    z-index: 2;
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
    display: inline-block;
    width: 9px;
    height: 9px;
    border-radius: 50%;
    flex: none;
  }
  .foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
    margin-top: 14px;
  }
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 14px;
    margin: 0;
    padding: 0;
    list-style: none;
    font: 500 10.5px var(--mono);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--inst-muted);
  }
  .legend li {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .more {
    font-size: 12px;
    min-height: 28px;
    padding: 0 12px;
    color: var(--inst-ink);
    background: rgba(255, 255, 255, 0.07);
    border: 1px solid rgba(255, 255, 255, 0.1);
    box-shadow: none;
  }
  @media (prefers-reduced-motion: reduce) {
    .cell {
      animation: fadein 120ms linear both;
    }
    @keyframes fadein {
      from {
        opacity: 0;
      }
    }
  }
</style>
