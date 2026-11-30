<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { app, attempt } from "../lib/app.svelte";
  import {
    CHANNEL_LABEL,
    KIND_LABEL,
    REASON_LABEL,
    REPLY_LABEL,
    STATUS_LABEL,
    addMonths,
    describeEvent,
    fmtDate,
    fmtDateTime,
    isPast,
    today,
  } from "../lib/format";
  import type { CaseDetail, Channel, ComplaintReason, Request, Status } from "../lib/types";
  import StatusBadge from "../components/StatusBadge.svelte";
  import Modal from "../components/Modal.svelte";
  import CopyField from "../components/CopyField.svelte";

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
    }, `${KIND_LABEL[r.kind]} gesendet.`);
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
      await act(() => api.discardDraft(r.id), "Entwurf verworfen.");
    } else {
      const ok = await attempt(() => api.discardDraft(r.id), "Entwurf verworfen.");
      if (ok !== undefined) app.go({ name: "overview" });
    }
  }

  async function saveEml(r: Request) {
    const p = await act(() => api.exportEml(r.id));
    if (p) app.toast(`Gespeichert: ${p}. Öffne die Datei in deinem Mailprogramm, sende sie ab und markiere sie dann als versendet.`);
  }

  async function saveText(r: Request, what: string) {
    const content = `An:\n${r.recipient ?? ""}\n\nBetreff: ${r.subject}\n\n${r.body}\n`;
    const p = await attempt(() => api.saveTextFile(`${r.reference}-${what}.txt`, content));
    if (p) app.toast(`Gespeichert: ${p}`);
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
    await act(() => api.markSentManually(r.id, markChannel, markDate, markNote || null), "Als versendet markiert – die Frist läuft.");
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
      await act(() => api.recordExtension(caseId, extUntil), "Fristverlängerung eingetragen.");
      return;
    }
    const r = await act(() => api.setStatus(caseId, replyChoice as Status, replyNote || null), `Status: ${STATUS_LABEL[replyChoice as Status]}`);
    if (r && replyChoice === "rejected") askEscalate();
  }

  async function importReply() {
    if (!c) return;
    const caseId = c.id;
    const r = await act(() => api.addReplyManually(caseId));
    if (r) app.toast(`Antwort gespeichert. Einschätzung: ${REPLY_LABEL[r]}. Bitte lies sie und setze den Status selbst.`);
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
    await act(() => api.draftComplaint(caseId, reason), "Beschwerde vorbereitet – bitte lesen und einreichen.");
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
    await act(() => api.markComplaintFiled(r.id, filedDate), "Beschwerde als eingereicht vermerkt.");
  }

  // ---------------------------------------------------------------- escalate
  let escOpen = $state(false);
  let escTo = $state("Verbraucherzentrale");
  function askEscalate() {
    escTo = "Verbraucherzentrale";
    escOpen = true;
  }
  async function doEscalate() {
    if (!c) return;
    escOpen = false;
    const caseId = c.id;
    await act(() => api.escalate(caseId, escTo), "Vorgang übergeben.");
  }

  // ---------------------------------------------------------------- finding / search
  let foundOpen = $state(false);
  let foundUrl = $state("https://");
  async function doFound() {
    if (!c) return;
    foundOpen = false;
    const { profile_id, broker_id } = c;
    await act(() => api.recordFinding(profile_id, broker_id, foundUrl), "Wiederfund gespeichert – ein neuer Antrag ist möglich.");
  }
  async function search() {
    if (!c) return;
    const { profile_id, broker_id } = c;
    const r = await act(() => api.runSearch(profile_id, broker_id));
    if (!r) return;
    const msg = {
      found: "Eintrag gefunden – als Wiederfund gespeichert.",
      not_found: "Kein Eintrag gefunden.",
      not_allowed: `Suche nicht erlaubt: ${"reason" in r ? r.reason : ""}`,
      blocked: "Die Seite blockiert automatische Abrufe (z. B. CAPTCHA). Bitte selbst im Browser nachsehen.",
    }[r.outcome];
    app.toast(msg);
  }

  async function newRequest() {
    if (!c) return;
    const { profile_id, broker_id } = c;
    const r = await act(() => api.createRequests(profile_id, [broker_id], { with_access: false, access_only: false }));
    if (r?.created[0]) app.go({ name: "case", id: r.created[0].id });
    else if (r?.skipped[0]) app.toast(r.skipped[0].reason, "error");
  }

  async function attach(kind: "screenshot" | "attachment" | "letter_receipt") {
    if (!c) return;
    const caseId = c.id;
    const ev = await act(() => api.attachFile(caseId, kind));
    if (ev) app.toast("Nachweis gespeichert.");
  }

  async function dossier() {
    if (!c) return;
    const caseId = c.id;
    const p = await attempt(() => api.exportDossier(caseId));
    if (p) app.toast(`Akte gespeichert: ${p}`);
  }
