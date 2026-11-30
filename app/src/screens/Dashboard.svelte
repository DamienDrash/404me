<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { app, attempt } from "../lib/app.svelte";
  import { fmtDate, nextStepLabel } from "../lib/format";
  import { i18n, t } from "../lib/i18n.svelte";
  import type { BrokerRow, Dashboard, HistoryPoint, ListingState } from "../lib/types";

  let data = $state<Dashboard | null>(null);
  let loading = $state(true);
  let profile = $state<string>("all");
  let stateFilter = $state<string>("all");
  let query = $state("");
  let feedLimit = $state(15);

  async function load() {
    loading = true;
    const r = await attempt(() => api.getDashboard(profile === "all" ? null : profile));
    if (r) data = r;
    loading = false;
  }
  onMount(load);

  // Reload after the hourly deadline check.
  let lastTick = $state<string | null>(app.notices?.last_tick ?? null);
  $effect(() => {
    const tick = app.notices?.last_tick ?? null;
    if (tick !== lastTick) {
      lastTick = tick;
      load();
    }
  });

  // ---------------------------------------------------------------- groups
  // The chart folds seven states into five groups so it stays readable.
  type Group = "done" | "progress" | "listed" | "stuck" | "unknown";
  const GROUPS: Group[] = ["done", "progress", "listed", "stuck", "unknown"];
  const GROUP_OF: Record<ListingState, Group> = {
    removed: "done",
    not_listed: "done",
    in_progress: "progress",
    listed: "listed",
    listed_again: "listed",
    stuck: "stuck",
    unknown: "unknown",
  };
  const STATE_ORDER: ListingState[] = ["listed_again", "stuck", "listed", "in_progress", "unknown", "removed", "not_listed"];

  const count = (pairs: [ListingState, number][], s: ListingState) => pairs.find(([k]) => k === s)?.[1] ?? 0;
  function grouped(p: HistoryPoint): Record<Group, number> {
    const g: Record<Group, number> = { done: 0, progress: 0, listed: 0, stuck: 0, unknown: 0 };
    for (const [s, n] of p.counts) g[GROUP_OF[s]] += n;
    return g;
  }

  // ---------------------------------------------------------------- chart
  let width = $state(720);
  const H = 220;
  const PAD = { l: 36, r: 16, t: 12, b: 28 };
  let hover = $state<number | null>(null);

  const series = $derived((data?.history ?? []).map(grouped));
  const yMax = $derived.by(() => {
    const m = Math.max(1, ...series.map((g) => GROUPS.reduce((a, k) => a + g[k], 0)));
    const step = m <= 5 ? 1 : m <= 20 ? 5 : 10;
    return Math.ceil(m / step) * step;
  });
  const x = (i: number) => PAD.l + (series.length > 1 ? (i * (width - PAD.l - PAD.r)) / (series.length - 1) : 0);
  const y = (v: number) => PAD.t + (H - PAD.t - PAD.b) * (1 - v / yMax);

  /** Stacked area paths, bottom group first. */
  const areas = $derived.by(() => {
    const base = series.map(() => 0);
    return GROUPS.map((g) => {
      const lower = [...base];
      series.forEach((p, i) => (base[i] += p[g]));
      const upper = [...base];
      const top = upper.map((v, i) => `${x(i)},${y(v)}`).join(" L");
      const bottom = lower
        .map((v, i) => `${x(i)},${y(v)}`)
        .reverse()
        .join(" L");
      return { g, d: `M${top} L${bottom} Z`, line: `M${top}`, last: upper[upper.length - 1], lastLow: lower[lower.length - 1] };
    });
  });

  function onMove(e: PointerEvent) {
    const svg = e.currentTarget as SVGSVGElement;
    const r = svg.getBoundingClientRect();
    const px = ((e.clientX - r.left) / r.width) * width;
    if (series.length < 2) return;
    const step = (width - PAD.l - PAD.r) / (series.length - 1);
    hover = Math.max(0, Math.min(series.length - 1, Math.round((px - PAD.l) / step)));
  }

  // Keyboard: the chart is a week slider (arrows, Home/End); the announced
  // value is the same text the tooltip shows (B6).
  function onChartKey(e: KeyboardEvent) {
    const last = series.length - 1;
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
  const weekText = $derived.by(() => {
    if (!data || series.length === 0) return "";
    const i = hover ?? series.length - 1;
    const g = series[i];
    const parts = [...GROUPS].reverse().map((k) => `${t(`dashboard.group.${k}`)}: ${g[k]}`);
    return `${t("dashboard.weekOf", { date: fmtDate(data.history[i].week) })} – ${parts.join(", ")}`;
  });

  // ---------------------------------------------------------------- table
  const rows = $derived(
    (data?.brokers ?? [])
      .filter((r) => stateFilter === "all" || r.state === stateFilter)
      .filter((r) => !query || r.broker_name.toLocaleLowerCase(i18n.locale).includes(query.toLocaleLowerCase(i18n.locale)))
      .sort((a, b) => STATE_ORDER.indexOf(a.state) - STATE_ORDER.indexOf(b.state) || a.broker_name.localeCompare(b.broker_name, i18n.locale)),
  );
  const now = $derived(data ? new Date(data.generated_at) : new Date());
  const recheck = $derived((data?.brokers ?? []).filter((r) => r.recheck_at && new Date(r.recheck_at) <= now));

  function sourceText(r: BrokerRow): string {
    if (r.source.kind === "none" || !r.source.at) return "–";
    return t(`dashboard.source.${r.source.kind}`, { date: fmtDate(r.source.at) });
  }

  function open(r: BrokerRow) {
    if (r.case_id) app.go({ name: "case", id: r.case_id });
  }

  const percent = $derived(data?.totals.progress == null ? null : Math.round(data.totals.progress * 100));
  const tiles: ListingState[] = ["removed", "not_listed", "in_progress", "listed", "listed_again", "stuck", "unknown"];
</script>

<header class="top">
  <div>
    <h1 tabindex="-1">{t("dashboard.title")}</h1>
    <p class="muted">{t("dashboard.subtitle")}</p>
  </div>
  {#if app.profiles.length > 1}
    <div>
      <label for="db-profile">{t("dashboard.profile")}</label>
      <select id="db-profile" bind:value={profile} onchange={load}>
        <option value="all">{t("dashboard.profileAll")}</option>
        {#each app.profiles as p (p.id)}
          <option value={p.id}>{p.full_name}</option>
        {/each}
      </select>
    </div>
  {/if}
</header>

{#if app.noticeCount > 0}
  <div class="notice small">
    {t("dashboard.notices", { count: app.noticeCount })}
    <button class="link" onclick={() => app.go({ name: "overview" })}>{t("dashboard.noticesLink")}</button>
  </div>
{/if}

{#if loading && !data}
  <p class="muted" aria-busy="true">{t("common.loading")}</p>
{:else if data}
  <!-- Summary -->
  <section class="summary" aria-labelledby="db-progress">
    <div class="hero">
      <h2 id="db-progress" class="small muted">{t("dashboard.progressTitle")}</h2>
      {#if percent !== null}
        <p class="big mono">{t("dashboard.progressValue", { percent })}</p>
        <p class="small">{t("dashboard.progressText", { done: data.totals.done, contacted: data.totals.contacted })}</p>
      {:else}
        <p class="small">{t("dashboard.noProgress")}</p>
      {/if}
      {#if data.totals.attention > 0}
        <p class="small attention-text">{t("dashboard.attention", { count: data.totals.attention })}</p>
      {/if}
    </div>
    <ul class="tiles">
      {#each tiles as s (s)}
        <li>
          <span class="swatch g-{GROUP_OF[s]}" aria-hidden="true"></span>
          <span class="n mono">{count(data.totals.counts, s)}</span>
          <span class="small">{t(`listing.${s}`)}</span>
        </li>
      {/each}
    </ul>
  </section>

  <!-- History chart -->
  <section aria-labelledby="db-chart">
    <h2 id="db-chart">{t("dashboard.chartTitle")}</h2>
    <p class="small muted">{t("dashboard.chartDesc")}</p>
    {#if series.length < 2}
      <p class="small muted">{t("dashboard.chartTooFew")}</p>
    {:else}
      <ul class="legend small" aria-hidden="true">
        {#each GROUPS as g (g)}
          <li><span class="swatch g-{g}" aria-hidden="true"></span>{t(`dashboard.group.${g}`)}</li>
        {/each}
      </ul>
      <div
        class="chart viz"
        bind:clientWidth={width}
        role="slider"
        tabindex="0"
        aria-label={t("dashboard.chartDesc")}
        aria-valuemin={0}
        aria-valuemax={Math.max(0, series.length - 1)}
        aria-valuenow={hover ?? series.length - 1}
        aria-valuetext={weekText}
        onkeydown={onChartKey}
        onfocus={() => (hover ??= series.length - 1)}
        onblur={() => (hover = null)}
      >
        <svg
          width={width}
          height={H}
          aria-hidden="true"
          onpointermove={onMove}
          onpointerleave={() => (hover = null)}
        >
          <line class="grid" x1={PAD.l} x2={width - PAD.r} y1={y(0)} y2={y(0)} />
          <line class="grid faint" x1={PAD.l} x2={width - PAD.r} y1={y(yMax)} y2={y(yMax)} />
          <text class="axis" x={PAD.l - 6} y={y(0)} text-anchor="end" dominant-baseline="middle">0</text>
          <text class="axis" x={PAD.l - 6} y={y(yMax)} text-anchor="end" dominant-baseline="middle">{yMax}</text>
          {#each areas as a (a.g)}
            <path class="area g-{a.g}" d={a.d} />
            <path class="edge" d={a.line} />
          {/each}
          <text class="axis" x={x(0)} y={H - 8} text-anchor="start">{fmtDate(series.length ? data.history[0].week : "")}</text>
          <text class="axis" x={x(series.length - 1)} y={H - 8} text-anchor="end">{fmtDate(data.history[data.history.length - 1].week)}</text>
          {#if hover !== null}
            <line class="cross" x1={x(hover)} x2={x(hover)} y1={PAD.t} y2={y(0)} />
          {/if}
        </svg>
        {#if hover !== null}
          {@const g = series[hover]}
          <div class="tip small" style:left={`${Math.min(x(hover) + 12, width - 200)}px`}>
            <strong>{t("dashboard.weekOf", { date: fmtDate(data.history[hover].week) })}</strong>
            {#each [...GROUPS].reverse() as k (k)}
              <div><span class="swatch g-{k}" aria-hidden="true"></span>{t(`dashboard.group.${k}`)} <span class="mono">{g[k]}</span></div>
            {/each}
          </div>
        {/if}
      </div>
    {/if}
    {#if series.length > 0}
      <details>
        <summary class="small">{t("dashboard.tableToggle")}</summary>
        <table class="small">
          <thead>
            <tr>
              <th scope="col">{t("dashboard.colWeek")}</th>
              {#each GROUPS as g (g)}<th scope="col">{t(`dashboard.group.${g}`)}</th>{/each}
            </tr>
          </thead>
          <tbody>
            {#each series as g, i (data.history[i].week)}
              <tr>
                <th scope="row">{fmtDate(data.history[i].week)}</th>
                {#each GROUPS as k (k)}<td class="mono">{g[k]}</td>{/each}
              </tr>
            {/each}
          </tbody>
        </table>
      </details>
    {/if}
  </section>

  {#if recheck.length > 0}
    <section class="notice" aria-labelledby="db-recheck">
      <h2 id="db-recheck">{t("dashboard.recheckTitle")}</h2>
      <p class="small">{t("dashboard.recheckText", { months: data.recheck_months })}</p>
      <ul>
        {#each recheck as r (r.profile_id + r.broker_id)}
          <li><button class="link" onclick={() => open(r)}>{r.broker_name}</button> <span class="small muted">({r.state_label})</span></li>
        {/each}
      </ul>
    </section>
  {/if}

  <!-- Where you are listed -->
  <section aria-labelledby="db-brokers">
    <h2 id="db-brokers">{t("dashboard.brokersTitle")}</h2>
    {#if data.brokers.length === 0}
      <p class="muted">{t("dashboard.empty")} <button class="link" onclick={() => app.go({ name: "catalog" })}>{t("dashboard.toCatalog")}</button></p>
    {:else}
      <div class="filters" role="search">
        <div>
          <label for="db-q">{t("common.search")}</label>
          <input id="db-q" type="search" bind:value={query} />
        </div>
        <div>
          <label for="db-state">{t("dashboard.filterState")}</label>
          <select id="db-state" bind:value={stateFilter}>
            <option value="all">{t("dashboard.all")}</option>
            {#each STATE_ORDER as s (s)}
              <option value={s}>{t(`listing.${s}`)}</option>
            {/each}
          </select>
        </div>
      </div>
      <table>
        <thead>
          <tr>
            <th scope="col">{t("dashboard.colBroker")}</th>
            <th scope="col">{t("dashboard.colCountry")}</th>
            <th scope="col">{t("dashboard.colState")}</th>
            <th scope="col">{t("dashboard.colSince")}</th>
            <th scope="col">{t("dashboard.colSource")}</th>
            <th scope="col">{t("dashboard.colNext")}</th>
          </tr>
        </thead>
        <tbody>
          {#each rows as r (r.profile_id + r.broker_id)}
            <tr>
              <th scope="row">
                {#if r.case_id}<button class="link" onclick={() => open(r)}>{r.broker_name}</button>{:else}{r.broker_name}{/if}
                {#if profile === "all" && app.profiles.length > 1}<div class="small muted">{app.profileName(r.profile_id)}</div>{/if}
              </th>
              <td class="mono">{r.country}</td>
              <td><span class="state"><span class="swatch g-{GROUP_OF[r.state]}" aria-hidden="true"></span>{t(`listing.${r.state}`)}</span></td>
              <td>{r.since ? fmtDate(r.since) : "–"}</td>
              <td class="small">{sourceText(r)}</td>
              <td class="small">{r.status ? nextStepLabel(r.status) : "–"}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
  </section>

  <!-- History feed -->
  <section aria-labelledby="db-feed">
    <h2 id="db-feed">{t("dashboard.historyTitle")}</h2>
    {#if data.feed.length === 0}
      <p class="muted">{t("dashboard.historyEmpty")}</p>
    {:else}
      <ol class="feed">
        {#each data.feed.slice(0, feedLimit) as f, i (f.case_id + f.at + i)}
          <li>
            <time class="mono small muted" datetime={f.at}>{fmtDate(f.at)}</time>
            <button class="link" onclick={() => app.go({ name: "case", id: f.case_id })}>{f.broker_name}</button>
            <span>{f.text}</span>
          </li>
        {/each}
      </ol>
      {#if data.feed.length > feedLimit}
        <button onclick={() => (feedLimit += 30)}>{t("dashboard.showMore")}</button>
      {/if}
    {/if}
  </section>
{/if}

<style>
  .viz,
  .summary,
  .legend,
  table,
  .tip {
    --g-done: #008300;
    --g-progress: #2a78d6;
    --g-listed: #eb6834;
    --g-stuck: #6250d6;
    --g-unknown: var(--border-strong);
  }
  @media (prefers-color-scheme: dark) {
    .viz,
    .summary,
    .legend,
    table,
    .tip {
      --g-done: #0ca30c;
      --g-progress: #3987e5;
      --g-listed: #d95926;
      --g-stuck: #9085e9;
    }
  }
  .top {
    display: flex;
    justify-content: space-between;
    align-items: flex-end;
    gap: var(--gap);
    flex-wrap: wrap;
  }
  section {
    margin-top: calc(var(--gap) * 1.5);
  }
  .summary {
    display: grid;
    grid-template-columns: minmax(200px, 1fr) 2fr;
    gap: var(--gap);
    align-items: start;
  }
  .hero h2 {
    margin: 0;
    font-weight: normal;
  }
  .big {
    font-size: 2.4rem;
    margin: 4px 0;
    line-height: 1;
  }
  .attention-text {
    font-weight: 600;
  }
  .tiles {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(120px, 1fr));
    gap: 8px;
  }
  .tiles li {
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 8px 10px;
    display: grid;
    grid-template-columns: auto 1fr;
    column-gap: 8px;
    align-items: center;
  }
  .tiles .n {
    font-size: 1.4rem;
  }
  .tiles .small {
    grid-column: 1 / -1;
  }
  .swatch {
    display: inline-block;
    width: 10px;
    height: 10px;
    border-radius: 2px;
    margin-right: 6px;
    vertical-align: middle;
  }
  .g-done { background: var(--g-done); fill: var(--g-done); }
  .g-progress { background: var(--g-progress); fill: var(--g-progress); }
  .g-listed { background: var(--g-listed); fill: var(--g-listed); }
  .g-stuck { background: var(--g-stuck); fill: var(--g-stuck); }
  .g-unknown { background: var(--g-unknown); fill: var(--g-unknown); }
  .legend {
    list-style: none;
    padding: 0;
    margin: 8px 0;
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
  }
  .chart {
    position: relative;
    width: 100%;
  }
  svg {
    display: block;
    touch-action: none;
  }
  .area {
    opacity: 0.9;
  }
  .edge {
    fill: none;
    stroke: var(--bg);
    stroke-width: 2;
  }
  .grid {
    stroke: var(--border);
    stroke-width: 1;
  }
  .grid.faint {
    stroke-dasharray: 2 4;
  }
  .cross {
    stroke: var(--text);
    stroke-width: 1;
  }
  .axis {
    fill: var(--muted);
    font-size: 11px;
    font-family: var(--mono);
  }
  .tip {
    position: absolute;
    top: 8px;
    background: var(--surface);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius);
    padding: 8px 10px;
    pointer-events: none;
    min-width: 180px;
  }
  .tip div {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .tip .mono {
    margin-left: auto;
  }
  details {
    margin-top: 8px;
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th,
  td {
    text-align: left;
    padding: 6px 8px;
    border-bottom: 1px solid var(--border);
    vertical-align: top;
  }
  th[scope="row"] {
    font-weight: normal;
  }
  .state {
    white-space: nowrap;
  }
  .filters {
    display: flex;
    gap: var(--gap);
    flex-wrap: wrap;
    margin-bottom: 8px;
  }
  .feed {
    list-style: none;
    padding: 0;
    margin: 0;
  }
  .feed li {
    display: flex;
    gap: 10px;
    align-items: baseline;
    padding: 4px 0;
    border-bottom: 1px solid var(--border);
  }
  @media (max-width: 720px) {
    .summary {
      grid-template-columns: 1fr;
    }
  }
</style>
