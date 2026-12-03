<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { app, attempt, useRail, type RailAction } from "../lib/app.svelte";
  import { ArrowLeft, Camera, FileArchive, FileText, MailCheck, Send } from "../lib/icons";
  import {
    COMPLAINT_REASONS,
    addMonths,
    channelLabel,
    describeEvent,
    evidenceKindLabel,
    fmtDate,
    fmtDateTime,
    fmtRelative,
    isPast,
    kindLabel,
    localizeError,
    nextStepLabel,
    reasonLabel,
    replyLabel,
    statusLabel,
    today,
  } from "../lib/format";
  import { t } from "../lib/i18n.svelte";
  import type { DialogText } from "../lib/api";
  import type { CaseDetail, Channel, ComplaintReason, Request, Status } from "../lib/types";
  import StatusBadge from "../components/StatusBadge.svelte";
  import Modal from "../components/Modal.svelte";
  import CopyField from "../components/CopyField.svelte";
  import Barcode from "../components/Barcode.svelte";

  let { id }: { id: string } = $props();

  let d = $state<CaseDetail | null>(null);
  let busy = $state(false);

  async function load() {
    const r = await attempt(() => api.getCase(id));
    if (r) d = r;
  }
  onMount(load);

  /** Run an action that changes the case, then reload. */
  async function act<T>(fn: () => Promise<T>, msg?: string): Promise<T | undefined> {
    busy = true;
    const r = await attempt(fn, msg);
    busy = false;
    await load();
    return r;
  }

  const c = $derived(d?.case);
  const hasEmail = (r: Request) => !!r.recipient && r.recipient.includes("@");
  const reminderChild = $derived(d?.children.find((x) => x.kind === "reminder"));
  const complaints = $derived(d?.children.filter((x) => x.kind === "complaint") ?? []);
  const openComplaint = $derived(complaints.find((x) => x.status === "draft"));
  const can = (s: Status) => !!d?.transitions.includes(s);
  const isOpen = $derived(!!c && !["draft", "completed", "escalated", "refound"].includes(c.status));
  const mayComplain = $derived(
    !!c && complaints.length === 0 && ["sent", "query", "overdue", "reminded", "rejected", "refound"].includes(c.status),
  );
  const deadline = $derived(c?.extended_until ?? c?.deadline_at ?? null);
  /** Name of the letter language if this letter's template is not legally reviewed. */
  function unreviewedLang(id: string): string | null {
    const hit = d?.unreviewed.find(([rid]) => rid === id);
    if (!hit) return null;
    const names: Record<string, string> = { de: "Deutsch", en: "English", fr: "Français", es: "Español", it: "Italiano", ru: "Русский", bg: "Български", tr: "Türkçe" };
    return names[hit[1]] ?? hit[1];
  }
  /** Language of a letter, so screen readers read it with the right voice (B6). */
  function letterLang(id: string): string | undefined {
    return d?.languages.find(([rid]) => rid === id)?.[1];
  }
  /** How a completed case ended (latest "outcome" event; set from the reply, changeable). */
  const outcome = $derived.by(() => {
    const ev = (d?.events ?? []).filter((e) => e.kind === "outcome");
    const last = ev[ev.length - 1]?.payload as { outcome?: string } | undefined;
    return last?.outcome === "no_data" ? "no_data" : "deleted";
  });
  /** Where the outcome comes from: the broker's reply, the user, or assumed at completion. */
  const outcomeSource = $derived.by(() => {
    const ev = (d?.events ?? []).filter((e) => e.kind === "outcome");
    const src = (ev[ev.length - 1]?.payload as { source?: string } | undefined)?.source;
    return src === "user" ? "hintUser" : src === "status" ? "hintStatus" : "hint";
  });
  async function switchOutcome() {
    if (!c) return;
    const next = outcome === "no_data" ? "deleted" : "no_data";
    await act(() => api.setOutcome(c.id, next), t("case.outcome.saved"));
  }

  // ---------------------------------------------------------------- send
  let sendTarget = $state<Request | null>(null);
  let sendOpen = $state(false);
  function askSend(r: Request) {
    sendTarget = r;
    sendOpen = true;
  }
  async function doSend() {
    const r = sendTarget;
    if (!r) return;
    sendOpen = false;
    await act(async () => {
      const sent = await api.sendRequest(r.id);
      if (r.kind === "complaint") await api.markComplaintFiled(r.id, null);
      return sent;
    }, t("case.toast.sent", { kind: kindLabel(r.kind) }));
  }

  // ---------------------------------------------------------------- discard
  let discardArmed = $state<string | null>(null);
  async function discard(r: Request) {
    if (discardArmed !== r.id) {
      discardArmed = r.id;
      return;
    }
    discardArmed = null;
    if (r.parent_id) {
      await act(() => api.discardDraft(r.id), t("case.toast.discarded"));
    } else {
      const ok = await attempt(() => api.discardDraft(r.id), t("case.toast.discarded"));
      if (ok !== undefined) app.go({ name: "overview" });
    }
  }

  async function saveEml(r: Request) {
    const p = await act(() => api.exportEml(r.id));
    if (p) app.toast(t("case.toast.emlSaved", { path: p }));
  }

  const saveDialog = (): DialogText => ({ title: t("dialog.saveAs"), filter: t("dialog.textFilter") });

  async function saveText(r: Request, what: string) {
    const content = `${t("case.file.to")}:\n${r.recipient ?? ""}\n\n${t("case.file.subject")}: ${r.subject}\n\n${r.body}\n`;
    const p = await attempt(() => api.saveTextFile(`${r.reference}-${what}.txt`, content, saveDialog()));
    if (p) app.toast(t("common.savedAt", { path: p }));
  }

  // ---------------------------------------------------------------- mark sent
  let markOpen = $state(false);
  let markTarget = $state<Request | null>(null);
  let markChannel = $state<Channel>("draft");
  let markDate = $state(today());
  let markNote = $state("");
  function askMark(r: Request) {
    markTarget = r;
    markChannel = r.channel === "letter" ? "letter" : r.channel === "web_form" ? "web_form" : "draft";
    markDate = today();
    markNote = "";
    markOpen = true;
  }
  async function doMark() {
    const r = markTarget;
    if (!r) return;
    markOpen = false;
    await act(() => api.markSentManually(r.id, markChannel, markDate, markNote || null), t("case.toast.markedSent"));
  }

  // ---------------------------------------------------------------- reply
  type ReplyChoice = "completed" | "query" | "rejected" | "extension";
  let replyOpen = $state(false);
  let replyChoice = $state<ReplyChoice>("completed");
  let replyNote = $state("");
  let extUntil = $state("");
  function askReply() {
    replyChoice = can("completed") ? "completed" : "extension";
    replyNote = "";
    extUntil = c?.sent_at ? addMonths(c.sent_at, 3) : today();
    replyOpen = true;
  }
  async function doReply() {
    if (!c) return;
    replyOpen = false;
    const caseId = c.id;
    if (replyChoice === "extension") {
      await act(() => api.recordExtension(caseId, extUntil), t("case.toast.extension"));
      return;
    }
    const r = await act(() => api.setStatus(caseId, replyChoice as Status, replyNote || null), t("case.toast.status", { status: statusLabel(replyChoice) }));
    if (r && replyChoice === "rejected") askEscalate();
  }

  async function importReply() {
    if (!c) return;
    const caseId = c.id;
    const r = await act(() =>
      api.addReplyManually(caseId, { title: t("dialog.chooseReply"), filter: t("dialog.emailFilter") }),
    );
    if (r) app.toast(t("case.toast.replySaved", { assessment: replyLabel(r) }));
  }

  // ---------------------------------------------------------------- complaint
  let complaintOpen = $state(false);
  let reason = $state<ComplaintReason>("no_response");
  function askComplaint() {
    reason = c?.status === "rejected" ? "rejected" : c?.status === "refound" ? "refound" : "no_response";
    complaintOpen = true;
  }
  async function doComplaint() {
    if (!c) return;
    complaintOpen = false;
    const caseId = c.id;
    await act(() => api.draftComplaint(caseId, reason), t("case.toast.complaintDrafted"));
  }

  let filedOpen = $state(false);
  let filedTarget = $state<Request | null>(null);
  let filedDate = $state(today());
  function askFiled(r: Request) {
    filedTarget = r;
    filedDate = today();
    filedOpen = true;
  }
  async function doFiled() {
    const r = filedTarget;
    if (!r) return;
    filedOpen = false;
    await act(() => api.markComplaintFiled(r.id, filedDate), t("case.toast.complaintFiled"));
  }

  // ---------------------------------------------------------------- escalate
  let escOpen = $state(false);
  let escTo = $state("");
  function askEscalate() {
    escTo = t("case.escalate.consumerOrg");
    escOpen = true;
  }
  async function doEscalate() {
    if (!c) return;
    escOpen = false;
    const caseId = c.id;
    await act(() => api.escalate(caseId, escTo), t("case.toast.escalated"));
  }

  // ---------------------------------------------------------------- finding / search
  let foundOpen = $state(false);
  let foundUrl = $state("https://");
  async function doFound() {
    if (!c) return;
    foundOpen = false;
    const { profile_id, broker_id } = c;
    await act(() => api.recordFinding(profile_id, broker_id, foundUrl), t("case.toast.foundSaved"));
  }
  async function search() {
    if (!c) return;
    const { profile_id, broker_id } = c;
    const r = await act(() => api.runSearch(profile_id, broker_id));
    if (!r) return;
    const msg = {
      found: t("case.search.found"),
      not_found: t("case.search.notFound"),
      not_allowed: t("case.search.notAllowed", { reason: "reason" in r ? localizeError(r.reason) : "" }),
      blocked: t("case.search.blocked"),
    }[r.outcome];
    app.toast(msg);
  }

  async function newRequest() {
    if (!c) return;
    const { profile_id, broker_id } = c;
    const r = await act(() => api.createRequests(profile_id, [broker_id], { with_access: false, access_only: false }));
    if (r?.created[0]) app.go({ name: "case", id: r.created[0].id });
    else if (r?.skipped[0]) app.toast(localizeError({ code: r.skipped[0].code, args: r.skipped[0].args, message: r.skipped[0].reason }), "error");
  }

  async function attach(kind: "screenshot" | "attachment" | "letter_receipt") {
    if (!c) return;
    const caseId = c.id;
    const ev = await act(() => api.attachFile(caseId, kind, { title: t("dialog.attachEvidence"), filter: t("dialog.imagesPdf") }));
    if (ev) app.toast(t("case.toast.evidenceSaved"));
  }

  // Context rail: back, the one next step (blue), evidence and dossier.
  useRail(() => {
    const cur = c;
    if (!cur) return [];
    const list: RailAction[] = [{ id: "back", label: t("nav.overview"), icon: ArrowLeft, run: () => app.go({ name: "overview" }) }];
    if (cur.status === "draft" && hasEmail(cur) && d?.mail_configured) {
      list.push({ id: "send", label: t("case.btn.sendNow"), icon: Send, run: () => askSend(cur), primary: true, disabled: busy });
    } else if (isOpen) {
      list.push({ id: "reply", label: t("case.btn.replyReceived"), icon: MailCheck, run: askReply, primary: true, disabled: busy });
    } else if (cur.status === "draft") {
      list.push({ id: "save", label: t("common.saveAsFile"), icon: FileText, run: () => saveText(cur, "letter") });
    }
    list.push(
      { id: "attach", label: cur.channel === "letter" ? t("case.btn.attachReceipt") : t("case.btn.attachScreenshot"), icon: Camera, run: () => attach(cur.channel === "letter" ? "letter_receipt" : "screenshot") },
      { id: "dossier", label: t("case.btn.exportDossierZip"), icon: FileArchive, run: dossier },
    );
    return list;
  });

  async function dossier() {
    if (!c) return;
    const caseId = c.id;
    const p = await attempt(() => api.exportDossier(caseId));
    if (p) app.toast(t("case.toast.dossierSaved", { path: p }));
  }
