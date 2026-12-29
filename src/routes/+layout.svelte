<script module lang="ts">
  const TITLES: Record<string, { title: string; subtitle: string }> = {
    '/': { title: 'Overview', subtitle: 'Your loadout at a glance' },
    '/weapons': { title: 'Weapon Models', subtitle: 'Pick one model per slot' },
    '/knife': { title: 'Knife', subtitle: 'Model and skin' },
    '/arms': { title: 'Arms', subtitle: 'Arm mode and arm variants' },
    '/sleeves': { title: 'Sleeves & Watches', subtitle: 'Sleeves, watches and no sleeves' },
    '/gloves': { title: 'Gloves', subtitle: 'Pick one pair of gloves' },
    '/loadouts': { title: 'Loadouts', subtitle: 'Save, load and share configurations' },
    '/export': {
      title: 'Export to Game',
      subtitle: 'Install your loadout into Counter-Strike: Source',
    },
    '/favorites': { title: 'Favorites', subtitle: 'Skins you hearted' },
  };
</script>

<script lang="ts">
  import { Settings, Search } from '@lucide/svelte';
  import { onMount } from 'svelte';
  import { page } from '$app/state';
  import '../app.css';
  import CustomFolderDialog from '#lib/components/CustomFolderDialog.svelte';
  import Dialogs from '#lib/components/Dialogs.svelte';
  import SearchOverlay from '#lib/components/SearchOverlay.svelte';
  import SettingsDialog from '#lib/components/SettingsDialog.svelte';
  import SetupView from '#lib/components/SetupView.svelte';
  import Sidebar from '#lib/components/Sidebar.svelte';
  import TitleBar from '#lib/components/TitleBar.svelte';
  import ToastStack from '#lib/components/ToastStack.svelte';
  import { catalog } from '#lib/stores/catalog.svelte';
  import { selection } from '#lib/stores/selection.svelte';
  import { toasts } from '#lib/stores/toasts.svelte';
  import { ui } from '#lib/stores/ui.svelte';
  import { userData } from '#lib/stores/userData.svelte';
  import { labelForKey, navItemForKey } from '#lib/utils/catalog';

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
    if (path.startsWith('/skins/')) {
      const key = page.params.key ?? '';
      const label = navItemForKey(key)?.label ?? labelForKey(key);
      return { title: `${label} Skins`, subtitle: 'Pick one skin' };
    }
    return TITLES[path] ?? { title: '', subtitle: '' };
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
            toasts.push('Restored your previous session.', 'info');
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
    const tag = target?.tagName ?? '';
    const typing =
      tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || target?.isContentEditable;
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
      event.preventDefault();
      ui.searchOpen = !ui.searchOpen;
      return;
    }
    if (!typing && event.key === '/') {
      event.preventDefault();
      ui.searchOpen = true;
    }
    if (event.key === 'Escape' && ui.searchOpen) {
      ui.searchOpen = false;
    }
  }
</script>

<svelte:window oncontextmenu={(event) => event.preventDefault()} onkeydown={onKeydown} />

<div class="shell">
  <TitleBar />
  <div class="shell-body">
    {#if !booted}
      <div class="splash">
        <img src="/icon.png" alt="" class="splash-logo" />
        <h1>Skin Selector</h1>
        <div class="row">
          <span class="spinner"></span>
          <span class="muted">Loading your loadout...</span>
        </div>
      </div>
    {:else if !catalog.ready || !catalog.catalog}
      <div class="setup-screen">
        <SetupView />
      </div>
    {:else}
      <div class="app">
        <Sidebar />
        <div class="main">
          <header class="topbar">
            <div class="topbar-titles">
              <h2>{heading.title}</h2>
              <p class="muted">{heading.subtitle}</p>
            </div>
            <div class="topbar-actions">
              <button
                class="btn btn-ghost btn-sm search-trigger"
                onclick={() => (ui.searchOpen = true)}
              >
                <Search size={14} strokeWidth={2.5} />
                Search
                <span class="kbd">Ctrl K</span>
              </button>
              <button
                class="btn btn-ghost btn-icon"
                title="Settings"
                aria-label="Settings"
                onclick={() => (ui.settingsOpen = true)}
              >
                <Settings size={16} />
              </button>
            </div>
          </header>

          <main class="content" bind:this={contentEl}>
            {@render children()}
          </main>
        </div>
      </div>
    {/if}
  </div>
</div>

<SearchOverlay />
<SettingsDialog />
<CustomFolderDialog exportDir={exportDirForManager} />
<Dialogs />
<ToastStack />

<style>
  .shell {
    display: flex;
    flex-direction: column;
    height: 100vh;
    overflow: hidden;
  }
  .shell-body {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .splash {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 14px;
  }
  .splash-logo {
    width: 72px;
    height: 72px;
    border-radius: 16px;
  }
  .setup-screen {
    flex: 1;
    overflow: hidden;
    min-height: 0;
  }
  .app {
    display: flex;
    flex: 1;
    overflow: hidden;
    min-height: 0;
  }
  .main {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }
  .topbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    padding: 13px 26px;
    border-bottom: 1px solid var(--border);
    background: var(--bg-elev);
    flex: none;
  }
  .topbar-titles h2 {
    font-size: 16px;
    font-weight: 650;
  }
  .topbar-titles p {
    font-size: 11.5px;
    margin-top: 1px;
  }
  .topbar-actions {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .search-trigger {
    gap: 8px;
  }
  .content {
    flex: 1;
    overflow-y: auto;
    scrollbar-gutter: stable;
    padding: 22px 26px 0;
    min-height: 0;
  }
</style>
