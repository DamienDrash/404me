<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { app, attempt } from "../lib/app.svelte";
  import { BROKER_CHANNEL_LABEL, deError, fmtDate } from "../lib/format";
  import type { Broker, CategoryView, CreateResult } from "../lib/types";
  import Modal from "../components/Modal.svelte";

  let brokers = $state<Broker[]>([]);
  let categories = $state<CategoryView[]>([]);
  let query = $state("");
  let category = $state("all");
  let channel = $state("all");
  let selected = $state<Set<string>>(new Set());
  // svelte-ignore state_referenced_locally
  let profileId = $state(app.profiles[0]?.id ?? "");
  let mode = $state<"bundle" | "with_access" | "access_only">("bundle");
  let creating = $state(false);
  let result = $state<CreateResult | null>(null);
  let resultOpen = $state(false);

  onMount(async () => {
    const [b, c] = await Promise.all([attempt(() => api.listBrokers()), attempt(() => api.listCategories())]);
    if (b) brokers = b.sort((x, y) => x.name.localeCompare(y.name, "de"));
    if (c) categories = c;
  });

  const visible = $derived(
    brokers.filter((b) => {
      if (category !== "all" && !b.categories.includes(category)) return false;
      if (channel !== "all" && b.channel !== channel) return false;
      if (query) {
        const q = query.toLowerCase();
        return b.name.toLowerCase().includes(q) || b.id.includes(q) || (b.notes ?? "").toLowerCase().includes(q);
      }
      return true;
    }),
  );
  const allVisibleSelected = $derived(visible.length > 0 && visible.every((b) => selected.has(b.id)));

  function toggle(id: string) {
    const s = new Set(selected);
    if (s.has(id)) s.delete(id);
    else s.add(id);
    selected = s;
  }

  function toggleAll() {
    const s = new Set(selected);
    if (allVisibleSelected) visible.forEach((b) => s.delete(b.id));
    else visible.forEach((b) => s.add(b.id));
    selected = s;
  }

  async function create() {
    if (!profileId) {
      app.toast("Bitte zuerst ein Profil anlegen.", "error");
      return;
    }
    creating = true;
    const r = await attempt(() =>
      api.createRequests(profileId, [...selected], { with_access: mode === "with_access", access_only: mode === "access_only" }),
    );
    creating = false;
    if (r) {
      result = r;
      resultOpen = true;
      selected = new Set();
    }
  }
</script>

<h1 tabindex="-1">Broker-Katalog</h1>
<p class="muted">
  {brokers.length} Datenbroker mit geprüfter Datenschutz-Adresse und Quelle. Wähle aus, an wen 404ME Anträge vorbereiten
  soll – du siehst jeden Entwurf, bevor er verschickt wird.
</p>

