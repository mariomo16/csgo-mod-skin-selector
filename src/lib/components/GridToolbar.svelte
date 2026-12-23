<script lang="ts">
  import {
    ArrowRight,
    ArrowUpDown,
    Check,
    ChevronDown,
    ChevronUp,
    Heart,
    Search,
    X,
  } from "@lucide/svelte";
  import type { SortOrder } from "#lib/types";

  interface Props {
    query?: string;
    sort?: SortOrder;
    onlyFavorites?: boolean;
    count: number;
    total: number;
    placeholder?: string;
    sortLabel?: string;
    showFavorites?: boolean;
    sorts?: SortOrder[];
  }
  let {
    query = $bindable(""),
    sort = $bindable<SortOrder>("rarity"),
    onlyFavorites = $bindable(false),
    count,
    total,
    placeholder = "Filter…",
    sortLabel = "items",
    showFavorites = true,
    sorts = ["rarity", "name-asc", "name-desc"],
  }: Props = $props();

  const sortOptions = [
    { value: "rarity", label: "Rarity" },
    { value: "name-asc", label: "Name A to Z", parts: ["A", "Z"] },
    { value: "name-desc", label: "Name Z to A", parts: ["Z", "A"] },
  ] as const;

  const visibleSortOptions = $derived(
    sortOptions.filter((option) => sorts.includes(option.value)),
  );

  const sortText = $derived(sortOptions.find((o) => o.value === sort)?.label ?? "");
  const currentSort = $derived(
    sortOptions.find((o) => o.value === sort) ?? sortOptions[0],
  );

  let sortOpen = $state(false);
  let sortEl = $state<HTMLDivElement | null>(null);

  function pickSort(value: SortOrder) {
    sort = value;
    sortOpen = false;
  }

  function onWindowPointer(event: MouseEvent) {
    if (!sortOpen || !sortEl) return;
    if (!sortEl.contains(event.target as Node)) sortOpen = false;
  }

  function onWindowKeydown(event: KeyboardEvent) {
    if (sortOpen && event.key === "Escape") sortOpen = false;
  }
</script>

<svelte:window onclick={onWindowPointer} onkeydown={onWindowKeydown} />

