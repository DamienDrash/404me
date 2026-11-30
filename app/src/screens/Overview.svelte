<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { app, attempt } from "../lib/app.svelte";
  import { ALL_STATUSES, ATTENTION, KIND_LABEL, STATUS_LABEL, CHANNEL_LABEL, deError, fmtDate, fmtDateTime, isPast } from "../lib/format";
  import type { CaseSummary, DraftItem, SendResult } from "../lib/types";
  import StatusBadge from "../components/StatusBadge.svelte";
  import Modal from "../components/Modal.svelte";

  let cases = $state<CaseSummary[]>([]);
  let loading = $state(true);
  let statusFilter = $state<string>("all");
  let profileFilter = $state<string>("all");
  let query = $state("");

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
        statusFilter === "all" ? true : statusFilter === "attention" ? ATTENTION.includes(c.case.status) : c.case.status === statusFilter,
      )
      .filter((c) => !query || `${c.broker_name} ${c.case.reference}`.toLowerCase().includes(query.toLowerCase()))
      .sort((a, b) => {
        const aw = ATTENTION.includes(a.case.status) ? 0 : 1;
        const bw = ATTENTION.includes(b.case.status) ? 0 : 1;
        if (aw !== bw) return aw - bw;
        return (a.due ?? "9999").localeCompare(b.due ?? "9999") || a.broker_name.localeCompare(b.broker_name);
      }),
  );

  const counts = $derived.by(() => {
    const m = new Map<string, number>();
    for (const c of cases) m.set(c.case.status, (m.get(c.case.status) ?? 0) + 1);
    return m;
  });
  const attentionCount = $derived(cases.filter((c) => ATTENTION.includes(c.case.status)).length);

  async function openSend() {
    results = null;
    const d = await attempt(() => api.sendableDrafts());
    if (!d) return;
    if (d.length === 0) {
      app.toast("Keine E-Mail-Entwürfe zum Senden. Formular- und Brief-Anträge versendest du im jeweiligen Vorgang.");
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
      app.toast(`${ok} von ${r.length} gesendet.`);
      await load();
    }
  }

  async function tick() {
    ticking = true;
    const r = await attempt(() => api.tickNow());
    ticking = false;
    if (r) {
      const n = r.overdue.length + r.reminders_drafted.length + r.complaints_drafted.length + r.authority_silent.length;
      app.toast(n ? "Fristen geprüft – es gibt Neuigkeiten." : "Fristen geprüft – nichts Neues.");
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

<header class="top">
  <div>
    <h1 tabindex="-1">Übersicht</h1>
    <p class="muted">
      {cases.length} Vorgänge{attentionCount ? ` · ${attentionCount} brauchen deine Aufmerksamkeit` : ""}
    </p>
  </div>
  <div class="actions">
    <button onclick={tick} disabled={ticking}>{ticking ? "Prüft …" : "Fristen prüfen"}</button>
    <button class="primary" onclick={openSend} disabled={!app.status?.mail_configured}>Alle Entwürfe senden</button>
  </div>
</header>

{#if !app.status?.mail_configured && cases.some((c) => c.case.status === "draft")}
  <div class="notice small">
    Kein Mailkonto eingerichtet: Öffne einen Entwurf und speichere ihn als <code>.eml</code>, um ihn aus deinem
    Mailprogramm zu senden – oder richte unter <button class="link" onclick={() => app.go({ name: "settings" })}>Einstellungen</button> ein Konto ein.
  </div>
{/if}

{#if app.notices && app.noticeCount + app.notices.overdue.length > 0}
  <section class="notice" aria-labelledby="notices-h">
    <h2 id="notices-h">Neu seit deinem letzten Blick</h2>
    <ul>
      {#each app.notices.overdue as ref (ref)}
        <li>Frist abgelaufen: <button class="link" onclick={() => { const c = findCase(ref); if (c) app.go({ name: "case", id: c.case.id }); }}>{findCase(ref)?.broker_name ?? ref}</button></li>
      {/each}
      {#each app.notices.reminders as ref (ref)}
        <li>Erinnerung vorbereitet ({ref}) – bitte prüfen und senden.</li>
      {/each}
      {#each app.notices.complaints as ref (ref)}
        <li>Beschwerde an die Aufsichtsbehörde vorbereitet ({ref}) – bitte prüfen und einreichen.</li>
      {/each}
      {#each app.notices.authority_silent as ref (ref)}
        <li>
          Behörde seit 3 Monaten ohne Rückmeldung: <button class="link" onclick={() => { const c = findCase(ref); if (c) app.go({ name: "case", id: c.case.id }); }}>{findCase(ref)?.broker_name ?? ref}</button>
          – Hinweis auf Art. 78 Abs. 2 DSGVO, bitte beraten lassen.
        </li>
      {/each}
    </ul>
    <button onclick={ack}>Gesehen</button>
    {#if app.notices.last_tick}<span class="small muted"> Letzte Prüfung: {fmtDateTime(app.notices.last_tick)}</span>{/if}
  </section>
{/if}
{#if app.notices?.last_error}
  <div class="error">Fristen konnten nicht geprüft werden: {deError(app.notices.last_error)}</div>
{/if}

<div class="filters" role="search">
  <div>
    <label for="ov-q">Suche</label>
    <input id="ov-q" type="search" bind:value={query} placeholder="Broker oder Referenz" />
  </div>
  <div>
    <label for="ov-status">Status</label>
    <select id="ov-status" bind:value={statusFilter}>
      <option value="all">Alle ({cases.length})</option>
      <option value="attention">Braucht Aufmerksamkeit ({attentionCount})</option>
      {#each ALL_STATUSES as s (s)}
        {#if counts.get(s)}<option value={s}>{STATUS_LABEL[s]} ({counts.get(s)})</option>{/if}
      {/each}
    </select>
  </div>
  {#if app.profiles.length > 1}
    <div>
      <label for="ov-profile">Profil</label>
      <select id="ov-profile" bind:value={profileFilter}>
        <option value="all">Alle Profile</option>
        {#each app.profiles as p (p.id)}
          <option value={p.id}>{p.full_name}</option>
        {/each}
      </select>
    </div>
  {/if}
</div>

{#if loading}
  <p class="muted mono cursor">lädt</p>
{:else if cases.length === 0}
  <div class="card empty">
    <h2>Noch keine Vorgänge</h2>
    <p>Wähle im Broker-Katalog aus, an wen 404ME Anträge vorbereiten soll.</p>
    <button class="primary" onclick={() => app.go({ name: "catalog" })}>Zum Broker-Katalog</button>
  </div>
{:else if filtered.length === 0}
  <p class="muted">Keine Vorgänge für diesen Filter.</p>
{:else}
  <table>
    <caption class="sr-only">Vorgänge</caption>
    <thead>
      <tr>
        <th scope="col">Broker</th>
        <th scope="col">Status</th>
        <th scope="col">Nächster Schritt</th>
        <th scope="col">Fällig</th>
        {#if app.profiles.length > 1}<th scope="col">Profil</th>{/if}
        <th scope="col">Kanal</th>
      </tr>
    </thead>
    <tbody>
      {#each filtered as c (c.case.id)}
        <tr>
          <td>
            <button class="link strong" onclick={() => app.go({ name: "case", id: c.case.id })}>{c.broker_name}</button>
            <div class="small muted mono">{c.case.reference} · {KIND_LABEL[c.case.kind]}</div>
          </td>
          <td><StatusBadge status={c.case.status} /></td>
          <td>{c.next_step}</td>
          <td class:overdue={isPast(c.due)}>{fmtDate(c.due)}</td>
          {#if app.profiles.length > 1}<td>{app.profileName(c.case.profile_id)}</td>{/if}
          <td class="small">{CHANNEL_LABEL[c.case.channel]}</td>
        </tr>
      {/each}
    </tbody>
  </table>
{/if}

<Modal bind:open={sendOpen} title="Alle Entwürfe senden" wide>
  {#if results}
    <ul class="results">
      {#each results as r (r.id)}
        {@const d = drafts.find((x) => x.id === r.id)}
        <li>
          <span class="mono">{r.ok ? "✓" : "✗"}</span>
          {d?.broker_name} ({d?.reference}) – {r.ok ? "gesendet" : deError(r.error ?? "")}
        </li>
      {/each}
    </ul>
  {:else}
    <p>
      Diese <strong>{drafts.length}</strong> E-Mails gehen jetzt über dein Mailkonto ({app.status?.mail_configured ? "eingerichtet" : "–"})
      an die Broker. Ab dem Versand läuft jeweils die Monatsfrist. Bitte prüfe vorher stichprobenartig die Texte.
    </p>
    <ul class="drafts">
      {#each drafts as d (d.id)}
        <li><strong>{d.broker_name}</strong> <span class="muted small">· {KIND_LABEL[d.kind]} · {d.recipient}</span></li>
      {/each}
    </ul>
    <p class="small muted">Das Stundenlimit deines Kontos wird eingehalten; was darüber liegt, wird nicht gesendet und bleibt Entwurf.</p>
  {/if}
  {#snippet footer()}
    {#if results}
      <button onclick={() => (sendOpen = false)}>Schließen</button>
    {:else}
      <button onclick={() => (sendOpen = false)} disabled={sending}>Abbrechen</button>
      <button class="primary" onclick={sendAll} disabled={sending}>{sending ? "Sendet …" : `${drafts.length} E-Mails jetzt senden`}</button>
    {/if}
  {/snippet}
</Modal>

<style>
  .top {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 16px;
    margin-bottom: 12px;
  }
  .filters {
    display: flex;
    gap: 12px;
    margin: 8px 0 16px;
    flex-wrap: wrap;
  }
  .filters > div {
    min-width: 200px;
  }
  .strong {
    font-weight: 600;
  }
  td.overdue {
    font-weight: 700;
    color: var(--accent);
  }
  .notice ul {
    margin: 0 0 10px;
    padding-left: 20px;
  }
  .notice h2 {
    margin-top: 0;
  }
  .drafts,
  .results {
    max-height: 320px;
    overflow: auto;
    padding-left: 20px;
  }
  .empty {
    text-align: left;
  }
</style>
