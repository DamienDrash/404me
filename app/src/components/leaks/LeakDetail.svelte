<script lang="ts">
  // Detail of one leak (docs/DESIGN-LANGUAGE.md §6.5 detail view): what leaked,
  // the recommended steps as a checklist, whom to write to, and the letters.
  // Step titles, help texts and data classes come translated from the core.
  import { api } from "../../lib/api";
  import { app, attempt } from "../../lib/app.svelte";
  import { fmtDate, fmtRelative, statusLabel } from "../../lib/format";
  import { i18n, t } from "../../lib/i18n.svelte";
  import { ExternalLink, FilePlus } from "../../lib/icons";
  import type { BreachListInfo, Controller, LeakState, LeakView, StepView } from "../../lib/types";
  import StatusBadge from "../StatusBadge.svelte";
  import Attribution from "./Attribution.svelte";

  interface Props {
    view: LeakView;
    info: BreachListInfo;
    /** Reload after a change. */
    onchange: () => Promise<void>;
  }
  let { view, info, onchange }: Props = $props();

  const leak = $derived(view.leak);
  const profile = $derived(app.profiles.find((p) => p.id === leak.profile_id));
  const sent = $derived(!!view.case?.case.sent_at);
  const numbers = $derived(new Intl.NumberFormat(i18n.locale));

  let busy = $state(false);
  async function act<T>(fn: () => Promise<T>, msg?: string): Promise<T | undefined> {
    busy = true;
    const r = await attempt(fn, msg);
    busy = false;
    if (r !== undefined) await onchange();
    return r;
  }

  // ---------------------------------------------------------------- steps
  const groups = $derived(
    (["protect", "rights"] as const)
      .map((g) => ({ id: g, steps: view.steps.filter((s) => s.group === g) }))
      .filter((g) => g.steps.length),
  );
  /** Optimistic state of boxes being saved: the box changes at once, the reload settles it. */
  let pending = $state<Record<string, boolean>>({});
  const isDone = (s: StepView) => pending[s.key] ?? s.done;
  const doneCount = $derived(view.steps.filter(isDone).length);
  async function toggle(s: StepView, done: boolean) {
    pending[s.key] = done;
    await attempt(() => api.setLeakStep(leak.id, s.key, done));
    await onchange();
    delete pending[s.key];
  }

  // ---------------------------------------------------------------- controller
  let form = $state<{ name: string; email: string; postal: string; country: string }>({ name: "", email: "", postal: "", country: "" });
  let formFor = "";
  $effect.pre(() => {
    // Fill the form when another leak is shown (not on every reload of the same leak).
    if (formFor === leak.id) return;
    formFor = leak.id;
    const c = view.controller;
    form = { name: c?.name ?? "", email: c?.email ?? "", postal: c?.postal ?? "", country: c?.country ?? "" };
  });
  async function saveController(e: SubmitEvent) {
    e.preventDefault();
    const c: Controller = {
      name: form.name,
      email: form.email.trim() || null,
      postal: form.postal.trim() || null,
      country: form.country.trim() || null,
    };
    await act(() => api.setLeakController(leak.id, c), t("leaks.controller.saved"));
  }
  const siteUrl = $derived(view.domain ? `https://${view.domain}` : "");

  // ---------------------------------------------------------------- letters
  let withErasure = $state(false);
  let amount = $state("");
  let impact = $state("");
  async function draftRequest() {
    const r = await act(() => api.draftLeakRequest(leak.id, withErasure), t("leaks.letters.requestDrafted"));
    if (r) app.go({ name: "case", id: r.id });
  }
  async function draftDamages(e: SubmitEvent) {
    e.preventDefault();
    const n = amount.trim() ? Math.round(Number(amount)) : null;
    if (n !== null && !(n > 0)) {
      app.toast(t("errors.amountZero"), "error");
      return;
    }
    const r = await act(() => api.draftLeakDamages(leak.id, n, impact.trim() || null), t("leaks.letters.damagesDrafted"));
    if (r) app.go({ name: "case", id: r.id });
  }
  async function draftComplaint() {
    const caseId = view.case?.case.id;
    if (!caseId) return;
    const r = await act(() => api.draftComplaint(caseId, "breach"), t("leaks.letters.complaintDrafted"));
    if (r) app.go({ name: "case", id: r.id });
  }
  /** Why the damages claim is not possible yet (first reason that applies). */
  const damagesWhy = $derived(
    profile?.agent ? "agent" : !leak.confirmed ? "notConfirmed" : !view.case ? "noRequest" : !sent ? "notSent" : null,
  );

  async function setState(s: LeakState) {
    await act(() => api.setLeakState(leak.id, s), t(`leaks.stateSaved.${s}`));
  }

  const open = (url: string) => attempt(() => api.openExternal(url));
</script>

