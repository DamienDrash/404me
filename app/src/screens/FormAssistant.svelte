<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { app, attempt } from "../lib/app.svelte";
  import { fmtDate, today } from "../lib/format";
  import { t } from "../lib/i18n.svelte";
  import type { CaseDetail } from "../lib/types";
  import CopyField from "../components/CopyField.svelte";
  import Modal from "../components/Modal.svelte";

  let { id }: { id: string } = $props();

  let d = $state<CaseDetail | null>(null);
  let opened = $state(false);
  let doneOpen = $state(false);
  let sentDate = $state(today());
  let note = $state("");
  let submitted = $state(false);

  onMount(async () => {
    const r = await attempt(() => api.getCase(id));
    if (r) d = r;
  });

  const p = $derived(d?.profile);
  const formUrl = $derived(d?.broker?.contacts.web_form ?? d?.case.recipient ?? "");
  const nameParts = $derived.by(() => {
    const parts = (p?.full_name ?? "").trim().split(/\s+/);
    return { first: parts.slice(0, -1).join(" "), last: parts.at(-1) ?? "" };
  });
  const addr = $derived.by(() => {
    // "Straße 1, 12345 Ort" → street / zip / city (best effort, for copying only).
    const a = p?.address ?? "";
    const m = a.match(/^(.*?),\s*(\d{4,5})\s+(.+)$/);
    return m ? { street: m[1], zip: m[2], city: m[3] } : { street: a, zip: "", city: "" };
  });
  const wantsBirthdate = $derived(!!d?.broker?.identity.matching_fields.includes("birthdate"));

  async function openForm() {
    if (!formUrl) return;
    const ok = await attempt(async () => {
      await api.openFormAssistant(formUrl, t("form.windowTitle", { name: d?.broker?.name ?? new URL(formUrl).host }), {
        // {host} is filled in by the app when the page tries to leave the broker's site.
        question: t("form.leave.question", { host: "{host}" }),
        here: t("form.leave.here"),
        browser: t("form.leave.browser"),
        cancel: t("form.leave.cancel"),
      });
      return true;
    });
    if (ok) opened = true;
  }

  async function confirmSent() {
    if (!d) return;
    const caseId = d.case.id;
    const r = await attempt(
      () => api.markSentManually(caseId, "web_form", sentDate, note || null),
      t("form.toast.markedSent"),
    );
    if (r) {
      submitted = true;
      await attempt(() => api.closeFormAssistant());
    }
  }

  async function attachScreenshot() {
    if (!d) return;
    const caseId = d.case.id;
    const ev = await attempt(() =>
      api.attachFile(caseId, "screenshot", { title: t("dialog.attachEvidence"), filter: t("dialog.imagesPdf") }),
    );
    if (ev) app.toast(t("form.toast.screenshotSaved"));
  }

  function finish() {
    doneOpen = false;
    if (d) app.go({ name: "case", id: d.case.id });
  }
</script>

