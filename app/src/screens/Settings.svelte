<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { app, attempt } from "../lib/app.svelte";
  import { REPLY_LABEL, deError, fmtDateTime } from "../lib/format";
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

  async function loadMail() {
    const m = await attempt(() => api.getMailConfig());
    if (m) mail = m;
    loaded = true;
  }

  onMount(async () => {
    await loadMail();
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
      updateMsg = v ? `Katalog aktualisiert auf Version ${v}.` : "Der Katalog ist aktuell.";
      catalog = await api.catalogInfo();
      await app.refreshStatus();
    } catch (e) {
      updateMsg = deError(errorText(e));
    } finally {
      updating = false;
    }
  }
</script>

<h1 tabindex="-1">Einstellungen</h1>

<section class="card" aria-labelledby="mail-h">
  <h2 id="mail-h" class="first">Mailkonto</h2>
  {#if !loaded}
    <p class="muted mono cursor">lädt</p>
  {:else if mail?.config && !editMail}
    <dl class="facts small">
      <dt>Absender</dt><dd>{mail.config.from_name} &lt;{mail.config.from_email}&gt;</dd>
      <dt>SMTP</dt><dd class="mono">{mail.config.smtp_host}:{mail.config.smtp_port} ({mail.config.smtp_security.toUpperCase()})</dd>
      <dt>Benutzer</dt><dd class="mono">{mail.config.username}</dd>
      <dt>Passwort</dt><dd>{mail.has_password ? "im Schlüsselbund gespeichert" : "fehlt"}</dd>
      <dt>IMAP</dt><dd class="mono">{mail.config.imap_host ? `${mail.config.imap_host}:${mail.config.imap_port}` : "nicht eingerichtet"}</dd>
      <dt>Limit</dt><dd>{mail.config.max_per_hour} Mails pro Stunde</dd>
    </dl>
    <div class="actions spaced">
      <button onclick={() => (editMail = true)}>Ändern</button>
    </div>
  {:else}
    {#if !mail?.config}
      <p class="small muted">
        Ohne Mailkonto speicherst du Entwürfe als <code>.eml</code> und versendest sie selbst. Mit Konto sendet 404ME
        direkt aus deinem Postfach.
      </p>
    {/if}
    <MailForm settings={mail} onsaved={async () => { editMail = false; await loadMail(); await app.refreshStatus(); }} />
    {#if editMail}<button class="ghost spaced" onclick={() => (editMail = false)}>Abbrechen</button>{/if}
  {/if}
</section>

<section class="card" aria-labelledby="imap-h">
  <h2 id="imap-h" class="first">Antworten abrufen</h2>
  <p class="small">
    404ME liest per IMAP nur Mails, die sich einem Vorgang zuordnen lassen, und sichert sie als Nachweis. Den Status
    setzt du danach selbst im Vorgang.
  </p>
  <button onclick={sync} disabled={syncing || !mail?.config?.imap_host}>{syncing ? "Ruft ab …" : "Antworten jetzt abrufen"}</button>
  {#if !mail?.config?.imap_host}<span class="small muted"> IMAP ist nicht eingerichtet.</span>{/if}
  {#if synced}
    {#if synced.length === 0}
      <p class="small spaced">Keine neuen Antworten.</p>
    {:else}
      <ul class="spaced">
        {#each synced as s (s.reference + s.subject)}
          <li><span class="mono">{s.reference}</span> – „{s.subject}“ von {s.from} <span class="muted">({REPLY_LABEL[s.suggestion]})</span></li>
        {/each}
      </ul>
    {/if}
  {/if}
</section>

<section class="card" aria-labelledby="cat-h">
  <h2 id="cat-h" class="first">Broker-Katalog</h2>
  {#if catalog}
    <p class="small">Version <span class="mono">{catalog.version}</span> · {catalog.brokers} Broker · {catalog.authorities} Aufsichtsbehörden</p>
  {/if}
  <p class="small muted">Updates werden nur übernommen, wenn sie vom Projekt signiert sind.</p>
  <button onclick={updateCatalog} disabled={updating}>{updating ? "Sucht …" : "Nach Update suchen"}</button>
  {#if updateMsg}<p class="small spaced" role="status">{updateMsg}</p>{/if}
</section>

<section class="card" aria-labelledby="ticks-h">
  <h2 id="ticks-h" class="first">Fristen</h2>
  <p class="small">
    404ME prüft beim Start und danach stündlich alle Fristen, bereitet Erinnerungen und Beschwerden vor und zeigt sie in
    der Übersicht. Versendet wird nichts ohne dich.
  </p>
  <p class="small muted">Letzte Prüfung: {fmtDateTime(app.notices?.last_tick)}</p>
</section>

<section class="card" aria-labelledby="data-h">
  <h2 id="data-h" class="first">Daten auf diesem Gerät</h2>
  <p class="small">Datenordner: <code class="break">{app.status?.data_dir ?? "–"}</code></p>
  <button onclick={() => attempt(() => api.openDataDir())}>Ordner öffnen</button>
  <h3>Alles löschen</h3>
  <p class="small">
    Einzelne Personen löschst du unter <button class="link" onclick={() => app.go({ name: "profiles" })}>Profile</button>.
    Um alles zu entfernen: App beenden, den Datenordner oben löschen und im Schlüsselbund deines Betriebssystems die
    Einträge des Dienstes „404ME“ entfernen (Datenbankschlüssel und Mail-Passwörter). Ohne den Schlüssel ist die
    Datenbank nicht mehr lesbar.
  </p>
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
