<script lang="ts">
  import { X } from "@lucide/svelte";
  import type { Snippet } from "svelte";

  interface Props {
    open: boolean;
    title?: string;
    subtitle?: string;
    wide?: boolean;
    xwide?: boolean;
    onclose: () => void;
    children?: Snippet;
    footer?: Snippet;
  }
  let { open, title, subtitle, wide = false, xwide = false, onclose, children, footer }: Props =
    $props();

  function onKeydown(event: KeyboardEvent) {
    if (open && event.key === "Escape") {
      event.stopPropagation();
      onclose();
    }
  }
</script>

<svelte:window onkeydown={onKeydown} />

{#if open}
  <div class="modal-layer">
    <button class="modal-backdrop" aria-label="Close dialog" onclick={onclose}></button>
    <div
      class="modal-box fade-in"
      class:wide
      class:xwide
      role="dialog"
      aria-modal="true"
      aria-label={title ?? "Dialog"}
    >
      {#if title}
        <header class="modal-head">
          <div>
            <h2>{title}</h2>
            {#if subtitle}<p class="modal-subtitle">{subtitle}</p>{/if}
          </div>
          <button class="btn btn-ghost btn-icon" onclick={onclose} aria-label="Close"><X size={16} /></button>
        </header>
      {/if}
      <div class="modal-content">
        {@render children?.()}
      </div>
      {#if footer}
        <footer class="modal-footer">
          {@render footer()}
        </footer>
      {/if}
    </div>
  </div>
{/if}

<style>
  .modal-layer {
    position: fixed;
    inset: 0;
    z-index: 300;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 28px;
  }
  .modal-backdrop {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    border: 0;
    padding: 0;
    margin: 0;
    cursor: default;
    background: rgba(4, 6, 10, 0.66);
    backdrop-filter: blur(3px);
  }
  .modal-box {
    position: relative;
    background: var(--surface);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow);
    width: min(560px, 100%);
    max-height: calc(100vh - 56px);
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .modal-box.wide {
    width: min(760px, 100%);
  }
  .modal-box.xwide {
    width: min(920px, 100%);
  }
  .modal-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
    padding: 18px 20px 12px;
  }
  .modal-head h2 {
    font-size: 17px;
  }
  .modal-subtitle {
    color: var(--text-2);
    font-size: 12.5px;
    margin-top: 3px;
  }
  .modal-content {
    padding: 4px 20px 20px;
    overflow-y: auto;
  }
  .modal-footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 14px 20px;
    border-top: 1px solid var(--border);
    background: var(--bg-elev);
  }
</style>
