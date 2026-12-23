<script lang="ts">
  import { CircleCheck, CircleX, Info, TriangleAlert } from "@lucide/svelte";
  import { toasts } from "#lib/stores/toasts.svelte";

  const icons = {
    success: CircleCheck,
    error: CircleX,
    warning: TriangleAlert,
    info: Info,
  };
</script>

<div class="toast-stack" aria-live="polite">
  {#each toasts.items as toast (toast.id)}
    {const ToastIcon = $derived(icons[toast.kind])}
    <button class="toast toast-{toast.kind}" onclick={() => toasts.dismiss(toast.id)}>
      <span class="toast-icon"><ToastIcon size={18} strokeWidth={2.2} /></span>
      <span class="toast-msg">{toast.message}</span>
    </button>
  {/each}
</div>

<style>
  .toast-stack {
    position: fixed;
    right: 24px;
    bottom: 24px;
    z-index: 500;
    display: flex;
    flex-direction: column;
    gap: 10px;
    align-items: flex-end;
    pointer-events: none;
  }
  .toast {
    pointer-events: auto;
    display: flex;
    align-items: center;
    gap: 12px;
    max-width: 420px;
    min-height: 52px;
    padding: 10px 20px 10px 14px;
    border: 0;
    border-radius: 16px;
    background: #e8ecf3;
    color: #10141b;
    font-family: inherit;
    font-size: 13.5px;
    font-weight: 560;
    line-height: 1.4;
    text-align: left;
    cursor: pointer;
    box-shadow:
      0 20px 44px -14px rgba(0, 0, 0, 0.75),
      0 4px 12px rgba(0, 0, 0, 0.35);
    animation: toast-in 0.3s var(--ease-out) both;
  }
  @keyframes toast-in {
    from {
      opacity: 0;
      transform: translateY(16px) scale(0.94);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
  .toast:hover {
    background: #f4f6fa;
  }
  .toast:focus-visible {
    outline: none;
    box-shadow:
      0 0 0 3px var(--accent),
      0 20px 44px -14px rgba(0, 0, 0, 0.75);
  }
  .toast-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
  }
  .toast-success .toast-icon {
    color: #0f8f5c;
  }
  .toast-error .toast-icon {
    color: #d3353f;
  }
  .toast-warning .toast-icon {
    color: #b9790c;
  }
  .toast-info .toast-icon {
    color: #1f6fd0;
  }
  .toast-msg {
    line-height: 1.4;
  }
</style>
