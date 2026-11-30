<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { app, attempt, useRail } from "../lib/app.svelte";
  import { FilePlus, ListChecks } from "../lib/icons";
  import { brokerChannelLabel, categoryLabel, compare, fmtDate, localizeError } from "../lib/format";
  import { i18n, t } from "../lib/i18n.svelte";
  import type { Broker, CategoryView, CreateResult } from "../lib/types";
  import Modal from "../components/Modal.svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import Success from "../components/Success.svelte";

  let brokers = $state<Broker[]>([]);
  let categories = $state<CategoryView[]>([]);
  let query = $state("");
  let category = $state("all");
  let channel = $state("all");
  let selected = $state<Set<string>>(new Set());
  // svelte-ignore state_referenced_locally
  let profileId = $state(app.profiles[0]?.id ?? "");
  let mode = $state<"bundle" | "with_access" | "access_only">("bundle");
  let reasons = $state("");
  let reasonsOpen = $state(false);
  let creating = $state(false);
  let result = $state<CreateResult | null>(null);
  let resultOpen = $state(false);

  onMount(async () => {
    const [b, c] = await Promise.all([attempt(() => api.listBrokers()), attempt(() => api.listCategories())]);
    if (b) brokers = b.sort((x, y) => compare(x.name, y.name));
    if (c) categories = c;
  });

  const visible = $derived(
    brokers.filter((b) => {
      if (category !== "all" && !b.categories.includes(category)) return false;
      if (channel !== "all" && b.channel !== channel) return false;
      if (query) {
        const q = query.toLocaleLowerCase(i18n.locale);
        return (
          b.name.toLocaleLowerCase(i18n.locale).includes(q) ||
          b.id.includes(q) ||
          (b.notes ?? "").toLocaleLowerCase(i18n.locale).includes(q) ||
          b.categories.some((c) => categoryLabel(c).toLocaleLowerCase(i18n.locale).includes(q))
        );
      }
      return true;
    }),
  );
  /** Category tabs with counts (only categories that have brokers). */
  const catTabs = $derived(
    categories
      .map((c) => ({ id: c.id, n: brokers.filter((b) => b.categories.includes(c.id)).length }))
      .filter((c) => c.n > 0),
  );

  useRail(() => [
    { id: "create", label: t("catalog.create", { count: selected.size }), icon: FilePlus, run: create, primary: true, disabled: selected.size === 0 || creating || !profileId },
    { id: "all", label: t("catalog.selectAllVisible"), icon: ListChecks, run: toggleAll, disabled: visible.length === 0 },
  ]);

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
      app.toast(t("catalog.needProfile"), "error");
      return;
    }
    creating = true;
    const r = await attempt(() =>
      api.createRequests(profileId, [...selected], {
        with_access: mode === "with_access",
        access_only: mode === "access_only",
        objection_reasons: mode !== "access_only" && reasons.trim() ? reasons.trim() : null,
      }),
    );
    creating = false;
    if (r) {
      result = r;
      resultOpen = true;
      selected = new Set();
    }
  }
</script>

