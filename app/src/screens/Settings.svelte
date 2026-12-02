<script lang="ts">
  import PageHeader from "../components/PageHeader.svelte";
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { app, attempt } from "../lib/app.svelte";
  import { fmtDateTime, localizeError, replyLabel } from "../lib/format";
  import { t } from "../lib/i18n.svelte";
  import { SPONSORS_URL } from "../lib/links";
  import LocaleSwitcher from "../components/LocaleSwitcher.svelte";
  import type { CatalogInfo, MailSettings, SearchSite, SyncedReply } from "../lib/types";
  import MailForm from "../components/MailForm.svelte";
  import Modal from "../components/Modal.svelte";

  let mail = $state<MailSettings | null>(null);
  let loaded = $state(false);
  let catalog = $state<CatalogInfo | null>(null);
  let syncing = $state(false);
  let synced = $state<SyncedReply[] | null>(null);
  let updating = $state(false);
  let updateMsg = $state("");
  let editMail = $state(false);
  let recheck = $state<number>(6);
  let sites = $state<SearchSite[]>([]);
  let allowTarget = $state<SearchSite | null>(null);
  let allowOpen = $state(false);

  async function reloadSites() {
    sites = (await attempt(() => api.searchSites())) ?? sites;
  }

  async function toggleSite(ev: Event, s: SearchSite) {
    // The box only changes after the backend did; for switching on, the user confirms first.
    (ev.currentTarget as HTMLInputElement).checked = s.opted_in;
    if (s.opted_in) {
      await attempt(() => api.setSearchOptIn(s.broker_id, false), t("settings.search.revoked", { name: s.name }));
      await reloadSites();
    } else {
      allowTarget = s;
      allowOpen = true;
    }
  }

  async function confirmAllow() {
    const s = allowTarget;
    allowOpen = false;
    if (!s) return;
    await attempt(() => api.setSearchOptIn(s.broker_id, true), t("settings.search.allowed", { name: s.name }));
    await reloadSites();
  }

  async function saveRecheck() {
    const m = Math.round(Number(recheck));
    if (!(m >= 1 && m <= 24)) {
      app.toast(t("settings.recheck.invalid"), "error");
      return;
    }
    await attempt(() => api.setRecheckMonths(m), t("settings.recheck.saved"));
  }

  async function loadMail() {
    const m = await attempt(() => api.getMailConfig());
    if (m) mail = m;
    loaded = true;
  }

  onMount(async () => {
    await loadMail();
    const r = await attempt(() => api.getRecheckMonths());
    if (r) recheck = r;
    const c = await attempt(() => api.catalogInfo());
    if (c) catalog = c;
    sites = (await attempt(() => api.searchSites())) ?? [];
  });

  async function sync() {
    syncing = true;
    synced = null;
    const r = await attempt(() => api.syncReplies());
    syncing = false;
    if (r) synced = r;
  }

  async function updateCatalog() {
    updating = true;
    updateMsg = "";
    try {
      const v = await api.updateCatalog();
      updateMsg = v ? t("settings.catalog.updated", { version: v }) : t("settings.catalog.current");
      catalog = await api.catalogInfo();
      await app.refreshStatus();
    } catch (e) {
      updateMsg = localizeError(e);
    } finally {
      updating = false;
    }
  }
</script>

<PageHeader crumb={t("nav.settings")} title={t("settings.title")} />

<section class="card" aria-labelledby="lang-h">
  <h2 id="lang-h" class="first">{t("settings.language.title")}</h2>
  <LocaleSwitcher id="settings-locale" />
  <p class="small muted spaced">{t("settings.language.hint")}</p>
</section>

