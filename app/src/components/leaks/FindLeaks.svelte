<script lang="ts">
  // "Find leaks": every way in one place, the most private first (docs/LEAKS.md).
  // 1 domains matched on the device, 2 mailbox senders, 3 Pwned Passwords
  // (k-anonymity), 4 HPI / Uni Bonn checkers answering by mail, 5 Have I Been
  // Pwned (free website and/or the person's own key), 6 XposedOrNot (opt-in).
  import { onDestroy } from "svelte";
  import { api } from "../../lib/api";
  import { app, attempt } from "../../lib/app.svelte";
  import { fmtDate } from "../../lib/format";
  import { t } from "../../lib/i18n.svelte";
  import { Bell, ClipboardPaste, ExternalLink, Inbox, KeyRound, Lock, MailSearch, Search, ShieldAlert } from "../../lib/icons";
  import type { BreachListInfo, ImportCandidate, LeakCheck, LeakSearchStatus, MailService, Profile } from "../../lib/types";
  import CopyField from "../CopyField.svelte";
  import ServiceReports from "./ServiceReports.svelte";
  import { MAX_POLLS, POLL_MS, SERVICE_NAMES, WAIT_MS } from "./services";

  interface Props {
    info: BreachListInfo;
    profile: Profile;
    /** Called after a check found something or a key or consent changed. */
    onchange: () => void;
  }
  let { info, profile, onchange }: Props = $props();

  const HIBP_KEY_URL = "https://haveibeenpwned.com/API/Key";
  const XON_PRIVACY_URL = "https://xposedornot.com/privacy";
  const hasList = $derived(info.fetched_at !== null);

  type Way = "domains" | "mailbox" | "password" | "services" | "hibp" | "xon";
  let busy = $state<"" | Way | "key" | "pickup" | "preview" | "import" | "xonConsent">("");
  /** Result line, shown (and announced politely) under the way it belongs to. */
  let result = $state<{ way: Way; text: string; tone: "done" | "attention" } | null>(null);

  // ------------------------------------------------------------ free search state
  let status = $state<LeakSearchStatus | null>(null);
  let statusFor = "";
  async function loadStatus() {
    const id = profile.id;
    const s = await attempt(() => api.leakSearchStatus(id));
    if (s && id === profile.id) status = s;
  }
  $effect(() => {
    if (profile.id !== statusFor) {
      statusFor = profile.id;
      status = null;
      candidates = null;
      result = null;
      polls = 0;
      loadStatus();
    }
  });

  function summary(r: LeakCheck): string {
    const parts = [r.found.length ? t("leaks.result.new", { count: r.found.length }) : t("leaks.result.none")];
    if (r.known) parts.push(t("leaks.result.known", { count: r.known }));
    if (r.unmatched?.length) parts.push(t("leaks.result.unmatched", { count: r.unmatched.length }));
    if (r.unknown_breaches.length) parts.push(t("leaks.result.unknown"));
    return parts.join(" · ");
  }
  const tone = (r: LeakCheck): "attention" | "done" => (r.found.length ? "attention" : "done");

  async function run(way: Way, fn: () => Promise<LeakCheck>) {
    busy = way;
    result = null;
    const r = await attempt(fn);
    busy = "";
    if (r) {
      result = { way, text: summary(r), tone: tone(r) };
      onchange();
    }
    loadStatus();
  }

  // ------------------------------------------------------------ 1 · domains
  let domains = $state("");
  function checkDomains(e: SubmitEvent) {
    e.preventDefault();
    const list = domains
      .split(/[\s,;]+/)
      .map((d) => d.trim())
      .filter(Boolean);
    if (!list.length) return;
    run("domains", () => api.checkLeaksByDomain(profile.id, list));
  }

  // ------------------------------------------------------------ 3 · password
  let password = $state("");
  async function checkPassword(e: SubmitEvent) {
    e.preventDefault();
    if (!password) return;
    busy = "password";
    result = null;
    const pw = password;
    try {
      const n = await attempt(() => api.checkPassword(pw));
      if (n !== undefined) {
        result = n
          ? { way: "password", text: t("leaks.find.password.found", { count: n }), tone: "attention" }
          : { way: "password", text: t("leaks.find.password.notFound"), tone: "done" };
      }
    } finally {
      password = "";
      busy = "";
    }
  }

  // ------------------------------------------------------------ 4 · services by mail
  const leave = () => ({
    // {host} is filled in by the app when the page tries to leave the service's site.
    question: t("leaks.find.services.leave", { host: "{host}" }),
    here: t("form.leave.here"),
    browser: t("form.leave.browser"),
    cancel: t("form.leave.cancel"),
  });
  const NAMES: Record<MailService | "hibp_search", string> = { ...SERVICE_NAMES, hibp_search: "Have I Been Pwned" };

  async function openService(service: MailService | "hibp_search") {
    const ok = await attempt(() => api.openLeakService(profile.id, service, t("form.windowTitle", { name: NAMES[service] }), leave()));
    if (ok !== undefined && service !== "hibp_search") {
      polls = 0;
      await loadStatus();
    }
  }

  /** The service whose result mail is awaited (opened in the last 30 minutes, no newer result yet). */
  const waitingFor = $derived.by((): MailService | null => {
    if (!status) return null;
    const now = Date.now();
    for (const [s, at] of status.opened) {
      // HIBP's notifications only come with a new leak, so there is nothing to wait for.
      if (s === "hibp_notify") continue;
      const since = Date.parse(at);
      if (!(now - since < WAIT_MS)) continue;
      if (!status.reports.some((r) => r.service === s && Date.parse(r.received_at) > since)) return s;
    }
    return null;
  });
  let polls = $state(0);
  const polling = $derived(!!waitingFor && !!status?.can_pick_up && polls < MAX_POLLS);

  async function pickUp(quiet = false) {
    if (!quiet) {
      busy = "pickup";
      result = null;
    }
    let r;
    if (quiet) {
      // Automatic pickups stay silent on errors; the button shows them.
      r = await api.pickUpLeakResults(profile.id).catch(() => undefined);
    } else {
      r = await attempt(() => api.pickUpLeakResults(profile.id));
      busy = "";
    }
    if (r && (!quiet || r.reports.length)) {
      const mails = t("leaks.find.services.mails", { count: r.reports.length });
      result = { way: "services", text: `${mails} · ${summary(r.check)}`, tone: tone(r.check) };
      if (r.reports.length) onchange();
    }
    await loadStatus();
  }

  let timer: ReturnType<typeof setInterval> | undefined;
  $effect(() => {
    if (!polling) return;
    timer = setInterval(() => {
      if (busy) return;
      polls += 1;
      pickUp(true);
    }, POLL_MS);
    return () => clearInterval(timer);
  });
  onDestroy(() => clearInterval(timer));

  // ------------------------------------------------------------ 5 · Have I Been Pwned
  let pasted = $state("");
  let candidates = $state<ImportCandidate[] | null>(null);
  let picked = $state<string[]>([]);
  let importEmail = $state("");
  $effect(() => {
    if (!profile.emails.includes(importEmail)) importEmail = profile.emails[0] ?? "";
  });

  async function preview(e: SubmitEvent) {
    e.preventDefault();
    if (!pasted.trim()) return;
    busy = "preview";
    const c = await attempt(() => api.leakImportPreview(pasted));
    busy = "";
    if (c) {
      candidates = c;
      picked = c.map((x) => x.breach);
    }
  }

  async function importPicked(e: SubmitEvent) {
    e.preventDefault();
    if (!picked.length || !importEmail) return;
    busy = "import";
    result = null;
    const breaches = [...picked];
    const r = await attempt(() => api.importLeaks(profile.id, importEmail, breaches));
    busy = "";
    if (r) {
      result = { way: "hibp", text: summary(r), tone: tone(r) };
      candidates = null;
      picked = [];
      pasted = "";
      onchange();
    }
  }

  let consent = $state(false);
  let key = $state("");

  async function saveKey(e: SubmitEvent) {
    e.preventDefault();
    if (!consent || !key.trim()) return;
    busy = "key";
    const ok = await attempt(() => api.setHibpKey(key.trim(), consent), t("leaks.find.hibp.saved"));
    busy = "";
    if (ok !== undefined) {
      key = "";
      consent = false;
      onchange();
    }
  }

  async function removeKey() {
    busy = "key";
    const ok = await attempt(() => api.removeHibpKey(), t("leaks.find.hibp.removed"));
    busy = "";
    if (ok !== undefined) onchange();
  }

  // ------------------------------------------------------------ 6 · XposedOrNot
  let xonAgree = $state(false);
  async function setXon(on: boolean) {
    busy = "xonConsent";
    const ok = await attempt(() => api.setXonConsent(on), t(on ? "leaks.find.xon.enabled" : "leaks.find.xon.withdrawn"));
    busy = "";
    if (ok !== undefined) {
      xonAgree = false;
      if (result?.way === "xon") result = null;
      await loadStatus();
      onchange();
    }
  }
  function enableXon(e: SubmitEvent) {
    e.preventDefault();
    if (xonAgree) setXon(true);
  }

  const open = (url: string) => attempt(() => api.openExternal(url));
  const sends = $derived(profile.emails.join(" · "));
