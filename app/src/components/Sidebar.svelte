<script lang="ts">
  // Glass sidebar with liquid active tab and white context rail
  // (docs/DESIGN-LANGUAGE.md §6.1). The liquid tab is one absolutely
  // positioned shape whose top and bottom edges move at different speeds,
  // so it stretches towards the new item and settles – it never fades.
  import { onMount, tick } from "svelte";
  import type { Component } from "svelte";
  import { ChevronLeft, ChevronRight, Inbox, LayoutDashboard, Library, LifeBuoy, Plus, Search, Settings, ShieldAlert, Users } from "../lib/icons";
  import { api } from "../lib/api";
  import { app, attempt, type Route } from "../lib/app.svelte";
  import { t } from "../lib/i18n.svelte";
  import ProgressRing from "./ProgressRing.svelte";

  interface NavItem {
    route: Route["name"];
    label: string;
    key: string;
    icon: Component;
  }

  const NAV: NavItem[] = [
    { route: "dashboard", label: "nav.dashboard", key: "1", icon: LayoutDashboard },
    { route: "overview", label: "nav.overview", key: "2", icon: Inbox },
    { route: "catalog", label: "nav.catalog", key: "3", icon: Library },
    // ⌘1–6 stay as they were; the leak screen came later and takes ⌘7.
    { route: "leaks", label: "nav.leaks", key: "7", icon: ShieldAlert },
    { route: "profiles", label: "nav.profiles", key: "4", icon: Users },
    { route: "settings", label: "nav.settings", key: "5", icon: Settings },
    { route: "help", label: "nav.help", key: "6", icon: LifeBuoy },
  ];

  const STORE = "404me.sidebarCollapsed";
  let collapsed = $state(localStorage.getItem(STORE) === "1");
  $effect(() => localStorage.setItem(STORE, collapsed ? "1" : "0"));

  const active = $derived(app.route.name === "case" || app.route.name === "form" ? "overview" : app.route.name);
  const activeItem = $derived(NAV.find((n) => n.route === active));

  let root: HTMLDivElement | undefined = $state();
  let searchInput: HTMLInputElement | undefined = $state();
  let search = $state("");
  let checking = $state(false);

  const reduced = typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;

  // ------------------------------------------------------------ liquid tab
  let tabTop = $state(0);
  let tabBottom = $state(0);
  let tabLeft = $state(0);
  let tabReady = $state(false);
  let leadTop = $state(true);

  async function measure() {
    await tick();
    if (!root) return;
    const btn = root.querySelector<HTMLElement>(`[data-route="${active}"]`);
    if (!btn) return;
    const r = root.getBoundingClientRect();
    const b = btn.getBoundingClientRect();
    const top = b.top - r.top;
    leadTop = top < tabTop;
    tabTop = top;
    tabBottom = r.bottom - b.bottom;
    tabLeft = b.left - r.left;
    // First placement without animation.
    if (!tabReady) requestAnimationFrame(() => (tabReady = true));
  }

  $effect(() => {
    void active;
    void collapsed;
    void app.profiles.length;
    measure();
  });

  onMount(() => {
    const ro = new ResizeObserver(() => measure());
    if (root) ro.observe(root);
    app.refreshProgress();
    return () => ro.disconnect();
  });

  // Refresh the progress card after deadline checks and screen changes.
  $effect(() => {
    void app.notices?.last_tick;
    void app.route;
    app.refreshProgress();
  });

  // ------------------------------------------------------------ hover light + dock
  let pointerY = $state<number | null>(null);
  function onItemsMove(e: PointerEvent) {
    const item = (e.target as HTMLElement).closest<HTMLElement>(".item");
    if (item) {
      const b = item.getBoundingClientRect();
      item.style.setProperty("--mx", `${e.clientX - b.left}px`);
      item.style.setProperty("--my", `${e.clientY - b.top}px`);
    }
    pointerY = e.clientY;
  }
  function magnify(el: HTMLElement | undefined, y: number | null): number {
    if (!collapsed || reduced || y === null || !el) return 1;
    const b = el.getBoundingClientRect();
    const d = Math.abs(y - (b.top + b.height / 2));
    return 1 + 0.25 * Math.max(0, 1 - d / 96);
  }
  let itemEls: HTMLElement[] = $state([]);

  // ------------------------------------------------------------ actions
  function onKey(e: KeyboardEvent) {
    if (!(e.metaKey || e.ctrlKey)) return;
    const k = e.key.toLowerCase();
    if (k === "b") {
      e.preventDefault();
      collapsed = !collapsed;
    } else if (k === "k") {
      e.preventDefault();
      collapsed = false;
      tick().then(() => searchInput?.focus());
    } else {
      const item = NAV.find((n) => n.key === e.key);
      if (item) {
        e.preventDefault();
        app.go({ name: item.route } as Route);
      }
    }
  }

  function submitSearch(e: SubmitEvent) {
    e.preventDefault();
    app.caseQuery = search.trim();
    app.go({ name: "overview" });
  }

  async function checkDeadlines() {
    checking = true;
    const r = await attempt(() => api.tickNow());
    checking = false;
    if (r) {
      const n = r.overdue.length + r.reminders_drafted.length + r.complaints_drafted.length + r.authority_silent.length + r.recheck_due.length;
      app.toast(n ? t("overview.tickNews") : t("overview.tickNothing"));
      app.notices = await api.getNotices().catch(() => app.notices);
      app.refreshProgress();
    }
  }

  const percent = $derived(app.totals?.progress == null ? null : Math.round(app.totals.progress * 100));
  const DOTS = ["var(--dot-1)", "var(--dot-2)", "var(--dot-3)", "var(--dot-4)", "var(--dot-5)"];