</script>

{#if !d || !c}
  <p class="muted mono cursor">{t("common.loading")}</p>
{:else}
  <p class="crumb"><button class="link back" onclick={() => app.go({ name: "overview" })}>404ME / {t("nav.overview")}</button></p>
  <div class="meta-row">
    <span class="chip">{c.reference}</span>
    <StatusBadge status={c.status} />
    <span class="when mono">{fmtRelative(c.sent_at ?? c.created_at)}</span>
  </div>
  <header class="head">
    <h1 tabindex="-1">{d.broker?.name ?? c.broker_id}</h1>
    <p class="muted">{kindLabel(c.kind)} · {channelLabel(c.channel)} · {d.profile?.full_name ?? ""}</p>
  </header>

  <div class="cols">
    <div class="main">
      {#if c.status === "rejected"}
        <div class="notice warn" role="note">
          <p><strong>{t("case.rejected.title")}</strong> {t("case.rejected.text")}</p>
        </div>
      {/if}
      {#if d.profile?.agent}
        <div class="notice small">
          {t("case.agentNotice", { name: d.profile.agent.name })}
          (<button class="link" onclick={() => app.go({ name: "profiles" })}>{t("profiles.mandate.create")}</button>).
        </div>
      {/if}

      <section aria-labelledby="letter-h">
        <h2 id="letter-h">{t("case.letter")}</h2>
        <dl class="facts">
          <dt>{t("case.to")}</dt><dd class="mono">{c.recipient ?? "–"}</dd>
          <dt>{t("case.subject")}</dt><dd>{c.subject}</dd>
        </dl>
        {#if c.status === "draft" && unreviewedLang(c.id)}<p class="notice small" role="note">{t("case.unreviewed", { language: unreviewedLang(c.id) ?? "" })}</p>{/if}
        {#if c.status === "draft" && d.profile?.agent}<p class="notice small" role="note">{t("case.mandateAttach", { name: d.profile.full_name })}</p>{/if}
        <pre class="letter print-area" lang={letterLang(c.id)}>{c.body}</pre>
        <div class="actions spaced">
          <CopyField label={t("case.text")} value={c.body} buttonOnly />
        </div>
      </section>

      {#if d.children.length}
        <section aria-labelledby="children-h">
          <h2 id="children-h">{t("case.followUps")}</h2>
          {#each d.children as ch (ch.id)}
            <details class="card child" open={ch.status === "draft"}>
              <summary>
                <strong>{kindLabel(ch.kind)}</strong>
                <span class="mono small muted">{ch.reference}</span>
                <span class="badge" class:attention={ch.status === "draft"}>{ch.status === "draft" ? statusLabel("draft") : t("case.sentOn", { date: fmtDate(ch.sent_at) })}</span>
              </summary>
              <dl class="facts small">
                <dt>{t("case.to")}</dt><dd class="mono">{ch.recipient ?? "–"}</dd>
                <dt>{t("case.channel")}</dt><dd>{channelLabel(ch.channel)}</dd>
                <dt>{t("case.subject")}</dt><dd>{ch.subject}</dd>
              </dl>
              {#if ch.status === "draft" && unreviewedLang(ch.id)}<p class="notice small" role="note">{t("case.unreviewed", { language: unreviewedLang(ch.id) ?? "" })}</p>{/if}
              <pre class="letter" lang={letterLang(ch.id)}>{ch.body}</pre>
              {#if ch.kind === "identity_reply"}
                <p class="small muted">{t("case.identityHint")}</p>
              {/if}
              {#if ch.status === "draft"}
                <div class="actions spaced">
                  {#if ch.kind === "complaint"}
                    {#if ch.channel === "portal" && ch.recipient?.startsWith("https://")}
                      <button class="primary" onclick={() => attempt(() => api.openExternal(ch.recipient!))}>{t("case.btn.openPortal")}</button>
                    {/if}
                    {#if hasEmail(ch)}
                      <button onclick={() => askSend(ch)} disabled={busy || !d?.mail_configured}>{t("case.btn.fileByEmail")}</button>
                      <button onclick={() => saveEml(ch)} disabled={busy}>{t("case.btn.saveEml")}</button>
                    {/if}
                    <button onclick={() => saveText(ch, "complaint")}>{t("common.saveAsFile")}</button>
                    <button onclick={dossier}>{t("case.btn.exportAttachments")}</button>
                    <button onclick={() => askFiled(ch)} disabled={busy}>{t("case.btn.complaintFiled")}</button>
                  {:else}
                    {#if hasEmail(ch)}
                      <button class="primary" onclick={() => askSend(ch)} disabled={busy || !d?.mail_configured}>{t("common.send")}</button>
                      <button onclick={() => saveEml(ch)} disabled={busy}>{t("case.btn.saveEml")}</button>
                    {:else}
                      <button onclick={() => saveText(ch, ch.kind)}>{t("common.saveAsFile")}</button>
                    {/if}
                    <button onclick={() => askMark(ch)} disabled={busy}>{t("case.btn.markSentEllipsis")}</button>
                  {/if}
                  <button class="danger" onclick={() => discard(ch)} disabled={busy}>{discardArmed === ch.id ? t("case.btn.discardConfirm") : t("case.btn.discard")}</button>
                </div>
                {#if ch.kind === "complaint"}
                  <p class="small muted">{t("case.complaintHint")}</p>
                {/if}
              {/if}
            </details>
          {/each}
        </section>
      {/if}

      <section aria-labelledby="timeline-h">
        <h2 id="timeline-h">{t("case.timeline")}</h2>
        <ol class="timeline card">
          {#each d.events as e, i (e.id)}
            <li class="enter" class:fail={e.kind === "status" && ["overdue", "rejected"].includes(String((e.payload as { to?: string } | null)?.to ?? ""))} style:--i={i}>
              <span class="step-dot" aria-hidden="true"></span>
              <span class="step-text">{describeEvent(e)}</span>
              <time class="mono small" datetime={e.at}>{fmtDateTime(e.at)}</time>
            </li>
          {/each}
        </ol>
      </section>
    </div>

    <aside class="side">
      <section class="card" aria-labelledby="facts-h">
        <h2 id="facts-h" class="first">{t("case.state")}</h2>
        <dl class="facts small">
          <dt>{t("overview.col.status")}</dt><dd>{statusLabel(c.status)}</dd>
          <dt>{t("overview.col.nextStep")}</dt><dd>{nextStepLabel(c.status)}</dd>
          {#if d.due}<dt>{t("overview.col.due")}</dt><dd class:hot={isPast(d.due)}>{fmtDate(d.due)}</dd>{/if}
          <dt>{t("case.channel")}</dt><dd>{channelLabel(c.channel)}</dd>
          <dt>{t("case.created")}</dt><dd>{fmtDate(c.created_at)}</dd>
          <dt>{t("case.sentAt")}</dt><dd>{fmtDate(c.sent_at)}</dd>
          <dt>{t("case.deadline")}</dt>
          <dd class:hot={isPast(deadline) && isOpen}>
            {fmtDate(deadline)}{c.extended_until ? ` (${t("case.extended")})` : ""}
          </dd>
          {#if c.sent_at && deadline && isOpen}
            <dt class="sr-only">{t("case.deadline")}</dt>
            <dd class="bc"><Barcode from={c.sent_at} to={deadline} /></dd>
          {/if}
        </dl>
      </section>

      <section class="card" aria-labelledby="actions-h">
        <h2 id="actions-h" class="first">{t("case.whatNow")}</h2>
        <div class="stack">
          {#if c.status === "draft"}
            {#if hasEmail(c)}
              <button class="primary" onclick={() => askSend(c)} disabled={busy || !d.mail_configured}>{t("case.btn.sendNow")}</button>
              {#if !d.mail_configured}<p class="small muted">{t("case.noMailHint")}</p>{/if}
              <button onclick={() => saveEml(c)} disabled={busy}>{t("case.btn.saveEml")}</button>
            {:else if c.channel === "web_form"}
              <button class="primary" onclick={() => app.go({ name: "form", id: c.id })}>{t("case.btn.openFormAssistant")}</button>
            {:else}
              <button class="primary" onclick={() => saveText(c, "letter")}>{t("case.btn.saveLetter")}</button>
              <button onclick={() => window.print()}>{t("case.btn.printLetter")}</button>
            {/if}
            <button onclick={() => askMark(c)} disabled={busy}>{t("case.btn.markSentEllipsis")}</button>
            <button class="danger" onclick={() => discard(c)} disabled={busy}>{discardArmed === c.id ? t("case.btn.discardConfirm") : t("case.btn.discardDraft")}</button>
          {/if}

          {#if isOpen}
            <button class="primary" onclick={askReply} disabled={busy}>{t("case.btn.replyReceived")}</button>
            <button onclick={importReply} disabled={busy}>{t("case.btn.addReplyEml")}</button>
          {/if}
          {#if c.status === "overdue" && !reminderChild}
            <button onclick={() => act(() => api.draftReminder(c.id), t("case.toast.reminderDrafted"))} disabled={busy}>{t("case.btn.draftReminder")}</button>
          {/if}
          {#if c.status === "query"}
            <button onclick={() => act(() => api.draftIdentityReply(c.id), t("case.toast.replyDrafted"))} disabled={busy}>{t("case.btn.draftIdentityReply")}</button>
          {/if}
          {#if mayComplain}
            <button onclick={askComplaint} disabled={busy}>{t("case.btn.prepareComplaintEllipsis")}</button>
          {/if}
          {#if openComplaint}
            <p class="small">{t("case.complaintWaiting")}</p>
          {/if}
          {#if can("escalated")}
            <button onclick={askEscalate} disabled={busy}>{t("case.btn.escalateEllipsis")}</button>
          {/if}
          {#if c.status === "completed"}
            <p class="small">
              {t("case.outcome.label")}: <strong>{outcome === "no_data" ? t("case.outcome.noData") : t("case.outcome.deleted")}</strong>
              <span class="muted">– {t(`case.outcome.${outcomeSource}`)}</span>
            </p>
            <button onclick={switchOutcome} disabled={busy}>{outcome === "no_data" ? t("case.outcome.toDeleted") : t("case.outcome.toNoData")}</button>
          {/if}
          {#if c.status === "completed"}
            <button onclick={() => { foundUrl = "https://"; foundOpen = true; }} disabled={busy}>{t("case.btn.foundAgain")}</button>
            {#if d.broker?.search}
              <button onclick={search} disabled={busy}>{t("case.btn.search")}</button>
            {/if}
          {/if}
          {#if c.status === "refound"}
            <button class="primary" onclick={newRequest} disabled={busy}>{t("case.btn.newRequest")}</button>
          {/if}
          <hr />
          <button onclick={() => attach(c.channel === "letter" ? "letter_receipt" : "screenshot")} disabled={busy}>
            {c.channel === "letter" ? t("case.btn.attachReceipt") : t("case.btn.attachScreenshot")}
          </button>
          <button onclick={dossier} disabled={busy}>{t("case.btn.exportDossierZip")}</button>
        </div>
      </section>

      <section class="card" aria-labelledby="ev-h">
        <h2 id="ev-h" class="first">{t("case.evidence")}</h2>
        {#if d.evidence.length === 0}
          <p class="small muted">{t("case.noEvidence")}</p>
        {:else}
          <ul class="evidence">
            {#each d.evidence as ev (ev.id)}
              <li>
                <button class="link small" onclick={() => attempt(() => api.revealEvidence(ev.request_id, ev.id))}>{ev.path.split("/").pop()}</button>
                <div class="small muted mono">{fmtDateTime(ev.at)} · {evidenceKindLabel(ev.kind)} · SHA-256 {ev.sha256.slice(0, 12)}…</div>
              </li>
            {/each}
          </ul>
        {/if}
        {#if d.findings.length}
          <h3>{t("case.findings")}</h3>
          <ul class="evidence">
            {#each d.findings as f (f.id)}
              <li class="small"><span class="mono muted">{fmtDate(f.at)}</span> {f.url}</li>
            {/each}
          </ul>
        {/if}
      </section>

      {#if d.authority}
        <section class="card small" aria-labelledby="auth-h">
          <h2 id="auth-h" class="first">{t("case.authority")}</h2>
          <p>{d.authority.name}</p>
          {#if d.authority.website}
            <button class="link" onclick={() => attempt(() => api.openExternal(d!.authority!.website!))}>{d.authority.website}</button>
          {/if}
        </section>
      {/if}
    </aside>
  </div>

  <!-- ------------------------------------------------------------ modals -->
  <Modal bind:open={sendOpen} title={t("case.send.title")}>
    {#if sendTarget}
      <p>{t("case.send.text", { kind: kindLabel(sendTarget.kind), to: sendTarget.recipient ?? "–" })}</p>
      {#if sendTarget.kind === "complaint"}
        <p class="small muted">{t("case.send.complaintHint")}</p>
      {/if}
    {/if}
    {#snippet footer()}
      <button onclick={() => (sendOpen = false)}>{t("common.cancel")}</button>
      <button class="primary" onclick={doSend}>{t("common.send")}</button>
    {/snippet}
  </Modal>

  <Modal bind:open={markOpen} title={t("case.mark.title")}>
    <p class="small">{t("case.mark.hint")}</p>
    <div class="field">
      <label for="mk-ch">{t("case.mark.how")}</label>
      <select id="mk-ch" bind:value={markChannel}>
        <option value="draft">{t("case.mark.viaEmail")}</option>
        <option value="letter">{t("case.mark.viaLetter")}</option>
        <option value="web_form">{t("case.mark.viaForm")}</option>
      </select>
    </div>
    <div class="field">
      <label for="mk-date">{t("case.mark.date")}</label>
      <input id="mk-date" type="date" bind:value={markDate} max={today()} />
    </div>
    <div class="field">
      <label for="mk-note">{t("case.mark.note")}</label>
      <input id="mk-note" type="text" bind:value={markNote} />
    </div>
    {#snippet footer()}
      <button onclick={() => (markOpen = false)}>{t("common.cancel")}</button>
      <button class="primary" onclick={doMark} disabled={!markDate}>{t("case.mark.title")}</button>
    {/snippet}
  </Modal>

  <Modal bind:open={replyOpen} title={t("case.reply.title")}>
    <p class="small">{t("case.reply.hint")}</p>
    <fieldset>
      <legend>{t("case.reply.legend")}</legend>
      {#if can("completed")}
        <label class="check"><input type="radio" bind:group={replyChoice} value="completed" /> {t("case.reply.completed")} → <strong>{statusLabel("completed")}</strong></label>
      {/if}
      {#if can("query")}
        <label class="check"><input type="radio" bind:group={replyChoice} value="query" /> {t("case.reply.query")} → <strong>{statusLabel("query")}</strong></label>
      {/if}
      {#if can("rejected")}
        <label class="check"><input type="radio" bind:group={replyChoice} value="rejected" /> {t("case.reply.rejected")} → <strong>{statusLabel("rejected")}</strong></label>
      {/if}
      {#if c.sent_at}
        <label class="check"><input type="radio" bind:group={replyChoice} value="extension" /> {t("case.reply.extension")} → <strong>{t("case.reply.extensionLabel")}</strong></label>
      {/if}
    </fieldset>
    {#if replyChoice === "extension"}
      <div class="field">
        <label for="rp-until">{t("case.reply.newDeadline")}</label>
        <input id="rp-until" type="date" bind:value={extUntil} />
        <div class="hint">{t("case.reply.newDeadlineHint")}</div>
      </div>
    {:else}
      <div class="field">
        <label for="rp-note">{t("case.reply.note")}</label>
        <input id="rp-note" type="text" bind:value={replyNote} />
      </div>
    {/if}
    {#if replyChoice === "query"}
      <p class="small muted">{t("case.reply.queryHint")}</p>
    {/if}
    {#snippet footer()}
      <button onclick={() => (replyOpen = false)}>{t("common.cancel")}</button>
      <button class="primary" onclick={doReply} disabled={replyChoice === "extension" && !extUntil}>{t("common.apply")}</button>
    {/snippet}
  </Modal>

  <Modal bind:open={complaintOpen} title={t("case.complaint.title")}>
    <p class="small">
      {d.authority?.short_name
        ? t("case.complaint.intro", { authority: d.authority.short_name })
        : t("case.complaint.introGeneric")}
    </p>
    <fieldset>
      <legend>{t("case.complaint.reason")}</legend>
      {#each COMPLAINT_REASONS as k (k)}
        <label class="check"><input type="radio" bind:group={reason} value={k} /> {reasonLabel(k)}</label>
      {/each}
    </fieldset>
    <p class="small muted">{t("case.complaint.noDamages")}</p>
    {#snippet footer()}
      <button onclick={() => (complaintOpen = false)}>{t("common.cancel")}</button>
      <button class="primary" onclick={doComplaint}>{t("case.complaint.title")}</button>
    {/snippet}
  </Modal>

  <Modal bind:open={filedOpen} title={t("case.filed.title")}>
    <div class="field">
      <label for="fd-date">{t("case.filed.date")}</label>
      <input id="fd-date" type="date" bind:value={filedDate} max={today()} />
    </div>
    <p class="small muted">{t("case.filed.hint")}</p>
    {#snippet footer()}
      <button onclick={() => (filedOpen = false)}>{t("common.cancel")}</button>
      <button class="primary" onclick={doFiled} disabled={!filedDate}>{t("case.filed.record")}</button>
    {/snippet}
  </Modal>

  <Modal bind:open={escOpen} title={t("case.escalate.title")}>
    <p><strong>{t("case.escalate.textStrong")}</strong> {t("case.escalate.text")}</p>
    <p class="small">{t("case.escalate.exportHint")}</p>
    <div class="field">
      <label for="esc-to">{t("case.escalate.to")}</label>
      <input id="esc-to" type="text" bind:value={escTo} list="esc-list" />
      <datalist id="esc-list">
        <option value={t("case.escalate.consumerOrg")}></option>
        <option value={t("case.escalate.lawyer")}></option>
        <option value={t("case.escalate.myself")}></option>
      </datalist>
    </div>
    {#snippet footer()}
      <button onclick={() => (escOpen = false)}>{t("common.later")}</button>
      <button onclick={dossier}>{t("case.btn.exportDossier")}</button>
      <button class="primary" onclick={doEscalate} disabled={!escTo.trim() || !can("escalated")}>{t("case.escalate.submit")}</button>
    {/snippet}
  </Modal>

  <Modal bind:open={foundOpen} title={t("case.found.title")}>
    <p class="small">{t("case.found.hint")}</p>
    <div class="field">
      <label for="fd-url">{t("case.found.url")}</label>
      <input id="fd-url" type="url" bind:value={foundUrl} />
    </div>
    {#snippet footer()}
      <button onclick={() => (foundOpen = false)}>{t("common.cancel")}</button>
      <button class="primary" onclick={doFound} disabled={foundUrl.length < 10}>{t("common.save")}</button>
    {/snippet}
  </Modal>
{/if}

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
  }
  .head p {
    margin: 0;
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
  .main > section > h2:first-child {
    margin-top: 0;
  }
  .main > section + section {
    margin-top: 28px;
  }
  .side .card {
    margin-bottom: 16px;
  }
  h2.first {
    margin-top: 0;
  }
  .stack {
    display: flex;
    flex-direction: column;
    gap: 8px;
    align-items: stretch;
  }
  .stack button {
    justify-content: center;
    white-space: normal;
  }
  .stack p {
    margin: 0;
  }
  hr {
    border: none;
    border-top: 1px solid var(--line);
    width: 100%;
    margin: 6px 0;
  }
  .spaced {
    margin-top: 12px;
  }
  dl.facts {
    margin-bottom: 14px;
  }
  dd.bc {
    grid-column: 1 / -1;
    text-align: left;
  }
  .child summary {
    display: flex;
    gap: 12px;
    align-items: center;
    cursor: pointer;
    margin-bottom: 8px;
  }
  .child pre.letter {
    margin-top: 10px;
    max-height: 320px;
  }
  /* Step timeline (R2): dots on a vertical line, date right in mono. */
  .timeline {
    list-style: none;
    margin: 0;
    padding: 18px 24px;
  }
  .timeline li {
    position: relative;
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 16px;
    padding: 0 0 16px 24px;
  }
  .timeline li:last-child {
    padding-bottom: 0;
  }
  .timeline li::before {
    content: "";
    position: absolute;
    left: 4px;
    top: 14px;
    bottom: -2px;
    width: 1px;
    background: var(--line-strong);
  }
  .timeline li:last-child::before {
    display: none;
  }
  .step-dot {
    position: absolute;
    left: 0;
    top: 5px;
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--ink);
  }
  .timeline li:last-child .step-dot {
    background: var(--card);
    border: 2px solid var(--ink);
  }
  .timeline li.fail .step-dot {
    background: var(--danger);
    border-color: var(--danger);
  }
  .timeline li.fail time {
    color: var(--danger);
  }
  .timeline time {
    color: var(--muted);
    white-space: nowrap;
  }
  .evidence {
    list-style: none;
    padding: 0;
    margin: 0;
  }
  .evidence li {
    margin-bottom: 10px;
    word-break: break-all;
  }
  .hot {
    font-weight: 600;
    color: var(--danger);
  }
</style>
