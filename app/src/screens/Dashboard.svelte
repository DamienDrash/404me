<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { app, attempt, useRail } from "../lib/app.svelte";
  import { ATTENTION, fmtDate, fmtRelative, nextStepLabel } from "../lib/format";
  import { Clock, Library, RefreshCw } from "../lib/icons";
  import PageHeader from "../components/PageHeader.svelte";
  import { i18n, t } from "../lib/i18n.svelte";
  import FlowChart from "../components/insights/FlowChart.svelte";
  import PhaseMatrix from "../components/insights/PhaseMatrix.svelte";
  import ResponseSpace from "../components/insights/ResponseSpace.svelte";
  import { PHASES, daysBetween, phaseCounts, responseStats } from "../lib/phases";
  import type { BrokerRow, BrokerTrack, Dashboard, ListingState, Phase } from "../lib/types";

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

  // ---------------------------------------------------------------- insights
  // Time range (segmented control): last 4 weeks, 13 weeks, or everything.
  let range = $state<"4" | "13" | "all">("all");
  const RANGES = [
    { id: "4", label: "dashboard.range.w4" },
    { id: "13", label: "dashboard.range.m3" },
    { id: "all", label: "dashboard.range.all" },
  ] as const;
  const weeks = $derived((data?.history ?? []).map((h) => h.week));
  const from = $derived(range === "all" ? 0 : Math.max(0, weeks.length - Number(range)));
  const rangeWeeks = $derived(weeks.slice(from));
  const nowCounts = $derived(phaseCounts(data?.tracks ?? [], weeks.length - 1));
  /** Done now minus done at the start of the shown range (delta chip). */
  const doneDelta = $derived(weeks.length > 1 ? nowCounts.done - phaseCounts(data?.tracks ?? [], from).done : 0);
  const stats = $derived(responseStats(data?.tracks ?? [], data ? new Date(data.generated_at).getTime() : Date.now()));
  /** "Found 12.10. → Requested 14.10. → Done 30.10." for the table view. */
  function pathText(tr: BrokerTrack): string {
    const out: string[] = [];
    let prev: Phase | null = null;
    tr.phases.forEach((p, i) => {
      if (p && p !== prev) out.push(`${t(`phase.${p}`)} ${fmtDate(weeks[i])}`);
      prev = p;
    });
    return out.join(" → ") || "–";
  }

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
          {#if doneDelta > 0}<span class="chip lime">↑ +{doneDelta}</span>{/if}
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

  <!-- Insights (R5): three instruments on dark cards -->
  {#if weeks.length < 2}
    <section class="card" aria-labelledby="db-chart">
      <h2 id="db-chart">{t("insights.flowTitle")}</h2>
      <p class="small muted">{t("dashboard.chartTooFew")}</p>
    </section>
  {:else}
    <section class="instrument wide" aria-labelledby="db-chart">
      <div class="i-head">
        <div>
          <p class="eyebrow">{t("insights.eyebrow")}</p>
          <h2 id="db-chart">{t("insights.flowTitle")}</h2>
          <p class="i-desc">{t("insights.flowDesc")}</p>
        </div>
      </div>
      <FlowChart tracks={data.tracks} weeks={rangeWeeks} from={from} />
      <div class="stats">
        <div class="stat">
          <p class="s-label"><span class="mk" style:background="var(--ph-done)"></span>{t("phase.done")}</p>
          <p class="s-num">{nowCounts.done}{#if doneDelta > 0}<span class="up">↑ +{doneDelta}</span>{/if}</p>
          <p class="s-sub">{t("insights.inRange")}</p>
        </div>
        <div class="stat">
          <p class="s-label"><span class="mk" style:background="var(--ph-answered)"></span>{t("insights.running")}</p>
          <p class="s-num">{nowCounts.requested + nowCounts.answered + nowCounts.found}</p>
          <p class="s-sub">{t("insights.runningSub", { answered: nowCounts.answered })}</p>
        </div>
        <div class="stat">
          <p class="s-label"><span class="mk" style:background="var(--ph-stuck)"></span>{t("phase.stuck")}</p>
          <p class="s-num">{nowCounts.stuck + nowCounts.refound}</p>
          <p class="s-sub">{t("insights.stuckSub", { refound: nowCounts.refound })}</p>
        </div>
      </div>
      <dl class="i-kv">
        <dt>{t("insights.median")}</dt>
        <dd>{stats.median === null ? "–" : t("insights.days", { days: stats.median })}</dd>
        <dt>{t("insights.fastest")}</dt>
        <dd>{stats.fastest ? `${stats.fastest.name} · ${t("insights.days", { days: stats.fastest.days })}` : "–"}</dd>
        <dt>{t("insights.longestWait")}</dt>
        <dd class:late={(stats.longestWait?.days ?? 0) > 30}>{stats.longestWait ? `${stats.longestWait.name} · ${t("insights.days", { days: stats.longestWait.days })}` : "–"}</dd>
      </dl>
      <details>
        <summary>{t("dashboard.tableToggle")}</summary>
        <table class="small">
          <thead>
            <tr>
              <th scope="col">{t("dashboard.colWeek")}</th>
              {#each PHASES as ph (ph)}<th scope="col">{t(`phase.${ph}`)}</th>{/each}
            </tr>
          </thead>
          <tbody>
            {#each rangeWeeks as w, i (w)}
              {@const c = phaseCounts(data.tracks, from + i)}
              <tr>
                <th scope="row" class="mono">{fmtDate(w)}</th>
                {#each PHASES as ph (ph)}<td class="mono">{c[ph]}</td>{/each}
              </tr>
            {/each}
          </tbody>
        </table>
      </details>
    </section>

    <div class="grid-insights">
      <section class="instrument" aria-labelledby="db-matrix">
        <div class="i-head">
          <div>
            <p class="eyebrow">{t("insights.eyebrowMatrix")}</p>
            <h2 id="db-matrix">{t("insights.matrixTitle")}</h2>
            <p class="i-desc">{t("insights.matrixDesc")}</p>
          </div>
        </div>
        <PhaseMatrix tracks={data.tracks} weeks={rangeWeeks} from={from} onopen={(tr) => tr.case_id && app.go({ name: "case", id: tr.case_id })} />
        <details>
          <summary>{t("dashboard.tableToggle")}</summary>
          <table class="small">
            <thead>
              <tr><th scope="col">{t("dashboard.colBroker")}</th><th scope="col">{t("insights.colPath")}</th></tr>
            </thead>
            <tbody>
              {#each data.tracks as tr (tr.profile_id + tr.broker_id)}
                <tr><th scope="row">{tr.broker_name}</th><td>{pathText(tr)}</td></tr>
              {/each}
            </tbody>
          </table>
        </details>
      </section>

      <section class="instrument" aria-labelledby="db-space">
        <div class="i-head">
          <div>
            <p class="eyebrow">{t("insights.eyebrowSpace")}</p>
            <h2 id="db-space">{t("insights.spaceTitle")}</h2>
            <p class="i-desc">{t("insights.spaceDesc")}</p>
          </div>
        </div>
        <ResponseSpace tracks={data.tracks} now={now.getTime()} />
        <details>
          <summary>{t("dashboard.tableToggle")}</summary>
          <table class="small">
            <thead>
              <tr>
                <th scope="col">{t("dashboard.colBroker")}</th>
                <th scope="col">{t("catalog.category")}</th>
                <th scope="col">{t("insights.colSent")}</th>
                <th scope="col">{t("insights.colDays")}</th>
              </tr>
            </thead>
            <tbody>
              {#each data.tracks.filter((x) => x.sent_at) as tr (tr.profile_id + tr.broker_id)}
                <tr>
                  <th scope="row">{tr.broker_name}</th>
                  <td>{tr.category ? t(`category.${tr.category}`) : "–"}</td>
                  <td class="mono">{fmtDate(tr.sent_at)}</td>
                  <td class="mono">{tr.replied_at ? t("insights.answeredDays", { days: daysBetween(tr.sent_at!, tr.replied_at) }) : t("insights.waitingDays", { days: daysBetween(tr.sent_at!, now.getTime()) })}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </details>
      </section>
    </div>
  {/if}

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
  .kpi,
  table {
    --g-done: #008300;
    --g-progress: #2a78d6;
    --g-listed: #eb6834;
    --g-stuck: #6250d6;
    --g-unknown: #8a8a8a;
  }
  @media (prefers-color-scheme: dark) {
    .kpi,
    table {
      --g-done: #0ca30c;
      --g-progress: #3987e5;
      --g-listed: #d95926;
      --g-stuck: #9085e9;
      --g-unknown: #737b88;
    }
  }
  /* Insight instruments (R5, docs/DESIGN-LANGUAGE.md §6.8): dark cards in both themes. */
  .instrument {
    position: relative;
    background:
      radial-gradient(120% 80% at 85% -10%, rgba(156, 252, 222, 0.08), transparent 60%),
      var(--inst);
    color: var(--inst-ink);
    border-radius: var(--r-card);
    border: 1px solid var(--inst-line);
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.2), 0 18px 40px rgba(6, 9, 18, 0.28);
    padding: 22px 24px 18px;
    margin-bottom: 16px;
    overflow: hidden;
  }
  .instrument h2 {
    color: var(--inst-ink);
    margin: 0;
  }
  .instrument :global(:focus-visible) {
    outline: 2px solid var(--glow);
    outline-offset: 3px;
  }
  .i-head {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 14px;
  }
  .eyebrow {
    margin: 0 0 4px;
    font: 500 11px var(--mono);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: var(--glow);
  }
  .i-desc {
    margin: 2px 0 0;
    font-size: 13px;
    color: var(--inst-muted);
  }
  .grid-insights {
    display: grid;
    grid-template-columns: minmax(0, 1.15fr) minmax(0, 1fr);
    gap: 16px;
  }
  .stats {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 16px;
    margin-top: 18px;
    padding-top: 16px;
    border-top: 1px solid var(--inst-line);
  }
  .s-label {
    margin: 0;
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: var(--inst-muted);
  }
  .mk {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    box-shadow: 0 0 8px currentColor;
  }
  .s-num {
    margin: 4px 0 0;
    font: 400 34px/1.1 var(--mono);
    letter-spacing: -0.02em;
    font-variant-numeric: tabular-nums;
    display: flex;
    align-items: baseline;
    gap: 8px;
  }
  .up {
    font: 600 11px var(--mono);
    color: var(--ph-done);
  }
  .s-sub {
    margin: 2px 0 0;
    font: 400 11px var(--mono);
    color: var(--inst-muted);
  }
  .i-kv {
    display: grid;
    grid-template-columns: auto 1fr;
    margin: 14px 0 0;
  }
  .i-kv dt,
  .i-kv dd {
    margin: 0;
    padding: 9px 0;
    border-top: 1px solid var(--inst-line);
    font-size: 13px;
  }
  .i-kv dt {
    color: var(--inst-muted);
  }
  .i-kv dd {
    text-align: right;
    font-family: var(--mono);
  }
  .i-kv dd.late {
    color: var(--ph-stuck);
  }
  .instrument details {
    margin-top: 12px;
  }
  .instrument summary {
    font-size: 12px;
    color: var(--inst-muted);
  }
  .instrument table {
    color: var(--inst-ink);
  }
  .instrument :global(th),
  .instrument :global(td) {
    border-color: var(--inst-line);
  }
  @media (prefers-reduced-transparency: reduce), (forced-colors: active) {
    .instrument {
      background: var(--inst);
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
    /* Insight instruments (R5, docs/DESIGN-LANGUAGE.md §6.8): dark cards in both themes. */
  .instrument {
    position: relative;
    background:
      radial-gradient(120% 80% at 85% -10%, rgba(156, 252, 222, 0.08), transparent 60%),
      var(--inst);
    color: var(--inst-ink);
    border-radius: var(--r-card);
    border: 1px solid var(--inst-line);
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.2), 0 18px 40px rgba(6, 9, 18, 0.28);
    padding: 22px 24px 18px;
    margin-bottom: 16px;
    overflow: hidden;
  }
  .instrument h2 {
    color: var(--inst-ink);
    margin: 0;
  }
  .instrument :global(:focus-visible) {
    outline: 2px solid var(--glow);
    outline-offset: 3px;
  }
  .i-head {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 14px;
  }
  .eyebrow {
    margin: 0 0 4px;
    font: 500 11px var(--mono);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: var(--glow);
  }
  .i-desc {
    margin: 2px 0 0;
    font-size: 13px;
    color: var(--inst-muted);
  }
  .grid-insights {
    display: grid;
    grid-template-columns: minmax(0, 1.15fr) minmax(0, 1fr);
    gap: 16px;
  }
  .stats {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 16px;
    margin-top: 18px;
    padding-top: 16px;
    border-top: 1px solid var(--inst-line);
  }
  .s-label {
    margin: 0;
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: var(--inst-muted);
  }
  .mk {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    box-shadow: 0 0 8px currentColor;
  }
  .s-num {
    margin: 4px 0 0;
    font: 400 34px/1.1 var(--mono);
    letter-spacing: -0.02em;
    font-variant-numeric: tabular-nums;
    display: flex;
    align-items: baseline;
    gap: 8px;
  }
  .up {
    font: 600 11px var(--mono);
    color: var(--ph-done);
  }
  .s-sub {
    margin: 2px 0 0;
    font: 400 11px var(--mono);
    color: var(--inst-muted);
  }
  .i-kv {
    display: grid;
    grid-template-columns: auto 1fr;
    margin: 14px 0 0;
  }
  .i-kv dt,
  .i-kv dd {
    margin: 0;
    padding: 9px 0;
    border-top: 1px solid var(--inst-line);
    font-size: 13px;
  }
  .i-kv dt {
    color: var(--inst-muted);
  }
  .i-kv dd {
    text-align: right;
    font-family: var(--mono);
  }
  .i-kv dd.late {
    color: var(--ph-stuck);
  }
  .instrument details {
    margin-top: 12px;
  }
  .instrument summary {
    font-size: 12px;
    color: var(--inst-muted);
  }
  .instrument table {
    color: var(--inst-ink);
  }
  .instrument :global(th),
  .instrument :global(td) {
    border-color: var(--inst-line);
  }
  @media (prefers-reduced-transparency: reduce), (forced-colors: active) {
    .instrument {
      background: var(--inst);
    }
  }
  .grid-top {
      grid-template-columns: 1fr;
    }
  }
</style>