{#if !d}
  <p class="muted mono cursor">{t("common.loading")}</p>
{:else}
  <p class="crumb"><button class="link back" onclick={() => app.go({ name: "case", id: d!.case.id })}>404ME / {t("nav.overview")} / {d.case.reference}</button></p>
  <h1 tabindex="-1" class="fa-title">{t("form.title", { name: d.broker?.name ?? "" })}</h1>

  <div class="notice">
    <p>
      {t("form.intro1")} <strong>{t("form.intro1Strong")}</strong> {t("form.intro1After")}
    </p>
    <p class="small">{t("form.intro2")}</p>
  </div>

  <div class="cols">
    <section class="card" aria-labelledby="fa-step1">
      <h2 id="fa-step1" class="first"><span class="prompt">1</span> {t("form.step1")}</h2>
      <p class="mono small break">{formUrl || t("form.noUrl")}</p>
      <div class="actions">
        <button class="primary" onclick={openForm} disabled={!formUrl.startsWith("https://")}>
          {opened ? t("form.reopen") : t("form.step1")}
        </button>
      </div>
      <p class="small muted">{t("form.isolationHint")}</p>

      <h2 id="fa-step3"><span class="prompt">3</span> {t("form.step3")}</h2>
      {#if submitted}
        <p>{t("form.doneText")}</p>
        <div class="actions">
          <button class="primary" onclick={attachScreenshot}>{t("form.attachScreenshot")}</button>
          <button onclick={finish}>{t("form.toCase")}</button>
        </div>
        <p class="small muted">{t("form.screenshotHint")}</p>
      {:else}
        <p class="small">{t("form.whenConfirmed")}</p>
        <button class="primary" onclick={() => (doneOpen = true)} disabled={d.case.status !== "draft"}>{t("form.iSubmitted")}</button>
        {#if d.case.status !== "draft"}<p class="small muted">{t("form.alreadySent")}</p>{/if}
      {/if}
    </section>

    <section class="card" aria-labelledby="fa-step2">
      <h2 id="fa-step2" class="first"><span class="prompt">2</span> {t("form.step2")}</h2>
      {#if p}
        <CopyField label={t("form.field.fullName")} value={p.full_name} />
        <CopyField label={t("form.field.firstName")} value={nameParts.first} />
        <CopyField label={t("form.field.lastName")} value={nameParts.last} />
        <CopyField label={t("form.field.addressLine")} value={p.address} />
        <CopyField label={t("form.field.street")} value={addr.street} />
        <CopyField label={t("form.field.zip")} value={addr.zip} />
        <CopyField label={t("form.field.city")} value={addr.city} />
        {#each p.emails as e, i (e)}
          <CopyField label={i === 0 ? t("form.field.email") : t("form.field.otherEmail", { n: i })} value={e} />
        {/each}
        {#each p.phones as tel, i (tel)}
          <CopyField label={i === 0 ? t("form.field.phone") : t("form.field.otherPhone", { n: i })} value={tel} />
        {/each}
        {#if wantsBirthdate && p.birthdate}
          <CopyField label={t("form.field.birthdate")} value={fmtDate(p.birthdate)} />
        {/if}
        {#each p.previous_addresses as a, i (a)}
          <CopyField label={t("form.field.previousAddress", { n: i + 1 })} value={a} />
        {/each}
        <CopyField label={t("form.field.reference")} value={d.case.reference} />
        <CopyField label={t("case.subject")} value={d.case.subject} />
        <CopyField label={t("form.field.body")} value={d.case.body} multiline />
      {/if}
    </section>
  </div>

  <Modal bind:open={doneOpen} title={t("form.iSubmitted")}>
    <p class="small">{t("form.modal.hint")}</p>
    <div class="field">
      <label for="fa-date">{t("form.modal.date")}</label>
      <input id="fa-date" type="date" bind:value={sentDate} max={today()} />
    </div>
    <div class="field">
      <label for="fa-note">{t("form.modal.note")}</label>
      <input id="fa-note" type="text" bind:value={note} />
    </div>
    {#snippet footer()}
      <button onclick={() => (doneOpen = false)}>{t("common.cancel")}</button>
      <button class="primary" onclick={async () => { doneOpen = false; await confirmSent(); }} disabled={!sentDate}>{t("case.mark.title")}</button>
    {/snippet}
  </Modal>
{/if}

<style>
  .back {
    text-decoration: none;
    color: var(--muted);
  }
  .fa-title {
    margin-bottom: 20px;
  }
  .crumb {
    margin-bottom: 8px;
  }
  .cols {
    display: grid;
    grid-template-columns: minmax(280px, 1fr) minmax(320px, 1.3fr);
    gap: 20px;
    align-items: start;
  }
  h2.first {
    margin-top: 0;
  }
  .break {
    word-break: break-all;
  }
</style>