<section class="card" aria-labelledby="mail-h">
  <h2 id="mail-h" class="first">{t("settings.mail.title")}</h2>
  {#if !loaded}
    <p class="muted mono cursor">{t("common.loading")}</p>
  {:else if mail?.config && !editMail}
    <dl class="facts small">
      <dt>{t("settings.mail.sender")}</dt><dd>{mail.config.from_name} &lt;{mail.config.from_email}&gt;</dd>
      <dt>SMTP</dt><dd class="mono">{mail.config.smtp_host}:{mail.config.smtp_port} ({mail.config.smtp_security.toUpperCase()})</dd>
      <dt>{t("settings.mail.user")}</dt><dd class="mono">{mail.config.username}</dd>
      <dt>{t("settings.mail.password")}</dt><dd>{mail.has_password ? t("settings.mail.passwordStored") : t("settings.mail.passwordMissing")}</dd>
      <dt>IMAP</dt><dd class="mono">{mail.config.imap_host ? `${mail.config.imap_host}:${mail.config.imap_port}` : t("settings.mail.notConfigured")}</dd>
      <dt>{t("settings.mail.limit")}</dt><dd>{t("settings.mail.perHour", { count: mail.config.max_per_hour })}</dd>
    </dl>
    <div class="actions spaced">
      <button onclick={() => (editMail = true)}>{t("common.change")}</button>
    </div>
  {:else}
    {#if !mail?.config}
      <p class="small muted">{t("settings.mail.noAccountHint")}</p>
    {/if}
    <MailForm settings={mail} onsaved={async () => { editMail = false; await loadMail(); await app.refreshStatus(); }} />
    {#if editMail}<button class="ghost spaced" onclick={() => (editMail = false)}>{t("common.cancel")}</button>{/if}
  {/if}
</section>

<section class="card" aria-labelledby="imap-h">
  <h2 id="imap-h" class="first">{t("settings.imap.title")}</h2>
  <p class="small">{t("settings.imap.text")}</p>
  <button onclick={sync} disabled={syncing || !mail?.config?.imap_host}>{syncing ? t("settings.imap.syncing") : t("settings.imap.sync")}</button>
  {#if !mail?.config?.imap_host}<span class="small muted"> {t("settings.imap.notConfigured")}</span>{/if}
  {#if synced}
    {#if synced.length === 0}
      <p class="small spaced">{t("settings.imap.none")}</p>
    {:else}
      <ul class="spaced">
        {#each synced as s (s.reference + s.subject)}
          <li><span class="mono">{s.reference}</span> – {t("settings.imap.reply", { subject: s.subject, from: s.from })} <span class="muted">({replyLabel(s.suggestion)})</span></li>
        {/each}
      </ul>
    {/if}
  {/if}
</section>

<section class="card" aria-labelledby="recheck-h">
  <h2 id="recheck-h" class="first">{t("settings.recheck.title")}</h2>
  <p class="small">{t("settings.recheck.text")}</p>
  <label for="recheck-m">{t("settings.recheck.label")}</label>
  <input id="recheck-m" type="number" min="1" max="24" step="1" bind:value={recheck} class="narrow" />
  <button onclick={saveRecheck}>{t("common.save")}</button>
</section>

<section class="card" aria-labelledby="search-h">
  <h2 id="search-h" class="first">{t("settings.search.title")}</h2>
  <p class="small">{t("settings.search.text")}</p>
  <ul class="sites">
    {#each sites as s (s.broker_id)}
      <li>
        <span>{s.name}</span>
        {#if s.cleared}
          <span class="small muted">{t("settings.search.cleared")}</span>
        {:else}
          <label class="small">
            <input
              type="checkbox"
              aria-label={s.name}
              checked={s.opted_in}
              onchange={(ev) => toggleSite(ev, s)}
            />
            {s.opted_in ? t("settings.search.optedIn") : t("settings.search.off")}
          </label>
        {/if}
      </li>
    {/each}
  </ul>
</section>

<Modal bind:open={allowOpen} title={t("settings.search.confirmTitle")}>
  {#if allowTarget}
    <p>{t("settings.search.confirmText", { name: allowTarget.name })}</p>
  {/if}
  {#snippet footer()}
    <button onclick={() => (allowOpen = false)}>{t("common.cancel")}</button>
    <button class="primary" onclick={confirmAllow}>{t("settings.search.confirmYes")}</button>
  {/snippet}
</Modal>

<section class="card" aria-labelledby="cat-h">
  <h2 id="cat-h" class="first">{t("nav.catalog")}</h2>
  {#if catalog}
    <p class="small">{t("settings.catalog.version")} <span class="mono">{catalog.version}</span> · {t("settings.catalog.brokers", { count: catalog.brokers })} · {t("settings.catalog.authorities", { count: catalog.authorities })}</p>
  {/if}
  <p class="small muted">{t("settings.catalog.signedOnly")}</p>
  <button onclick={updateCatalog} disabled={updating}>{updating ? t("settings.catalog.checking") : t("settings.catalog.check")}</button>
  {#if updateMsg}<p class="small spaced" role="status">{updateMsg}</p>{/if}
</section>

<section class="card" aria-labelledby="ticks-h">
  <h2 id="ticks-h" class="first">{t("settings.deadlines.title")}</h2>
  <p class="small">{t("settings.deadlines.text")}</p>
  <p class="small muted">{t("common.lastCheck", { date: fmtDateTime(app.notices?.last_tick) })}</p>
</section>

<section class="card" aria-labelledby="data-h">
  <h2 id="data-h" class="first">{t("settings.data.title")}</h2>
  <p class="small">{t("settings.data.folder")} <code class="break">{app.status?.data_dir ?? "–"}</code></p>
  <button onclick={() => attempt(() => api.openDataDir())}>{t("settings.data.openFolder")}</button>
  <h3>{t("settings.data.deleteAll")}</h3>
  <p class="small">
    {t("settings.data.deleteBefore")} <button class="link" onclick={() => app.go({ name: "profiles" })}>{t("nav.profiles")}</button>{t("settings.data.deleteAfter")}
  </p>
</section>

<section class="card" aria-labelledby="support-h">
  <h2 id="support-h" class="first">{t("support.title")}</h2>
  <p class="small">{t("support.text")}</p>
  <button onclick={() => attempt(() => api.openExternal(SPONSORS_URL))}>{t("support.button")}</button>
</section>

<style>
  h2.first {
    margin-top: 0;
  }
  .spaced {
    margin-top: 10px;
  }
  .break {
    word-break: break-all;
  }
  .sites {
    list-style: none;
    padding: 0;
    margin: 8px 0 0;
  }
  .sites li {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
    padding: 6px 0;
  }
</style>
