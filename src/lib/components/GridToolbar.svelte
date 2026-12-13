<script lang="ts">
  import Icon from "#lib/components/Icon.svelte";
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
    { value: "name-asc", label: "Name A → Z" },
    { value: "name-desc", label: "Name Z → A" },
  ] as const;

  const visibleSortOptions = $derived(
    sortOptions.filter((option) => sorts.includes(option.value)),
  );

  const sortText = $derived(sortOptions.find((o) => o.value === sort)?.label ?? "");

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

<div class="grid-toolbar">
  <div class="search-box">
    <span class="search-icon"><Icon name="search" size={18} /></span>
    <input class="input" bind:value={query} {placeholder} aria-label={placeholder} />
    {#if query}
      <button class="search-clear" onclick={() => (query = "")} aria-label="Clear filter">✕</button>
    {/if}
  </div>
  {#if showFavorites}
    <button
      class="btn fav-filter"
      class:active={onlyFavorites}
      onclick={() => (onlyFavorites = !onlyFavorites)}
      title="Show only favorites"
    >
      <Icon name={onlyFavorites ? "starSolid" : "star"} size={16} />
      Favorites
    </button>
  {/if}
  <div class="sort-select" bind:this={sortEl}>
    <button
      class="sort-trigger"
      class:open={sortOpen}
      aria-haspopup="listbox"
      aria-expanded={sortOpen}
      aria-label={`Sort ${sortLabel}: ${sortText}`}
      onclick={() => (sortOpen = !sortOpen)}
    >
      <svg class="sort-glyph" viewBox="0 0 12 12" width="12" height="12" aria-hidden="true">
        <path
          d="M3 2v8M3 10 1.5 8.5M3 10l1.5-1.5M9 10V2M9 2 7.5 3.5M9 2l1.5 1.5"
          fill="none"
          stroke="currentColor"
          stroke-width="1.3"
          stroke-linecap="round"
          stroke-linejoin="round"
        />
      </svg>
      <span>{sortText}</span>
      <svg class="chev" class:open={sortOpen} viewBox="0 0 10 10" width="9" height="9" aria-hidden="true">
        <path
          d="M1.5 3.5 5 7 8.5 3.5"
          fill="none"
          stroke="currentColor"
          stroke-width="1.5"
          stroke-linecap="round"
          stroke-linejoin="round"
        />
      </svg>
    </button>
    {#if sortOpen}
      <div class="sort-menu" role="listbox" aria-label={`Sort ${sortLabel}`}>
        {#each visibleSortOptions as option (option.value)}
          <button
            class="sort-option"
            class:active={sort === option.value}
            role="option"
            aria-selected={sort === option.value}
            onclick={() => pickSort(option.value)}
          >
            <span>{option.label}</span>
            {#if sort === option.value}
              <Icon name="check" size={12} />
            {/if}
          </button>
        {/each}
      </div>
    {/if}
  </div>
  <span class="grid-count subtle">{count} / {total}</span>
</div>

<style>
  .grid-toolbar {
    --toolbar-h: 38px;
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .search-box {
    position: relative;
    flex: 1;
    min-width: 180px;
    display: flex;
    align-items: center;
  }
  .search-box .input {
    width: 100%;
    height: var(--toolbar-h);
    padding-left: 33px;
    font-size: 14.5px;
  }
  .search-icon {
    position: absolute;
    left: 10px;
    top: 50%;
    transform: translateY(-50%);
    display: flex;
    align-items: center;
    color: var(--text-3);
    pointer-events: none;
  }
  .search-clear {
    position: absolute;
    right: 6px;
    border: 0;
    background: transparent;
    color: var(--text-3);
    cursor: pointer;
    font-size: 11px;
    padding: 4px;
  }
  .search-clear:hover {
    color: var(--text);
  }
  .btn.fav-filter.active,
  .btn.fav-filter.active:hover:not(:disabled) {
    color: var(--accent-contrast);
    border-color: var(--accent);
    background: var(--accent);
  }
  .btn.fav-filter.active {
    font-weight: 560;
  }
  .fav-filter {
    height: var(--toolbar-h);
    padding-left: 10px;
  }
  .sort-select {
    position: relative;
  }
  .sort-trigger {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    min-width: 132px;
    height: var(--toolbar-h);
    padding: 8px 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    background: var(--bg-elev);
    color: var(--text-2);
    font-family: inherit;
    font-size: 12.5px;
    font-weight: 560;
    cursor: pointer;
    transition:
      border-color 0.15s ease,
      color 0.15s ease,
      box-shadow 0.15s ease;
  }
  .sort-trigger:hover {
    border-color: var(--border-strong);
    color: var(--text);
  }
  .sort-trigger.open {
    border-color: var(--accent);
    color: var(--text);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
  .sort-trigger:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  .sort-glyph {
    color: var(--text-3);
    flex: none;
  }
  .sort-trigger.open .sort-glyph {
    color: var(--accent);
  }
  .chev {
    margin-left: auto;
    color: var(--text-3);
    transition: transform 0.15s ease;
    flex: none;
  }
  .chev.open {
    transform: rotate(180deg);
  }
  .sort-menu {
    position: absolute;
    top: calc(100% + 6px);
    right: 0;
    z-index: 40;
    min-width: 170px;
    padding: 4px;
    background: var(--surface-2);
    border: 1px solid var(--border-strong);
    border-radius: 9px;
    box-shadow: var(--shadow);
    display: flex;
    flex-direction: column;
    gap: 1px;
    animation: menu-in 0.12s ease;
  }
  @keyframes menu-in {
    from {
      opacity: 0;
      transform: translateY(-3px);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
  .sort-option {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 7px 9px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--text-2);
    font-family: inherit;
    font-size: 12.5px;
    text-align: left;
    cursor: pointer;
    transition:
      background 0.1s ease,
      color 0.1s ease;
  }
  .sort-option:hover {
    background: var(--surface-3);
    color: var(--text);
  }
  .sort-option.active {
    background: var(--accent-soft);
    color: var(--accent-strong);
    font-weight: 600;
  }
  .sort-option.active :global(.icon) {
    margin-left: auto;
  }
  .sort-option:focus-visible {
    outline: 1px solid var(--accent);
    outline-offset: -1px;
  }
  .grid-count {
    font-size: 11.5px;
    font-variant-numeric: tabular-nums;
    margin-left: auto;
    min-width: 9ch;
    text-align: right;
    white-space: nowrap;
  }
</style>
