<script lang="ts">
  import { ATTENTION, STATUS_LABEL } from "../lib/format";
  import type { Status } from "../lib/types";

  let { status }: { status: Status } = $props();
  const attention = $derived(ATTENTION.includes(status));
  const done = $derived(status === "completed" || status === "escalated");
</script>

<span class="badge" class:attention class:done>{STATUS_LABEL[status]}</span>
