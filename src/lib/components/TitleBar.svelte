<script lang="ts">
  import { Minus, Square, Copy, X } from "@lucide/svelte";
  import { isTauri } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount } from "svelte";

  let appWindow: ReturnType<typeof getCurrentWindow> | null = null;
  let maximized = $state(false);
  let visible = $state(false);
  const icon = { strokeWidth: 1, absoluteStrokeWidth: true };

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
      <button class="caption-btn" onclick={minimize} aria-label="Minimize">
        <Minus size={16} {...icon} />
      </button>
      <button
        class="caption-btn"
        onclick={toggleMaximize}
        aria-label={maximized ? "Restore" : "Maximize"}
      >
        {#if maximized}
          <Copy size={12} {...icon} />
        {:else}
          <Square size={12} {...icon} />
        {/if}
      </button>
      <button class="caption-btn caption-close" onclick={close} aria-label="Close">
        <X size={19} {...icon} />
      </button>
    </div>
  </div>
{/if}

<style>
  .titlebar {
    height: 34px;
    flex: none;
    display: flex;
    align-items: stretch;
    background: var(--bg);
    border-bottom: 1px solid var(--border-subtle);
  }
  .titlebar-brand {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 14px;
    flex: 1;
    min-width: 0;
  }
  .titlebar-icon {
    width: 16px;
    height: 16px;
    border-radius: 5px;
    object-fit: contain;
    pointer-events: none;
  }
  .titlebar-title {
    font-size: 11.5px;
    font-weight: 600;
    color: var(--text-3);
    letter-spacing: 0.02em;
  }
  .titlebar-controls {
    display: flex;
    flex: none;
  }
  .caption-btn {
    width: 44px;
    border: 0;
    background: transparent;
    color: var(--text-2);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: default;
    transition:
      background 0.12s ease,
      color 0.12s ease;
  }
  .caption-btn:hover {
    background: var(--surface-2);
    color: var(--text);
  }
  .caption-btn:active {
    background: var(--surface-3);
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
