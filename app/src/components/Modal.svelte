<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../lib/i18n.svelte";

  interface Props {
    open: boolean;
    title: string;
    wide?: boolean;
    onclose?: () => void;
    children: Snippet;
    footer?: Snippet;
  }

  let { open = $bindable(), title, wide = false, onclose, children, footer }: Props = $props();
  let dialog: HTMLDialogElement | undefined = $state();
  const titleId = `modal-${Math.random().toString(36).slice(2)}`;

  $effect(() => {
    if (!dialog) return;
    if (open && !dialog.open) dialog.showModal();
    if (!open && dialog.open) dialog.close();
  });

  function close() {
    open = false;
    onclose?.();
  }
</script>

<!-- Native <dialog>: focus trap, Esc to close and inert background come for free. -->
<dialog bind:this={dialog} class:wide aria-labelledby={titleId} onclose={close}>
  {#if open}
    <header>
      <h2 id={titleId}>{title}</h2>
      <button class="ghost" type="button" aria-label={t("common.close")} onclick={close}>✕</button>
    </header>
    <div class="body">
      {@render children()}
    </div>
    {#if footer}
      <footer class="actions">
        {@render footer()}
      </footer>
    {/if}
  {/if}
</dialog>

<style>
  dialog {
    background: var(--surface);
    color: var(--text);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius);
    padding: 0;
    width: min(560px, calc(100vw - 48px));
    max-height: calc(100vh - 64px);
  }
  dialog.wide {
    width: min(860px, calc(100vw - 48px));
  }
  dialog::backdrop {
    background: rgba(0, 0, 0, 0.7);
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 14px 18px;
    border-bottom: 1px solid var(--border);
    position: sticky;
    top: 0;
    background: var(--surface);
  }
  h2 {
    margin: 0;
    font-size: 1.05rem;
  }
  .body {
    padding: 18px;
  }
  footer {
    justify-content: flex-end;
    padding: 12px 18px;
    border-top: 1px solid var(--border);
    position: sticky;
    bottom: 0;
    background: var(--surface);
  }
</style>