<div class="filters" role="search">
  <div class="grow">
    <label for="cat-q">Suche</label>
    <input id="cat-q" type="search" bind:value={query} placeholder="Name oder Stichwort" />
  </div>
  <div>
    <label for="cat-cat">Kategorie</label>
    <select id="cat-cat" bind:value={category}>
      <option value="all">Alle Kategorien</option>
      {#each categories as c (c.id)}
        <option value={c.id}>{c.label}</option>
      {/each}
    </select>
  </div>
  <div>
    <label for="cat-ch">Kanal</label>
    <select id="cat-ch" bind:value={channel}>
      <option value="all">Alle Kanäle</option>
      <option value="smtp">E-Mail</option>
      <option value="web_form">Formular</option>
      <option value="letter">Brief</option>
    </select>
  </div>
</div>

<section class="card sticky" aria-label="Anträge erstellen">
  <div class="create">
    <div>
      <label for="cat-profile">Für</label>
      <select id="cat-profile" bind:value={profileId}>
        {#each app.profiles as p (p.id)}
          <option value={p.id}>{p.full_name}</option>
        {/each}
      </select>
    </div>
    <fieldset class="mode">
      <legend>Antrag</legend>
      <label class="check"><input type="radio" name="mode" value="bundle" bind:group={mode} /> Widerspruch + Löschung</label>
      <label class="check"><input type="radio" name="mode" value="with_access" bind:group={mode} /> … plus Auskunft (Art. 15)</label>
      <label class="check"><input type="radio" name="mode" value="access_only" bind:group={mode} /> Nur Auskunft</label>
    </fieldset>
    <button class="primary" onclick={create} disabled={selected.size === 0 || creating || !profileId}>
      {creating ? "Erstellt …" : `Anträge erstellen (${selected.size})`}
    </button>
  </div>
  <p class="small muted">
    Je Person und Broker gibt es nur einen offenen Antrag. Ein neuer Antrag ist erst möglich, wenn die Daten nach
    Erledigung wieder auftauchen.
  </p>
</section>

<table>
  <caption class="sr-only">Broker</caption>
  <thead>
    <tr>
      <th scope="col">
        <input type="checkbox" checked={allVisibleSelected} onchange={toggleAll} aria-label="Alle angezeigten auswählen" />
      </th>
      <th scope="col">Broker</th>
      <th scope="col">Kategorie</th>
      <th scope="col">Kanal</th>
      <th scope="col">Sitz</th>
    </tr>
  </thead>
  <tbody>
    {#each visible as b (b.id)}
      <tr class:selected={selected.has(b.id)}>
        <td>
          <input id={`sel-${b.id}`} type="checkbox" checked={selected.has(b.id)} onchange={() => toggle(b.id)} />
        </td>
        <td>
          <label for={`sel-${b.id}`} class="name">{b.name}</label>
          <details>
            <summary class="small muted">Details</summary>
            <dl class="facts small">
              {#if b.contacts.privacy_email}<dt>Datenschutz</dt><dd>{b.contacts.privacy_email}</dd>{/if}
              {#if b.contacts.dpo_email}<dt>DSB</dt><dd>{b.contacts.dpo_email}</dd>{/if}
              {#if b.contacts.web_form}<dt>Formular</dt><dd class="mono">{b.contacts.web_form}</dd>{/if}
              {#if b.contacts.postal}<dt>Post</dt><dd>{b.contacts.postal}</dd>{/if}
              {#if b.notes}<dt>Notiz</dt><dd>{b.notes}</dd>{/if}
              {#if b.identity.known_id_demand}<dt>Achtung</dt><dd>Verlangt erfahrungsgemäß einen Ausweis. 404ME schickt keinen – ein Abgleich mit Name und Anschrift genügt in der Regel.</dd>{/if}
              {#if b.behaviour.known_tactics.length}<dt>Bekannte Taktiken</dt><dd>{b.behaviour.known_tactics.join(", ")}</dd>{/if}
              <dt>Quelle</dt><dd><button class="link" onclick={() => attempt(() => api.openExternal(b.source.url))}>{b.source.url}</button> ({fmtDate(b.source.retrieved)})</dd>
              <dt>Geprüft</dt><dd>{fmtDate(b.last_verified)}{b.stale ? " – älter als 12 Monate, Angaben evtl. veraltet" : ""}</dd>
            </dl>
          </details>
        </td>
        <td class="small">{b.category_labels.join(", ")}</td>
        <td><span class="badge" class:attention={b.channel !== "smtp"}>{BROKER_CHANNEL_LABEL[b.channel]}</span></td>
        <td class="small mono">{b.jurisdiction}{b.eu_establishment ? "" : " (ohne EU-Sitz)"}</td>
      </tr>
    {:else}
      <tr><td colspan="5" class="muted">Kein Broker passt zu diesem Filter.</td></tr>
    {/each}
  </tbody>
</table>

<Modal bind:open={resultOpen} title="Anträge erstellt" wide>
  {#if result}
    <p><strong>{result.created.length}</strong> Entwürfe erstellt.</p>
    {#if result.skipped.length}
      <h3>Übersprungen ({result.skipped.length})</h3>
      <ul>
        {#each result.skipped as s (s.broker_id)}
          <li><strong>{s.broker_name}</strong>: {deError(s.reason)}</li>
        {/each}
      </ul>
    {/if}
    <p class="muted small">
      Die Entwürfe findest du in der Übersicht. E-Mail-Anträge kannst du dort gesammelt senden; Formular- und
      Brief-Anträge erledigst du im jeweiligen Vorgang.
    </p>
  {/if}
  {#snippet footer()}
    <button onclick={() => (resultOpen = false)}>Weiter auswählen</button>
    <button class="primary" onclick={() => { resultOpen = false; app.go({ name: "overview" }); }}>Zur Übersicht</button>
  {/snippet}
</Modal>

<style>
  .filters {
    display: flex;
    gap: 12px;
    margin: 12px 0 16px;
    flex-wrap: wrap;
  }
  .filters > div {
    min-width: 180px;
  }
  .grow {
    flex: 1;
  }
  .sticky {
    position: sticky;
    top: -28px;
    z-index: 2;
  }
  .create {
    display: flex;
    gap: 16px;
    align-items: flex-end;
    flex-wrap: wrap;
  }
  .create > div {
    min-width: 200px;
  }
  .mode {
    display: flex;
    gap: 14px;
    margin: 0;
    padding: 6px 12px 8px;
  }
  .create + p {
    margin: 10px 0 0;
  }
  .name {
    color: var(--text);
    font-size: 0.98rem;
    font-weight: 600;
    margin: 0;
    cursor: pointer;
  }
  summary {
    cursor: pointer;
  }
  details dl {
    margin-top: 6px;
  }
  tr.selected td {
    background: var(--accent-soft);
  }
</style>
