<script lang="ts">
  // Data leaks: the leak list (Have I Been Pwned, CC BY 4.0), three ways to find
  // the leaks that concern a person, and what to do about each (docs/LEAKS.md).
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { app, attempt, useRail } from "../lib/app.svelte";
  import { fmtDate } from "../lib/format";
  import { i18n, t } from "../lib/i18n.svelte";
  import { Clock, RefreshCw } from "../lib/icons";
  import type { BreachListInfo, LeakState, LeakView } from "../lib/types";
  import PageHeader from "../components/PageHeader.svelte";
  import Attribution from "../components/leaks/Attribution.svelte";
  import FindLeaks from "../components/leaks/FindLeaks.svelte";
  import LeakDetail from "../components/leaks/LeakDetail.svelte";

  let { id }: { id?: string } = $props();

  let info = $state<BreachListInfo | null>(null);
  let leaks = $state<LeakView[]>([]);
  let detail = $state<LeakView | null>(null);
  let loading = $state(true);
  let updating = $state(false);

  // The person whose leaks are shown (like the dashboard's profile picker,
  // but finding leaks always needs one person).
  const PROFILE_KEY = "404me.leaksProfile";
  let profileId = $state(localStorage.getItem(PROFILE_KEY) ?? "");
  $effect(() => {
    if (!app.profiles.some((p) => p.id === profileId)) profileId = app.profiles[0]?.id ?? "";
  });
  $effect(() => localStorage.setItem(PROFILE_KEY, profileId));
  const profile = $derived(app.profiles.find((p) => p.id === profileId) ?? null);

  async function loadInfo() {
    info = (await attempt(() => api.breachListInfo())) ?? info;
  }
  async function loadLeaks() {
    if (!profileId) return;
    leaks = (await attempt(() => api.listLeaks(profileId))) ?? leaks;
  }
  async function loadDetail() {
    if (!id) {
      detail = null;
      return;
    }
    detail = (await attempt(() => api.getLeak(id))) ?? detail;
  }
  async function reload() {
    await Promise.all([loadInfo(), loadLeaks(), loadDetail()]);
  }
  onMount(async () => {
    await Promise.all([loadInfo(), loadDetail()]);
    loading = false;
  });
  // Another person picked: show their leaks.
  let shownFor = "";
  $effect(() => {
    if (profileId && profileId !== shownFor) {
      shownFor = profileId;
      loadLeaks();
    }
  });

  async function updateList() {
    updating = true;
    const n = await attempt(() => api.updateBreachList());
    updating = false;
    if (n !== undefined) {
      app.toast(t("leaks.updated", { count: n }));
      await reload();
    }
  }

  // ---------------------------------------------------------------- list
  const TABS: LeakState[] = ["open", "done", "dismissed"];
  let tab = $state<LeakState>("open");
  const counts = $derived(Object.fromEntries(TABS.map((s) => [s, leaks.filter((l) => l.leak.state === s).length])) as Record<LeakState, number>);
  const shown = $derived(leaks.filter((l) => l.leak.state === tab));
  const MAX_CLASSES = 5;
  const stepsOpen = (v: LeakView) => v.steps.filter((s) => !s.done).length;

  useRail(() => [
    { id: "update", label: t("leaks.update"), icon: RefreshCw, run: updateList, primary: true, disabled: updating },
    { id: "cases", label: t("nav.overview"), icon: Clock, run: () => app.go({ name: "overview" }) },
  ]);

  const fetched = $derived(info?.fetched_at ? fmtDate(info.fetched_at) : null);
  const numbers = $derived(new Intl.NumberFormat(i18n.locale));
</script>

