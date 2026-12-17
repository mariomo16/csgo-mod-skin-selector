<script lang="ts">
  import { PackageOpen } from "@lucide/svelte";
  import type { Snippet } from "svelte";

  interface Props {
    icon?: Snippet;
    title: string;
    message?: string;
    children?: Snippet;
  }
  let { icon, title, message, children }: Props = $props();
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
  {#if children}
    <div class="empty-actions">{@render children()}</div>
  {/if}
</div>

<style>
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    padding: 42px 20px;
    gap: 6px;
    color: var(--text-2);
  }
  .empty-icon {
    font-size: 30px;
    opacity: 0.6;
    margin-bottom: 4px;
    color: var(--accent);
  }
  .empty-title {
    color: var(--text);
  }
  .empty-msg {
    max-width: 420px;
    font-size: 13px;
  }
  .empty-actions {
    margin-top: 10px;
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    justify-content: center;
  }
</style>
