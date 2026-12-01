<script lang="ts">
  // Stored results of the free leak checkers that answer by mail (HPI, Uni Bonn,
  // HIBP notifications). Only the leak entries are kept, never the mails.
  import { fmtDate } from "../../lib/format";
  import { t } from "../../lib/i18n.svelte";
  import type { ServiceReport } from "../../lib/types";
  import { SERVICE_NAMES } from "./services";

  let { reports }: { reports: ServiceReport[] } = $props();

  const sorted = $derived([...reports].sort((a, b) => b.received_at.localeCompare(a.received_at)));
</script>

{#if sorted.length}
  <div class="reports">
    <p class="label">{t("leaks.find.services.reports")}</p>
    <ul>
      {#each sorted as r (`${r.service}:${r.email}`)}
        <li class="report">
          <div class="head">
            <div class="who">
              <span class="name">{SERVICE_NAMES[r.service]}</span>
              <span class="meta mono">{r.email} · {t("leaks.find.services.received", { date: fmtDate(r.received_at) })}</span>
            </div>
            <div class="badges">
              {#if r.found}
                <span class="badge attention">{t("leaks.find.services.found", { count: r.entries.length })}</span>
              {:else}
                <span class="badge done">{t("leaks.find.services.notFound")}</span>
              {/if}
              {#if !r.sender_verified}
                <span class="badge danger">{t("leaks.find.services.unverified")}</span>
              {/if}
            </div>
          </div>
          {#if !r.sender_verified}
            <p class="hint">{t("leaks.find.services.unverifiedText")}</p>
          {/if}
          {#if r.entries.length}
            <ul class="entries">
              {#each r.entries as e, i (`${e.name}:${i}`)}
                <li>
                  <span class="e-name">{e.name}</span>
                  <span class="e-meta mono">
                    {[e.domain && e.domain !== e.name ? e.domain : null, e.date, e.verified === undefined ? null : e.verified ? t("leaks.find.services.verified") : t("leaks.find.services.notVerified")]
                      .filter(Boolean)
                      .join(" · ")}
                  </span>
                  {#if e.data.length}
                    <span class="classes">{#each e.data as c (c)}<span class="dc">{c}</span>{/each}</span>
                  {/if}
                  <span class="match small" class:none={!e.breach}>
                    {e.breach ? t("leaks.find.services.matched") : t("leaks.find.services.unmatched")}
                  </span>
                </li>
              {/each}
            </ul>
          {/if}
        </li>
      {/each}
    </ul>
  </div>
{/if}

<style>
  .reports {
    margin-top: 18px;
  }
  .reports > ul,
  .entries {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .reports > ul {
    margin-top: 8px;
  }
  .report {
    background: var(--card-raised);
    border-radius: var(--r-tile);
    padding: 12px 14px;
  }
  .report + .report {
    margin-top: 8px;
  }
  .head {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 6px 12px;
  }
  .who {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .name {
    font-weight: 600;
    font-size: 14px;
  }
  .meta,
  .e-meta {
    font-size: 12px;
    color: var(--muted);
    word-break: break-word;
  }
  .badges {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    align-items: flex-start;
  }
  .hint {
    margin: 6px 0 0;
  }
  .entries {
    margin-top: 8px;
  }
  .entries li {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 8px 0;
    border-top: 1px solid var(--line);
  }
  .e-name {
    font-size: 14px;
    word-break: break-word;
  }
  .classes {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .dc {
    font-size: 12px;
    padding: 1px 9px;
    border-radius: var(--r-pill);
    background: var(--subtle);
    color: var(--ink);
  }
  .match {
    color: var(--success-text);
  }
  .match.none {
    color: var(--muted);
  }
</style>
