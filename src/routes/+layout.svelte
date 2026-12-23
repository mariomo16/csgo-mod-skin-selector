<script lang="ts">
  import { Search, Settings } from "@lucide/svelte";
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import "../app.css";
  import CustomFolderDialog from "#lib/components/CustomFolderDialog.svelte";
  import Dialogs from "#lib/components/Dialogs.svelte";
  import SearchOverlay from "#lib/components/SearchOverlay.svelte";
  import SettingsDialog from "#lib/components/SettingsDialog.svelte";
  import SetupView from "#lib/components/SetupView.svelte";
  import Sidebar from "#lib/components/Sidebar.svelte";
  import TitleBar from "#lib/components/TitleBar.svelte";
  import ToastStack from "#lib/components/ToastStack.svelte";
  import { catalog } from "#lib/stores/catalog.svelte";
  import { selection } from "#lib/stores/selection.svelte";
  import { toasts } from "#lib/stores/toasts.svelte";
  import { ui } from "#lib/stores/ui.svelte";
  import { userData } from "#lib/stores/userData.svelte";
  import { labelForKey, navItemForKey } from "#lib/utils/catalog";

  let { children } = $props();

  let booted = $state(false);
  let restoring = $state(true);
  let contentEl = $state<HTMLElement | null>(null);

  $effect(() => {
    void page.url.pathname;
    if (contentEl) contentEl.scrollTop = 0;
  });

  const heading = $derived.by(() => {
    const path = page.url.pathname;
    if (path.startsWith("/skins/")) {
      const key = page.params.key ?? "";
      const label = navItemForKey(key)?.label ?? labelForKey(key);
      return { title: `${label} Skins`, subtitle: "Pick one skin" };
    }
    return TITLES[path] ?? { title: "", subtitle: "" };
  });

  const exportDirForManager = $derived(
    userData.settings.exportDir ?? userData.lastExportDir ?? null,
  );

  onMount(async () => {
    try {
      await userData.load();
      await catalog.refreshStatus();
      if (catalog.ready) {
        await catalog.scan();
        const session = userData.data?.lastSession;
        if (catalog.catalog && session) {
          const warnings = selection.applySnapshot(session, catalog.catalog);
          if (warnings.length === 0 && session.armModeChosen) {
            toasts.push("Restored your previous session.", "info");
          }
        }
      }
    } catch (err) {
      toasts.error(String(err));
    } finally {
      restoring = false;
      booted = true;
    }
  });

  $effect(() => {
    if (!userData.loaded || restoring) return;
    const snapshot = selection.toSnapshot(selection.activeLoadoutName ?? undefined);
    // Touch the reactive fields so changes retrigger this effect.
    void snapshot;
    userData.saveSession(snapshot);
  });

  $effect(() => {
    const settings = userData.settings;
    const root = document.documentElement;
    root.dataset.accent = settings.accent;
    root.dataset.reducedMotion = String(settings.reducedMotion);
    root.dataset.cardSize = settings.cardSize;
  });

  function onKeydown(event: KeyboardEvent) {
    const target = event.target as HTMLElement | null;
    const tag = target?.tagName ?? "";
    const typing =
      tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || target?.isContentEditable;
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
      event.preventDefault();
      ui.searchOpen = !ui.searchOpen;
      return;
    }
    if (!typing && event.key === "/") {
      event.preventDefault();
      ui.searchOpen = true;
    }
    if (event.key === "Escape" && ui.searchOpen) {
      ui.searchOpen = false;
    }
  }
</script>

<svelte:window oncontextmenu={(event) => event.preventDefault()} onkeydown={onKeydown} />

