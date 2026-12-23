<script lang="ts">
  import { Check, FileText, X } from "@lucide/svelte";
  import EmptyState from "#lib/components/EmptyState.svelte";
  import GridToolbar from "#lib/components/GridToolbar.svelte";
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

  <div class="selection-bar">
    <div class={["selection-main", { "has-value": selectedGlove }]}>
      <span class="selection-icon"><Check size={15} strokeWidth={2.5} /></span>
      <div class="selection-text">
        <span class="selection-label">Selected gloves</span>
        <span class="selection-value ellipsis">
          {selectedGlove ? gloveTitle(selectedGlove) : "None"}
        </span>
      </div>
    </div>
    <div class="selection-file">
      <span class="selection-file-icon"><FileText size={14} /></span>
      <span class="selection-file-name mono">
        {selectedGlove ? fileName(selectedGlove.path) : "No gloves selected"}
      </span>
      <button
        class={["selection-clear", { invisible: !selectedGlove }]}
        onclick={() => selectedGlove && selection.setCosmetic("glove", null)}
        aria-label="Clear selection"
      >
        <X size={15} />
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
          ? "Heart gloves to collect them here."
          : query
            ? "Try a different filter."
            : "No glove variants found."}
      />
    {:else}
      <div class="option-grid">
        {#each filtered as file, i (file.path)}
          {const glove = $derived(gloveInfo(file.displayName))}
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
    gap: 20px;
    padding-bottom: 40px;
  }
  .grid-wrap {
    display: flex;
    flex-direction: column;
    gap: 18px;
  }
</style>
