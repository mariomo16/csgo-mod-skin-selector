<script lang="ts">
  import { PackageOpen } from "@lucide/svelte";
  import type { Snippet } from "svelte";

  interface Props {
    icon?: Snippet;
    title: string;
    message?: string;
  }
  let { icon, title, message }: Props = $props();
</script>

<div class="empty">
  <div class="empty-icon">
    {#if icon}
      {@render icon()}
    {:else}
      <PackageOpen size={30} strokeWidth={1.75} />
    {/if}
  </div>
  <h3 class="empty-title">{title}</h3>
  {#if message}<p class="empty-msg">{message}</p>{/if}
</div>

<style>
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    padding: 64px 24px;
    gap: 8px;
    color: var(--text-2);
    border-radius: 28px;
    background:
      radial-gradient(420px 200px at 50% 0%, var(--accent-soft), transparent 75%),
      var(--surface-container-low);
    box-shadow: 0 0 0 1px var(--border-subtle);
  }
  .empty-icon {
    width: 76px;
    height: 76px;
    border-radius: 26px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    margin-bottom: 10px;
    color: var(--accent-strong);
    background: var(--accent-container);
  }
  .empty-title {
    color: var(--text);
    font-family: var(--font-display);
    font-size: 18px;
    font-weight: 660;
    letter-spacing: -0.02em;
  }
  .empty-msg {
    max-width: 400px;
    font-size: 13.5px;
    line-height: 1.6;
    color: var(--text-2);
  }
</style>
