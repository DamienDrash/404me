<script lang="ts">
  // "Find leaks": three ways, the most private first (docs/LEAKS.md).
  // 1 domains matched on the device, 2 mailbox senders, 3 HIBP account search
  // with the person's own key after explicit consent.
  import { api } from "../../lib/api";
  import { app, attempt } from "../../lib/app.svelte";
  import { t } from "../../lib/i18n.svelte";
  import { ExternalLink, KeyRound, MailSearch, Search } from "../../lib/icons";
  import type { BreachListInfo, LeakCheck, Profile } from "../../lib/types";

  interface Props {
    info: BreachListInfo;
    profile: Profile;
    /** Called after a check found something or the HIBP key changed. */
    onchange: () => void;
  }
  let { info, profile, onchange }: Props = $props();

  const HIBP_KEY_URL = "https://haveibeenpwned.com/API/Key";
  const hasList = $derived(info.fetched_at !== null);

  let domains = $state("");
  let busy = $state<"" | "domains" | "mailbox" | "hibp" | "key">("");
  /** Result line per way, announced politely. */
  let result = $state<{ way: string; text: string } | null>(null);

  let consent = $state(false);
  let key = $state("");

  function summary(r: LeakCheck): string {
    const parts = [r.found.length ? t("leaks.result.new", { count: r.found.length }) : t("leaks.result.none")];
    if (r.known) parts.push(t("leaks.result.known", { count: r.known }));
    if (r.unknown_breaches.length) parts.push(t("leaks.result.unknown"));
    return parts.join(" · ");
  }

  async function run(way: "domains" | "mailbox" | "hibp", fn: () => Promise<LeakCheck>) {
    busy = way;
    result = null;
    const r = await attempt(fn);
    busy = "";
    if (r) {
      result = { way, text: summary(r) };
      onchange();
    }
  }

  function checkDomains(e: SubmitEvent) {
    e.preventDefault();
    const list = domains
      .split(/[\s,;]+/)
      .map((d) => d.trim())
      .filter(Boolean);
    if (!list.length) return;
    run("domains", () => api.checkLeaksByDomain(profile.id, list));
  }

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

  const open = (url: string) => attempt(() => api.openExternal(url));
</script>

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
          <p class="hint">
            {t("leaks.find.mailbox.noMail")}
            <button type="button" class="link" onclick={() => app.go({ name: "settings" })}>{t("leaks.find.mailbox.setup")}</button>
          </p>
        {:else if !hasList}
          <p class="hint">{t("leaks.find.needList")}</p>
        {/if}
      </div>
    </li>

    <!-- 3 · Have I Been Pwned, own key, explicit consent -->
    <li class="way">
      <div class="text">
        <p class="label"><span class="num" aria-hidden="true">03</span> {t("leaks.find.hibp.eyebrow")}</p>
        <h3 id="way-hibp">{t("leaks.find.hibp.title")}</h3>
        <p class="small muted">{t("leaks.find.hibp.text")}</p>
      </div>
      <div class="ctrl">
        {#if info.hibp_ready}
          {#if profile.emails.length}
            <p class="small sends">{t("leaks.find.hibp.sends")} <span class="mono">{profile.emails.join(" · ")}</span></p>
          {:else}
            <p class="hint">{t("leaks.find.hibp.noEmails")}</p>
          {/if}
          <div class="actions">
            <button
              type="button"
              disabled={!!busy || !profile.emails.length}
              onclick={() => run("hibp", () => api.checkLeaksHibp(profile.id))}
            >
              <Search size={16} aria-hidden="true" />{busy === "hibp" ? t("leaks.find.hibp.running") : t("leaks.find.hibp.button")}
            </button>
            <button type="button" class="ghost" disabled={!!busy} onclick={removeKey}>{t("leaks.find.hibp.remove")}</button>
          </div>
          <p class="hint">{t("leaks.find.hibp.ready")}</p>
        {:else}
          <form onsubmit={saveKey} aria-labelledby="way-hibp">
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
      </div>
    </li>
  </ol>

  <p class="result small" role="status" aria-live="polite">
    {#if result}<span class="badge done">{t(`leaks.find.${result.way}.title`)}</span> {result.text}{/if}
  </p>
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
  .consent p {
    margin: 0 0 8px;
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
  .result {
    margin: 4px 0 0;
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
