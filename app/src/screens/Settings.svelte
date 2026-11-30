<script lang="ts">
  import PageHeader from "../components/PageHeader.svelte";
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { app, attempt } from "../lib/app.svelte";
  import { fmtDateTime, localizeError, replyLabel } from "../lib/format";
  import { t } from "../lib/i18n.svelte";
  import { SPONSORS_URL } from "../lib/links";
  import LocaleSwitcher from "../components/LocaleSwitcher.svelte";
  import { errorText } from "../lib/api";
  import type { CatalogInfo, MailSettings, SyncedReply } from "../lib/types";
  import MailForm from "../components/MailForm.svelte";

  let mail = $state<MailSettings | null>(null);
  let loaded = $state(false);
  let catalog = $state<CatalogInfo | null>(null);
  let syncing = $state(false);
  let synced = $state<SyncedReply[] | null>(null);
  let updating = $state(false);
  let updateMsg = $state("");
  let editMail = $state(false);
  let recheck = $state<number>(6);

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
      updateMsg = localizeError(errorText(e));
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
</style>
