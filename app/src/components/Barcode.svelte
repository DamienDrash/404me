<script lang="ts">
  // Deadline barcode (R2 "last runs" sparkline, docs/DESIGN-LANGUAGE.md §6.5):
  // one bar per day from sending to the deadline. Past days are ink, days
  // after the deadline red, remaining days hatched. Decorative; the text
  // next to it states the deadline.
  let { from, to, now = new Date().toISOString(), max = 40 }: { from: string; to: string; now?: string; max?: number } = $props();

  const DAY = 86_400_000;
  const bars = $derived.by(() => {
    const a = new Date(from).getTime();
    const b = new Date(to).getTime();
    const n = new Date(now).getTime();
    if (!(b > a)) return [];
    const total = Math.round((Math.max(b, n) - a) / DAY);
    const step = Math.max(1, Math.ceil(total / max));
    const out: ("past" | "late" | "future")[] = [];
    for (let d = 0; d < total; d += step) {
      const at = a + d * DAY;
      out.push(at > n ? "future" : at > b ? "late" : "past");
    }
    return out;
  });
</script>

{#if bars.length}
  <span class="barcode" aria-hidden="true">
    {#each bars as k, i (i)}<span class="bar {k}"></span>{/each}
  </span>
{/if}

<style>
  .barcode {
    display: inline-flex;
    gap: 2px;
    align-items: stretch;
    height: 16px;
    vertical-align: middle;
  }
  .bar {
    width: 2px;
    border-radius: 1px;
    background: var(--ink);
  }
  .bar.late {
    background: var(--danger);
  }
  .bar.future {
    background: repeating-linear-gradient(45deg, var(--line-strong) 0 1px, transparent 1px 3px);
    outline: 1px solid var(--line);
  }
  @media (forced-colors: active) {
    .bar {
      forced-color-adjust: none;
      background: CanvasText;
    }
    .bar.future {
      background: Canvas;
      outline-color: CanvasText;
    }
  }
</style>
