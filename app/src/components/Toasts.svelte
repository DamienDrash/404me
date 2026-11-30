<script lang="ts">
  import { CircleCheck, X } from "../lib/icons";
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/i18n.svelte";
</script>

<!-- Glass pills bottom right (docs/DESIGN-LANGUAGE.md §10): success with a
     green tick, errors with a red dot and the word "Error". -->
<div class="toasts" role="status" aria-live="polite">
  {#each app.toasts as toast (toast.id)}
    <div class="toast smoke" class:error={toast.kind === "error"}>
      {#if toast.kind === "error"}
        <span class="dot err" aria-hidden="true"></span>
      {:else}
        <span class="ok" aria-hidden="true"><CircleCheck size={18} /></span>
      {/if}
      <span class="text">{toast.kind === "error" ? `${t("toast.errorPrefix")} ` : ""}{toast.text}</span>
      <button class="x" type="button" aria-label={t("toast.dismiss")} onclick={() => app.dismiss(toast.id)}><X size={14} aria-hidden="true" /></button>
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
    align-items: flex-end;
    gap: 8px;
    z-index: 50;
    max-width: 460px;
  }
  .toast {
    display: flex;
    gap: 10px;
    align-items: center;
    border-radius: 22px;
    padding: 10px 10px 10px 16px;
    font-size: 13px;
    font-weight: 500;
    animation: in var(--t-slow) var(--ease-out) both;
  }
  @keyframes in {
    from {
      opacity: 0;
      transform: translateY(8px);
      filter: blur(4px);
    }
  }
  .ok {
    display: inline-flex;
    color: #4acb92;
    flex: none;
  }
  .err {
    width: 9px;
    height: 9px;
    background: #ff6b5e;
  }
  .text {
    flex: 1;
  }
  .x {
    width: 26px;
    min-height: 26px;
    padding: 0;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.08);
    border: 1px solid var(--glass-rim);
    color: var(--glass-text);
    box-shadow: none;
    flex: none;
  }
  .x:focus-visible {
    outline-color: #fff;
  }
</style>
