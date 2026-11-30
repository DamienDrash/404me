<script lang="ts">
  // Status pill (docs/DESIGN-LANGUAGE.md §6.4): dot + word, colour never alone.
  // Lime = you need to act; red dot = overdue/rejected; green dot = done.
  import { ATTENTION, statusLabel } from "../lib/format";
  import type { Status } from "../lib/types";

  let { status }: { status: Status } = $props();
  const danger = $derived(status === "overdue" || status === "rejected");
  const attention = $derived(!danger && ATTENTION.includes(status));
  const done = $derived(status === "completed");
</script>

<span class="badge" class:attention class:danger class:done>{statusLabel(status)}</span>
