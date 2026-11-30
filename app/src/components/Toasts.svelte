<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n.svelte";
</script>

<div class="toasts" role="status" aria-live="polite">
  {#each app.toasts as toast (toast.id)}
    <div class="toast" class:error={toast.kind === "error"}>
      <span>{toast.kind === "error" ? `${t("toast.errorPrefix")} ` : ""}{toast.text}</span>
      <button class="ghost" type="button" aria-label={t("toast.dismiss")} onclick={() => app.dismiss(toast.id)}>✕</button>
    </div>
  {/each}
</div>

<style>
  .toasts {
    position: fixed;
    right: 20px;
    bottom: 20px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    z-index: 50;
    max-width: 440px;
  }
  .toast {
    display: flex;
    gap: 10px;
    align-items: flex-start;
    justify-content: space-between;
    background: var(--surface-2);
    color: var(--text);
    border: 1px solid var(--border-strong);
    border-left: 4px solid var(--accent);
    border-radius: var(--radius);
    padding: 10px 12px;
    font-size: 0.92rem;
  }
  .toast.error {
    border-left-color: var(--text);
    border-style: solid solid solid solid;
  }
</style>
