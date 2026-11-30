<script lang="ts">
  import { LOCALES, i18n, isLocale, t } from "../lib/i18n.svelte";

  let { id = "locale-switcher" }: { id?: string } = $props();

  function change(e: Event) {
    const v = (e.currentTarget as HTMLSelectElement).value;
    if (isLocale(v)) i18n.set(v);
  }
</script>

<div class="locale">
  <label for={id}>{t("locale.label")}</label>
  <select {id} value={i18n.locale} onchange={change}>
    {#each LOCALES as l (l.code)}
      <option value={l.code} lang={l.code}>{l.name}</option>
    {/each}
  </select>
</div>

<style>
  .locale {
    display: flex;
    flex-direction: column;
    gap: 4px;
    max-width: 240px;
  }
</style>
