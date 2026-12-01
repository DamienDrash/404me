<script lang="ts">
  // CC BY 4.0 attribution for the leak data (Have I Been Pwned). Must be visible
  // wherever leak data are shown (licence requirement, crates/core/src/leaks.rs).
  import { api } from "../../lib/api";
  import { attempt } from "../../lib/app.svelte";
  import { t } from "../../lib/i18n.svelte";
  import type { BreachListInfo } from "../../lib/types";

  let { info, inline = false }: { info: BreachListInfo | null; inline?: boolean } = $props();
  const open = (url: string) => attempt(() => api.openExternal(url));
</script>

<p class="attribution small" class:inline>
  <span class="lbl">{t("leaks.attribution")}:</span>
  <button type="button" class="link" onclick={() => open("https://haveibeenpwned.com")}>Have I Been Pwned</button>,
  <button type="button" class="link" onclick={() => open(info?.license_url ?? "https://creativecommons.org/licenses/by/4.0/")}>CC BY 4.0</button>
</p>

<style>
  .attribution {
    color: var(--muted);
    margin: 0;
    padding-top: 12px;
    border-top: 1px solid var(--line);
  }
  .attribution.inline {
    border-top: none;
    padding-top: 0;
  }
  .lbl {
    margin-right: 2px;
  }
  button.link {
    font-size: inherit;
  }
</style>
