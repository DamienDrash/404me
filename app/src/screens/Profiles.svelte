<script lang="ts">
  import { api } from "../lib/api";
  import { app, attempt } from "../lib/app.svelte";
  import { addMonths, fmtDate, today } from "../lib/format";
  import type { Broker, Letter, Profile } from "../lib/types";
  import ProfileForm from "../components/ProfileForm.svelte";
  import Modal from "../components/Modal.svelte";
  import CopyField from "../components/CopyField.svelte";

  let editing = $state<Profile | null>(null);
  let adding = $state(false);
  let delTarget = $state<Profile | null>(null);
  let delOpen = $state(false);
  let delConfirm = $state("");

  // Mandate (Vollmacht)
  let mandateFor = $state<Profile | null>(null);
  let mandateOpen = $state(false);
  let brokers = $state<Broker[]>([]);
  let mBroker = $state("");
  let mAccess = $state(false);
  let mUntil = $state(addMonths(new Date().toISOString(), 12));
  let mandate = $state<Letter | null>(null);

  async function openMandate(p: Profile) {
    mandateFor = p;
    mandate = null;
    if (brokers.length === 0) {
      const b = await attempt(() => api.listBrokers());
      if (b) brokers = b.sort((x, y) => x.name.localeCompare(y.name, "de"));
    }
    mBroker = brokers[0]?.id ?? "";
    mandateOpen = true;
  }

  async function makeMandate() {
    if (!mandateFor || !mBroker) return;
    const pid = mandateFor.id;
    const r = await attempt(() => api.mandateText(pid, mBroker, mAccess, mUntil));
    if (r) mandate = r;
  }

  async function saveMandate() {
    if (!mandate || !mandateFor) return;
    const name = `Vollmacht-${mandateFor.full_name}-${mBroker}.txt`;
    const p = await attempt(() => api.saveTextFile(name, mandate!.body));
    if (p) app.toast(`Gespeichert: ${p}`);
  }

  function askDelete(p: Profile) {
    delTarget = p;
    delConfirm = "";
    delOpen = true;
  }

  async function doDelete() {
    const p = delTarget;
    if (!p) return;
    delOpen = false;
    const ok = await attempt(async () => {
      await api.deleteProfile(p.id);
      return true;
    }, "Profil mit allen Vorgängen gelöscht.");
    if (ok) await app.refreshProfiles();
  }
</script>