<div class="shell">
  <TitleBar />
  {#if !booted}
    <div class="splash">
      <div class="splash-logo-wrap">
        <img src="/icon.png" alt="" class="splash-logo" />
      </div>
      <h1>Skin Selector</h1>
      <p class="splash-sub">CS:GO Mod for Counter-Strike: Source</p>
      <div class="splash-loader">
        <span class="spinner"></span>
        <span>Loading your loadout…</span>
      </div>
    </div>
  {:else if !catalog.ready || !catalog.catalog}
    <div class="setup-screen">
      <SetupView />
    </div>
  {:else}
    <div class="app">
      <header class="topbar">
        <div class="brand">
          <img src="/icon.png" alt="" class="brand-logo" draggable="false" />
          <div class="brand-text">
            <span class="brand-name">Skin Selector</span>
            <span class="brand-sub">CS:GO Mod for CS:S</span>
          </div>
        </div>
        <div class="page-title">
          <h2>{heading.title}</h2>
          {#if heading.subtitle}<p>{heading.subtitle}</p>{/if}
        </div>
        <div class="topbar-actions">
          <button
            class="search-pill"
            onclick={() => (ui.searchOpen = true)}
            aria-label="Search skins, weapons and gloves"
          >
            <Search size={18} strokeWidth={2} />
            <span class="search-pill-text">Search skins, weapons, gloves…</span>
            <span class="kbd">Ctrl K</span>
          </button>
          <button
            class="icon-btn"
            title="Settings"
            aria-label="Settings"
            onclick={() => (ui.settingsOpen = true)}
          >
            <Settings size={19} strokeWidth={2} />
          </button>
        </div>
      </header>

      <div class="app-body">
        <Sidebar />
        <main class="content" bind:this={contentEl}>
          <div class="content-inner">
            {@render children()}
          </div>
        </main>
      </div>
    </div>
  {/if}
</div>

<SearchOverlay />
<SettingsDialog />
<CustomFolderDialog exportDir={exportDirForManager} />
<Dialogs />
<ToastStack />

<script module lang="ts">
  const TITLES: Record<string, { title: string; subtitle: string }> = {
    "/": { title: "Overview", subtitle: "Your loadout at a glance" },
    "/weapons": { title: "Weapon Models", subtitle: "Pick one model per slot" },
    "/knife": { title: "Knife", subtitle: "Model and skin" },
    "/arms": { title: "Arms", subtitle: "Arm mode and arm variants" },
    "/sleeves": { title: "Sleeves & Watches", subtitle: "Sleeves, watches and no sleeves" },
    "/gloves": { title: "Gloves", subtitle: "Pick one pair of gloves" },
    "/loadouts": { title: "Loadouts", subtitle: "Save, load and share configurations" },
    "/export": {
      title: "Export to Game",
      subtitle: "Install your loadout into Counter-Strike: Source",
    },
    "/favorites": { title: "Favorites", subtitle: "Skins you hearted" },
  };
</script>

<style>
  .shell {
    display: flex;
    flex-direction: column;
    height: 100vh;
    overflow: hidden;
    background: var(--bg);
  }
  .splash {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    background:
      radial-gradient(640px 400px at 50% 34%, var(--accent-soft), transparent 72%),
      var(--bg);
  }
  .splash-logo-wrap {
    padding: 5px;
    border-radius: 32px;
    background: linear-gradient(
      160deg,
      color-mix(in srgb, var(--accent) 50%, transparent),
      transparent 62%
    );
    margin-bottom: 10px;
    box-shadow: 0 26px 60px -18px rgba(0, 0, 0, 0.75);
  }
  .splash-logo {
    display: block;
    width: 86px;
    height: 86px;
    border-radius: 27px;
    object-fit: contain;
  }
  .splash h1 {
    font-size: 28px;
  }
  .splash-sub {
    color: var(--text-3);
    font-size: 13px;
  }
  .splash-loader {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: 20px;
    color: var(--text-2);
    font-size: 13px;
  }
  .setup-screen {
    flex: 1;
    overflow: hidden;
    min-height: 0;
  }
  .app {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
    overflow: hidden;
  }
  .topbar {
    flex: none;
    display: flex;
    align-items: center;
    gap: 20px;
    height: var(--topbar-h);
    padding: 0 20px 0 0;
    background: var(--bg-elev);
    border-bottom: 1px solid var(--border-subtle);
    z-index: 20;
  }
  .brand {
    flex: none;
    width: var(--sidebar-w);
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 22px;
    min-width: 0;
  }
  .brand-logo {
    width: 38px;
    height: 38px;
    border-radius: 12px;
    object-fit: contain;
    flex: none;
    box-shadow: 0 6px 16px -6px rgba(0, 0, 0, 0.6);
  }
  .brand-text {
    display: flex;
    flex-direction: column;
    line-height: 1.25;
    min-width: 0;
  }
  .brand-name {
    font-family: var(--font-display);
    font-size: 15.5px;
    font-weight: 660;
    letter-spacing: -0.015em;
    color: var(--text);
  }
  .brand-sub {
    font-size: 11px;
    color: var(--text-3);
    letter-spacing: 0.01em;
  }
  .page-title {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    justify-content: center;
    line-height: 1.25;
  }
  .page-title h2 {
    font-family: var(--font-display);
    font-size: 18px;
    font-weight: 660;
    letter-spacing: -0.02em;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .page-title p {
    font-size: 12px;
    color: var(--text-3);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    margin-top: 1px;
  }
  .topbar-actions {
    flex: none;
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .search-pill {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    height: 44px;
    width: clamp(220px, 30vw, 360px);
    padding: 0 8px 0 16px;
    border: 0;
    border-radius: var(--radius-full);
    background: var(--surface-2);
    color: var(--text-2);
    font-family: inherit;
    font-size: 13px;
    cursor: pointer;
    transition:
      background 0.18s var(--ease),
      box-shadow 0.18s var(--ease),
      color 0.18s var(--ease);
  }
  .search-pill:hover {
    background: var(--surface-3);
    color: var(--text);
    box-shadow: var(--shadow-sm);
  }
  .search-pill:focus-visible {
    outline: none;
    box-shadow: var(--ring);
  }
  .search-pill-text {
    flex: 1;
    min-width: 0;
    text-align: left;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .search-pill :global(svg) {
    flex: none;
    color: var(--text-2);
  }
  .search-pill .kbd {
    flex: none;
  }
  .icon-btn {
    width: 44px;
    height: 44px;
    flex: none;
    border: 0;
    border-radius: 50%;
    background: transparent;
    color: var(--text-2);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition:
      background 0.18s var(--ease),
      color 0.18s var(--ease);
  }
  .icon-btn:hover {
    background: var(--surface-2);
    color: var(--text);
  }
  .icon-btn:focus-visible {
    outline: none;
    box-shadow: var(--ring);
  }
  .app-body {
    flex: 1;
    min-height: 0;
    display: flex;
    overflow: hidden;
  }
  .content {
    flex: 1;
    min-width: 0;
    min-height: 0;
    overflow-y: auto;
    scrollbar-gutter: stable;
    padding: 28px 32px 0;
  }
  .content-inner {
    width: 100%;
    max-width: 1560px;
    margin: 0 auto;
  }
  @media (max-width: 1080px) {
    .search-pill {
      width: 220px;
    }
    .search-pill-text {
      display: none;
    }
    .search-pill {
      width: auto;
      padding: 0 10px;
    }
  }
  @media (max-width: 900px) {
    .brand {
      width: auto;
      padding: 0 16px;
    }
    .page-title p {
      display: none;
    }
    .topbar {
      padding-right: 12px;
      gap: 12px;
    }
    .content {
      padding: 20px 20px 0;
    }
  }
</style>