</script>

<svelte:window onkeydown={onKey} />

<div class="sidebar glass" class:collapsed bind:this={root}>
  <!-- Liquid active tab: one shape that flows into the rail. -->
  {#if activeItem}
    <div
      class="liquid"
      class:ready={tabReady}
      class:lead-top={leadTop}
      aria-hidden="true"
      style:top={`${tabTop}px`}
      style:bottom={`${tabBottom}px`}
      style:left={`${tabLeft}px`}
    ></div>
  {/if}

  <div class="col">
    <header class="head">
      <button class="logo" type="button" aria-label="404ME – {t('nav.dashboard')}" onclick={() => app.go({ name: "dashboard" })}>
        <img src="/logo-white.png" alt="" width="28" height="28" />
      </button>
      {#if !collapsed}
        <div class="name">
          <strong>404ME</strong>
          <span class="tagline">Person not found<span class="cursor"></span></span>
        </div>
      {/if}
      <button
        class="collapse"
        type="button"
        aria-label={collapsed ? t("nav.expand") : t("nav.collapse")}
        aria-expanded={!collapsed}
        onclick={() => (collapsed = !collapsed)}
      >
        {#if collapsed}<ChevronRight size={16} />{:else}<ChevronLeft size={16} />{/if}
        <span class="tip" aria-hidden="true">{collapsed ? t("nav.expand") : t("nav.collapse")} <kbd>⌘B</kbd></span>
      </button>
    </header>

    {#if collapsed}
      <button class="item round search-btn" type="button" aria-label={t("nav.search")} onclick={() => { collapsed = false; tick().then(() => searchInput?.focus()); }}>
        <Search size={18} />
        <span class="tip" aria-hidden="true">{t("nav.search")} <kbd>⌘K</kbd></span>
      </button>
    {:else}
      <form class="search" role="search" aria-label={t("nav.search")} onsubmit={submitSearch}>
        <Search size={16} aria-hidden="true" />
        <label class="sr-only" for="nav-search">{t("nav.search")}</label>
        <input id="nav-search" bind:this={searchInput} bind:value={search} type="text" placeholder={t("nav.searchPlaceholder")} autocomplete="off" />
        <kbd aria-hidden="true">⌘K</kbd>
      </form>
    {/if}

    <nav aria-label={t("nav.label")}>
      <ul class="items" onpointermove={onItemsMove} onpointerleave={() => (pointerY = null)}>
        {#each NAV as item, i (item.route)}
          {@const Icon = item.icon}
          <li>
            <button
              bind:this={itemEls[i]}
              class="item"
              class:round={collapsed}
              class:active={active === item.route}
              data-route={item.route}
              aria-current={active === item.route ? "page" : undefined}
              aria-label={collapsed ? t(item.label) : undefined}
              aria-keyshortcuts={`Meta+${item.key} Control+${item.key}`}
              onclick={() => app.go({ name: item.route } as Route)}
              style:transform={collapsed ? `scale(${magnify(itemEls[i], pointerY)})` : undefined}
            >
              <span class="ico"><Icon size={collapsed ? 20 : 18} aria-hidden="true" /></span>
              {#if !collapsed}<span class="text">{t(item.label)}</span>{/if}
              {#if item.route === "dashboard" && app.noticeCount > 0}
                <span class="count" class:dotonly={collapsed} aria-label={t("nav.newNotices", { count: app.noticeCount })}>
                  {collapsed ? "" : app.noticeCount}
                </span>
              {/if}
              {#if collapsed}<span class="tip" aria-hidden="true">{t(item.label)} <kbd>⌘{item.key}</kbd></span>{/if}
            </button>
          </li>
        {/each}
      </ul>
    </nav>

    {#if app.profiles.length > 0}
      <section class="profiles" aria-labelledby="nav-profiles">
        {#if !collapsed}
          <div class="section-head">
            <h2 id="nav-profiles" class="seclabel">{t("nav.profiles")}</h2>
            <button class="plus" type="button" aria-label={t("nav.addProfile")} onclick={() => app.go({ name: "profiles" })}><Plus size={14} /></button>
          </div>
        {:else}
          <h2 id="nav-profiles" class="sr-only">{t("nav.profiles")}</h2>
          <hr aria-hidden="true" />
        {/if}
        <ul>
          {#each app.profiles.slice(0, 5) as p, i (p.id)}
            <li>
              <button
                class="prow"
                class:round={collapsed}
                type="button"
                aria-label={collapsed ? p.full_name : undefined}
                onclick={() => app.go({ name: "profiles" })}
              >
                <span class="pdot" style:background={DOTS[i % DOTS.length]} aria-hidden="true"></span>
                {#if !collapsed}
                  <span class="text">{p.full_name}</span>
                  {#if app.openByProfile[p.id]}
                    <span class="pcount mono" aria-label={t("nav.openCases", { count: app.openByProfile[p.id] })}>{app.openByProfile[p.id]}</span>
                  {/if}
                {:else}
                  <span class="tip" aria-hidden="true">{p.full_name}</span>
                {/if}
              </button>
            </li>
          {/each}
        </ul>
      </section>
    {/if}

    <footer class="foot">
      {#if collapsed}
        <div class="ring-only" role="img" aria-label={percent === null ? t("dashboard.noProgress") : t("nav.progressAria", { percent, done: app.totals?.done ?? 0, contacted: app.totals?.contacted ?? 0 })}>
          <ProgressRing value={app.totals?.progress ?? 0} size={40} />
        </div>
      {:else}
        <div class="progress-card">
          <div class="pc-top">
            <ProgressRing value={app.totals?.progress ?? 0} size={40} />
            <div>
              <div class="pc-title">{t("dashboard.progressTitle")}</div>
              <div class="pc-sub mono">
                {#if percent === null}{t("nav.progressNone")}{:else}{percent} % · {t("nav.progressOf", { done: app.totals?.done ?? 0, contacted: app.totals?.contacted ?? 0 })}{/if}
              </div>
            </div>
          </div>
          <button class="lime" type="button" onclick={checkDeadlines} disabled={checking}>
            {checking ? t("overview.ticking") : t("overview.tick")}
          </button>
        </div>
        <p class="local">{t("nav.localOnly")}</p>
        <p class="ver mono">
          v{app.status?.version} · {app.status?.stage}{app.status?.catalog_version ? ` · ${t("nav.catalogVersion", { version: app.status.catalog_version })}` : ""}
        </p>
      {/if}
    </footer>
  </div>

  {#if !collapsed}
    <aside class="rail" aria-label={t("nav.railLabel")}>
      <div class="rail-actions">
        {#each app.rail as a, i (a.id)}
          {@const Icon = a.icon}
          <button
            class="rbtn"
            class:primary={a.primary}
            type="button"
            aria-label={a.label}
            disabled={a.disabled}
            onclick={a.run}
            style:animation-delay={`${i * 40}ms`}
          >
            <Icon size={18} aria-hidden="true" />
            <span class="tip" aria-hidden="true">{a.label}</span>
          </button>
        {/each}
      </div>
      {#if activeItem}
        {#key active}
          <span class="vlabel" aria-hidden="true">{t(activeItem.label)}</span>
        {/key}
      {/if}
    </aside>
  {/if}
</div>

<style>
  .sidebar {
    position: relative;
    display: flex;
    height: calc(100vh - 24px);
    margin: 12px 0 12px 12px;
    width: 300px;
    padding: 6px;
    transition: width var(--t-slow) var(--ease-out);
    isolation: isolate;
  }
  .sidebar.collapsed {
    width: 76px;
  }

  /* ---------------------------------------------------------- liquid tab */
  .liquid {
    position: absolute;
    right: 6px;
    background: var(--pill);
    border-radius: 999px 0 0 999px;
    z-index: 0;
    pointer-events: none;
  }
  .liquid.ready {
    /* The leading edge moves faster than the trailing one: a liquid stretch. */
    transition:
      top var(--t-base) var(--ease-out),
      bottom calc(var(--t-base) + 90ms) var(--ease-out),
      left var(--t-slow) var(--ease-out);
  }
  .liquid.ready.lead-top {
    transition:
      top calc(var(--t-base) - 40ms) var(--ease-out),
      bottom calc(var(--t-base) + 90ms) var(--ease-out),
      left var(--t-slow) var(--ease-out);
  }
  .liquid.ready:not(.lead-top) {
    transition:
      top calc(var(--t-base) + 90ms) var(--ease-out),
      bottom calc(var(--t-base) - 40ms) var(--ease-out),
      left var(--t-slow) var(--ease-out);
  }
  /* Concave inverted corners where the pill joins the rail. */
  .liquid::before,
  .liquid::after {
    content: "";
    position: absolute;
    right: 56px;
    width: 20px;
    height: 20px;
  }
  .liquid::before {
    top: -20px;
    background: radial-gradient(circle at 0 0, transparent 19.5px, var(--pill) 20px);
  }
  .liquid::after {
    bottom: -20px;
    background: radial-gradient(circle at 0 100%, transparent 19.5px, var(--pill) 20px);
  }
  .collapsed .liquid {
    right: auto;
    width: 44px;
    border-radius: 50%;
  }
  .collapsed .liquid::after {
    display: none;
  }
  /* Collapsed: white circle with a small dot to its left. */
  .collapsed .liquid::before {
    top: 50%;
    right: auto;
    left: -9px;
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--pill);
    transform: translateY(-50%);
  }

  /* ---------------------------------------------------------- column */
  .col {
    position: relative;
    z-index: 1;
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    padding: 8px 4px 8px 8px;
    overflow-y: auto;
    overflow-x: hidden;
    scrollbar-width: none;
  }
  .collapsed .col {
    padding: 8px 6px;
    align-items: center;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 14px;
    position: relative;
  }
  .collapsed .head {
    flex-direction: column;
  }
  .logo {
    width: 44px;
    height: 44px;
    min-height: 44px;
    padding: 0;
    border-radius: 50%;
    background: var(--glass-item);
    border: 1px solid var(--glass-item-border);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.08);
    flex: none;
  }
  .logo img {
    width: 26px;
    height: 26px;
  }
  .name {
    display: flex;
    flex-direction: column;
    min-width: 0;
    flex: 1;
    line-height: 1.25;
  }
  .name strong {
    font-size: 15px;
    font-weight: 700;
    letter-spacing: -0.01em;
    color: var(--glass-text);
  }
  .tagline {
    font-family: var(--mono);
    font-size: 11px;
    color: var(--glass-muted);
  }
  .collapse {
    width: 28px;
    height: 28px;
    min-height: 28px;
    padding: 0;
    border-radius: 50%;
    background: var(--glass-item);
    border: 1px solid var(--glass-item-border);
    color: var(--glass-text);
    box-shadow: none;
    flex: none;
    position: relative;
  }

  /* ---------------------------------------------------------- search */
  .search {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 40px;
    padding: 0 8px 0 14px;
    margin: 0 6px 14px 0;
    border-radius: 999px;
    background: var(--glass-item);
    border: 1px solid var(--glass-item-border);
    color: var(--glass-muted);
  }
  .search input {
    background: transparent;
    border: none;
    padding: 0;
    min-height: 0;
    color: var(--glass-text);
    font-size: 13px;
  }
  .search input::placeholder {
    color: var(--glass-muted);
  }
  .search input:focus-visible {
    outline: none;
  }
  .search:focus-within {
    outline: 2px solid #fff;
    outline-offset: 2px;
    box-shadow: 0 0 0 4px rgba(16, 20, 20, 0.6);
  }
  .search kbd {
    color: var(--glass-muted);
  }

  /* ---------------------------------------------------------- items */
  nav {
    width: 100%;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .collapsed ul {
    align-items: center;
  }
  .item,
  .prow {
    position: relative;
    width: calc(100% - 6px);
    min-height: 40px;
    justify-content: flex-start;
    gap: 12px;
    padding: 0 14px;
    border-radius: 999px;
    background: var(--glass-item);
    border: 1px solid var(--glass-item-border);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.06);
    color: var(--glass-text);
    font-size: 14px;
    font-weight: 500;
    transition:
      color var(--t-base) var(--ease-out),
      background var(--t-base) var(--ease-out),
      transform var(--t-fast) var(--ease-out);
    transform-origin: center;
  }
  /* Hover: a soft radial light follows the pointer. */
  .item::before {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: inherit;
    background: radial-gradient(64px circle at var(--mx, 50%) var(--my, 50%), rgba(255, 255, 255, 0.12), transparent 70%);
    opacity: 0;
    transition: opacity var(--t-fast) var(--ease-out);
    pointer-events: none;
  }
  .item:hover::before {
    opacity: 1;
  }
  .item:hover:not(:disabled),
  .prow:hover:not(:disabled) {
    border-color: rgba(255, 255, 255, 0.16);
  }
  .item.active {
    background: transparent;
    border-color: transparent;
    box-shadow: none;
    color: var(--pill-ink);
    font-weight: 600;
  }
  .item.active::before {
    display: none;
  }
  .item.round,
  .prow.round {
    width: 44px;
    height: 44px;
    min-height: 44px;
    padding: 0;
    justify-content: center;
    border-radius: 50%;
  }
  .search-btn {
    margin-bottom: 14px;
  }
  .ico {
    display: inline-flex;
    flex: none;
  }
  .text {
    flex: 1;
    min-width: 0;
    text-align: left;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .count {
    font-family: var(--mono);
    font-size: 11px;
    font-weight: 600;
    min-width: 22px;
    height: 20px;
    padding: 0 6px;
    border-radius: 999px;
    background: var(--badge);
    color: var(--pill-ink);
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }
  .count.dotonly {
    position: absolute;
    top: 8px;
    right: 8px;
    min-width: 8px;
    width: 8px;
    height: 8px;
    padding: 0;
  }

  /* ---------------------------------------------------------- tooltips */
  .tip {
    position: absolute;
    left: calc(100% + 14px);
    top: 50%;
    transform: translate(-4px, -50%);
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px 6px 12px;
    border-radius: 999px;
    background: rgba(21, 30, 45, 0.94);
    border: 1px solid var(--glass-rim);
    color: var(--glass-text);
    font-size: 12px;
    font-weight: 500;
    white-space: nowrap;
    opacity: 0;
    pointer-events: none;
    transition:
      opacity var(--t-fast) var(--ease-out),
      transform var(--t-fast) var(--ease-out);
    z-index: 20;
  }
  .tip kbd {
    color: var(--glass-muted);
  }
  :is(.item, .prow, .collapse, .rbtn):is(:hover, :focus-visible) > .tip {
    opacity: 1;
    transform: translate(0, -50%);
  }
  .sidebar:not(.collapsed) .collapse > .tip {
    left: auto;
    right: 0;
    top: calc(100% + 8px);
    transform: translateY(-4px);
  }
  .sidebar:not(.collapsed) .collapse:is(:hover, :focus-visible) > .tip {
    transform: translateY(0);
  }

  /* ---------------------------------------------------------- profiles */
  .profiles {
    margin-top: 22px;
    width: 100%;
  }
  .section-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0 10px 8px 6px;
  }
  .seclabel {
    margin: 0;
    font-family: var(--mono);
    font-size: 11px;
    font-weight: 500;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: var(--glass-label);
  }
  .plus {
    width: 24px;
    height: 24px;
    min-height: 24px;
    padding: 0;
    border-radius: 50%;
    background: var(--glass-item);
    border: 1px solid var(--glass-item-border);
    color: var(--glass-text);
    box-shadow: none;
  }
  .prow {
    min-height: 36px;
    background: transparent;
    border-color: transparent;
    box-shadow: none;
    font-size: 13px;
  }
  .prow:hover:not(:disabled) {
    background: var(--glass-item);
  }
  .pdot {
    width: 12px;
    height: 12px;
    border-radius: 4px;
    flex: none;
  }
  .prow.round .pdot {
    width: 14px;
    height: 14px;
  }
  .pcount {
    font-size: 11px;
    color: var(--glass-muted);
    padding: 1px 8px;
    border-radius: 999px;
    background: var(--glass-item);
  }
  hr {
    width: 20px;
    border: none;
    border-top: 1px solid var(--glass-rim);
    margin: 4px auto 10px;
  }

  /* ---------------------------------------------------------- footer */
  .foot {
    margin-top: auto;
    padding-top: 18px;
    width: 100%;
  }
  .progress-card {
    padding: 14px;
    margin-right: 6px;
    border-radius: 20px;
    background: var(--glass-item);
    border: 1px solid var(--glass-item-border);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.06);
  }
  .pc-top {
    display: flex;
    gap: 12px;
    align-items: center;
    margin-bottom: 12px;
  }
  .pc-title {
    font-weight: 600;
    font-size: 14px;
  }
  .pc-sub {
    font-size: 11px;
    color: var(--glass-text);
  }
  .lime {
    width: 100%;
    min-height: 34px;
    background: var(--lime);
    border-color: var(--lime);
    color: var(--lime-ink);
    font-weight: 600;
  }
  .local,
  .ver {
    font-size: 11px;
    color: var(--glass-text);
    margin: 10px 6px 0;
    line-height: 1.4;
  }
  .ver {
    margin-top: 4px;
    color: var(--glass-muted);
  }
  .ring-only {
    display: flex;
    justify-content: center;
  }

  /* ---------------------------------------------------------- context rail */
  .rail {
    position: relative;
    z-index: 1;
    width: 56px;
    flex: none;
    background: var(--pill);
    border-radius: 22px;
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 10px 0 16px;
  }
  .rail-actions {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .rbtn {
    position: relative;
    width: 40px;
    height: 40px;
    min-height: 40px;
    padding: 0;
    border-radius: 12px;
    background: var(--rail-btn);
    border: none;
    box-shadow: none;
    color: var(--pill-ink);
    animation: rail-in 180ms var(--ease-out) both;
  }
  .rbtn.primary {
    background: var(--action-blue);
    color: #fff;
  }
  .rbtn:focus-visible {
    outline: 2px solid var(--pill-ink);
    outline-offset: 2px;
  }
  @keyframes rail-in {
    from {
      opacity: 0;
      filter: blur(4px);
      transform: translateY(4px);
    }
  }
  .vlabel {
    margin-top: auto;
    writing-mode: vertical-rl;
    transform: rotate(180deg);
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.3em;
    text-transform: uppercase;
    color: var(--rail-label);
    white-space: nowrap;
    animation: rail-in 220ms var(--ease-out) both;
  }

  /* Focus on glass: white ring with an ink halo. */
  .sidebar :focus-visible {
    outline: 2px solid #fff;
    outline-offset: 2px;
    box-shadow: 0 0 0 5px rgba(16, 20, 20, 0.7);
  }
  .sidebar .item.active:focus-visible {
    outline-color: var(--pill-ink);
    box-shadow: 0 0 0 5px rgba(255, 255, 255, 0.8);
  }

  @media (prefers-reduced-motion: reduce) {
    .liquid.ready,
    .liquid.ready.lead-top,
    .liquid.ready:not(.lead-top) {
      transition: none;
    }
  }
  @media (forced-colors: active) {
    .liquid {
      background: Highlight;
      forced-color-adjust: none;
    }
    .item.active {
      color: HighlightText;
      forced-color-adjust: none;
    }
    .rail {
      border: 1px solid CanvasText;
    }
  }
</style>