</script>

{#snippet resultLine(way: Way)}
  <p class="result small" role="status" aria-live="polite">
    {#if result?.way === way}<span class="badge {result.tone}">{t(`leaks.find.${way}.title`)}</span> <span>{result.text}</span>{/if}
  </p>
{/snippet}

{#snippet mailHint(text: string)}
  <p class="hint">
    {text}
    <button type="button" class="link" onclick={() => app.go({ name: "settings" })}>{t("leaks.find.mailbox.setup")}</button>
  </p>
{/snippet}

<section class="card find" aria-labelledby="find-h">
  <div class="card-head">
    <h2 id="find-h">{t("leaks.find.title")}</h2>
    <span class="label">{t("leaks.find.order")}</span>
  </div>

  <ol class="ways">
    <!-- 1 · on this device -->
    <li class="way">
      <div class="text">
        <p class="label"><span class="num" aria-hidden="true">01</span> {t("leaks.find.domains.eyebrow")}</p>
        <h3 id="way-domains">{t("leaks.find.domains.title")}</h3>
        <p class="small muted">{t("leaks.find.domains.text")}</p>
      </div>
      <form class="ctrl" onsubmit={checkDomains} aria-labelledby="way-domains">
        <label for="leak-domains">{t("leaks.find.domains.label")}</label>
        <textarea id="leak-domains" rows="3" bind:value={domains} placeholder="adobe.com, shop.example" spellcheck="false" autocapitalize="off"></textarea>
        <div class="actions">
          <button type="submit" disabled={!hasList || !!busy || !domains.trim()}>
            <Search size={16} aria-hidden="true" />{busy === "domains" ? t("leaks.find.running") : t("leaks.find.domains.button")}
          </button>
        </div>
        {#if !hasList}<p class="hint">{t("leaks.find.needList")}</p>{/if}
        {@render resultLine("domains")}
      </form>
    </li>

    <!-- 2 · mailbox senders -->
    <li class="way">
      <div class="text">
        <p class="label"><span class="num" aria-hidden="true">02</span> {t("leaks.find.mailbox.eyebrow")}</p>
        <h3>{t("leaks.find.mailbox.title")}</h3>
        <p class="small muted">{t("leaks.find.mailbox.text")}</p>
      </div>
      <div class="ctrl">
        <div class="actions">
          <button
            type="button"
            disabled={!hasList || !!busy || !app.status?.mail_configured}
            onclick={() => run("mailbox", () => api.scanMailboxLeaks(profile.id))}
          >
            <MailSearch size={16} aria-hidden="true" />{busy === "mailbox" ? t("leaks.find.running") : t("leaks.find.mailbox.button")}
          </button>
        </div>
        {#if !app.status?.mail_configured}
          {@render mailHint(t("leaks.find.mailbox.noMail"))}
        {:else if !hasList}
          <p class="hint">{t("leaks.find.needList")}</p>
        {/if}
        {@render resultLine("mailbox")}
      </div>
    </li>

    <!-- 3 · Pwned Passwords: only 5 hash characters leave the device -->
    <li class="way">
      <div class="text">
        <p class="label"><span class="num" aria-hidden="true">03</span> {t("leaks.find.password.eyebrow")}</p>
        <h3 id="way-password">{t("leaks.find.password.title")}</h3>
        <p class="small muted">{t("leaks.find.password.text")}</p>
      </div>
      <form class="ctrl" onsubmit={checkPassword} aria-labelledby="way-password">
        <label for="leak-password">{t("leaks.find.password.label")}</label>
        <input id="leak-password" type="password" bind:value={password} autocomplete="off" spellcheck="false" autocapitalize="off" disabled={busy === "password"} />
        <div class="actions">
          <button type="submit" disabled={!!busy || !password}>
            <Lock size={16} aria-hidden="true" />{busy === "password" ? t("leaks.find.running") : t("leaks.find.password.button")}
          </button>
        </div>
        <p class="hint">{t("leaks.find.password.hint")}</p>
        {@render resultLine("password")}
      </form>
    </li>

    <!-- 4 · HPI and Uni Bonn: the person submits the service's own page, the result comes by mail -->
    <li class="way">
      <div class="text">
        <p class="label"><span class="num" aria-hidden="true">04</span> {t("leaks.find.services.eyebrow")}</p>
        <h3 id="way-services">{t("leaks.find.services.title")}</h3>
        <p class="small muted">{t("leaks.find.services.text")}</p>
        <p class="small muted">{t("leaks.find.services.privacy")}</p>
      </div>
      <div class="ctrl" role="group" aria-labelledby="way-services">
        {#if profile.emails.length}
          <p class="small step"><span class="num mono" aria-hidden="true">1</span> {t("leaks.find.services.copyHint")}</p>
          <div class="addresses">
            {#each [...new Set(profile.emails)] as email (email)}
              <CopyField label={t("leaks.find.services.address")} value={email} />
            {/each}
          </div>
          <p class="small step"><span class="num mono" aria-hidden="true">2</span> {t("leaks.find.services.openHint")}</p>
          <div class="actions">
            <button type="button" disabled={!!busy} onclick={() => openService("hpi")}>
              <ExternalLink size={16} aria-hidden="true" />{t("leaks.find.services.openHpi")}
            </button>
            <button type="button" disabled={!!busy} onclick={() => openService("uni_bonn")}>
              <ExternalLink size={16} aria-hidden="true" />{t("leaks.find.services.openBonn")}
            </button>
          </div>
          <p class="hint">{t("leaks.find.services.selfSubmit")} {t("leaks.find.services.weekly")}</p>
          <p class="small step"><span class="num mono" aria-hidden="true">3</span> {t("leaks.find.services.pickHint")}</p>
          <div class="actions">
            <button type="button" disabled={!!busy || !status?.can_pick_up} onclick={() => pickUp()}>
              <Inbox size={16} aria-hidden="true" />{busy === "pickup" ? t("leaks.find.running") : t("leaks.find.services.pickUp")}
            </button>
          </div>
          {#if status && !status.can_pick_up}
            {@render mailHint(t("leaks.find.services.needImap"))}
          {:else if polling && waitingFor}
            <p class="waiting small" aria-live="polite">
              <span class="cursor">{t("leaks.find.services.waiting", { service: SERVICE_NAMES[waitingFor] })}</span>
              <span class="hint">{t("leaks.find.services.waitingHint")}</span>
            </p>
          {/if}
          {@render resultLine("services")}
          <div class="notify">
            <p class="small muted">{t("leaks.find.services.notifyText")}</p>
            <button type="button" class="link" disabled={!!busy} onclick={() => openService("hibp_notify")}>
              <Bell size={14} aria-hidden="true" />{t("leaks.find.services.notifyButton")}
            </button>
          </div>
        {:else}
          <p class="hint">{t("leaks.find.hibp.noEmails")}</p>
        {/if}
        {#if status}<ServiceReports reports={status.reports} />{/if}
      </div>
    </li>

    <!-- 5 · Have I Been Pwned: free website and/or own key with explicit consent -->
    <li class="way">
      <div class="text">
        <p class="label"><span class="num" aria-hidden="true">05</span> {t("leaks.find.hibp.eyebrow")}</p>
        <h3 id="way-hibp">{t("leaks.find.hibp.title")}</h3>
        <p class="small muted">{t("leaks.find.hibp.text")}</p>
        <p class="small muted">{t("leaks.find.hibp.both")}</p>
      </div>
      <div class="ctrl">
        <section class="route" aria-labelledby="hibp-free-h">
          <p id="hibp-free-h" class="label">{t("leaks.find.hibp.freeLabel")}</p>
          <p class="small">{t("leaks.find.hibp.freeText")}</p>
          <div class="actions">
            <button type="button" disabled={!!busy} onclick={() => openService("hibp_search")}>
              <ExternalLink size={16} aria-hidden="true" />{t("leaks.find.hibp.openSearch")}
            </button>
          </div>
          <form onsubmit={preview} class="spaced">
            <label for="hibp-paste">{t("leaks.find.hibp.pasteLabel")}</label>
            <textarea id="hibp-paste" rows="4" bind:value={pasted} spellcheck="false" maxlength="200000"></textarea>
            <div class="actions">
              <button type="submit" disabled={!hasList || !!busy || !pasted.trim()}>
                <ClipboardPaste size={16} aria-hidden="true" />{busy === "preview" ? t("leaks.find.running") : t("leaks.find.hibp.findText")}
              </button>
            </div>
            {#if !hasList}<p class="hint">{t("leaks.find.needList")}</p>{/if}
          </form>
          {#if candidates}
            {#if candidates.length}
              <form onsubmit={importPicked} class="spaced">
                <fieldset class="cands">
                  <legend>{t("leaks.find.hibp.candidates", { count: candidates.length })}</legend>
                  <p class="hint cands-hint">{t("leaks.find.hibp.candidatesHint")}</p>
                  {#each candidates as c (c.breach)}
                    <label class="check">
                      <input type="checkbox" value={c.breach} bind:group={picked} />
                      <span>
                        <span class="c-title">{c.title}</span>
                        <span class="c-meta mono">{[c.domain, c.breach_date ? fmtDate(c.breach_date) : null].filter(Boolean).join(" · ") || "–"}</span>
                      </span>
                    </label>
                  {/each}
                </fieldset>
                {#if profile.emails.length}
                  <label for="hibp-import-email">{t("leaks.find.hibp.forAddress")}</label>
                  <select id="hibp-import-email" bind:value={importEmail}>
                    {#each [...new Set(profile.emails)] as email (email)}<option value={email}>{email}</option>{/each}
                  </select>
                {:else}
                  <p class="hint">{t("leaks.find.hibp.noEmails")}</p>
                {/if}
                <div class="actions">
                  <button type="submit" disabled={!!busy || !picked.length || !importEmail}>
                    {busy === "import" ? t("leaks.find.running") : t("leaks.find.hibp.add", { count: picked.length })}
                  </button>
                  <button type="button" class="ghost" disabled={!!busy} onclick={() => (candidates = null)}>{t("common.cancel")}</button>
                </div>
              </form>
            {:else}
              <p class="hint" role="status">{t("leaks.find.hibp.noCandidates")}</p>
            {/if}
          {/if}
        </section>

        <p class="or label" aria-hidden="true"><span>{t("leaks.find.hibp.or")}</span></p>

        <section class="route" aria-labelledby="hibp-key-h">
          <p id="hibp-key-h" class="label">{t("leaks.find.hibp.keyRoute")}</p>
          {#if info.hibp_ready}
            {#if profile.emails.length}
              <p class="small sends">{t("leaks.find.hibp.sends")} <span class="mono">{sends}</span></p>
            {:else}
              <p class="hint">{t("leaks.find.hibp.noEmails")}</p>
            {/if}
            <div class="actions">
              <button type="button" disabled={!!busy || !profile.emails.length} onclick={() => run("hibp", () => api.checkLeaksHibp(profile.id))}>
                <Search size={16} aria-hidden="true" />{busy === "hibp" ? t("leaks.find.hibp.running") : t("leaks.find.hibp.button")}
              </button>
              <button type="button" class="ghost" disabled={!!busy} onclick={removeKey}>{t("leaks.find.hibp.remove")}</button>
            </div>
            <p class="hint">{t("leaks.find.hibp.ready")}</p>
          {:else}
            <form onsubmit={saveKey} aria-labelledby="hibp-key-h">
              <div class="consent" role="group" aria-labelledby="hibp-consent-h">
                <p id="hibp-consent-h" class="label">{t("leaks.find.hibp.consentTitle")}</p>
                <p class="small">{t("leaks.find.hibp.consentText")}</p>
                <p class="small">
                  {t("leaks.find.hibp.keyNeeded")}
                  <button type="button" class="link" onclick={() => open(HIBP_KEY_URL)}>
                    haveibeenpwned.com/API/Key<ExternalLink size={12} aria-hidden="true" />
                  </button>
                </p>
                <label class="check">
                  <input type="checkbox" bind:checked={consent} />
                  <span>{t("leaks.find.hibp.consentCheck")}</span>
                </label>
              </div>
              <label for="hibp-key">{t("leaks.find.hibp.keyLabel")}</label>
              <input id="hibp-key" type="password" bind:value={key} autocomplete="off" spellcheck="false" disabled={!consent} />
              <div class="actions spaced">
                <button type="submit" disabled={!consent || !key.trim() || !!busy}>
                  <KeyRound size={16} aria-hidden="true" />{t("leaks.find.hibp.save")}
                </button>
              </div>
            </form>
          {/if}
        </section>
        {@render resultLine("hibp")}
      </div>
    </li>

    <!-- 6 · XposedOrNot: opt-in, sends the address in plain text -->
    <li class="way">
      <div class="text">
        <p class="label"><span class="num" aria-hidden="true">06</span> {t("leaks.find.xon.eyebrow")}</p>
        <h3 id="way-xon">{t("leaks.find.xon.title")}</h3>
        <p class="small muted">{t("leaks.find.xon.text")}</p>
      </div>
      <div class="ctrl">
        {#if status?.xon_ready}
          {#if profile.emails.length}
            <p class="small sends">{t("leaks.find.xon.sends")} <span class="mono">{sends}</span></p>
          {:else}
            <p class="hint">{t("leaks.find.hibp.noEmails")}</p>
          {/if}
          <div class="actions">
            <button type="button" disabled={!hasList || !!busy || !profile.emails.length} onclick={() => run("xon", () => api.checkLeaksXon(profile.id))}>
              <Search size={16} aria-hidden="true" />{busy === "xon" ? t("leaks.find.hibp.running") : t("leaks.find.xon.button")}
            </button>
            <button type="button" class="ghost" disabled={!!busy} onclick={() => setXon(false)}>{t("leaks.find.xon.withdraw")}</button>
          </div>
          {#if !hasList}<p class="hint">{t("leaks.find.needList")}</p>{/if}
          <p class="hint">{t("leaks.find.xon.limit")}</p>
        {:else if status}
          <form onsubmit={enableXon} aria-labelledby="way-xon">
            <div class="consent warn" role="group" aria-labelledby="xon-warn-h">
              <p id="xon-warn-h" class="label warn-h"><ShieldAlert size={14} aria-hidden="true" />{t("leaks.find.xon.warnTitle")}</p>
              <ul class="small">
                <li>{t("leaks.find.xon.warnPlain")}</li>
                <li>{t("leaks.find.xon.warnCountry")}</li>
                <li>{t("leaks.find.xon.limit")}</li>
              </ul>
              <p class="small">
                <button type="button" class="link" onclick={() => open(XON_PRIVACY_URL)}>
                  {t("leaks.find.xon.privacy")}<ExternalLink size={12} aria-hidden="true" />
                </button>
              </p>
              <label class="check">
                <input type="checkbox" bind:checked={xonAgree} />
                <span>{t("leaks.find.xon.consentCheck")}</span>
              </label>
            </div>
            <div class="actions">
              <button type="submit" disabled={!xonAgree || !!busy}>{t("leaks.find.xon.enable")}</button>
            </div>
          </form>
        {/if}
        {@render resultLine("xon")}
      </div>
    </li>
  </ol>
</section>

<style>
  .find {
    container-type: inline-size;
  }
  .ways {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .way {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.15fr);
    gap: 12px 28px;
    padding: 18px 0;
    border-top: 1px solid var(--line);
  }
  .way:first-child {
    border-top: none;
    padding-top: 4px;
  }
  @container (max-width: 640px) {
    .way {
      grid-template-columns: 1fr;
    }
  }
  .text p {
    margin: 0;
  }
  .text p + p {
    margin-top: 8px;
  }
  .text .label {
    display: flex;
    gap: 8px;
    align-items: baseline;
  }
  .num {
    color: var(--ink);
  }
  h3 {
    margin: 4px 0 6px;
    font-size: 15px;
    font-weight: 600;
  }
  .ctrl {
    min-width: 0;
  }
  .ctrl textarea {
    min-height: 64px;
    font-family: var(--mono);
    font-size: 13px;
  }
  .ctrl .actions {
    margin-top: 10px;
  }
  .consent {
    border-left: 3px solid var(--lime);
    padding: 2px 0 2px 14px;
    margin-bottom: 14px;
  }
  .consent.warn {
    border-left-color: var(--danger);
  }
  .consent p {
    margin: 0 0 8px;
  }
  .consent ul {
    margin: 0 0 8px;
    padding-left: 18px;
  }
  .consent li + li {
    margin-top: 4px;
  }
  .warn-h {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--danger);
  }
  .consent .check {
    margin-top: 10px;
  }
  .sends {
    margin: 0;
    word-break: break-word;
  }
  .spaced {
    margin-top: 10px;
  }
  button.link {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .step {
    display: flex;
    gap: 8px;
    align-items: baseline;
    margin: 14px 0 4px;
  }
  .step:first-child {
    margin-top: 0;
  }
  .step .num {
    font-size: 11px;
    color: var(--muted);
  }
  .addresses {
    margin-bottom: 4px;
  }
  .waiting {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin: 10px 0 0;
  }
  .waiting .hint {
    margin: 0;
  }
  .notify {
    margin-top: 14px;
    padding-top: 12px;
    border-top: 1px dotted var(--line-strong);
  }
  .notify p {
    margin: 0 0 4px;
  }
  .route p {
    margin: 0 0 6px;
  }
  .route .label {
    margin-bottom: 6px;
  }
  .or {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 18px 0;
  }
  .or::before,
  .or::after {
    content: "";
    flex: 1;
    height: 1px;
    background: var(--line);
  }
  .cands {
    margin: 0 0 12px;
    max-height: 260px;
    overflow-y: auto;
  }
  .cands-hint {
    margin: 0 0 10px;
  }
  .cands .check + .check {
    margin-top: 8px;
  }
  .cands .check > span {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .c-title {
    word-break: break-word;
  }
  .c-meta {
    font-size: 12px;
    color: var(--muted);
  }
  .result {
    margin: 10px 0 0;
    min-height: 1.4em;
    display: flex;
    gap: 8px;
    align-items: center;
    flex-wrap: wrap;
  }
  .result:empty {
    display: none;
  }
</style>
