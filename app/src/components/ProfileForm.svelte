<script lang="ts">
  import { api } from "../lib/api";
  import { app } from "../lib/app.svelte";
  import type { Profile } from "../lib/types";

  interface Props {
    profile?: Profile | null;
    submitLabel?: string;
    onsaved: (p: Profile) => void;
    oncancel?: () => void;
  }
  let { profile = null, submitLabel = "Profil speichern", onsaved, oncancel }: Props = $props();

  const REGIONS: [string, string][] = [
    ["BW", "Baden-Württemberg"],
    ["BY", "Bayern"],
    ["BE", "Berlin"],
    ["BB", "Brandenburg"],
    ["HB", "Bremen"],
    ["HH", "Hamburg"],
    ["HE", "Hessen"],
    ["MV", "Mecklenburg-Vorpommern"],
    ["NI", "Niedersachsen"],
    ["NW", "Nordrhein-Westfalen"],
    ["RP", "Rheinland-Pfalz"],
    ["SL", "Saarland"],
    ["SN", "Sachsen"],
    ["ST", "Sachsen-Anhalt"],
    ["SH", "Schleswig-Holstein"],
    ["TH", "Thüringen"],
  ];

  // Form state is initialised once from the profile being edited.
  // svelte-ignore state_referenced_locally
  const init = profile;
  let fullName = $state(init?.full_name ?? "");
  let address = $state(init?.address ?? "");
  let previous = $state((init?.previous_addresses ?? []).join("\n"));
  let emails = $state((init?.emails ?? []).join("\n"));
  let phones = $state((init?.phones ?? []).join("\n"));
  let birthdate = $state(init?.birthdate ?? "");
  let country = $state(init?.country ?? "DE");
  let region = $state(init?.region ?? "");
  let language = $state(init?.language ?? "de");
  let hasAgent = $state(!!init?.agent);
  let agentName = $state(init?.agent?.name ?? "");
  let agentAddress = $state(init?.agent?.address ?? "");
  let agentEmail = $state(init?.agent?.email ?? "");
  let saving = $state(false);
  let error = $state("");

  const lines = (s: string) =>
    s
      .split(/\n|;/)
      .map((x) => x.trim())
      .filter(Boolean);

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    error = "";
    if (hasAgent && (!agentName.trim() || !agentAddress.trim() || !agentEmail.trim())) {
      error = "Für die Vertretung bitte Name, Anschrift und E-Mail angeben.";
      return;
    }
    saving = true;
    try {
      const p = await api.saveProfile({
        id: init?.id ?? "",
        full_name: fullName.trim(),
        address: address.trim(),
        previous_addresses: lines(previous),
        emails: lines(emails),
        phones: lines(phones),
        birthdate: birthdate || null,
        country: country.trim().toUpperCase(),
        region: country.trim().toUpperCase() === "DE" ? region || null : region.trim() || null,
        language,
        agent: hasAgent ? { name: agentName.trim(), address: agentAddress.trim(), email: agentEmail.trim() } : null,
      });
      await app.refreshProfiles();
      onsaved(p);
    } catch (err) {
      app.error(err);
    } finally {
      saving = false;
    }
  }
</script>