<PageHeader crumb={t("nav.catalog")} title={t("catalog.title")}>
  {#snippet sub()}{t("catalog.intro", { count: brokers.length })}{/snippet}
</PageHeader>

<div class="tabs" role="tablist" aria-label={t("catalog.category")}>
  <button role="tab" aria-selected={category === "all"} onclick={() => (category = "all")}>
    {t("catalog.allCategories")}<span class="count">{brokers.length}</span>
  </button>
  {#each catTabs as c (c.id)}
    <button role="tab" aria-selected={category === c.id} onclick={() => (category = c.id)}>
      {categoryLabel(c.id)}<span class="count">{c.n}</span>
    </button>
  {/each}
</div>

<div class="filters" role="search" aria-label={t("catalog.caption")}>
  <div class="grow">
    <label for="cat-q">{t("common.search")}</label>
    <input id="cat-q" type="search" bind:value={query} placeholder={t("catalog.searchPlaceholder")} />
  </div>
  <div>
    <label for="cat-ch">{t("catalog.channel")}</label>
    <select id="cat-ch" bind:value={channel}>
      <option value="all">{t("catalog.allChannels")}</option>
      <option value="smtp">{brokerChannelLabel("smtp")}</option>
      <option value="web_form">{brokerChannelLabel("web_form")}</option>
      <option value="letter">{brokerChannelLabel("letter")}</option>
    </select>
  </div>
</div>

<section class="card" class:sticky={!reasonsOpen} aria-label={t("catalog.createLabel")}>
  <div class="create">
    <div>
      <label for="cat-profile">{t("catalog.for")}</label>
      <select id="cat-profile" bind:value={profileId}>
        {#each app.profiles as p (p.id)}
          <option value={p.id}>{p.full_name}</option>
        {/each}
      </select>
    </div>
    <fieldset class="mode">
      <legend>{t("catalog.request")}</legend>
      <label class="check"><input type="radio" name="mode" value="bundle" bind:group={mode} /> {t("catalog.modeBundle")}</label>
      <label class="check"><input type="radio" name="mode" value="with_access" bind:group={mode} /> {t("catalog.modeWithAccess")}</label>
      <label class="check"><input type="radio" name="mode" value="access_only" bind:group={mode} /> {t("catalog.modeAccessOnly")}</label>
    </fieldset>
    <button class="primary" onclick={create} disabled={selected.size === 0 || creating || !profileId}>
      {creating ? t("catalog.creating") : t("catalog.create", { count: selected.size })}
    </button>
  </div>
  {#if mode !== "access_only"}
    <details class="reasons" bind:open={reasonsOpen}>
      <summary>{t("catalog.reasonsToggle")}</summary>
      <label for="cat-reasons">{t("catalog.reasonsLabel")}</label>
      <textarea id="cat-reasons" rows="3" maxlength="2000" bind:value={reasons} aria-describedby="cat-reasons-hint"></textarea>
      <p id="cat-reasons-hint" class="small muted">{t("catalog.reasonsHint")}</p>
    </details>
  {/if}
  <p class="small muted">{t("catalog.oneOpenRule")}</p>
</section>

<div class="table-card">
<table>
  <caption class="sr-only">{t("catalog.caption")}</caption>
  <thead>
    <tr>
      <th scope="col">
        <input type="checkbox" checked={allVisibleSelected} onchange={toggleAll} aria-label={t("catalog.selectAllVisible")} />
      </th>
      <th scope="col">{t("catalog.col.broker")}</th>
      <th scope="col">{t("catalog.category")}</th>
      <th scope="col">{t("catalog.channel")}</th>
      <th scope="col">{t("catalog.col.seat")}</th>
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
            <summary class="small muted">{t("catalog.details")}</summary>
            <dl class="facts small">
              {#if b.contacts.privacy_email}<dt>{t("catalog.facts.privacy")}</dt><dd>{b.contacts.privacy_email}</dd>{/if}
              {#if b.contacts.dpo_email}<dt>{t("catalog.facts.dpo")}</dt><dd>{b.contacts.dpo_email}</dd>{/if}
              {#if b.contacts.web_form}<dt>{t("catalog.facts.form")}</dt><dd class="mono">{b.contacts.web_form}</dd>{/if}
              {#if b.contacts.postal}<dt>{t("catalog.facts.postal")}</dt><dd>{b.contacts.postal}</dd>{/if}
              {#if b.notes}<dt>{t("catalog.facts.note")}</dt><dd>{b.notes}</dd>{/if}
              {#if b.identity.known_id_demand}<dt>{t("catalog.facts.warning")}</dt><dd>{t("catalog.facts.idDemand")}</dd>{/if}
              {#if b.behaviour.known_tactics.length}<dt>{t("catalog.facts.tactics")}</dt><dd>{b.behaviour.known_tactics.join(", ")}</dd>{/if}
              <dt>{t("catalog.facts.source")}</dt><dd><button class="link" onclick={() => attempt(() => api.openExternal(b.source.url))}>{b.source.url}</button> ({fmtDate(b.source.retrieved)})</dd>
              <dt>{t("catalog.facts.verified")}</dt><dd>{fmtDate(b.last_verified)}{b.stale ? ` – ${t("catalog.facts.stale")}` : ""}</dd>
            </dl>
          </details>
        </td>
        <td class="small">{b.categories.map(categoryLabel).join(", ")}</td>
        <td><span class="chip">{brokerChannelLabel(b.channel)}</span></td>
        <td class="small mono">{b.jurisdiction}{b.eu_establishment ? "" : ` (${t("catalog.noEuSeat")})`}</td>
      </tr>
    {:else}
      <tr><td colspan="5" class="muted">{t("catalog.noMatch")}</td></tr>
    {/each}
  </tbody>
</table>
</div>

<Modal bind:open={resultOpen} title={t("catalog.result.title")} wide>
  {#if result}
    {#if result.created.length > 0}
      <Success title={t("catalog.result.successTitle")} text={t("catalog.result.created", { count: result.created.length })} />
    {:else}
      <p>{t("catalog.result.created", { count: result.created.length })}</p>
    {/if}
    {#if result.skipped.length}
      <h3>{t("catalog.result.skipped", { count: result.skipped.length })}</h3>
      <ul>
        {#each result.skipped as s (s.broker_id)}
          <li><strong>{s.broker_name}</strong>: {localizeError({ code: s.code, args: s.args, message: s.reason })}</li>
        {/each}
      </ul>
    {/if}
    <p class="muted small">{t("catalog.result.hint")}</p>
  {/if}
  {#snippet footer()}
    <button onclick={() => (resultOpen = false)}>{t("catalog.result.continue")}</button>
    <button class="primary" onclick={() => { resultOpen = false; app.go({ name: "overview" }); }}>{t("catalog.result.toOverview")}</button>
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
    min-width: 180px;
  }
  .grow {
    flex: 1;
  }
  .sticky {
    position: sticky;
    top: -32px;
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
  .create ~ p {
    margin: 10px 0 0;
  }
  .reasons {
    margin-top: 12px;
  }
  .reasons label {
    display: block;
    margin: 8px 0 4px;
  }
  .reasons textarea {
    width: 100%;
    box-sizing: border-box;
  }
  .reasons p {
    margin: 6px 0 0;
  }
  .name {
    color: var(--ink);
    font-size: 14px;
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
    background: color-mix(in srgb, var(--lime) 22%, transparent);
  }
</style>
