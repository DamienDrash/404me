<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { app, attempt, useRail } from "../lib/app.svelte";
  import { ATTENTION, fmtDate, fmtRelative, nextStepLabel } from "../lib/format";
  import { Clock, Library, RefreshCw } from "../lib/icons";
  import PageHeader from "../components/PageHeader.svelte";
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

  // Time range (segmented control): last 4 weeks, 13 weeks, or everything.
  let range = $state<"4" | "13" | "all">("all");
  const RANGES = [
    { id: "4", label: "dashboard.range.w4" },
    { id: "13", label: "dashboard.range.m3" },
    { id: "all", label: "dashboard.range.all" },
  ] as const;
  const history = $derived.by(() => {
    const h = data?.history ?? [];
    return range === "all" ? h : h.slice(-Number(range));
  });
  const series = $derived(history.map(grouped));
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
    return `${t("dashboard.weekOf", { date: fmtDate(history[i].week) })} – ${parts.join(", ")}`;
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

  /** Done now minus done at the start of the shown range (lime delta chip). */
  const delta = $derived(series.length > 1 ? series[series.length - 1].done - series[0].done : 0);

  /** "Needs you" queue: brokers whose case waits on the user. */
  const queue = $derived(
    (data?.brokers ?? [])
      .filter((r) => r.case_id && (r.state === "stuck" || r.state === "listed_again" || (r.status && ATTENTION.includes(r.status))))
      .sort((a, b) => (a.due ?? "9999").localeCompare(b.due ?? "9999"))
      .slice(0, 5),
  );

  useRail(() => [
    { id: "catalog", label: t("dashboard.toCatalog"), icon: Library, run: () => app.go({ name: "catalog" }), primary: true },
    { id: "refresh", label: t("dashboard.refresh"), icon: RefreshCw, run: load, disabled: loading },
    { id: "cases", label: t("nav.overview"), icon: Clock, run: () => app.go({ name: "overview" }) },
  ]);

  const percent = $derived(data?.totals.progress == null ? null : Math.round(data.totals.progress * 100));
  const tiles: ListingState[] = ["removed", "not_listed", "in_progress", "listed", "listed_again", "stuck", "unknown"];
</script>