<header class="top">
  <h1 tabindex="-1">Profile</h1>
  {#if !adding && !editing}
    <button class="primary" onclick={() => (adding = true)}>Profil hinzufügen</button>
  {/if}
</header>
<p class="muted">
  Personen, für die 404ME Anträge stellt – du selbst und, mit schriftlicher Vollmacht, zum Beispiel Angehörige.
</p>

{#if adding}
  <section class="card">
    <h2 class="first">Neues Profil</h2>
    <ProfileForm onsaved={() => { adding = false; app.toast("Profil angelegt."); }} oncancel={() => (adding = false)} />
  </section>
{:else if editing}
  <section class="card">
    <h2 class="first">Profil bearbeiten</h2>
    <p class="small muted">Änderungen gelten für neue Schreiben. Bereits erstellte Entwürfe bleiben unverändert.</p>
    <ProfileForm profile={editing} onsaved={() => { editing = null; app.toast("Profil gespeichert."); }} oncancel={() => (editing = null)} />
  </section>
{:else}
  {#each app.profiles as p (p.id)}
    <article class="card">
      <header class="row">
        <h2 class="first">{p.full_name}</h2>
        <div class="actions">
          <button onclick={() => (editing = p)}>Bearbeiten</button>
          {#if p.agent}<button onclick={() => openMandate(p)}>Vollmacht erstellen</button>{/if}
          <button class="danger" onclick={() => askDelete(p)}>Löschen</button>
        </div>
      </header>
      <dl class="facts small">
        <dt>Anschrift</dt><dd>{p.address}</dd>
        {#if p.previous_addresses.length}<dt>Früher</dt><dd>{p.previous_addresses.join(" · ")}</dd>{/if}
        {#if p.emails.length}<dt>E-Mail</dt><dd>{p.emails.join(", ")}</dd>{/if}
        {#if p.phones.length}<dt>Telefon</dt><dd>{p.phones.join(", ")}</dd>{/if}
        {#if p.birthdate}<dt>Geburtsdatum</dt><dd>{fmtDate(p.birthdate)}</dd>{/if}
        <dt>Land</dt><dd>{p.country}{p.region ? `-${p.region}` : ""} · Schreiben auf {p.language === "de" ? "Deutsch" : "Englisch"}</dd>
        {#if p.agent}<dt>Vertreten durch</dt><dd>{p.agent.name}, {p.agent.address} ({p.agent.email})</dd>{/if}
      </dl>
    </article>
  {:else}
    <p>Noch kein Profil.</p>
  {/each}
{/if}

<Modal bind:open={delOpen} title="Profil löschen?">
  {#if delTarget}
    <p>
      <strong>{delTarget.full_name}</strong> wird mit allen Vorgängen, Schreiben, Antworten und Nachweisen von diesem Gerät
      gelöscht. Das lässt sich nicht rückgängig machen. Bereits verschickte Anträge bei den Brokern bleiben davon unberührt.
    </p>
    <div class="field">
      <label for="del-confirm">Zur Bestätigung „löschen“ eingeben</label>
      <input id="del-confirm" type="text" bind:value={delConfirm} autocomplete="off" />
    </div>
  {/if}
  {#snippet footer()}
    <button onclick={() => (delOpen = false)}>Abbrechen</button>
    <button class="danger" onclick={doDelete} disabled={delConfirm.trim().toLowerCase() !== "löschen"}>Endgültig löschen</button>
  {/snippet}
</Modal>

<Modal bind:open={mandateOpen} title="Vollmacht erstellen" wide>
  {#if mandateFor}
    <div class="notice warn small">
      <p>
        Eine Vollmacht gilt je Broker. Die vertretene Person ({mandateFor.full_name}) unterschreibt sie; du legst sie dem
        Antrag bei. <strong>RDG-Hinweis:</strong> Unentgeltliche Vertretung im Familien- und Freundeskreis ist erlaubt; für
        Fremde oder gegen Entgelt gelten strengere Regeln.
      </p>
    </div>
    <div class="grid-2">
      <div class="field">
        <label for="md-broker">Broker</label>
        <select id="md-broker" bind:value={mBroker}>
          {#each brokers as b (b.id)}
            <option value={b.id}>{b.name}</option>
          {/each}
        </select>
      </div>
      <div class="field">
        <label for="md-until">Gültig bis</label>
        <input id="md-until" type="date" bind:value={mUntil} min={today()} />
      </div>
    </div>
    <label class="check"><input type="checkbox" bind:checked={mAccess} /> Auch für Auskunft nach Art. 15 DSGVO</label>
    <div class="actions spaced">
      <button class="primary" onclick={makeMandate} disabled={!mBroker || !mUntil}>Vollmacht erzeugen</button>
    </div>
    {#if mandate}
      <h3>{mandate.subject}</h3>
      <pre class="letter print-area">{mandate.body}</pre>
      <div class="actions spaced">
        <CopyField label="Vollmacht" value={mandate.body} buttonOnly />
      </div>
    {/if}
  {/if}
  {#snippet footer()}
    <button onclick={() => (mandateOpen = false)}>Schließen</button>
    <button onclick={() => window.print()} disabled={!mandate}>Drucken</button>
    <button class="primary" onclick={saveMandate} disabled={!mandate}>Als Datei speichern</button>
  {/snippet}
</Modal>

<style>
  .top,
  .row {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 16px;
  }
  h2.first {
    margin-top: 0;
  }
  .spaced {
    margin: 12px 0;
  }
</style>
