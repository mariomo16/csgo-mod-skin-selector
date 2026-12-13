<script lang="ts">
  import { isTauri } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount } from "svelte";

  let appWindow: ReturnType<typeof getCurrentWindow> | null = null;
  let maximized = $state(false);
  let visible = $state(false);

  onMount(() => {
    if (!isTauri()) return;
    const win = getCurrentWindow();
    appWindow = win;
    visible = true;

    let unlisten: (() => void) | undefined;
    let disposed = false;
    const sync = () => {
      win.isMaximized().then((value) => {
        if (!disposed) maximized = value;
      });
    };
    sync();
    win.onResized(sync).then((fn) => {
      if (disposed) fn();
      else unlisten = fn;
    });

    return () => {
      disposed = true;
      unlisten?.();
    };
  });

  function minimize() {
    void appWindow?.minimize();
  }

  function toggleMaximize() {
    void appWindow?.toggleMaximize();
  }

  function close() {
    void appWindow?.close();
  }
</script>

{#if visible}
  <div class="titlebar" data-tauri-drag-region>
    <div class="titlebar-brand" data-tauri-drag-region>
      <img src="/icon.png" alt="" class="titlebar-icon" draggable="false" data-tauri-drag-region />
      <span class="titlebar-title" data-tauri-drag-region>Skin Selector</span>
    </div>
    <div class="titlebar-controls">
      <button class="caption-btn" onclick={minimize} aria-label="Minimize" title="Minimize">
        <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
          <path d="M0 5h10" stroke="currentColor" stroke-width="1" />
        </svg>
      </button>
      <button
        class="caption-btn"
        onclick={toggleMaximize}
        aria-label={maximized ? "Restore" : "Maximize"}
        title={maximized ? "Restore" : "Maximize"}
      >
        {#if maximized}
          <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
            <path d="M2.5 2.5v-2h7v7h-2" fill="none" stroke="currentColor" stroke-width="1" />
            <rect x="0.5" y="2.5" width="7" height="7" fill="none" stroke="currentColor" stroke-width="1" />
          </svg>
        {:else}
          <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
            <rect x="0.5" y="0.5" width="9" height="9" fill="none" stroke="currentColor" stroke-width="1" />
          </svg>
        {/if}
      </button>
      <button class="caption-btn caption-close" onclick={close} aria-label="Close" title="Close">
        <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
          <path d="M0 0l10 10M10 0L0 10" stroke="currentColor" stroke-width="1" />
        </svg>
      </button>
    </div>
  </div>
{/if}

<style>
  .titlebar {
    height: 36px;
    flex: none;
    display: flex;
    align-items: stretch;
    background: var(--bg-elev);
    border-bottom: 1px solid var(--border);
  }
  .titlebar-brand {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 12px;
    flex: 1;
    min-width: 0;
  }
  .titlebar-icon {
    width: 16px;
    height: 16px;
    border-radius: 4px;
    object-fit: contain;
    pointer-events: none;
  }
  .titlebar-title {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-2);
    letter-spacing: 0.02em;
  }
  .titlebar-controls {
    display: flex;
    flex: none;
  }
  .caption-btn {
    width: 46px;
    border: 0;
    background: transparent;
    color: var(--text-2);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: default;
    transition:
      background 0.1s ease,
      color 0.1s ease;
  }
  .caption-btn:hover {
    background: var(--surface-3);
    color: var(--text);
  }
  .caption-btn:active {
    background: var(--surface-2);
  }
  .caption-close:hover {
    background: #e81123;
    color: #fff;
  }
  .caption-close:active {
    background: #c50f1f;
    color: #fff;
  }
</style>
