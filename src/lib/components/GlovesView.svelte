<script lang="ts">
  import EmptyState from "#lib/components/EmptyState.svelte";
  import GridToolbar from "#lib/components/GridToolbar.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import OptionCard from "#lib/components/OptionCard.svelte";
  import { catalog } from "#lib/stores/catalog.svelte";
  import { selection } from "#lib/stores/selection.svelte";
  import { userData } from "#lib/stores/userData.svelte";
  import type { ModFile, SortOrder } from "#lib/types";
  import {
    baseWeaponImageUrl,
    cosmeticImageUrl,
    fileName,
    gloveInfo,
  } from "#lib/utils/names";

  const mode = $derived(selection.state.armMode);
  const gloveList = $derived(catalog.catalog?.gloves ?? []);
  const favorites = $derived(new Set(userData.favorites));
  const selectedGlove = $derived(
    gloveList.find((file) => file.path === selection.state.glove) ?? null,
  );

  let query = $state("");
  let sort = $state<SortOrder>("name-asc");
  let onlyFavorites = $state(false);

  function gloveTitle(file: ModFile): string {
    return gloveInfo(file.displayName)?.name ?? file.displayName;
  }

  function isPerfectWorld(file: ModFile): boolean {
    return /\(perfect world\)/i.test(file.displayName);
  }

  function defaultPriority(file: ModFile): number {
    const className = gloveInfo(file.displayName)?.className;
    if (className === "Default Gloves") return 0;
    if (className === "No Gloves") return 1;
    return 2;
  }

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    let list = gloveList.filter((file) => {
      if (onlyFavorites && !favorites.has(file.path)) return false;
      if (!q) return true;
      return (
        gloveTitle(file).toLowerCase().includes(q) ||
        file.displayName.toLowerCase().includes(q)
      );
    });
    const compare = (a: ModFile, b: ModFile) => {
      const typeA = gloveInfo(a.displayName)?.className ?? "Gloves";
      const typeB = gloveInfo(b.displayName)?.className ?? "Gloves";
      return (
        typeA.localeCompare(typeB) ||
        gloveTitle(a).localeCompare(gloveTitle(b)) ||
        Number(isPerfectWorld(a)) - Number(isPerfectWorld(b))
      );
    };
    // Default and No Gloves always come first, regardless of sort order.
    list = [...list].sort((a, b) => {
      const priorityA = defaultPriority(a);
      const priorityB = defaultPriority(b);
      if (priorityA !== priorityB) return priorityA - priorityB;
      if (priorityA < 2)
        return gloveTitle(a).localeCompare(gloveTitle(b));
      const cmp = compare(a, b);
      return sort === "name-asc" ? cmp : -cmp;
    });
    return list;
  });

  function gloveImage(file: ModFile): string | null {
    return (
      baseWeaponImageUrl(file.displayName) ??
      baseWeaponImageUrl(fileName(file.path)) ??
      cosmeticImageUrl(file.displayName)
    );
  }

  function toggleGlove(file: ModFile) {
    selection.setCosmetic("glove", selection.state.glove === file.path ? null : file.path);
  }
</script>

<div class="view">
  {#if mode === "css"}
    <span class="chip chip-warn">Gloves are ignored in CS:S arms mode</span>
  {:else if mode === null}
    <span class="chip chip-warn">Pick an arm mode first</span>
  {/if}

  <div class="selection-row">
    <span class="foot-field selected-field">
      <span class="subtle small selected-label">Selected:</span>
      <span class="small ellipsis selected-value" class:selected-name={selectedGlove}>
        {selectedGlove ? gloveTitle(selectedGlove) : "none"}
      </span>
    </span>
    <div class="selection-foot card">
      <span class="foot-field file-field">
        <span class="subtle small">File:</span>
        <span class="mono small ellipsis">
          {selectedGlove ? fileName(selectedGlove.path) : "No gloves selected"}
        </span>
      </span>
      <button
        class="clear-btn"
        class:invisible={!selectedGlove}
        onclick={() => selectedGlove && selection.setCosmetic("glove", null)}
        aria-label="Clear selection"
      >
        <Icon name="xMark" size={18} />
      </button>
    </div>
  </div>

  <div class="grid-wrap">
    <GridToolbar
      bind:query
      bind:sort
      bind:onlyFavorites
      count={filtered.length}
      total={gloveList.length}
      placeholder="Filter gloves…"
      sortLabel="gloves"
      sorts={["name-asc", "name-desc"]}
    />

    {#if filtered.length === 0}
      <EmptyState
        title={onlyFavorites ? "No favorites here" : query ? "No matches" : "No gloves"}
        message={onlyFavorites
          ? "Star gloves to collect them here."
          : query
            ? "Try a different filter."
            : "No glove variants found."}
      />
    {:else}
      <div class="option-grid">
        {#each filtered as file, i (file.path)}
          {@const glove = gloveInfo(file.displayName)}
            <OptionCard
              title={glove?.name ?? file.displayName}
              subtitle={glove?.className ?? "Gloves"}
              image={gloveImage(file)}
              selected={selection.state.glove === file.path}
              rarity={glove?.rarity ?? null}
              badge={isPerfectWorld(file) ? "Perfect World" : undefined}
              favorite={favorites.has(file.path)}
              showFavorite
              index={i}
              onfavorite={() => userData.toggleFavorite(file.path)}
              onselect={() => toggleGlove(file)}
            />
        {/each}
      </div>
    {/if}
  </div>
</div>

<style>
  .view {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding-bottom: 30px;
  }
  .selection-row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .selected-name {
    color: var(--accent-strong);
  }
  .foot-field {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }
  .selected-field {
    flex: 0 0 38%;
  }
  .file-field {
    flex: 1 1 0;
  }
  .foot-field > .ellipsis {
    min-width: 0;
  }
  .selection-foot {
    flex: 1 1 0;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 12px;
  }
  .clear-btn {
    margin-left: auto;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 26px;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--text-2);
    cursor: pointer;
    transition: color 0.15s ease;
  }
  .clear-btn:hover {
    border: 0;
    background: transparent;
    color: var(--danger);
  }
  .invisible {
    visibility: hidden;
  }
  .small {
    font-size: 11.5px;
  }
  .selected-label,
  .selected-value {
    font-size: 14px;
    line-height: 18.2px;
  }
  .grid-wrap {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
</style>