</script>

{#if !d || !c}
  <p class="muted mono cursor">lädt</p>
{:else}
  <nav class="crumb small"><button class="link" onclick={() => app.go({ name: "overview" })}>← Übersicht</button></nav>
  <header class="head">
    <div>
      <h1 tabindex="-1">{d.broker?.name ?? c.broker_id}</h1>
      <p class="muted mono small">
        {c.reference} · {KIND_LABEL[c.kind]} · {d.profile?.full_name ?? ""}
      </p>
    </div>
    <StatusBadge status={c.status} />
  </header>

  <div class="cols">
    <div class="main">
      {#if c.status === "rejected"}
        <div class="notice warn" role="note">
          <p>
            <strong>404ME bewertet Ablehnungen nicht rechtlich.</strong> Ob die Begründung des Brokers trägt, ist eine
            Einzelfallfrage. Du kannst eine Beschwerde bei der Aufsichtsbehörde vorbereiten oder den Vorgang an die
            Verbraucherzentrale oder eine Anwältin/einen Anwalt übergeben.
          </p>
        </div>
      {/if}
      {#if d.profile?.agent}
        <div class="notice small">
          Vertretung: Dieses Schreiben geht im Namen und mit Vollmacht von {d.profile.agent.name}. Lege die Vollmacht bei
          (<button class="link" onclick={() => app.go({ name: "profiles" })}>Vollmacht erstellen</button>).
        </div>
      {/if}

      <section aria-labelledby="letter-h">
        <h2 id="letter-h">Schreiben</h2>
        <dl class="facts">
          <dt>An</dt><dd class="mono">{c.recipient ?? "–"}</dd>
          <dt>Betreff</dt><dd>{c.subject}</dd>
        </dl>
        <pre class="letter print-area">{c.body}</pre>
        <div class="actions spaced">
          <CopyField label="Text" value={c.body} buttonOnly />
        </div>
      </section>

      {#if d.children.length}
        <section aria-labelledby="children-h">
          <h2 id="children-h">Folgeschreiben</h2>
          {#each d.children as ch (ch.id)}
            <details class="card child" open={ch.status === "draft"}>
              <summary>
                <strong>{KIND_LABEL[ch.kind]}</strong>
                <span class="mono small muted">{ch.reference}</span>
                <span class="badge" class:attention={ch.status === "draft"}>{ch.status === "draft" ? "Entwurf" : `versendet ${fmtDate(ch.sent_at)}`}</span>
              </summary>
              <dl class="facts small">
                <dt>An</dt><dd class="mono">{ch.recipient ?? "–"}</dd>
                <dt>Kanal</dt><dd>{CHANNEL_LABEL[ch.channel]}</dd>
                <dt>Betreff</dt><dd>{ch.subject}</dd>
              </dl>
              <pre class="letter">{ch.body}</pre>
              {#if ch.kind === "identity_reply"}
                <p class="small muted">Diese Antwort bestätigt deine Identität über Abgleichsdaten. Schicke keine Ausweiskopie mit.</p>
              {/if}
              {#if ch.status === "draft"}
                <div class="actions spaced">
                  {#if ch.kind === "complaint"}
                    {#if ch.channel === "portal" && ch.recipient?.startsWith("https://")}
                      <button class="primary" onclick={() => attempt(() => api.openExternal(ch.recipient!))}>Beschwerdeportal öffnen</button>
                    {/if}
                    {#if hasEmail(ch)}
                      <button onclick={() => askSend(ch)} disabled={busy || !d?.mail_configured}>Per E-Mail einreichen</button>
                      <button onclick={() => saveEml(ch)} disabled={busy}>Als .eml speichern</button>
                    {/if}
                    <button onclick={() => saveText(ch, "beschwerde")}>Als Datei speichern</button>
                    <button onclick={dossier}>Anlagen (Akte) exportieren</button>
                    <button onclick={() => askFiled(ch)} disabled={busy}>Beschwerde eingereicht …</button>
                  {:else}
                    {#if hasEmail(ch)}
                      <button class="primary" onclick={() => askSend(ch)} disabled={busy || !d?.mail_configured}>Senden</button>
                      <button onclick={() => saveEml(ch)} disabled={busy}>Als .eml speichern</button>
                    {:else}
                      <button onclick={() => saveText(ch, ch.kind)}>Als Datei speichern</button>
                    {/if}
                    <button onclick={() => askMark(ch)} disabled={busy}>Als versendet markieren …</button>
                  {/if}
                  <button class="danger" onclick={() => discard(ch)} disabled={busy}>{discardArmed === ch.id ? "Wirklich verwerfen?" : "Verwerfen"}</button>
                </div>
                {#if ch.kind === "complaint"}
                  <p class="small muted">
                    Du reichst die Beschwerde selbst ein – über das Portal, per E-Mail oder per Post. Der Text ist ein
                    Vorschlag: Prüfe und ergänze ihn. Die Akte (ZIP) enthält Zeitstrahl und Nachweise als Anlage.
                  </p>
                {/if}
              {/if}
            </details>
          {/each}
        </section>
      {/if}

      <section aria-labelledby="timeline-h">
        <h2 id="timeline-h">Verlauf</h2>
        <ol class="timeline">
          {#each d.events as e (e.id)}
            <li><span class="mono small muted">{fmtDateTime(e.at)}</span> {describeEvent(e)}</li>
          {/each}
        </ol>
      </section>
    </div>

    <aside class="side">
      <section class="card" aria-labelledby="facts-h">
        <h2 id="facts-h" class="first">Stand</h2>
        <dl class="facts small">
          <dt>Status</dt><dd>{STATUS_LABEL[c.status]}</dd>
          <dt>Nächster Schritt</dt><dd>{d.next_step}</dd>
          {#if d.due}<dt>Fällig</dt><dd class:hot={isPast(d.due)}>{fmtDate(d.due)}</dd>{/if}
          <dt>Kanal</dt><dd>{CHANNEL_LABEL[c.channel]}</dd>
          <dt>Erstellt</dt><dd>{fmtDate(c.created_at)}</dd>
          <dt>Versendet</dt><dd>{fmtDate(c.sent_at)}</dd>
          <dt>Frist</dt>
          <dd class:hot={isPast(deadline) && isOpen}>
            {fmtDate(deadline)}{c.extended_until ? " (verlängert)" : ""}
          </dd>
        </dl>
      </section>

      <section class="card" aria-labelledby="actions-h">
        <h2 id="actions-h" class="first">Was jetzt?</h2>
        <div class="stack">
          {#if c.status === "draft"}
            {#if hasEmail(c)}
              <button class="primary" onclick={() => askSend(c)} disabled={busy || !d.mail_configured}>Jetzt senden</button>
              {#if !d.mail_configured}<p class="small muted">Kein Mailkonto eingerichtet – speichere den Entwurf und sende ihn selbst.</p>{/if}
              <button onclick={() => saveEml(c)} disabled={busy}>Als .eml speichern</button>
            {:else if c.channel === "web_form"}
              <button class="primary" onclick={() => app.go({ name: "form", id: c.id })}>Formular-Assistent öffnen</button>
            {:else}
              <button class="primary" onclick={() => saveText(c, "brief")}>Brief als Datei speichern</button>
              <button onclick={() => window.print()}>Brief drucken</button>
            {/if}
            <button onclick={() => askMark(c)} disabled={busy}>Als versendet markieren …</button>
            <button class="danger" onclick={() => discard(c)} disabled={busy}>{discardArmed === c.id ? "Wirklich verwerfen?" : "Entwurf verwerfen"}</button>
          {/if}

          {#if isOpen}
            <button class="primary" onclick={askReply} disabled={busy}>Antwort erhalten …</button>
            <button onclick={importReply} disabled={busy}>Antwort-Mail (.eml) hinzufügen</button>
          {/if}
          {#if c.status === "overdue" && !reminderChild}
            <button onclick={() => act(() => api.draftReminder(c.id), "Erinnerung vorbereitet.")} disabled={busy}>Erinnerung vorbereiten</button>
          {/if}
          {#if c.status === "query"}
            <button onclick={() => act(() => api.draftIdentityReply(c.id), "Antwort vorbereitet.")} disabled={busy}>Antwort auf Rückfrage vorbereiten</button>
          {/if}
          {#if mayComplain}
            <button onclick={askComplaint} disabled={busy}>Beschwerde vorbereiten …</button>
          {/if}
          {#if openComplaint}
            <p class="small">Eine Beschwerde wartet auf dich – siehe Folgeschreiben.</p>
          {/if}
          {#if can("escalated")}
            <button onclick={askEscalate} disabled={busy}>An Beratung übergeben …</button>
          {/if}
          {#if c.status === "completed"}
            <button onclick={() => { foundUrl = "https://"; foundOpen = true; }} disabled={busy}>Wiedergefunden …</button>
            {#if d.broker?.search}
              <button onclick={search} disabled={busy}>Nach eigenem Eintrag suchen</button>
            {/if}
          {/if}
          {#if c.status === "refound"}
            <button class="primary" onclick={newRequest} disabled={busy}>Neuen Antrag erstellen</button>
          {/if}
          <hr />
          <button onclick={() => attach(c.channel === "letter" ? "letter_receipt" : "screenshot")} disabled={busy}>
            {c.channel === "letter" ? "Einlieferungsbeleg anhängen" : "Screenshot / Nachweis anhängen"}
          </button>
          <button onclick={dossier} disabled={busy}>Akte exportieren (ZIP)</button>
        </div>
      </section>

      <section class="card" aria-labelledby="ev-h">
        <h2 id="ev-h" class="first">Nachweise</h2>
        {#if d.evidence.length === 0}
          <p class="small muted">Noch keine. Versandte Mails und Antworten werden automatisch gesichert.</p>
        {:else}
          <ul class="evidence">
            {#each d.evidence as ev (ev.id)}
              <li>
                <button class="link small" onclick={() => attempt(() => api.revealEvidence(ev.request_id, ev.id))}>{ev.path.split("/").pop()}</button>
                <div class="small muted mono">{fmtDateTime(ev.at)} · {ev.kind} · SHA-256 {ev.sha256.slice(0, 12)}…</div>
              </li>
            {/each}
          </ul>
        {/if}
        {#if d.findings.length}
          <h3>Wiederfunde</h3>
          <ul class="evidence">
            {#each d.findings as f (f.id)}
              <li class="small"><span class="mono muted">{fmtDate(f.at)}</span> {f.url}</li>
            {/each}
          </ul>
        {/if}
      </section>

      {#if d.authority}
        <section class="card small" aria-labelledby="auth-h">
          <h2 id="auth-h" class="first">Zuständige Aufsicht</h2>
          <p>{d.authority.name}</p>
          {#if d.authority.website}
            <button class="link" onclick={() => attempt(() => api.openExternal(d!.authority!.website!))}>{d.authority.website}</button>
          {/if}
        </section>
      {/if}
    </aside>
  </div>

  <!-- ------------------------------------------------------------ modals -->
  <Modal bind:open={sendOpen} title="Jetzt senden?">
    {#if sendTarget}
      <p>
        <strong>{KIND_LABEL[sendTarget.kind]}</strong> an <span class="mono">{sendTarget.recipient}</span> wird jetzt über
        dein Mailkonto verschickt. Eine Kopie wird als Nachweis gesichert.
      </p>
      {#if sendTarget.kind === "complaint"}
        <p class="small muted">Danach wird die Beschwerde als eingereicht vermerkt.</p>
      {/if}
    {/if}
    {#snippet footer()}
      <button onclick={() => (sendOpen = false)}>Abbrechen</button>
      <button class="primary" onclick={doSend}>Senden</button>
    {/snippet}
  </Modal>

  <Modal bind:open={markOpen} title="Als versendet markieren">
    <p class="small">Ab dem Versanddatum läuft die Frist von einem Monat. Trage das tatsächliche Datum ein.</p>
    <div class="field">
      <label for="mk-ch">Wie hast du es versendet?</label>
      <select id="mk-ch" bind:value={markChannel}>
        <option value="draft">E-Mail aus meinem Mailprogramm</option>
        <option value="letter">Brief (Post)</option>
        <option value="web_form">Web-Formular</option>
      </select>
    </div>
    <div class="field">
      <label for="mk-date">Versanddatum</label>
      <input id="mk-date" type="date" bind:value={markDate} max={today()} />
    </div>
    <div class="field">
      <label for="mk-note">Notiz (z. B. Einschreiben-Nummer)</label>
      <input id="mk-note" type="text" bind:value={markNote} />
    </div>
    {#snippet footer()}
      <button onclick={() => (markOpen = false)}>Abbrechen</button>
      <button class="primary" onclick={doMark} disabled={!markDate}>Als versendet markieren</button>
    {/snippet}
  </Modal>

  <Modal bind:open={replyOpen} title="Antwort erhalten">
    <p class="small">Lies die Antwort des Brokers und wähle, was sie sagt. 404ME schlägt nichts rechtlich vor – du entscheidest.</p>
    <fieldset>
      <legend>Der Broker …</legend>
      {#if can("completed")}
        <label class="check"><input type="radio" bind:group={replyChoice} value="completed" /> hat gelöscht bzw. den Widerspruch bestätigt → <strong>Erledigt</strong></label>
      {/if}
      {#if can("query")}
        <label class="check"><input type="radio" bind:group={replyChoice} value="query" /> hat eine Rückfrage (z. B. zur Identität) → <strong>Rückfrage</strong></label>
      {/if}
      {#if can("rejected")}
        <label class="check"><input type="radio" bind:group={replyChoice} value="rejected" /> lehnt ab → <strong>Abgelehnt</strong></label>
      {/if}
      {#if c.sent_at}
        <label class="check"><input type="radio" bind:group={replyChoice} value="extension" /> verlängert die Frist → <strong>Fristverlängerung</strong></label>
      {/if}
    </fieldset>
    {#if replyChoice === "extension"}
      <div class="field">
        <label for="rp-until">Neue Frist laut Broker</label>
        <input id="rp-until" type="date" bind:value={extUntil} />
        <div class="hint">Höchstens drei Monate nach Eingang (Art. 12 Abs. 3 DSGVO) – ein späteres Datum wird automatisch begrenzt.</div>
      </div>
    {:else}
      <div class="field">
        <label for="rp-note">Notiz (optional)</label>
        <input id="rp-note" type="text" bind:value={replyNote} />
      </div>
    {/if}
    {#if replyChoice === "query"}
      <p class="small muted">Danach kannst du eine Antwort vorbereiten, die deine Identität über Abgleichsdaten bestätigt – ohne Ausweiskopie.</p>
    {/if}
    {#snippet footer()}
      <button onclick={() => (replyOpen = false)}>Abbrechen</button>
      <button class="primary" onclick={doReply} disabled={replyChoice === "extension" && !extUntil}>Übernehmen</button>
    {/snippet}
  </Modal>

  <Modal bind:open={complaintOpen} title="Beschwerde vorbereiten">
    <p class="small">
      404ME bereitet eine Beschwerde nach Art. 77 DSGVO an {d.authority?.short_name ?? "die zuständige Aufsichtsbehörde"} vor.
      Du liest sie, ergänzt sie und reichst sie selbst ein.
    </p>
    <fieldset>
      <legend>Grund</legend>
      {#each Object.entries(REASON_LABEL) as [k, label] (k)}
        <label class="check"><input type="radio" bind:group={reason} value={k} /> {label}</label>
      {/each}
    </fieldset>
    <p class="small muted">Die Beschwerde fordert keinen Schadensersatz und bewertet keine Rechtsfragen.</p>
    {#snippet footer()}
      <button onclick={() => (complaintOpen = false)}>Abbrechen</button>
      <button class="primary" onclick={doComplaint}>Beschwerde vorbereiten</button>
    {/snippet}
  </Modal>

  <Modal bind:open={filedOpen} title="Beschwerde eingereicht">
    <div class="field">
      <label for="fd-date">Eingereicht am</label>
      <input id="fd-date" type="date" bind:value={filedDate} max={today()} />
    </div>
    <p class="small muted">Antwortet die Behörde drei Monate lang nicht, weist 404ME auf Art. 78 Abs. 2 DSGVO hin.</p>
    {#snippet footer()}
      <button onclick={() => (filedOpen = false)}>Abbrechen</button>
      <button class="primary" onclick={doFiled} disabled={!filedDate}>Vermerken</button>
    {/snippet}
  </Modal>

  <Modal bind:open={escOpen} title="An Beratung übergeben">
    <p>
      <strong>404ME prüft Ablehnungen nicht rechtlich</strong> und argumentiert nicht automatisch dagegen. Ob eine
      Begründung (etwa nach Art. 17 Abs. 3 oder Art. 21 Abs. 1 DSGVO) trägt, ist eine Einzelfallprüfung – das ist
      Rechtsberatung und gehört zu Verbraucherzentrale, Anwältin oder Anwalt.
    </p>
    <p class="small">Exportiere die Akte (ZIP) mit Schreiben, Antworten und Zeitstrahl und gib sie weiter.</p>
    <div class="field">
      <label for="esc-to">Übergeben an</label>
      <input id="esc-to" type="text" bind:value={escTo} list="esc-list" />
      <datalist id="esc-list">
        <option value="Verbraucherzentrale"></option>
        <option value="Rechtsanwältin / Rechtsanwalt"></option>
        <option value="Ich kümmere mich selbst"></option>
      </datalist>
    </div>
    {#snippet footer()}
      <button onclick={() => (escOpen = false)}>Später</button>
      <button onclick={dossier}>Akte exportieren</button>
      <button class="primary" onclick={doEscalate} disabled={!escTo.trim() || !can("escalated")}>Übergeben</button>
    {/snippet}
  </Modal>

  <Modal bind:open={foundOpen} title="Daten wiedergefunden">
    <p class="small">
      Trage ein, wo deine Daten wieder auftauchen. Das wird mit Zeitstempel festgehalten und erlaubt einen neuen Antrag.
      Am besten hängst du danach einen Screenshot als Nachweis an.
    </p>
    <div class="field">
      <label for="fd-url">Adresse der Seite</label>
      <input id="fd-url" type="url" bind:value={foundUrl} />
    </div>
    {#snippet footer()}
      <button onclick={() => (foundOpen = false)}>Abbrechen</button>
      <button class="primary" onclick={doFound} disabled={foundUrl.length < 10}>Speichern</button>
    {/snippet}
  </Modal>
{/if}

<style>
  .crumb {
    margin-bottom: 8px;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 16px;
  }
  .cols {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 320px;
    gap: 28px;
    align-items: start;
  }
  @media (max-width: 1100px) {
    .cols {
      grid-template-columns: 1fr;
    }
  }
  .side .card {
    margin-bottom: 14px;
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
    border-top: 1px solid var(--border);
    width: 100%;
    margin: 4px 0;
  }
  .spaced {
    margin-top: 10px;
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
  .timeline {
    list-style: none;
    padding: 0;
    margin: 0;
    border-left: 2px solid var(--border-strong);
  }
  .timeline li {
    padding: 4px 0 8px 14px;
    position: relative;
  }
  .timeline li::before {
    content: "";
    position: absolute;
    left: -5px;
    top: 11px;
    width: 8px;
    height: 8px;
    background: var(--accent);
    border-radius: 50%;
  }
  .evidence {
    list-style: none;
    padding: 0;
    margin: 0;
  }
  .evidence li {
    margin-bottom: 8px;
    word-break: break-all;
  }
  .hot {
    font-weight: 700;
    color: var(--accent);
  }
</style>
