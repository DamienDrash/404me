<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { app, attempt, useRail } from "../lib/app.svelte";
  import { Clock, Library, Send } from "../lib/icons";
  import { ALL_STATUSES, ATTENTION, channelLabel, compare, fmtDate, fmtDateTime, isPast, kindLabel, localizeError, nextStepLabel, statusLabel } from "../lib/format";
  import { i18n, t } from "../lib/i18n.svelte";
  import type { CaseSummary, DraftItem, SendResult } from "../lib/types";
  import StatusBadge from "../components/StatusBadge.svelte";
  import Modal from "../components/Modal.svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import Barcode from "../components/Barcode.svelte";
  import Success from "../components/Success.svelte";

  const DONE: string[] = ["completed", "escalated"];
  let cases = $state<CaseSummary[]>([]);
  let loading = $state(true);
  let statusFilter = $state<string>("all");
  let profileFilter = $state<string>("all");
  // The sidebar search hands its text over once.
  let query = $state(app.caseQuery);
  app.caseQuery = "";

  let sendOpen = $state(false);
  let drafts = $state<DraftItem[]>([]);
  let sending = $state(false);
  let results = $state<SendResult[] | null>(null);
  let ticking = $state(false);

  async function load() {
    loading = true;
    const r = await attempt(() => api.listCases(null));
    if (r) cases = r;
    loading = false;
  }

  onMount(load);

  // Reload when the hourly deadline check reports something.
  let lastTick = $state<string | null>(app.notices?.last_tick ?? null);
  $effect(() => {
    const t = app.notices?.last_tick ?? null;
    if (t !== lastTick) {
      lastTick = t;
      load();
    }
  });

  const filtered = $derived(
    cases
      .filter((c) => profileFilter === "all" || c.case.profile_id === profileFilter)
      .filter((c) =>
        statusFilter === "all"
          ? true
          : statusFilter === "attention"
            ? ATTENTION.includes(c.case.status)
            : statusFilter === "open"
              ? !DONE.includes(c.case.status) && c.case.status !== "draft"
              : statusFilter === "done"
                ? DONE.includes(c.case.status)
                : c.case.status === statusFilter,
      )
      .filter((c) => !query || `${c.broker_name} ${c.case.reference}`.toLocaleLowerCase(i18n.locale).includes(query.toLocaleLowerCase(i18n.locale)))
      .sort((a, b) => {
        const aw = ATTENTION.includes(a.case.status) ? 0 : 1;
        const bw = ATTENTION.includes(b.case.status) ? 0 : 1;
        if (aw !== bw) return aw - bw;
        return (a.due ?? "9999").localeCompare(b.due ?? "9999") || compare(a.broker_name, b.broker_name);
      }),
  );

  const counts = $derived.by(() => {
    const m = new Map<string, number>();
    for (const c of cases) m.set(c.case.status, (m.get(c.case.status) ?? 0) + 1);
    return m;
  });
  const attentionCount = $derived(cases.filter((c) => ATTENTION.includes(c.case.status)).length);
  const TABS = $derived([
    { id: "all", label: t("overview.tab.all"), n: cases.length },
    { id: "attention", label: t("overview.tab.attention"), n: attentionCount },
    { id: "draft", label: t("overview.tab.draft"), n: counts.get("draft") ?? 0 },
    { id: "open", label: t("overview.tab.open"), n: cases.filter((c) => !DONE.includes(c.case.status) && c.case.status !== "draft").length },
    { id: "done", label: t("overview.tab.done"), n: cases.filter((c) => DONE.includes(c.case.status)).length },
  ]);

  useRail(() => [
    { id: "send", label: t("overview.sendAll"), icon: Send, run: openSend, primary: true, disabled: !app.status?.mail_configured },
    { id: "tick", label: t("overview.tick"), icon: Clock, run: tick, disabled: ticking },
    { id: "catalog", label: t("nav.catalog"), icon: Library, run: () => app.go({ name: "catalog" }) },
  ]);

  async function openSend() {
    results = null;
    const d = await attempt(() => api.sendableDrafts());
    if (!d) return;
    if (d.length === 0) {
      app.toast(t("overview.noDrafts"));
      return;
    }
    drafts = d;
    sendOpen = true;
  }

  async function sendAll() {
    sending = true;
    const r = await attempt(() => api.sendRequests(drafts.map((d) => d.id)));
    sending = false;
    if (r) {
      results = r;
      const ok = r.filter((x) => x.ok).length;
      app.toast(t("overview.sentCount", { ok, count: r.length }));
      await load();
    }
  }

  async function tick() {
    ticking = true;
    const r = await attempt(() => api.tickNow());
    ticking = false;
    if (r) {
      const n = r.overdue.length + r.reminders_drafted.length + r.complaints_drafted.length + r.authority_silent.length + r.recheck_due.length;
      app.toast(n ? t("overview.tickNews") : t("overview.tickNothing"));
      await load();
    }
  }

  async function ack() {
    const n = await attempt(() => api.ackNotices());
    if (n) app.notices = n;
  }

  function findCase(ref: string) {
    return cases.find((c) => c.case.reference === ref);
  }
