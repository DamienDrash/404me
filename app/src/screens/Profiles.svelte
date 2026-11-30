<script lang="ts">
  import { Plus } from "../lib/icons";
  import PageHeader from "../components/PageHeader.svelte";
  import { api } from "../lib/api";
  import { app, attempt } from "../lib/app.svelte";
  import { addMonths, compare, fmtDate, today } from "../lib/format";
  import { i18n, localeName, t } from "../lib/i18n.svelte";
  import type { Broker, Letter, Profile } from "../lib/types";
  import ProfileForm from "../components/ProfileForm.svelte";
  import Modal from "../components/Modal.svelte";
  import CopyField from "../components/CopyField.svelte";

  let editing = $state<Profile | null>(null);
  let adding = $state(false);
  let delTarget = $state<Profile | null>(null);
  let delOpen = $state(false);
  let delConfirm = $state("");

  // Mandate (Vollmacht)
  let mandateFor = $state<Profile | null>(null);
  let mandateOpen = $state(false);
  let brokers = $state<Broker[]>([]);
  let mBroker = $state("");
  let mAccess = $state(false);
  let mUntil = $state(addMonths(new Date().toISOString(), 12));
  let mandate = $state<Letter | null>(null);

  async function openMandate(p: Profile) {
    mandateFor = p;
    mandate = null;
    if (brokers.length === 0) {
      const b = await attempt(() => api.listBrokers());
      if (b) brokers = b.sort((x, y) => compare(x.name, y.name));
    }
    mBroker = brokers[0]?.id ?? "";
    mandateOpen = true;
  }

  async function makeMandate() {
    if (!mandateFor || !mBroker) return;
    const pid = mandateFor.id;
    const r = await attempt(() => api.mandateText(pid, mBroker, mAccess, mUntil));
    if (r) mandate = r;
  }

  async function saveMandate() {
    if (!mandate || !mandateFor) return;
    const name = `${t("profiles.mandate.fileName")}-${mandateFor.full_name}-${mBroker}.txt`;
    const p = await attempt(() =>
      api.saveTextFile(name, mandate!.body, { title: t("dialog.saveAs"), filter: t("dialog.textFilter") }),
    );
    if (p) app.toast(t("common.savedAt", { path: p }));
  }

  function askDelete(p: Profile) {
    delTarget = p;
    delConfirm = "";
    delOpen = true;
  }

  async function doDelete() {
    const p = delTarget;
    if (!p) return;
    delOpen = false;
    const ok = await attempt(async () => {
      await api.deleteProfile(p.id);
      return true;
    }, t("profiles.deleted"));
    if (ok) await app.refreshProfiles();
  }
</script>

