<script lang="ts">
  import { api } from "../lib/api";
  import { app } from "../lib/app.svelte";
  import { LOCALES, i18n, isLocale, t } from "../lib/i18n.svelte";
  import type { Profile } from "../lib/types";

  interface Props {
    profile?: Profile | null;
    submitLabel?: string;
    onsaved: (p: Profile) => void;
    oncancel?: () => void;
  }
  let { profile = null, submitLabel, onsaved, oncancel }: Props = $props();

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

  // German federal states keep their official names in every UI language.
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
  // New profiles start with the UI language as preferred language.
  let language = $state<string>(init && isLocale(init.language) ? init.language : i18n.locale);
  /** "" = automatic (language of the broker's country). */
  let letterLanguage = $state<string>(init?.letter_language ?? "");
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
      error = t("profileForm.agentIncomplete");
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
        letter_language: letterLanguage || null,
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
    <label for="pf-name">{t("profileForm.fullName")} *</label>
    <input id="pf-name" type="text" bind:value={fullName} required minlength="3" autocomplete="name" />
  </div>
  <div class="field">
    <label for="pf-address">{t("profileForm.address")} *</label>
    <input id="pf-address" type="text" bind:value={address} required minlength="5" placeholder={t("profileForm.addressPlaceholder")} />
    <div class="hint">{t("profileForm.addressHint")}</div>
  </div>
  <div class="field">
    <label for="pf-prev">{t("profileForm.previousAddresses")}</label>
    <textarea id="pf-prev" bind:value={previous} rows="2"></textarea>
    <div class="hint">{t("profileForm.previousHint")}</div>
  </div>
  <div class="grid-2">
    <div class="field">
      <label for="pf-emails">{t("profileForm.emails")}</label>
      <textarea id="pf-emails" bind:value={emails} rows="2"></textarea>
      <div class="hint">{t("profileForm.onePerLine")}</div>
    </div>
    <div class="field">
      <label for="pf-phones">{t("profileForm.phones")}</label>
      <textarea id="pf-phones" bind:value={phones} rows="2"></textarea>
      <div class="hint">{t("profileForm.onePerLine")}</div>
    </div>
  </div>
  <div class="grid-2">
    <div class="field">
      <label for="pf-birth">{t("profileForm.birthdate")}</label>
      <input id="pf-birth" type="date" bind:value={birthdate} />
      <div class="hint">{t("profileForm.birthdateHint")}</div>
    </div>
    <div class="field">
      <label for="pf-lang">{t("profileForm.language")}</label>
      <select id="pf-lang" bind:value={language}>
        {#each LOCALES as l (l.code)}
          <option value={l.code} lang={l.code}>{l.name}</option>
        {/each}
      </select>
      <div class="hint">{t("profileForm.languageHint")}</div>
    </div>
  </div>
  <div class="field">
    <label for="pf-letter-lang">{t("profileForm.letterLanguage")}</label>
    <select id="pf-letter-lang" bind:value={letterLanguage} aria-describedby="pf-letter-lang-hint">
      <option value="">{t("profileForm.letterLanguageAuto")}</option>
      {#each LOCALES as l (l.code)}
        <option value={l.code} lang={l.code}>{l.name}</option>
      {/each}
    </select>
    <div class="hint" id="pf-letter-lang-hint">{t("profileForm.letterLanguageHint")}</div>
  </div>
  <div class="grid-2">
    <div class="field">
      <label for="pf-country">{t("profileForm.country")} *</label>
      <input id="pf-country" type="text" bind:value={country} required maxlength="2" minlength="2" />
    </div>
    <div class="field">
      <label for="pf-region">{country.toUpperCase() === "DE" ? `${t("profileForm.state")} *` : t("profileForm.region")}</label>
      {#if country.toUpperCase() === "DE"}
        <!-- Required: complaints go to the authority of the federal state (B2 round 1, P1). -->
        <select id="pf-region" bind:value={region} required>
          <option value="">{t("profileForm.pleaseChoose")}</option>
          {#each REGIONS as [code, name] (code)}
            <option value={code}>{name}</option>
          {/each}
        </select>
      {:else}
        <input id="pf-region" type="text" bind:value={region} />
      {/if}
      <div class="hint">{t("profileForm.regionHint")}</div>
    </div>
  </div>

  <fieldset>
    <legend>{t("profileForm.agent")}</legend>
    <label class="check">
      <input type="checkbox" bind:checked={hasAgent} />
      <span>{t("profileForm.agentCheck")}</span>
    </label>
    {#if hasAgent}
      <div class="notice warn small" role="note">
        <p>
          <strong>{t("profileForm.rdgTitle")}</strong> {t("profileForm.rdgText")}
        </p>
      </div>
      <div class="field">
        <label for="pf-ag-name">{t("profileForm.agentName")} *</label>
        <input id="pf-ag-name" type="text" bind:value={agentName} />
      </div>
      <div class="field">
        <label for="pf-ag-addr">{t("profileForm.agentAddress")} *</label>
        <input id="pf-ag-addr" type="text" bind:value={agentAddress} />
      </div>
      <div class="field">
        <label for="pf-ag-mail">{t("profileForm.agentEmail")} *</label>
        <input id="pf-ag-mail" type="email" bind:value={agentEmail} />
      </div>
    {/if}
  </fieldset>

  <p class="hint">{t("profileForm.storageHint")}</p>
  <div class="actions">
    <button class="primary" type="submit" disabled={saving}>{saving ? t("common.saving") : (submitLabel ?? t("profileForm.submit"))}</button>
    {#if oncancel}<button type="button" onclick={oncancel}>{t("common.cancel")}</button>{/if}
  </div>
</form>
