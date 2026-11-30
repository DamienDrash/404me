<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n.svelte";

  let { label, value, multiline = false, buttonOnly = false }: { label: string; value: string; multiline?: boolean; buttonOnly?: boolean } = $props();
  let copied = $state(false);

  async function copy() {
    try {
      await navigator.clipboard.writeText(value);
      copied = true;
      setTimeout(() => (copied = false), 1500);
    } catch {
      app.toast(t("copy.failed"), "error");
    }
  }
</script>

{#if buttonOnly}
  <button type="button" onclick={copy} disabled={!value}>{copied ? `✓ ${t("copy.copied")}` : t("copy.copyLabel", { label })}</button>
  <span class="sr-only" aria-live="polite">{copied ? t("copy.labelCopied", { label }) : ""}</span>
{:else}
<div class="copy-field">
  <div class="text">
    <span class="label">{label}</span>
    {#if multiline}
      <pre class="value">{value || "–"}</pre>
    {:else}
      <span class="value">{value || "–"}</span>
    {/if}
  </div>
  <button type="button" class="ghost" onclick={copy} disabled={!value} aria-label={t("copy.copyLabel", { label })}>
    {copied ? `✓ ${t("copy.copied")}` : t("copy.copy")}
  </button>
  <span class="sr-only" aria-live="polite">{copied ? t("copy.labelCopied", { label }) : ""}</span>
</div>
{/if}

<style>
  .copy-field {
    display: flex;
    gap: 12px;
    align-items: flex-start;
    justify-content: space-between;
    padding: 8px 0;
    border-bottom: 1px solid var(--border);
  }
  .text {
    min-width: 0;
    flex: 1;
  }
  .label {
    display: block;
    font-size: 0.8rem;
    color: var(--muted);
    font-family: var(--mono);
  }
  .value {
    word-break: break-word;
  }
  pre.value {
    white-space: pre-wrap;
    margin: 2px 0 0;
    font-family: var(--sans);
    font-size: 0.92rem;
    max-height: 160px;
    overflow: auto;
  }
</style>