<form onsubmit={submit}>
  {#if error}<div class="error" role="alert">{error}</div>{/if}
  <div class="field">
    <label for="pf-name">Vollständiger Name *</label>
    <input id="pf-name" type="text" bind:value={fullName} required minlength="3" autocomplete="name" />
  </div>
  <div class="field">
    <label for="pf-address">Aktuelle Anschrift *</label>
    <input id="pf-address" type="text" bind:value={address} required minlength="5" placeholder="Musterstraße 1, 12345 Musterstadt" />
    <div class="hint">In einer Zeile: Straße Nr, PLZ Ort.</div>
  </div>
  <div class="field">
    <label for="pf-prev">Frühere Anschriften</label>
    <textarea id="pf-prev" bind:value={previous} rows="2"></textarea>
    <div class="hint">Eine pro Zeile. Hilft Brokern, alte Datensätze zu finden.</div>
  </div>
  <div class="grid-2">
    <div class="field">
      <label for="pf-emails">E-Mail-Adressen</label>
      <textarea id="pf-emails" bind:value={emails} rows="2"></textarea>
      <div class="hint">Eine pro Zeile.</div>
    </div>
    <div class="field">
      <label for="pf-phones">Telefonnummern</label>
      <textarea id="pf-phones" bind:value={phones} rows="2"></textarea>
      <div class="hint">Eine pro Zeile.</div>
    </div>
  </div>
  <div class="grid-2">
    <div class="field">
      <label for="pf-birth">Geburtsdatum (optional)</label>
      <input id="pf-birth" type="date" bind:value={birthdate} />
      <div class="hint">Wird nur Brokern genannt, die es zum Abgleich nutzen (z. B. Auskunfteien).</div>
    </div>
    <div class="field">
      <label for="pf-lang">Sprache der Schreiben</label>
      <select id="pf-lang" bind:value={language}>
        <option value="de">Deutsch</option>
        <option value="en">English</option>
      </select>
    </div>
  </div>
  <div class="grid-2">
    <div class="field">
      <label for="pf-country">Land (ISO-Code) *</label>
      <input id="pf-country" type="text" bind:value={country} required maxlength="2" minlength="2" />
    </div>
    <div class="field">
      <label for="pf-region">{country.toUpperCase() === "DE" ? "Bundesland" : "Region (optional)"}</label>
      {#if country.toUpperCase() === "DE"}
        <select id="pf-region" bind:value={region}>
          <option value="">– bitte wählen –</option>
          {#each REGIONS as [code, name] (code)}
            <option value={code}>{name}</option>
          {/each}
        </select>
      {:else}
        <input id="pf-region" type="text" bind:value={region} />
      {/if}
      <div class="hint">Bestimmt die zuständige Datenschutz-Aufsichtsbehörde für Beschwerden.</div>
    </div>
  </div>

  <fieldset>
    <legend>Vertretung</legend>
    <label class="check">
      <input type="checkbox" bind:checked={hasAgent} />
      <span>Jemand anderes handelt mit schriftlicher Vollmacht für diese Person (z. B. in der Familie).</span>
    </label>
    {#if hasAgent}
      <div class="notice warn small" role="note">
        <p>
          <strong>Hinweis zum Rechtsdienstleistungsgesetz (RDG):</strong> Unentgeltliche Hilfe im Familien- und
          Freundeskreis ist erlaubt (§ 6 Abs. 1 RDG). Wer für Fremde oder gegen Geld handelt, braucht eine eigene
          rechtliche Grundlage. Für jeden Broker ist eine schriftliche Vollmacht nötig – 404ME erstellt sie im Profil.
        </p>
      </div>
      <div class="field">
        <label for="pf-ag-name">Name der bevollmächtigten Person *</label>
        <input id="pf-ag-name" type="text" bind:value={agentName} />
      </div>
      <div class="field">
        <label for="pf-ag-addr">Anschrift *</label>
        <input id="pf-ag-addr" type="text" bind:value={agentAddress} />
      </div>
      <div class="field">
        <label for="pf-ag-mail">E-Mail für Antworten *</label>
        <input id="pf-ag-mail" type="email" bind:value={agentEmail} />
      </div>
    {/if}
  </fieldset>

  <p class="hint">Gespeichert wird nur auf diesem Gerät, verschlüsselt. Kein Ausweis, keine Ausweisnummer.</p>
  <div class="actions">
    <button class="primary" type="submit" disabled={saving}>{saving ? "Speichert …" : submitLabel}</button>
    {#if oncancel}<button type="button" onclick={oncancel}>Abbrechen</button>{/if}
  </div>
</form>
