<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { api } from "./lib/api";
  import { app, attempt, type Route } from "./lib/app.svelte";
  import type { Notices } from "./lib/types";
  import Toasts from "./components/Toasts.svelte";
  import Onboarding from "./screens/Onboarding.svelte";
  import Overview from "./screens/Overview.svelte";
  import Catalog from "./screens/Catalog.svelte";
  import CaseView from "./screens/CaseView.svelte";
  import FormAssistant from "./screens/FormAssistant.svelte";
  import Profiles from "./screens/Profiles.svelte";
  import Settings from "./screens/Settings.svelte";
  import Help from "./screens/Help.svelte";

  let loadError = $state("");
  let retrying = $state(false);

  const NAV: { route: Route["name"]; label: string; key: string }[] = [
    { route: "overview", label: "Übersicht", key: "1" },
    { route: "catalog", label: "Broker-Katalog", key: "2" },
    { route: "profiles", label: "Profile", key: "3" },
    { route: "settings", label: "Einstellungen", key: "4" },
    { route: "help", label: "Rechtliches & Hilfe", key: "5" },
  ];

  onMount(() => {
    app.refreshStatus().catch((e) => (loadError = String(e)));
    const unlisten = listen<Notices>("notices", (ev) => {
      app.notices = ev.payload;
    });
    return () => {
      unlisten.then((f) => f());
    };
  });

  function onKey(e: KeyboardEvent) {
    // Cmd/Ctrl + 1..5 switches screens.
    if (!(e.metaKey || e.ctrlKey) || !app.status?.initialized) return;
    const item = NAV.find((n) => n.key === e.key);
    if (item) {
      e.preventDefault();
      app.go({ name: item.route } as Route);
    }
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
  const active = $derived(app.route.name === "case" || app.route.name === "form" ? "overview" : app.route.name);
</script>

<svelte:window onkeydown={onKey} />

{#if loadError}
  <main class="center">
    <h1>404ME konnte nicht starten</h1>
    <div class="error">{loadError}</div>
  </main>
{:else if app.status === null}
  <main class="center" aria-busy="true">
    <p class="mono cursor">404ME startet</p>
  </main>
{:else if app.status.open_error}
  <main class="center">
    <h1 tabindex="-1">Daten können nicht geöffnet werden</h1>
    <p>
      Die verschlüsselte Datenbank unter <code>{app.status.data_dir}</code> ist vorhanden, aber der Schlüssel aus dem
      Schlüsselbund des Betriebssystems konnte nicht gelesen werden.
    </p>
    <div class="error">{app.status.open_error}</div>
    <p class="muted">Erlaube 404ME den Zugriff auf den Schlüsselbund-Eintrag „404ME / database-key“ und versuche es erneut.</p>
    <button class="primary" onclick={retry} disabled={retrying}>Erneut versuchen</button>
  </main>
{:else if showOnboarding}
  <Onboarding />
{:else}
  <a class="skip" href="#main">Zum Inhalt springen</a>
  <div class="layout">
    <nav aria-label="Hauptnavigation">
      <div class="brand">
        <picture>
          <source srcset="/logo-black.png" media="(prefers-color-scheme: light)" />
          <img src="/logo-white.png" alt="404ME" width="96" height="96" />
        </picture>
        <span class="tagline mono">Person not found<span class="cursor"></span></span>
      </div>
      <ul>
        {#each NAV as item (item.route)}
          <li>
            <button
              class="nav-item"
              class:active={active === item.route}
              aria-current={active === item.route ? "page" : undefined}
              onclick={() => app.go({ name: item.route } as Route)}
              title={`⌘${item.key}`}
            >
              <span>{item.label}</span>
              {#if item.route === "overview" && app.noticeCount > 0}
                <span class="badge solid" aria-label={`${app.noticeCount} neue Hinweise`}>{app.noticeCount}</span>
              {/if}
            </button>
          </li>
        {/each}
      </ul>
      <div class="foot small muted">
        <p>Alle Daten bleiben auf diesem Gerät.</p>
        <p class="mono">v{app.status.version}{app.status.catalog_version ? ` · Katalog ${app.status.catalog_version}` : ""}</p>
      </div>
    </nav>
    <main id="main">
      {#if app.route.name === "overview"}
        <Overview />
      {:else if app.route.name === "catalog"}
        <Catalog />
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
    grid-template-columns: 232px 1fr;
    height: 100vh;
  }
  nav {
    border-right: 1px solid var(--border);
    background: var(--bg);
    display: flex;
    flex-direction: column;
    padding: 20px 12px;
    overflow-y: auto;
  }
  .brand {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    padding: 0 8px 20px;
  }
  .brand img {
    width: 84px;
    height: 84px;
    display: block;
  }
  .tagline {
    font-size: 0.8rem;
    color: var(--muted);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .nav-item {
    width: 100%;
    justify-content: space-between;
    background: transparent;
    border: 1px solid transparent;
    padding: 9px 10px;
    font-size: 0.9rem;
  }
  .nav-item:hover {
    border-color: var(--border-strong);
  }
  .nav-item.active {
    background: var(--surface-2);
    border-color: var(--border-strong);
  }
  .nav-item.active span:first-child::before {
    content: "> ";
    color: var(--accent);
  }
  .foot {
    margin-top: auto;
    padding: 16px 8px 0;
  }
  .foot p {
    margin: 0 0 4px;
  }
  main {
    overflow-y: auto;
    padding: 28px 36px 64px;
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
    background: var(--accent);
    color: var(--accent-ink);
    padding: 8px 12px;
  }
  .skip:focus {
    left: 8px;
  }
</style>
