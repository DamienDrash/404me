<script lang="ts">
  import { onMount, tick } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { api } from "./lib/api";
  import { app, attempt } from "./lib/app.svelte";
  import { t } from "./lib/i18n.svelte";
  import { localizeError } from "./lib/format";
  import type { Notices } from "./lib/types";
  import Toasts from "./components/Toasts.svelte";
  import Sidebar from "./components/Sidebar.svelte";
  import Onboarding from "./screens/Onboarding.svelte";
  import Overview from "./screens/Overview.svelte";
  import Dashboard from "./screens/Dashboard.svelte";
  import Catalog from "./screens/Catalog.svelte";
  import Leaks from "./screens/Leaks.svelte";
  import CaseView from "./screens/CaseView.svelte";
  import FormAssistant from "./screens/FormAssistant.svelte";
  import Profiles from "./screens/Profiles.svelte";
  import Settings from "./screens/Settings.svelte";
  import Help from "./screens/Help.svelte";

  let loadError = $state("");
  let retrying = $state(false);

  onMount(() => {
    app.refreshStatus().catch((e) => (loadError = localizeError(e)));
    const unlisten = listen<Notices>("notices", (ev) => {
      app.notices = ev.payload;
    });
    return () => {
      unlisten.then((f) => f());
    };
  });

  // On a screen change, move focus to the new screen's heading so screen
  // readers announce it and keyboard users start at the top (B6).
  let firstRoute = true;
  $effect(() => {
    void app.route;
    if (firstRoute) {
      firstRoute = false;
      return;
    }
    // Some screens (a case) load their data first, so their heading appears a
    // little later: look for it for up to a second.
    const run = ++focusRun;
    // Take the focus after the new screen rendered (the old screen's button is gone).
    tick().then(() => focusHeading(20, run, document.activeElement));
  });

  let focusRun = 0;
  /** Stops when another route change started, or the user moved focus meanwhile. */
  function focusHeading(triesLeft: number, run: number, startFocus: Element | null) {
    if (run !== focusRun || document.activeElement !== startFocus) return;
    const h = document.querySelector<HTMLElement>("main h1");
    if (!h) {
      if (triesLeft > 0) setTimeout(() => focusHeading(triesLeft - 1, run, startFocus), 50);
      return;
    }
    if (!h.hasAttribute("tabindex")) h.setAttribute("tabindex", "-1");
    h.focus({ preventScroll: false });
  }

  async function retry() {
    retrying = true;
    await attempt(async () => {
      await api.retryOpen();
      await app.refreshStatus();
    });
    retrying = false;
  }

  const showOnboarding = $derived(
    app.status !== null && (!app.status.initialized || (!app.status.has_profiles && !app.onboardingDone)) && !app.status.open_error,
  );
</script>

{#if loadError}
  <main class="center">
    <h1>{t("app.startFailed")}</h1>
    <div class="error">{loadError}</div>
  </main>
{:else if app.status === null}
  <main class="center" aria-busy="true">
    <p class="mono cursor">{t("app.starting")}</p>
  </main>
{:else if app.status.open_error}
  <main class="center">
    <h1 tabindex="-1">{t("app.openErrorTitle")}</h1>
    <p>
      {t("app.openErrorBefore")} <code>{app.status.data_dir}</code> {t("app.openErrorAfter")}
    </p>
    <div class="error">{app.status.open_error}</div>
    <p class="muted">{t("app.openErrorHint", { entry: "404ME / database-key" })}</p>
    <button class="primary" onclick={retry} disabled={retrying}>{t("app.retry")}</button>
  </main>
{:else if showOnboarding}
  <Onboarding />
{:else}
  <a class="skip" href="#main">{t("app.skipToContent")}</a>
  <div class="layout">
    <Sidebar />
    <main id="main" tabindex="-1">
      {#if app.route.name === "dashboard"}
        <Dashboard />
      {:else if app.route.name === "overview"}
        <Overview />
      {:else if app.route.name === "catalog"}
        <Catalog />
      {:else if app.route.name === "leaks"}
        {#key app.route.id}<Leaks id={app.route.id} />{/key}
      {:else if app.route.name === "case"}
        {#key app.route.id}<CaseView id={app.route.id} />{/key}
      {:else if app.route.name === "form"}
        {#key app.route.id}<FormAssistant id={app.route.id} />{/key}
      {:else if app.route.name === "profiles"}
        <Profiles />
      {:else if app.route.name === "settings"}
        <Settings />
      {:else if app.route.name === "help"}
        <Help />
      {/if}
    </main>
  </div>
{/if}
<Toasts />

<style>
  .layout {
    display: grid;
    grid-template-columns: auto 1fr;
    height: 100vh;
  }
  main {
    overflow-y: auto;
    padding: 32px 40px 72px;
  }
  main#main > :global(*) {
    max-width: 1180px;
  }
  main.center {
    max-width: 640px;
    margin: 12vh auto 0;
    padding: 24px;
  }
  .skip {
    position: absolute;
    left: -9999px;
    top: 8px;
    z-index: 100;
    background: var(--btn);
    color: var(--btn-ink);
    padding: 8px 14px;
    border-radius: 999px;
  }
  /* The skip link moves focus to <main>; WebKit needs tabindex for that (B6). */
  #main:focus {
    outline: none;
  }
  .skip:focus {
    left: 8px;
  }
</style>
