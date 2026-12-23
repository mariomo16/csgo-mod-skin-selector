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
    <button class="toast toast-{toast.kind} fade-in" onclick={() => toasts.dismiss(toast.id)}>
      <span class="toast-icon"><ToastIcon size={15} /></span>
      <span class="toast-msg">{toast.message}</span>
    </button>
  {/each}
</div>

<style>
  .toast-stack {
    position: fixed;
    right: 18px;
    bottom: 18px;
    z-index: 500;
    display: flex;
    flex-direction: column;
    gap: 8px;
    align-items: flex-end;
    pointer-events: none;
  }
  .toast {
    pointer-events: auto;
    display: flex;
    align-items: center;
    gap: 9px;
    max-width: 380px;
    padding: 10px 14px;
    border-radius: 9px;
    background: var(--surface-2);
    border: 1px solid var(--border-strong);
    color: var(--text);
    font-size: 13px;
    box-shadow: var(--shadow);
    cursor: pointer;
    text-align: left;
  }
  .toast-icon {
    width: 18px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
  }
  .toast-success {
    border-color: color-mix(in srgb, var(--success) 55%, transparent);
  }
  .toast-success .toast-icon {
    color: var(--success);
  }
  .toast-error {
    border-color: color-mix(in srgb, var(--danger) 55%, transparent);
  }
  .toast-error .toast-icon {
    color: var(--danger);
  }
  .toast-warning {
    border-color: color-mix(in srgb, var(--warn) 55%, transparent);
  }
  .toast-warning .toast-icon {
    color: var(--warn);
  }
  .toast-info .toast-icon {
    color: var(--accent);
  }
  .toast-msg {
    line-height: 1.35;
  }
</style>