<PageHeader crumb={t("nav.dashboard")} title={t("dashboard.title")}>
  {#snippet sub()}{t("dashboard.subtitle")}{/snippet}
  {#snippet actions()}
    <div class="segmented" role="group" aria-label={t("dashboard.rangeLabel")}>
      {#each RANGES as r (r.id)}
        <button type="button" aria-pressed={range === r.id} onclick={() => (range = r.id)}>{t(r.label)}</button>
      {/each}
    </div>
    {#if app.profiles.length > 1}
      <label class="sr-only" for="db-profile">{t("dashboard.profile")}</label>
      <select id="db-profile" class="pill-select" bind:value={profile} onchange={load}>
        <option value="all">{t("dashboard.profileAll")}</option>
        {#each app.profiles as p (p.id)}
          <option value={p.id}>{p.full_name}</option>
        {/each}
      </select>
    {/if}
  {/snippet}
</PageHeader>

{#if app.noticeCount > 0}
  <div class="notice attention small">
    {t("dashboard.notices", { count: app.noticeCount })}
    <button class="link" onclick={() => app.go({ name: "overview" })}>{t("dashboard.noticesLink")}</button>
  </div>
{/if}

{#if loading && !data}
  <p class="muted" aria-busy="true">{t("common.loading")}</p>
{:else if data}
  <div class="grid-top">
    <!-- KPI card -->
    <section class="card kpi" aria-labelledby="db-progress">
      <div class="card-head">
        <h2 id="db-progress">{t("dashboard.progressTitle")}</h2>
        <span class="label">{t("dashboard.evidenceOnly")}</span>
      </div>
      {#if percent !== null}
        <div class="hero-row">
          <p class="hero-num">{percent}<span class="unit">%</span></p>
          {#if delta > 0}<span class="chip lime">↑ +{delta}</span>{/if}
        </div>
        <p class="small muted">{t("dashboard.progressText", { done: data.totals.done, contacted: data.totals.contacted })}</p>
      {:else}
        <p class="small muted">{t("dashboard.noProgress")}</p>
      {/if}
      {#if data.totals.attention > 0}
        <p class="small"><span class="badge attention">{t("dashboard.attention", { count: data.totals.attention })}</span></p>
      {/if}
      <dl class="kv states">
        {#each tiles as s (s)}
          <dt><span class="swatch g-{GROUP_OF[s]}" aria-hidden="true"></span>{t(`listing.${s}`)}</dt>
          <dd>{count(data.totals.counts, s)}</dd>
        {/each}
      </dl>
    </section>

    <!-- Needs you -->
    <section class="card queue-card" aria-labelledby="db-queue">
      <div class="card-head">
        <h2 id="db-queue">{t("dashboard.queueTitle")}</h2>
        {#if queue.length}<span class="badge solid">{queue.length}</span>{/if}
      </div>
      {#if queue.length === 0}
        <p class="small muted">{t("dashboard.queueEmpty")}</p>
      {:else}
        <ol class="queue">
          {#each queue as r, i (r.profile_id + r.broker_id)}
            <li class="enter" style:--i={i}>
              <button class="qcard" class:first={i === 0} type="button" onclick={() => open(r)}>
                <span class="qtop">
                  <span class="chip">{r.reference}</span>
                  <span class="mono small muted">{fmtRelative(r.due ?? r.since)}</span>
                </span>
                <span class="qtitle">{r.broker_name}</span>
                <span class="small muted">{r.status ? nextStepLabel(r.status) : t(`listing.${r.state}`)}</span>
                {#if i === 0}<span class="qact"><span class="primary-like">{t("dashboard.open")} <kbd>⏎</kbd></span></span>{/if}
              </button>
            </li>
          {/each}
        </ol>
      {/if}
    </section>
  </div>

  <!-- History chart -->
  <section class="card" aria-labelledby="db-chart">
    <div class="card-head">
      <div>
        <h2 id="db-chart">{t("dashboard.chartTitle")}</h2>
        <p class="small muted desc">{t("dashboard.chartDesc")}</p>
      </div>
      {#if series.length >= 2}
        <ul class="legend label" aria-hidden="true">
          {#each [...GROUPS].reverse() as g (g)}
            <li><span class="swatch g-{g}" aria-hidden="true"></span>{t(`dashboard.group.${g}`)}</li>
          {/each}
        </ul>
      {/if}
    </div>
    {#if series.length < 2}
      <p class="small muted">{t("dashboard.chartTooFew")}</p>
    {:else}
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
          <text class="axis" x={x(0)} y={H - 8} text-anchor="start">{fmtDate(series.length ? history[0].week : "")}</text>
          <line class="now" x1={x(series.length - 1)} x2={x(series.length - 1)} y1={PAD.t} y2={y(0)} />
          {#if hover !== null}
            <line class="cross" x1={x(hover)} x2={x(hover)} y1={PAD.t} y2={y(0)} />
          {/if}
        </svg>
        <span class="chip black now-chip" aria-hidden="true">{t("dashboard.today")}</span>
        {#if hover !== null}
          {@const g = series[hover]}
          <div class="tip small" style:left={`${Math.max(0, Math.min(x(hover) + 12, width - 220))}px`}>
            <strong>{t("dashboard.weekOf", { date: fmtDate(history[hover].week) })}</strong>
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
            {#each series as g, i (history[i].week)}
              <tr>
                <th scope="row" class="mono">{fmtDate(history[i].week)}</th>
                {#each GROUPS as k (k)}<td class="mono">{g[k]}</td>{/each}
              </tr>
            {/each}
          </tbody>
        </table>
      </details>
    {/if}
  </section>

  {#if recheck.length > 0}
    <section class="notice attention" aria-labelledby="db-recheck">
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
  <section class="block" aria-labelledby="db-brokers">
    <div class="card-head">
      <h2 id="db-brokers">{t("dashboard.brokersTitle")}</h2>
      {#if data.brokers.length > 0}
        <div class="filters" role="search" aria-label={t("dashboard.brokersTitle")}>
          <label class="sr-only" for="db-q">{t("common.search")}</label>
          <input id="db-q" type="search" bind:value={query} placeholder={t("common.search")} />
          <label class="sr-only" for="db-state">{t("dashboard.filterState")}</label>
          <select id="db-state" class="pill-select" bind:value={stateFilter}>
            <option value="all">{t("dashboard.filterState")}: {t("dashboard.all")}</option>
            {#each STATE_ORDER as s (s)}
              <option value={s}>{t(`listing.${s}`)}</option>
            {/each}
          </select>
        </div>
      {/if}
    </div>
    {#if data.brokers.length === 0}
      <p class="muted">{t("dashboard.empty")} <button class="link" onclick={() => app.go({ name: "catalog" })}>{t("dashboard.toCatalog")}</button></p>
    {:else}
      <div class="table-card">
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
            {#each rows as r, i (r.profile_id + r.broker_id)}
              <tr class="enter" style:--i={i}>
                <th scope="row">
                  {#if r.case_id}<button class="link strong" onclick={() => open(r)}>{r.broker_name}</button>{:else}{r.broker_name}{/if}
                  <div class="small muted mono">{r.reference ?? ""}{profile === "all" && app.profiles.length > 1 ? ` · ${app.profileName(r.profile_id)}` : ""}</div>
                </th>
                <td class="mono">{r.country}</td>
                <td><span class="state"><span class="swatch g-{GROUP_OF[r.state]}" aria-hidden="true"></span>{t(`listing.${r.state}`)}</span></td>
                <td class="mono small">{r.since ? fmtDate(r.since) : "–"}</td>
                <td class="small muted">{sourceText(r)}</td>
                <td class="small">{r.status ? nextStepLabel(r.status) : "–"}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </section>

  <!-- History feed as step timeline -->
  <section class="block" aria-labelledby="db-feed">
    <h2 id="db-feed">{t("dashboard.historyTitle")}</h2>
    {#if data.feed.length === 0}
      <p class="muted">{t("dashboard.historyEmpty")}</p>
    {:else}
      <ol class="feed card">
        {#each data.feed.slice(0, feedLimit) as f, i (f.case_id + f.at + i)}
          <li>
            <span class="step-dot" aria-hidden="true"></span>
            <span><button class="link strong" onclick={() => app.go({ name: "case", id: f.case_id })}>{f.broker_name}</button> <span class="muted">{f.text}</span></span>
            <time class="mono small muted" datetime={f.at}>{fmtDate(f.at)}</time>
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
  /* Validated data-viz palette (dataviz validator, against --card in both themes). */
  .viz,
  .kpi,
  .legend,
  table,
  .tip {
    --g-done: #008300;
    --g-progress: #2a78d6;
    --g-listed: #eb6834;
    --g-stuck: #6250d6;
    --g-unknown: #8a8a8a;
  }
  @media (prefers-color-scheme: dark) {
    .viz,
    .kpi,
    .legend,
    table,
    .tip {
      --g-done: #0ca30c;
      --g-progress: #3987e5;
      --g-listed: #d95926;
      --g-stuck: #9085e9;
      --g-unknown: #737b88;
    }
  }
  .grid-top {
    display: grid;
    grid-template-columns: minmax(0, 1.1fr) minmax(0, 1fr);
    gap: 16px;
    align-items: stretch;
  }
  .grid-top .card {
    margin-bottom: 16px;
  }
  .block {
    margin-top: 28px;
  }
  .block > h2 {
    margin-top: 0;
  }
  .desc {
    margin: 2px 0 0;
  }
  .hero-row {
    display: flex;
    align-items: flex-start;
    gap: 12px;
  }
  .hero-num {
    margin: 4px 0 8px;
  }
  .unit {
    font-size: 0.45em;
    margin-left: 4px;
    color: var(--muted);
    letter-spacing: 0;
  }
  .hero-row .chip {
    margin-top: 12px;
  }
  .states {
    margin-top: 14px;
  }
  .states dt {
    display: flex;
    align-items: center;
    color: var(--ink);
  }
  /* Queue (R2 "Needs you"): first card raised with its action. */
  .queue {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .qcard {
    width: 100%;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    justify-content: stretch;
    align-content: start;
    gap: 4px;
    justify-items: start;
    text-align: left;
    white-space: normal;
    padding: 12px 14px;
    border-radius: 16px;
    background: transparent;
    border: 1px solid var(--line);
    box-shadow: none;
    min-height: 0;
  }
  .qcard.first {
    background: var(--card-raised);
    border-color: transparent;
    box-shadow: var(--shadow-raised);
  }
  .qcard:not(.first) {
    background-image: repeating-linear-gradient(45deg, var(--line) 0 1px, transparent 1px 7px);
  }
  .qtop {
    display: flex;
    width: 100%;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
  }
  .qtitle {
    font-weight: 600;
    font-size: 15px;
  }
  .qact {
    margin-top: 6px;
  }
  .primary-like {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    padding: 0 6px 0 14px;
    border-radius: 999px;
    background: var(--btn);
    color: var(--btn-ink);
    font-size: 13px;
    font-weight: 500;
  }
  .pill-select {
    width: auto;
    border-radius: 999px;
    min-height: 36px;
    padding: 0 34px 0 14px;
  }
  .swatch {
    display: inline-block;
    width: 10px;
    height: 10px;
    border-radius: 3px;
    margin-right: 8px;
    vertical-align: middle;
    flex: none;
  }
  .g-done { background: var(--g-done); fill: var(--g-done); }
  .g-progress { background: var(--g-progress); fill: var(--g-progress); }
  .g-listed { background: var(--g-listed); fill: var(--g-listed); }
  .g-stuck { background: var(--g-stuck); fill: var(--g-stuck); }
  .g-unknown { background: var(--g-unknown); fill: var(--g-unknown); }
  .legend {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 6px 14px;
  }
  .legend li {
    display: inline-flex;
    align-items: center;
  }
  .legend .swatch {
    margin-right: 6px;
  }
  .chart {
    position: relative;
    width: 100%;
    border-radius: 12px;
  }
  svg {
    display: block;
    touch-action: none;
  }
  .area {
    opacity: 0.92;
  }
  .edge {
    fill: none;
    stroke: var(--card);
    stroke-width: 2;
  }
  .grid {
    stroke: var(--line-strong);
    stroke-width: 1;
  }
  .grid.faint {
    stroke-dasharray: 2 4;
  }
  .now {
    stroke: var(--ink);
    stroke-width: 1;
    stroke-dasharray: 2 3;
  }
  .now-chip {
    position: absolute;
    top: 0;
    right: 0;
    font-size: 10px;
    padding: 2px 8px;
  }
  .cross {
    stroke: var(--ink);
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
    background: var(--card-raised);
    border-radius: 14px;
    box-shadow: var(--shadow-raised), 0 12px 32px rgba(16, 20, 20, 0.12);
    padding: 10px 12px;
    pointer-events: none;
    min-width: 200px;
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
    margin-top: 12px;
  }
  summary {
    cursor: pointer;
  }
  .strong {
    font-weight: 600;
    text-decoration: none;
  }
  .state {
    white-space: nowrap;
    display: inline-flex;
    align-items: center;
  }
  .filters {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
  .filters input {
    width: 220px;
  }
  .feed {
    list-style: none;
    padding: 18px 24px;
    margin: 0 0 12px;
  }
  .feed li {
    position: relative;
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 16px;
    padding: 0 0 14px 24px;
  }
  .feed li:last-child {
    padding-bottom: 0;
  }
  .feed li::before {
    content: "";
    position: absolute;
    left: 4px;
    top: 14px;
    bottom: -2px;
    width: 1px;
    background: var(--line-strong);
  }
  .feed li:last-child::before {
    display: none;
  }
  .step-dot {
    position: absolute;
    left: 0;
    top: 6px;
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--ink);
  }
  @media (max-width: 980px) {
    .grid-top {
      grid-template-columns: 1fr;
    }
  }
</style>
