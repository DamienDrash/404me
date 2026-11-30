<script lang="ts">
  import { api } from "../lib/api";
  import { app } from "../lib/app.svelte";
  import { deError } from "../lib/format";
  import { errorText } from "../lib/api";
  import type { MailSettings, Security } from "../lib/types";

  interface Props {
    settings: MailSettings | null;
    onsaved: () => void;
    submitLabel?: string;
  }
  let { settings, onsaved, submitLabel = "Speichern" }: Props = $props();

  // svelte-ignore state_referenced_locally
  const c = settings?.config ?? null;
  // svelte-ignore state_referenced_locally
  const hasPassword = settings?.has_password ?? false;
  let fromName = $state(c?.from_name ?? app.profiles[0]?.full_name ?? "");
  let fromEmail = $state(c?.from_email ?? app.profiles[0]?.emails[0] ?? "");
  let smtpHost = $state(c?.smtp_host ?? "");
  let security = $state<Security>(c?.smtp_security ?? "starttls");
  let smtpPort = $state(c?.smtp_port ?? 587);
  let username = $state(c?.username ?? "");
  let imapHost = $state(c?.imap_host ?? "");
  let imapPort = $state(c?.imap_port ?? 993);
  let maxPerHour = $state(c?.max_per_hour ?? 20);
  let password = $state("");
  let imapPassword = $state("");
  let testing = $state(false);
  let saving = $state(false);
  let testResult = $state<{ ok: boolean; text: string } | null>(null);

  function setSecurity(s: Security) {
    security = s;
    if (s === "tls" && smtpPort === 587) smtpPort = 465;
    if (s === "starttls" && smtpPort === 465) smtpPort = 587;
  }

  function config() {
    return {
      from_name: fromName.trim(),
      from_email: fromEmail.trim(),
      smtp_host: smtpHost.trim(),
      smtp_port: Number(smtpPort),
      smtp_security: security,
      username: (username || fromEmail).trim(),
      imap_host: imapHost.trim() || null,
      imap_port: Number(imapPort) || 993,
      max_per_hour: Math.max(1, Number(maxPerHour) || 20),
    };
  }

  async function test() {
    testing = true;
    testResult = null;
    try {
      await api.testSmtp(config(), password || null);
      testResult = { ok: true, text: "Verbindung erfolgreich." };
    } catch (e) {
      testResult = { ok: false, text: deError(errorText(e)) };
    } finally {
      testing = false;
    }
  }

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if (!password && !hasPassword) {
      app.toast("Bitte das Passwort eingeben (am besten ein App-Passwort).", "error");
      return;
    }
    saving = true;
    try {
      await api.setMailConfig(config(), password || null, imapPassword || null);
      password = "";
      imapPassword = "";
      app.toast("Mailkonto gespeichert.");
      onsaved();
    } catch (err) {
      app.error(err);
    } finally {
      saving = false;
    }
  }
</script>

<form onsubmit={submit} autocomplete="off">
  <div class="grid-2">
    <div class="field">
      <label for="mf-name">Absendername *</label>
      <input id="mf-name" type="text" bind:value={fromName} required />
    </div>
    <div class="field">
      <label for="mf-from">Absender-E-Mail *</label>
      <input id="mf-from" type="email" bind:value={fromEmail} required />
    </div>
  </div>
  <div class="grid-2">
    <div class="field">
      <label for="mf-host">SMTP-Server *</label>
      <input id="mf-host" type="text" bind:value={smtpHost} required placeholder="smtp.example.org" />
    </div>
    <div class="field">
      <label for="mf-port">SMTP-Port *</label>
      <input id="mf-port" type="number" min="1" max="65535" bind:value={smtpPort} required />
    </div>
  </div>
  <fieldset>
    <legend>Verschlüsselung</legend>
    <div class="actions">
      <label class="check"><input type="radio" name="sec" checked={security === "starttls"} onchange={() => setSecurity("starttls")} /> STARTTLS (meist Port 587)</label>
      <label class="check"><input type="radio" name="sec" checked={security === "tls"} onchange={() => setSecurity("tls")} /> TLS (meist Port 465)</label>
    </div>
  </fieldset>
  <div class="grid-2">
    <div class="field">
      <label for="mf-user">Benutzername</label>
      <input id="mf-user" type="text" bind:value={username} placeholder={fromEmail} />
    </div>
    <div class="field">
      <label for="mf-pw">Passwort {hasPassword ? "(gespeichert – leer lassen zum Behalten)" : "*"}</label>
      <input id="mf-pw" type="password" bind:value={password} autocomplete="new-password" />
      <div class="hint">Am besten ein App-Passwort. Es liegt im Schlüsselbund des Betriebssystems, nicht in 404ME.</div>
    </div>
  </div>
  <details>
    <summary class="small">Antworten automatisch zuordnen (IMAP, optional)</summary>
    <div class="grid-2">
      <div class="field">
        <label for="mf-imap">IMAP-Server</label>
        <input id="mf-imap" type="text" bind:value={imapHost} placeholder="imap.example.org" />
      </div>
      <div class="field">
        <label for="mf-imap-port">IMAP-Port</label>
        <input id="mf-imap-port" type="number" min="1" max="65535" bind:value={imapPort} />
      </div>
    </div>
    <div class="field">
      <label for="mf-imap-pw">IMAP-Passwort (nur falls abweichend)</label>
      <input id="mf-imap-pw" type="password" bind:value={imapPassword} autocomplete="new-password" />
    </div>
    <div class="field">
      <label for="mf-rate">Höchstens Mails pro Stunde</label>
      <input id="mf-rate" type="number" min="1" max="200" bind:value={maxPerHour} />
      <div class="hint">Schützt vor Sperren durch den Mail-Anbieter.</div>
    </div>
  </details>

  {#if testResult}
    <div class={testResult.ok ? "notice" : "error"} role="status">{testResult.text}</div>
  {/if}

  <div class="actions">
    <button class="primary" type="submit" disabled={saving}>{saving ? "Speichert …" : submitLabel}</button>
    <button type="button" onclick={test} disabled={testing || !smtpHost}>{testing ? "Teste …" : "Verbindung testen"}</button>
  </div>
</form>

<style>
  details {
    margin: 0 0 14px;
  }
  summary {
    cursor: pointer;
    margin-bottom: 10px;
    font-family: var(--mono);
  }
</style>
