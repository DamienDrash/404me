<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { app, attempt } from "../lib/app.svelte";
  import { today } from "../lib/format";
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
      await api.openFormAssistant(formUrl, d?.broker?.name ?? null);
      return true;
    });
    if (ok) opened = true;
  }

  async function confirmSent() {
    if (!d) return;
    const caseId = d.case.id;
    const r = await attempt(
      () => api.markSentManually(caseId, "web_form", sentDate, note || null),
      "Als über das Formular versendet markiert – die Frist läuft.",
    );
    if (r) {
      submitted = true;
      await attempt(() => api.closeFormAssistant());
    }
  }

  async function attachScreenshot() {
    if (!d) return;
    const caseId = d.case.id;
    const ev = await attempt(() => api.attachFile(caseId, "screenshot"));
    if (ev) app.toast("Screenshot als Nachweis gespeichert.");
  }

  function finish() {
    doneOpen = false;
    if (d) app.go({ name: "case", id: d.case.id });
  }
</script>

{#if !d}
  <p class="muted mono cursor">lädt</p>
{:else}
  <nav class="crumb small"><button class="link" onclick={() => app.go({ name: "case", id: d!.case.id })}>← Zurück zum Vorgang</button></nav>
  <h1 tabindex="-1">Formular-Assistent: {d.broker?.name}</h1>

  <div class="notice">
    <p>
      Dieser Broker nimmt Anträge nur über ein Web-Formular an. 404ME öffnet das Formular in einem eigenen Fenster.
      <strong>Du füllst es selbst aus und schickst es selbst ab</strong> – auch ein CAPTCHA oder eine Bestätigung löst du
      selbst. 404ME füllt nichts automatisch aus und umgeht keine Sperren.
    </p>
    <p class="small">
      Kopiere die Angaben unten mit den Knöpfen ins Formular. Gib nur an, was das Formular verlangt. Lade keinen Ausweis
      hoch – falls das Formular darauf besteht oder ein Konto verlangt, kannst du im Vorgang eine Beschwerde wegen
      erschwerter Rechtsausübung vorbereiten.
    </p>
  </div>

  <div class="cols">
    <section class="card" aria-labelledby="fa-step1">
      <h2 id="fa-step1" class="first"><span class="prompt">1</span> Formular öffnen</h2>
      <p class="mono small break">{formUrl || "Keine Formular-Adresse im Katalog."}</p>
      <div class="actions">
        <button class="primary" onclick={openForm} disabled={!formUrl.startsWith("https://")}>
          {opened ? "Formular erneut öffnen" : "Formular öffnen"}
        </button>
      </div>
      <p class="small muted">Das Formularfenster hat keinen Zugriff auf 404ME oder deine Daten – nur, was du selbst einfügst.</p>

      <h2 id="fa-step3"><span class="prompt">3</span> Abgeschickt?</h2>
      {#if submitted}
        <p>Erledigt. Sichere jetzt am besten die Bestätigungsseite als Screenshot.</p>
        <div class="actions">
          <button class="primary" onclick={attachScreenshot}>Screenshot anhängen</button>
          <button onclick={finish}>Zum Vorgang</button>
        </div>
        <p class="small muted">Screenshot unter macOS: ⇧⌘4, dann Leertaste und auf das Formularfenster klicken.</p>
      {:else}
        <p class="small">Wenn das Formular bestätigt hat, dass dein Antrag eingegangen ist:</p>
        <button class="primary" onclick={() => (doneOpen = true)} disabled={d.case.status !== "draft"}>Ich habe abgeschickt</button>
        {#if d.case.status !== "draft"}<p class="small muted">Dieser Antrag ist bereits als versendet markiert.</p>{/if}
      {/if}
    </section>

    <section class="card" aria-labelledby="fa-step2">
      <h2 id="fa-step2" class="first"><span class="prompt">2</span> Angaben kopieren</h2>
      {#if p}
        <CopyField label="Vollständiger Name" value={p.full_name} />
        <CopyField label="Vorname" value={nameParts.first} />
        <CopyField label="Nachname" value={nameParts.last} />
        <CopyField label="Anschrift (eine Zeile)" value={p.address} />
        <CopyField label="Straße und Hausnummer" value={addr.street} />
        <CopyField label="PLZ" value={addr.zip} />
        <CopyField label="Ort" value={addr.city} />
        {#each p.emails as e, i (e)}
          <CopyField label={i === 0 ? "E-Mail" : `Weitere E-Mail ${i}`} value={e} />
        {/each}
        {#each p.phones as t, i (t)}
          <CopyField label={i === 0 ? "Telefon" : `Weiteres Telefon ${i}`} value={t} />
        {/each}
        {#if wantsBirthdate && p.birthdate}
          <CopyField label="Geburtsdatum" value={new Date(p.birthdate).toLocaleDateString("de-DE")} />
        {/if}
        {#each p.previous_addresses as a, i (a)}
          <CopyField label={`Frühere Anschrift ${i + 1}`} value={a} />
        {/each}
        <CopyField label="Referenz" value={d.case.reference} />
        <CopyField label="Betreff" value={d.case.subject} />
        <CopyField label="Anliegen (Text des Antrags)" value={d.case.body} multiline />
      {/if}
    </section>
  </div>

  <Modal bind:open={doneOpen} title="Ich habe abgeschickt">
    <p class="small">Ab dem Absendedatum läuft die Monatsfrist.</p>
    <div class="field">
      <label for="fa-date">Abgeschickt am</label>
      <input id="fa-date" type="date" bind:value={sentDate} max={today()} />
    </div>
    <div class="field">
      <label for="fa-note">Notiz (z. B. Ticketnummer aus der Bestätigung)</label>
      <input id="fa-note" type="text" bind:value={note} />
    </div>
    {#snippet footer()}
      <button onclick={() => (doneOpen = false)}>Abbrechen</button>
      <button class="primary" onclick={async () => { doneOpen = false; await confirmSent(); }} disabled={!sentDate}>Als versendet markieren</button>
    {/snippet}
  </Modal>
{/if}

<style>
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
