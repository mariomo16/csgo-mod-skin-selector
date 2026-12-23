<script lang="ts">
  import { X } from "@lucide/svelte";
  import type { Snippet } from "svelte";

  interface Props {
    open: boolean;
    title?: string;
    subtitle?: string;
    wide?: boolean;
    onclose: () => void;
    children?: Snippet;
  }
  let { open, title, subtitle, wide = false, onclose, children }: Props = $props();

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
      class={["modal-box", { wide }]}
      role="dialog"
      aria-modal="true"
      aria-label={title ?? "Dialog"}
    >
      {#if title}
        <header class="modal-head">
          <div class="modal-titles">
            <h2>{title}</h2>
            {#if subtitle}<p class="modal-subtitle">{subtitle}</p>{/if}
          </div>
          <button class="close-btn" onclick={onclose} aria-label="Close"><X size={20} /></button>
        </header>
      {/if}
      <div class="modal-content">
        {@render children?.()}
      </div>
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
    background: var(--scrim);
    animation: backdrop-in 0.2s ease both;
  }
  @keyframes backdrop-in {
    from {
      opacity: 0;
    }
    to {
      opacity: 1;
    }
  }
  .modal-box {
    position: relative;
    width: min(580px, 100%);
    max-height: calc(100vh - 56px);
    display: flex;
    flex-direction: column;
    overflow: hidden;
    border-radius: 28px;
    background: var(--surface-container-high);
    box-shadow:
      0 32px 80px -16px rgba(0, 0, 0, 0.85),
      0 8px 24px rgba(0, 0, 0, 0.45);
    animation: modal-in 0.24s var(--ease-out) both;
  }
  @keyframes modal-in {
    from {
      opacity: 0;
      transform: translateY(14px) scale(0.96);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
  .modal-box.wide {
    width: min(800px, 100%);
  }
  .modal-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 14px;
    padding: 24px 24px 14px;
  }
  .modal-titles {
    min-width: 0;
  }
  .modal-head h2 {
    font-family: var(--font-display);
    font-size: 21px;
    font-weight: 660;
    letter-spacing: -0.025em;
    line-height: 1.25;
  }
  .modal-subtitle {
    color: var(--text-2);
    font-size: 13px;
    line-height: 1.5;
    margin-top: 4px;
    overflow-wrap: anywhere;
  }
  .close-btn {
    flex: none;
    width: 40px;
    height: 40px;
    margin: -6px -6px 0 0;
    border: 0;
    border-radius: 50%;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: transparent;
    color: var(--text-2);
    cursor: pointer;
    transition:
      background 0.18s var(--ease),
      color 0.18s var(--ease);
  }
  .close-btn:hover {
    background: var(--surface-4);
    color: var(--text);
  }
  .close-btn:focus-visible {
    outline: none;
    box-shadow: var(--ring);
  }
  .modal-content {
    padding: 4px 24px 24px;
    overflow-y: auto;
  }
</style>