</script>

<PageHeader crumb={t("nav.overview")} title={t("overview.title")}>
  {#snippet sub()}
    {t("overview.caseCount", { count: cases.length })}{attentionCount ? ` · ${t("overview.attentionCount", { count: attentionCount })}` : ""}
  {/snippet}
  {#snippet actions()}
    <button onclick={tick} disabled={ticking}>{ticking ? t("overview.ticking") : t("overview.tick")}</button>
    <button class="primary" onclick={openSend} disabled={!app.status?.mail_configured}>{t("overview.sendAll")}</button>
  {/snippet}
</PageHeader>

{#if !app.status?.mail_configured && cases.some((c) => c.case.status === "draft")}
  <div class="notice small">
    {t("overview.noMailBefore")} <button class="link" onclick={() => app.go({ name: "settings" })}>{t("nav.settings")}</button>{t("overview.noMailAfter")}
  </div>
{/if}

{#if app.notices && app.noticeCount + app.notices.overdue.length > 0}
  <section class="notice" aria-labelledby="notices-h">
    <h2 id="notices-h">{t("overview.notices.title")}</h2>
    <ul>
      {#each app.notices.overdue as ref (ref)}
        <li>{t("overview.notices.overdue")} <button class="link" onclick={() => { const c = findCase(ref); if (c) app.go({ name: "case", id: c.case.id }); }}>{findCase(ref)?.broker_name ?? ref}</button></li>
      {/each}
      {#each app.notices.reminders as ref (ref)}
        <li>{t("overview.notices.reminder", { ref })}</li>
      {/each}
      {#each app.notices.complaints as ref (ref)}
        <li>{t("overview.notices.complaint", { ref })}</li>
      {/each}
      {#each app.notices.recheck ?? [] as ref (ref)}
        <li>{t("overview.notices.recheck")} <button class="link" onclick={() => { const c = findCase(ref); if (c) app.go({ name: "case", id: c.case.id }); }}>{findCase(ref)?.broker_name ?? ref}</button></li>
      {/each}
      {#each app.notices.authority_silent as ref (ref)}
        <li>
          {t("overview.notices.authoritySilent")} <button class="link" onclick={() => { const c = findCase(ref); if (c) app.go({ name: "case", id: c.case.id }); }}>{findCase(ref)?.broker_name ?? ref}</button>
          {t("overview.notices.authoritySilentHint")}
        </li>
      {/each}
    </ul>
    <button onclick={ack}>{t("overview.notices.ack")}</button>
    {#if app.notices.last_tick}<span class="small muted"> {t("common.lastCheck", { date: fmtDateTime(app.notices.last_tick) })}</span>{/if}
  </section>
{/if}
{#if app.notices?.last_error}
  <div class="error">{t("overview.tickError", { error: localizeError(app.notices.last_error) })}</div>
{/if}

<div class="tabs" role="tablist" aria-label={t("overview.col.status")}>
  {#each TABS as tab (tab.id)}
    <button role="tab" aria-selected={statusFilter === tab.id} onclick={() => (statusFilter = tab.id)}>
      {tab.label}<span class="count">{tab.n}</span>
    </button>
  {/each}
</div>

<div class="filters" role="search" aria-label={t("overview.caption")}>
  <div>
    <label for="ov-q">{t("common.search")}</label>
    <input id="ov-q" type="search" bind:value={query} placeholder={t("overview.searchPlaceholder")} />
  </div>
  <div>
    <label for="ov-status">{t("overview.col.status")}</label>
    <select id="ov-status" bind:value={statusFilter}>
      <option value="all">{t("overview.filterAll", { count: cases.length })}</option>
      <option value="attention">{t("overview.filterAttention", { count: attentionCount })}</option>
      <option value="open" hidden>{t("overview.tab.open")}</option>
      <option value="done" hidden>{t("overview.tab.done")}</option>
      {#each ALL_STATUSES as s (s)}
        {#if counts.get(s)}<option value={s}>{statusLabel(s)} ({counts.get(s)})</option>{/if}
      {/each}
    </select>
  </div>
  {#if app.profiles.length > 1}
    <div>
      <label for="ov-profile">{t("overview.col.profile")}</label>
      <select id="ov-profile" bind:value={profileFilter}>
        <option value="all">{t("overview.allProfiles")}</option>
        {#each app.profiles as p (p.id)}
          <option value={p.id}>{p.full_name}</option>
        {/each}
      </select>
    </div>
  {/if}
</div>

{#if loading}
  <p class="muted mono cursor">{t("common.loading")}</p>
{:else if cases.length === 0}
  <div class="card empty">
    <h2>{t("overview.empty.title")}</h2>
    <p>{t("overview.empty.text")}</p>
    <button class="primary" onclick={() => app.go({ name: "catalog" })}>{t("overview.empty.button")}</button>
  </div>
{:else if filtered.length === 0}
  <p class="muted">{t("overview.noMatch")}</p>
{:else}
  <div class="table-card">
  <table>
    <caption class="sr-only">{t("overview.caption")}</caption>
    <thead>
      <tr>
        <th scope="col">{t("overview.col.broker")}</th>
        <th scope="col">{t("overview.col.status")}</th>
        <th scope="col">{t("overview.col.nextStep")}</th>
        <th scope="col">{t("overview.col.due")}</th>
        {#if app.profiles.length > 1}<th scope="col">{t("overview.col.profile")}</th>{/if}
        <th scope="col">{t("overview.col.channel")}</th>
      </tr>
    </thead>
    <tbody>
      {#each filtered as c, i (c.case.id)}
        <tr class="enter" style:--i={i}>
          <td>
            <button class="link strong" onclick={() => app.go({ name: "case", id: c.case.id })}>{c.broker_name}</button>
            <div class="small muted mono">{c.case.reference} · {kindLabel(c.case.kind)}</div>
          </td>
          <td><StatusBadge status={c.case.status} /></td>
          <td>{nextStepLabel(c.case.status)}</td>
          <td class="due">
            <span class="mono" class:overdue={isPast(c.due)}>{fmtDate(c.due)}</span>
            {#if c.case.sent_at && c.due && !DONE.includes(c.case.status)}<Barcode from={c.case.sent_at} to={c.due} max={30} />{/if}
          </td>
          {#if app.profiles.length > 1}<td>{app.profileName(c.case.profile_id)}</td>{/if}
          <td class="small">{channelLabel(c.case.channel)}</td>
        </tr>
      {/each}
    </tbody>
  </table>
  </div>
{/if}

<Modal bind:open={sendOpen} title={t("overview.sendAll")} wide>
  {#if results}
    {@const ok = results.filter((x) => x.ok).length}
    {#if ok > 0}<Success title={t("overview.successTitle")} text={t("overview.sentCount", { ok, count: results.length })} />{/if}
    <ul class="results">
      {#each results as r (r.id)}
        {@const d = drafts.find((x) => x.id === r.id)}
        <li>
          <span class="mono">{r.ok ? "✓" : "✗"}</span>
          {d?.broker_name} ({d?.reference}) – {r.ok ? t("overview.sent") : localizeError(r.error)}
        </li>
      {/each}
    </ul>
  {:else}
    <p>{t("overview.sendIntro", { count: drafts.length })}</p>
    <ul class="drafts">
      {#each drafts as d (d.id)}
        <li><strong>{d.broker_name}</strong> <span class="muted small">· {kindLabel(d.kind)} · {d.recipient}</span></li>
      {/each}
    </ul>
    <p class="small muted">{t("overview.sendLimitHint")}</p>
  {/if}
  {#snippet footer()}
    {#if results}
      <button onclick={() => (sendOpen = false)}>{t("common.close")}</button>
    {:else}
      <button onclick={() => (sendOpen = false)} disabled={sending}>{t("common.cancel")}</button>
      <button class="primary" onclick={sendAll} disabled={sending}>{sending ? t("overview.sending") : t("overview.sendNow", { count: drafts.length })}</button>
    {/if}
  {/snippet}
</Modal>

<style>
  .filters {
    display: flex;
    gap: 12px;
    margin: 16px 0;
    flex-wrap: wrap;
  }
  .filters > div {
    min-width: 220px;
  }
  .strong {
    font-weight: 600;
    text-decoration: none;
  }
  td.due {
    white-space: nowrap;
  }
  td.due .mono {
    display: inline-block;
    min-width: 6.5em;
    font-size: 13px;
  }
  .overdue {
    font-weight: 600;
    color: var(--danger);
  }
  .notice ul {
    margin: 0 0 10px;
    padding-left: 20px;
  }
  .drafts,
  .results {
    max-height: 320px;
    overflow: auto;
    padding-left: 20px;
  }
</style>