<p class="crumb"><button class="link back" onclick={() => app.go({ name: "leaks" })}>404ME / {t("leaks.title")}</button></p>
<div class="meta-row">
  <span class="chip">{leak.breach}</span>
  <span class="badge" class:attention={leak.state === "open"} class:done={leak.state === "done"} class:plain={leak.state === "dismissed"}>
    {t(`leaks.state.${leak.state}`)}
  </span>
  <span class="when mono">{t("leaks.detail.found", { when: fmtRelative(leak.found_at) })}</span>
</div>
<header class="head">
  <h1 tabindex="-1">{view.title}</h1>
  <p class="muted">
    {#if leak.confirmed}<span class="conf yes">{t("leaks.confirmed")}</span>{:else}<span class="conf">{t("leaks.account")}</span>{/if}
    · <span class="mono small">{view.breach_date ? fmtDate(view.breach_date) : "–"}</span>
    {#if profile} · {profile.full_name}{/if}
  </p>
</header>

<div class="cols">
  <div class="main">
    {#if view.unknown}
      <div class="notice warn" role="note"><p>{t("leaks.unknownLeak")}</p></div>
    {/if}
    {#if view.flags.length}
      <ul class="flags" aria-label={t("leaks.detail.flags")}>
        {#each view.flags as f (f)}<li class="badge" class:danger={f === "sensitive" || f === "fabricated"}>{t(`leaks.flag.${f}`)}</li>{/each}
      </ul>
    {/if}

    <section aria-labelledby="what-h">
      <h2 id="what-h">{t("leaks.detail.whatLeaked")}</h2>
      {#if view.data_classes.length}
        <ul class="classes">
          {#each view.data_classes as c (c)}<li class="dc">{c}</li>{/each}
        </ul>
      {:else}
        <p class="muted small">–</p>
      {/if}
    </section>

    {#if view.description}
      <section aria-labelledby="desc-h">
        <div class="sec-head">
          <h2 id="desc-h">{t("leaks.detail.description")}</h2>
          <span class="label" lang="en">EN</span>
        </div>
        <blockquote class="card desc" lang="en" cite={view.url}>
          <p>{view.description}</p>
        </blockquote>
        <p class="small muted">
          {t("leaks.detail.descriptionNote")}
          <button type="button" class="link" onclick={() => open(view.url)}>{t("leaks.detail.hibpPage")}<ExternalLink size={12} aria-hidden="true" /></button>
        </p>
      </section>
    {/if}

    <section aria-labelledby="steps-h">
      <div class="sec-head">
        <h2 id="steps-h">{t("leaks.detail.steps")}</h2>
        <span class="label">{t("leaks.detail.progress", { done: doneCount, total: view.steps.length })}</span>
      </div>
      {#each groups as g (g.id)}
        <fieldset class="card steps">
          <legend>{t(`leaks.detail.group.${g.id}`)}</legend>
          <ul>
            {#each g.steps as s, i (s.key)}
              <li class="enter" class:done={isDone(s)} style:--i={i}>
                <label class="step">
                  <input type="checkbox" checked={isDone(s)} onchange={(e) => toggle(s, e.currentTarget.checked)} aria-describedby="help-{s.key}" />
                  <span class="st">{s.title}</span>
                </label>
                <p id="help-{s.key}" class="small muted help">{s.help}</p>
              </li>
            {/each}
          </ul>
        </fieldset>
      {/each}
    </section>

    <!-- Your rights: whom to write to, and the letters. -->
    {#if !view.can_write}
      <div class="notice small" role="note"><p>{t("leaks.controller.noCompany")}</p></div>
    {:else}
      <div class="rights">
      <section class="card" aria-labelledby="ctrl-h">
        <h2 id="ctrl-h" class="first">{t("leaks.controller.title")}</h2>
        <p class="small muted">
          {t("leaks.controller.hint")}
          {#if siteUrl}
            <button type="button" class="link" onclick={() => open(siteUrl)}>{t("leaks.controller.openSite", { domain: view.domain })}<ExternalLink size={12} aria-hidden="true" /></button>
          {/if}
        </p>
        <form onsubmit={saveController}>
          <div class="field">
            <label for="c-name">{t("leaks.controller.name")}</label>
            <input id="c-name" type="text" bind:value={form.name} required minlength="2" autocomplete="organization" />
          </div>
          <div class="field">
            <label for="c-email">{t("leaks.controller.email")}</label>
            <input id="c-email" type="email" bind:value={form.email} autocomplete="off" aria-describedby="c-contact-hint" />
          </div>
          <div class="field">
            <label for="c-postal">{t("leaks.controller.postal")}</label>
            <textarea id="c-postal" rows="2" bind:value={form.postal} aria-describedby="c-contact-hint"></textarea>
            <p id="c-contact-hint" class="hint">{t("leaks.controller.contactHint")}</p>
          </div>
          <div class="field">
            <label for="c-country">{t("leaks.controller.country")}</label>
            <input id="c-country" class="narrow mono" type="text" bind:value={form.country} maxlength="2" autocomplete="off" spellcheck="false" />
          </div>
          <button type="submit" disabled={busy || form.name.trim().length < 2}>{t("common.save")}</button>
        </form>
      </section>

      <section class="card" aria-labelledby="letters-h">
        <h2 id="letters-h" class="first">{t("leaks.letters.title")}</h2>

        <!-- Access request -->
        <div class="letter">
          <h3>{t("leaks.letters.request")}</h3>
          {#if view.case}
            <p class="small case-line">
              <span class="chip">{view.case.case.reference}</span>
              <StatusBadge status={view.case.case.status} />
            </p>
            <button type="button" onclick={() => app.go({ name: "case", id: view.case!.case.id })}>{t("leaks.letters.openCase")} →</button>
          {:else}
            <p class="small muted">{t("leaks.letters.requestText")}</p>
            <label class="check small">
              <input type="checkbox" bind:checked={withErasure} />
              <span>{t("leaks.letters.erasure")}</span>
            </label>
            <button type="button" class="primary" disabled={busy || !view.controller} onclick={draftRequest}>
              <FilePlus size={16} aria-hidden="true" />{t("leaks.letters.requestButton")}
            </button>
            {#if !view.controller}<p class="hint">{t("leaks.letters.needController")}</p>{/if}
          {/if}
        </div>

        <!-- Damages claim -->
        <div class="letter">
          <h3>{t("leaks.letters.damages")}</h3>
          <p class="small muted">{t("leaks.letters.damagesText")}</p>
          {#if view.can_claim_damages}
            <form onsubmit={draftDamages}>
              <div class="field">
                <label for="d-amount">{t("leaks.letters.amount")}</label>
                <input id="d-amount" class="narrow mono" type="number" min="1" step="1" inputmode="numeric" bind:value={amount} aria-describedby="d-amount-hint" />
                <p id="d-amount-hint" class="hint">{t("leaks.letters.amountHint")}</p>
              </div>
              <div class="field">
                <label for="d-impact">{t("leaks.letters.impact")}</label>
                <textarea id="d-impact" rows="3" maxlength="2000" bind:value={impact} aria-describedby="d-impact-hint"></textarea>
                <p id="d-impact-hint" class="hint">{t("leaks.letters.impactHint")} <span class="mono">{impact.length} / 2000</span></p>
              </div>
              <button type="submit" disabled={busy}>{t("leaks.letters.damagesButton")}</button>
            </form>
          {:else if damagesWhy}
            <p class="why small"><span class="dot" aria-hidden="true"></span>{t(`leaks.letters.why.${damagesWhy}`)}</p>
          {/if}
        </div>

        <!-- Complaint -->
        <div class="letter">
          <h3>{t("leaks.letters.complaint")}</h3>
          <p class="small muted">{t("leaks.letters.complaintText")}</p>
          {#if view.can_complain}
            <button type="button" disabled={busy} onclick={draftComplaint}>{t("leaks.letters.complaintButton")}</button>
          {:else}
            <p class="why small"><span class="dot" aria-hidden="true"></span>{t("leaks.letters.complaintWhy")}</p>
          {/if}
        </div>
      </section>
      </div>
    {/if}

    <Attribution {info} />
  </div>

  <aside class="side">
    <section class="card" aria-labelledby="facts-h">
      <h2 id="facts-h" class="first">{t("leaks.detail.facts")}</h2>
      <dl class="kv">
        <dt>{t("leaks.detail.date")}</dt><dd>{view.breach_date ? fmtDate(view.breach_date) : "–"}</dd>
        <dt>{t("leaks.detail.accounts")}</dt><dd>{view.pwn_count ? numbers.format(view.pwn_count) : "–"}</dd>
        <dt>{t("leaks.detail.domain")}</dt><dd>{view.domain || "–"}</dd>
        <dt>{t("leaks.detail.via")}</dt><dd class="sans">{t(`leaks.source.${leak.source}`)}</dd>
        <dt>{t("leaks.detail.matched")}</dt><dd>{leak.matched}</dd>
        <dt>{t("leaks.detail.foundAt")}</dt><dd>{fmtDate(leak.found_at)}</dd>
      </dl>
    </section>

    <section class="card" aria-labelledby="state-h">
      <h2 id="state-h" class="first">{t("leaks.detail.state")}</h2>
      {#if !leak.confirmed}
        <p class="small muted">{t("leaks.confirm.text")}</p>
        <button type="button" class="wide" disabled={busy} onclick={() => act(() => api.confirmLeak(leak.id), t("leaks.confirm.done"))}>
          {t("leaks.confirm.button")}
        </button>
        <hr />
      {:else}
        <p class="small"><span class="badge done">{t("leaks.confirmed")}</span></p>
      {/if}
      <div class="stack" role="group" aria-label={t("leaks.detail.state")}>
        {#if leak.state === "open"}
          <button type="button" disabled={busy} onclick={() => setState("done")}>{t("leaks.stateBtn.done")}</button>
          <button type="button" class="ghost" disabled={busy} onclick={() => setState("dismissed")}>{t("leaks.stateBtn.dismissed")}</button>
        {:else}
          <button type="button" disabled={busy} onclick={() => setState("open")}>{t("leaks.stateBtn.reopen")}</button>
        {/if}
      </div>
      {#if view.case}
        <p class="small muted next">{t("leaks.detail.caseState", { status: statusLabel(view.case.case.status) })}</p>
      {/if}
    </section>
  </aside>
</div>

<style>
  .crumb {
    margin: 0 0 14px;
  }
  .back {
    text-decoration: none;
    color: var(--muted);
  }
  .meta-row {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 14px;
    flex-wrap: wrap;
  }
  .when {
    margin-left: auto;
    font-size: 12px;
    color: var(--muted);
  }
  .head {
    margin-bottom: 24px;
  }
  .head h1 {
    font-size: 40px;
    margin: 0 0 6px;
    overflow-wrap: anywhere;
  }
  .head p {
    margin: 0;
  }
  .conf {
    font-weight: 500;
  }
  .conf.yes {
    color: var(--ink);
  }
  .cols {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 340px;
    gap: 24px;
    align-items: start;
  }
  @media (max-width: 1100px) {
    .cols {
      grid-template-columns: 1fr;
    }
  }
  .main > section + section,
  .main > :global(.attribution) {
    margin-top: 28px;
  }
  .main section > h2:first-child {
    margin-top: 0;
  }
  .sec-head {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 12px;
  }
  .side .card {
    margin-bottom: 16px;
  }
  .rights {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 300px), 1fr));
    gap: 16px;
    align-items: start;
    margin-top: 28px;
  }
  .rights .card {
    margin-bottom: 0;
  }
  .rights h2 + p {
    margin: 0 0 14px;
  }
  .main > .notice {
    margin-top: 28px;
  }
  h2.first {
    margin-top: 0;
  }
  h3 {
    margin: 0 0 4px;
    font-size: 14px;
    font-weight: 600;
  }
  .flags,
  .classes {
    list-style: none;
    margin: 0 0 8px;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .flags {
    margin-bottom: 20px;
  }
  .dc {
    font-size: 13px;
    padding: 4px 12px;
    border-radius: var(--r-pill);
    background: var(--card-raised);
    border: 1px solid var(--line);
  }
  .desc {
    margin: 0 0 8px;
    padding: 16px 20px;
  }
  .desc p {
    margin: 0;
    line-height: 1.55;
  }
  button.link {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .steps {
    padding: 8px 20px 14px;
  }
  .steps legend {
    background: var(--card);
    border-radius: var(--r-pill);
    padding: 2px 8px;
  }
  .steps ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .steps li {
    padding: 12px 0;
    border-bottom: 1px dotted var(--line-strong);
  }
  .steps li:last-child {
    border-bottom: none;
  }
  .step {
    display: flex;
    gap: 10px;
    align-items: flex-start;
    color: var(--ink);
    font-size: 14px;
    font-weight: 500;
    margin: 0;
    cursor: pointer;
  }
  .step input {
    margin-top: 2px;
    flex: none;
  }
  .st {
    transition: color var(--t-fast) var(--ease-out);
  }
  li.done .st {
    color: var(--muted);
    text-decoration: line-through;
    text-decoration-color: var(--line-strong);
  }
  .help {
    margin: 4px 0 0 26px;
  }
  dl.kv dd.sans {
    font-family: var(--sans);
  }
  .letter + .letter {
    margin-top: 18px;
    padding-top: 16px;
    border-top: 1px solid var(--line);
  }
  .letter p {
    margin: 0 0 10px;
  }
  .letter .check {
    margin-bottom: 12px;
  }
  .case-line {
    display: flex;
    gap: 8px;
    align-items: center;
    flex-wrap: wrap;
  }
  .why {
    display: flex;
    gap: 8px;
    align-items: baseline;
    color: var(--muted);
  }
  .why .dot {
    width: 7px;
    height: 7px;
    background: transparent;
    border: 1.5px solid var(--muted);
    flex: none;
  }
  .stack {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .stack button,
  button.wide {
    white-space: normal;
    width: 100%;
  }
  hr {
    border: none;
    border-top: 1px solid var(--line);
    margin: 14px 0;
  }
  .next {
    margin: 12px 0 0;
  }
  .field textarea {
    min-height: 56px;
  }
</style>