<PageHeader crumb={t("nav.profiles")} title={t("profiles.title")}>
  {#snippet sub()}{t("profiles.intro")}{/snippet}
  {#snippet actions()}
    {#if !adding && !editing}
      <button class="primary" onclick={() => (adding = true)}><Plus size={16} aria-hidden="true" />{t("profiles.add")}</button>
    {/if}
  {/snippet}
</PageHeader>

{#if adding}
  <section class="card">
    <h2 class="first">{t("profiles.new")}</h2>
    <ProfileForm onsaved={() => { adding = false; app.toast(t("profiles.created")); }} oncancel={() => (adding = false)} />
  </section>
{:else if editing}
  <section class="card">
    <h2 class="first">{t("profiles.edit")}</h2>
    <p class="small muted">{t("profiles.editHint")}</p>
    <ProfileForm profile={editing} onsaved={() => { editing = null; app.toast(t("profiles.saved")); }} oncancel={() => (editing = null)} />
  </section>
{:else}
  {#each app.profiles as p (p.id)}
    <article class="card">
      <header class="row">
        <h2 class="first">{p.full_name}</h2>
        <div class="actions">
          <button onclick={() => (editing = p)}>{t("common.edit")}</button>
          {#if p.agent}<button onclick={() => openMandate(p)}>{t("profiles.mandate.create")}</button>{/if}
          <button class="danger" onclick={() => askDelete(p)}>{t("common.delete")}</button>
        </div>
      </header>
      <dl class="facts small">
        <dt>{t("profiles.facts.address")}</dt><dd>{p.address}</dd>
        {#if p.previous_addresses.length}<dt>{t("profiles.facts.previous")}</dt><dd>{p.previous_addresses.join(" · ")}</dd>{/if}
        {#if p.emails.length}<dt>{t("profiles.facts.email")}</dt><dd>{p.emails.join(", ")}</dd>{/if}
        {#if p.phones.length}<dt>{t("profiles.facts.phone")}</dt><dd>{p.phones.join(", ")}</dd>{/if}
        {#if p.birthdate}<dt>{t("profiles.facts.birthdate")}</dt><dd>{fmtDate(p.birthdate)}</dd>{/if}
        <dt>{t("profiles.facts.country")}</dt><dd>{p.country}{p.region ? `-${p.region}` : ""}</dd>
        <dt>{t("profiles.facts.language")}</dt><dd>{localeName(p.language)} · {t("profiles.facts.letters", { language: p.letter_language ? localeName(p.letter_language) : t("profiles.facts.lettersAuto") })}</dd>
        {#if p.agent}<dt>{t("profiles.facts.agent")}</dt><dd>{p.agent.name}, {p.agent.address} ({p.agent.email})</dd>{/if}
      </dl>
    </article>
  {:else}
    <p>{t("profiles.none")}</p>
  {/each}
{/if}

<Modal bind:open={delOpen} title={t("profiles.delete.title")}>
  {#if delTarget}
    <p>{t("profiles.delete.text", { name: delTarget.full_name })}</p>
    <div class="field">
      <label for="del-confirm">{t("profiles.delete.confirmLabel", { word: t("profiles.delete.confirmWord") })}</label>
      <input id="del-confirm" type="text" bind:value={delConfirm} autocomplete="off" />
    </div>
  {/if}
  {#snippet footer()}
    <button onclick={() => (delOpen = false)}>{t("common.cancel")}</button>
    <button
      class="danger"
      onclick={doDelete}
      disabled={delConfirm.trim().toLocaleLowerCase(i18n.locale) !== t("profiles.delete.confirmWord").toLocaleLowerCase(i18n.locale)}
    >{t("profiles.delete.confirm")}</button>
  {/snippet}
</Modal>

<Modal bind:open={mandateOpen} title={t("profiles.mandate.create")} wide>
  {#if mandateFor}
    <div class="notice warn small">
      <p>
        {t("profiles.mandate.intro", { name: mandateFor.full_name })} <strong>{t("profiles.mandate.rdgTitle")}</strong>
        {t("profiles.mandate.rdgText")}
      </p>
    </div>
    <div class="grid-2">
      <div class="field">
        <label for="md-broker">{t("profiles.mandate.broker")}</label>
        <select id="md-broker" bind:value={mBroker}>
          {#each brokers as b (b.id)}
            <option value={b.id}>{b.name}</option>
          {/each}
        </select>
      </div>
      <div class="field">
        <label for="md-until">{t("profiles.mandate.validUntil")}</label>
        <input id="md-until" type="date" bind:value={mUntil} min={today()} />
      </div>
    </div>
    <label class="check"><input type="checkbox" bind:checked={mAccess} /> {t("profiles.mandate.withAccess")}</label>
    <div class="actions spaced">
      <button class="primary" onclick={makeMandate} disabled={!mBroker || !mUntil}>{t("profiles.mandate.generate")}</button>
    </div>
    {#if mandate}
      <h3>{mandate.subject}</h3>
      <pre class="letter print-area">{mandate.body}</pre>
      <div class="actions spaced">
        <CopyField label={t("profiles.mandate.label")} value={mandate.body} buttonOnly />
      </div>
    {/if}
  {/if}
  {#snippet footer()}
    <button onclick={() => (mandateOpen = false)}>{t("common.close")}</button>
    <button onclick={() => window.print()} disabled={!mandate}>{t("common.print")}</button>
    <button class="primary" onclick={saveMandate} disabled={!mandate}>{t("common.saveAsFile")}</button>
  {/snippet}
</Modal>

<style>
  .row {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 16px;
  }
  h2.first {
    margin-top: 0;
  }
  .spaced {
    margin: 12px 0;
  }
</style>
