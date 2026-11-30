<script lang="ts">
  import PageHeader from "../components/PageHeader.svelte";
  import { api } from "../lib/api";
  import { attempt } from "../lib/app.svelte";
  import { statusLabel } from "../lib/format";
  import { t } from "../lib/i18n.svelte";
  import { LEGAL_DOCS_URL, REPO_URL, SPONSORS_URL } from "../lib/links";

  // Each rule has help.rules.<id>.title and help.rules.<id>.text in the locale files.
  const RULES = [
    "local",
    "emailFirst",
    "noCaptcha",
    "bundle",
    "mandate",
    "noId",
    "searchSelf",
    "deadlines",
    "noAbuse",
    "evidence",
    "rejection",
  ] as const;

  const open = (url: string) => attempt(() => api.openExternal(url));
</script>

<PageHeader crumb={t("nav.help")} title={t("nav.help")} />

<div class="notice warn">
  <p><strong>{t("help.disclaimerTitle")}</strong> {t("help.disclaimerText")}</p>
</div>

<h2>{t("help.rulesTitle")}</h2>
<p class="muted">{t("help.rulesIntro")}</p>
<ol class="rules">
  {#each RULES as r (r)}
    <li>
      <h3>{t(`help.rules.${r}.title`)}</h3>
      <p>{t(`help.rules.${r}.text`)}</p>
    </li>
  {/each}
</ol>

<h2>{t("help.flowTitle")}</h2>
<p class="mono small flow">
  {statusLabel("draft")} → {statusLabel("sent")} → ({statusLabel("query")}) → {statusLabel("completed")}<br />
  {statusLabel("sent")} → {statusLabel("overdue")} → {statusLabel("reminded")} → {t("help.flowComplaint")} → {statusLabel("completed")}<br />
  {statusLabel("rejected")} → {t("help.flowRejected")}<br />
  {statusLabel("completed")} → {statusLabel("refound")} → {t("help.flowNewRequest")}
</p>

<h2>{t("help.moreTitle")}</h2>
<div class="actions">
  <button onclick={() => open(LEGAL_DOCS_URL)}>{t("help.legalDocs")}</button>
  <button onclick={() => open(REPO_URL)}>{t("help.repo")}</button>
  <button onclick={() => open(SPONSORS_URL)}>{t("support.button")}</button>
</div>
<p class="small muted spaced">{t("help.license")}</p>
<p class="small muted">{t("support.text")}</p>
<p class="small muted">{t("help.copyright")}</p>

<style>
  .rules {
    padding-left: 22px;
    max-width: 780px;
  }
  .rules li {
    margin-bottom: 14px;
  }
  .rules h3 {
    margin-bottom: 2px;
  }
  .rules li::marker {
    font-family: var(--mono);
    color: var(--accent);
  }
  .flow {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 12px 16px;
    max-width: 780px;
  }
  .spaced {
    margin-top: 14px;
  }
</style>