{#snippet sortOptionLabel(option: (typeof sortOptions)[number])}
  {#if "parts" in option}
    <span class="sort-name">
      Name {option.parts[0]}
      <ArrowRight size={11} strokeWidth={2.5} />
      {option.parts[1]}
    </span>
  {:else}
    {option.label}
  {/if}
{/snippet}

<div class="grid-toolbar">
  <div class="search-box">
    <span class="search-icon"><Search size={19} strokeWidth={2} /></span>
    <input class="input" bind:value={query} {placeholder} aria-label={placeholder} />
    {#if query}
      <button class="search-clear" onclick={() => (query = "")} aria-label="Clear filter">
        <X size={16} />
      </button>
    {/if}
  </div>
  {#if showFavorites}
    <button
      class={["fav-filter", { active: onlyFavorites }]}
      onclick={() => (onlyFavorites = !onlyFavorites)}
      title="Show only favorites"
      aria-pressed={onlyFavorites}
    >
      <Heart size={17} strokeWidth={2} fill={onlyFavorites ? "currentColor" : "none"} />
      Favorites
    </button>
  {/if}
  <div class="sort-select" bind:this={sortEl}>
    <button
      class={["sort-trigger", { open: sortOpen }]}
      aria-haspopup="listbox"
      aria-expanded={sortOpen}
      aria-label={`Sort ${sortLabel}: ${sortText}`}
      onclick={() => (sortOpen = !sortOpen)}
    >
      <span class="sort-glyph"><ArrowUpDown size={16} strokeWidth={2.2} /></span>
      <span>{@render sortOptionLabel(currentSort)}</span>
      <span class="chev">
        {#if sortOpen}
          <ChevronUp size={16} strokeWidth={2.2} />
        {:else}
          <ChevronDown size={16} strokeWidth={2.2} />
        {/if}
      </span>
    </button>
    {#if sortOpen}
      <div class="sort-menu" role="listbox" aria-label={`Sort ${sortLabel}`}>
        {#each visibleSortOptions as option (option.value)}
          <button
            class={["sort-option", { active: sort === option.value }]}
            role="option"
            aria-selected={sort === option.value}
            onclick={() => pickSort(option.value)}
          >
            {@render sortOptionLabel(option)}
            {#if sort === option.value}
              <Check class="sort-check" size={15} strokeWidth={2.5} />
            {/if}
          </button>
        {/each}
      </div>
    {/if}
  </div>
  <span class="grid-count">{count} of {total}</span>
</div>

<style>
  .grid-toolbar {
    --toolbar-h: 48px;
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }
  .search-box {
    position: relative;
    flex: 1;
    min-width: 220px;
    display: flex;
    align-items: center;
  }
  .search-box .input {
    width: 100%;
    height: var(--toolbar-h);
    padding: 0 44px 0 46px;
    font-size: 13.5px;
    border: 0;
    border-radius: var(--radius-full);
    background: var(--surface-container-high);
  }
  .search-box .input:hover {
    background: var(--surface-container-highest);
  }
  .search-box .input:focus {
    background: var(--surface-container-high);
    box-shadow: 0 0 0 2px var(--accent);
  }
  .search-icon {
    position: absolute;
    left: 16px;
    top: 50%;
    transform: translateY(-50%);
    display: flex;
    align-items: center;
    color: var(--text-2);
    pointer-events: none;
  }
  .search-clear {
    position: absolute;
    right: 8px;
    width: 32px;
    height: 32px;
    border: 0;
    border-radius: 50%;
    background: transparent;
    color: var(--text-2);
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 0;
    transition:
      background 0.15s var(--ease),
      color 0.15s var(--ease);
  }
  .search-clear:hover {
    background: var(--surface-4);
    color: var(--text);
  }
  .fav-filter {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: var(--toolbar-h);
    padding: 0 18px;
    border: 0;
    border-radius: var(--radius-full);
    background: transparent;
    color: var(--text-2);
    font-family: inherit;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
    box-shadow: inset 0 0 0 1px var(--border-strong);
    transition:
      background 0.18s var(--ease),
      color 0.18s var(--ease),
      box-shadow 0.18s var(--ease);
  }
  .fav-filter:hover {
    background: var(--surface-2);
    color: var(--text);
  }
  .fav-filter.active {
    background: var(--accent-container);
    color: var(--accent-strong);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 42%, transparent);
  }
  .fav-filter.active:hover {
    background: color-mix(in srgb, var(--accent) 28%, transparent);
    color: var(--accent-strong);
  }
  .fav-filter:focus-visible {
    outline: none;
    box-shadow: var(--ring);
  }
  .sort-select {
    position: relative;
  }
  .sort-trigger {
    display: inline-flex;
    align-items: center;
    gap: 9px;
    min-width: 164px;
    height: var(--toolbar-h);
    padding: 0 14px 0 16px;
    border: 0;
    border-radius: var(--radius-full);
    background: var(--surface-container-high);
    color: var(--text-2);
    font-family: inherit;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
    transition:
      background 0.18s var(--ease),
      color 0.18s var(--ease),
      box-shadow 0.18s var(--ease);
  }
  .sort-trigger:hover {
    background: var(--surface-container-highest);
    color: var(--text);
  }
  .sort-trigger.open {
    background: var(--surface-container-highest);
    color: var(--text);
    box-shadow: 0 0 0 2px var(--accent);
  }
  .sort-trigger:focus-visible {
    outline: none;
    box-shadow: 0 0 0 2px var(--accent);
  }
  .sort-glyph {
    color: var(--text-2);
    flex: none;
    display: inline-flex;
  }
  .sort-name {
    display: inline-flex;
    align-items: center;
    gap: 3px;
  }
  .sort-trigger.open .sort-glyph {
    color: var(--accent-strong);
  }
  .chev {
    margin-left: auto;
    color: var(--text-3);
    flex: none;
    display: inline-flex;
  }
  .sort-menu {
    position: absolute;
    top: calc(100% + 8px);
    right: 0;
    z-index: 40;
    min-width: 204px;
    padding: 8px;
    background: var(--surface-container-highest);
    border: 0;
    border-radius: 16px;
    box-shadow: var(--shadow);
    display: flex;
    flex-direction: column;
    gap: 2px;
    animation: menu-in 0.18s var(--ease-out);
    transform-origin: top right;
  }
  @keyframes menu-in {
    from {
      opacity: 0;
      transform: translateY(-6px) scale(0.94);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
  .sort-option {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    height: 40px;
    padding: 0 12px;
    border: 0;
    border-radius: 10px;
    background: transparent;
    color: var(--text-2);
    font-family: inherit;
    font-size: 13px;
    font-weight: 500;
    text-align: left;
    cursor: pointer;
    transition:
      background 0.14s var(--ease),
      color 0.14s var(--ease);
  }
  .sort-option:hover {
    background: var(--surface-4);
    color: var(--text);
  }
  .sort-option.active {
    background: var(--accent-container);
    color: var(--accent-strong);
    font-weight: 650;
  }
  .sort-option.active :global(.sort-check) {
    margin-left: auto;
  }
  .sort-option:focus-visible {
    outline: none;
    background: var(--surface-4);
  }
  .grid-count {
    font-size: 12px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    color: var(--text-2);
    padding: 6px 12px;
    border-radius: var(--radius-full);
    background: var(--surface-container);
    margin-left: auto;
    white-space: nowrap;
  }
</style>