{#if id}
  {#if detail && info}
    <LeakDetail view={detail} {info} onchange={reload} />
  {:else}
    <p class="muted mono cursor" aria-busy="true">{t("common.loading")}</p>
  {/if}
{:else}
  <PageHeader crumb={t("leaks.title")} title={t("leaks.title")}>
    {#snippet sub()}
      <p>{t("leaks.subtitle")}</p>
      <p class="status mono small">
        {#if info && fetched}
          {t("leaks.listCount", { count: info.count, n: numbers.format(info.count) })} · {t("leaks.listDate", { date: fetched })}
        {:else if info}
          {t("leaks.listMissing")}
        {/if}
      </p>
      {#if info?.fetched_at}<Attribution {info} inline />{/if}
    {/snippet}
    {#snippet actions()}
      {#if app.profiles.length > 1}
        <label class="sr-only" for="leaks-profile">{t("leaks.profile")}</label>
        <select id="leaks-profile" class="pill-select" bind:value={profileId}>
          {#each app.profiles as p (p.id)}
            <option value={p.id}>{p.full_name}</option>
          {/each}
        </select>
      {/if}
      <button type="button" onclick={updateList} disabled={updating}>
        <RefreshCw size={16} aria-hidden="true" />{updating ? t("leaks.updating") : t("leaks.update")}
      </button>
    {/snippet}
  </PageHeader>

  {#if loading}
    <p class="muted mono cursor" aria-busy="true">{t("common.loading")}</p>
  {:else if !profile}
    <div class="notice" role="note">
      <p>{t("leaks.noProfile")} <button class="link" onclick={() => app.go({ name: "profiles" })}>{t("nav.addProfile")}</button></p>
    </div>
  {:else if info}
    {#if !info.fetched_at}
      <div class="notice attention" role="note">
        <h2 class="small-h">{t("leaks.missing.title")}</h2>
        <p class="small">{t("leaks.missing.text")}</p>
        <button type="button" class="primary" onclick={updateList} disabled={updating}>
          <RefreshCw size={16} aria-hidden="true" />{updating ? t("leaks.updating") : t("leaks.missing.button")}
        </button>
      </div>
    {/if}

    <FindLeaks {info} {profile} onchange={reload} />

    <section class="list" aria-labelledby="list-h">
      <div class="list-head">
        <h2 id="list-h">{t("leaks.list.title")}</h2>
        <span class="label">{t("leaks.list.for", { name: profile.full_name })}</span>
      </div>
      <div class="tabs" role="tablist" aria-label={t("leaks.list.title")}>
        {#each TABS as s (s)}
          <button type="button" role="tab" id="tab-{s}" aria-selected={tab === s} aria-controls="leak-panel" onclick={() => (tab = s)}>
            {t(`leaks.state.${s}`)}<span class="count">{counts[s]}</span>
          </button>
        {/each}
      </div>
      <div id="leak-panel" role="tabpanel" aria-labelledby="tab-{tab}">
        {#if shown.length === 0}
          <p class="empty muted small">{leaks.length === 0 ? t("leaks.list.empty", { name: profile.full_name }) : t("leaks.list.emptyTab")}</p>
        {:else}
          <ul class="rows">
            {#each shown as v, i (v.leak.id)}
              <li class="enter" style:--i={i}>
                <button type="button" class="row" onclick={() => app.go({ name: "leaks", id: v.leak.id })}>
                  <span class="r-main">
                    <span class="r-title">{v.title}</span>
                    <span class="r-meta mono">
                      {v.breach_date ? fmtDate(v.breach_date) : "–"}{v.domain ? ` · ${v.domain}` : ""} · {t(`leaks.source.${v.leak.source}`)}
                    </span>
                    {#if v.data_classes.length}
                      <span class="r-classes">
                        {#each v.data_classes.slice(0, MAX_CLASSES) as c (c)}<span class="dc">{c}</span>{/each}
                        {#if v.data_classes.length > MAX_CLASSES}<span class="dc more">{t("leaks.more", { count: v.data_classes.length - MAX_CLASSES })}</span>{/if}
                      </span>
                    {/if}
                  </span>
                  <span class="r-side">
                    {#if v.leak.confirmed}
                      <span class="badge conf">{t("leaks.confirmed")}</span>
                    {:else}
                      <span class="badge">{t("leaks.account")}</span>
                    {/if}
                    {#each v.flags as f (f)}<span class="flag mono">{t(`leaks.flag.${f}`)}</span>{/each}
                    {#if v.leak.state === "open"}
                      {#if stepsOpen(v)}
                        <span class="badge attention">{t("leaks.stepsOpen", { count: stepsOpen(v) })}</span>
                      {:else}
                        <span class="badge done">{t("leaks.stepsDone")}</span>
                      {/if}
                    {:else}
                      <span class="badge" class:done={v.leak.state === "done"} class:plain={v.leak.state === "dismissed"}>{t(`leaks.state.${v.leak.state}`)}</span>
                    {/if}
                  </span>
                  <span class="chev" aria-hidden="true">→</span>
                </button>
              </li>
            {/each}
          </ul>
        {/if}
      </div>
    </section>
  {/if}
{/if}

<style>
  .status {
    margin-top: 6px !important;
    color: var(--muted);
    font-size: 12px;
  }
  .small-h {
    font-size: 15px;
    margin: 0 0 4px;
  }
  .notice .primary {
    margin-top: 6px;
  }
  .list {
    margin-top: 32px;
  }
  .list-head {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 12px;
    flex-wrap: wrap;
    margin-bottom: 8px;
  }
  .list-head h2 {
    margin: 0;
  }
  .empty {
    padding: 20px 0;
  }
  .rows {
    list-style: none;
    margin: 12px 0 0;
    padding: 6px 12px;
    background: var(--card);
    border-radius: var(--r-card);
    box-shadow: var(--shadow-card);
  }
  .rows li + li {
    border-top: 1px solid var(--line);
  }
  .row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    gap: 8px 20px;
    align-items: center;
    width: 100%;
    min-height: 64px;
    padding: 12px;
    background: transparent;
    border: none;
    box-shadow: none;
    border-radius: var(--r-tile);
    text-align: left;
    white-space: normal;
  }
  .row:hover:not(:disabled) {
    background: color-mix(in srgb, var(--card-raised) 70%, transparent);
  }
  .row:active:not(:disabled) {
    transform: none;
  }
  .r-main {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }
  .r-title {
    font-size: 15px;
    font-weight: 600;
    color: var(--ink);
  }
  .r-meta {
    font-size: 12px;
    color: var(--muted);
  }
  .r-classes {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-top: 4px;
  }
  .dc {
    font-size: 12px;
    padding: 1px 9px;
    border-radius: var(--r-pill);
    background: var(--subtle);
    color: var(--ink);
  }
  .dc.more {
    font-family: var(--mono);
    color: var(--muted);
    background: transparent;
    border: 1px solid var(--line);
  }
  .r-side {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 6px;
  }
  .badge.conf::before {
    background: currentColor;
  }
  .flag {
    font-size: 11px;
    color: var(--muted);
    text-align: right;
  }
  .chev {
    color: var(--muted);
    transition: transform var(--t-fast) var(--ease-out);
  }
  .row:hover .chev {
    transform: translateX(3px);
  }
  @media (max-width: 760px) {
    .row {
      grid-template-columns: minmax(0, 1fr);
    }
    .r-side {
      flex-direction: row;
      flex-wrap: wrap;
      align-items: center;
    }
    .chev {
      display: none;
    }
  }
  .pill-select {
    width: auto;
    border-radius: 999px;
    min-height: 36px;
    padding: 0 34px 0 14px;
  }
</style>
