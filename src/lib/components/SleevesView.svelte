<script lang="ts">
  import { File, X } from "@lucide/svelte";
  import EmptyState from "#lib/components/EmptyState.svelte";
  import GridToolbar from "#lib/components/GridToolbar.svelte";
  import OptionCard from "#lib/components/OptionCard.svelte";
  import { catalog } from "#lib/stores/catalog.svelte";
  import { selection } from "#lib/stores/selection.svelte";
  import { userData } from "#lib/stores/userData.svelte";
  import type { ModFile, SortOrder } from "#lib/types";
  import { cosmeticImageUrl, fileName, sleeveImageUrl } from "#lib/utils/names";

  let query = $state("");
  let sort = $state<SortOrder>("name-asc");
  let onlyFavorites = $state(false);

  const mode = $derived(selection.state.armMode);
  const sleeveLists = $derived(
    catalog.catalog?.sleeveCategories ?? { sleeves: [], watches: [], none: [] },
  );
  const watchPaths = $derived(new Set(sleeveLists.watches.map((file) => file.path)));
  const favorites = $derived(new Set(userData.favorites));
  const selectedSleeve = $derived(
    (catalog.catalog?.sleeves ?? []).find((file) => file.path === selection.state.sleeve) ?? null,
  );

  function isNoSleevesOption(file: ModFile): boolean {
    const lower = `${file.displayName} ${file.name}`.toLowerCase();
    return lower.includes("no sleeves") && !lower.includes("watch");
  }

  const sleeveList = $derived.by<ModFile[]>(() => {
    const noSleeves = sleeveLists.none.filter(isNoSleevesOption);
    return [...noSleeves, ...sleeveLists.sleeves, ...sleeveLists.watches];
  });

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    const list = sleeveList.filter((file) => {
      if (onlyFavorites && !favorites.has(file.path)) return false;
      if (q && !file.displayName.toLowerCase().includes(q)) return false;
      return true;
    });

    const group = (file: ModFile): number => {
      if (isNoSleevesOption(file)) return 0;
      const isWatch = watchPaths.has(file.path);
      if (sort === "name-desc") return isWatch ? 1 : 2;
      return isWatch ? 2 : 1;
    };

    return [...list].sort((a, b) => {
      const byGroup = group(a) - group(b);
      if (byGroup !== 0) return byGroup;
      const cmp = a.displayName.localeCompare(b.displayName);
      return sort === "name-asc" ? cmp : -cmp;
    });
  });

  function sleeveCategory(file: ModFile): string {
    if (watchPaths.has(file.path)) return "Watch";
    return isNoSleevesOption(file) ? "No Sleeves" : "Sleeves";
  }

  function toggleSleeve(file: ModFile) {
    selection.setCosmetic("sleeve", selection.state.sleeve === file.path ? null : file.path);
  }
</script>

<div class="view">
  {#if mode === "css"}
    <span class="chip chip-warn">Sleeves are ignored in CS:S arms mode</span>
  {:else if mode === null}
    <span class="chip chip-warn">Pick an arm mode first</span>
  {/if}

  <div class="selection-row">
    <span class="foot-field selected-field">
      <span class="subtle small selected-label">Selected:</span>
      <span class={["small ellipsis selected-value", { "selected-name": selectedSleeve }]}>
        {selectedSleeve ? selectedSleeve.displayName : "none"}
      </span>
    </span>
    <div class="selection-foot card">
      <span class="foot-field file-field">
        <File size={14} class="subtle" />
        <span class="mono small ellipsis">
          {selectedSleeve ? fileName(selectedSleeve.path) : "No sleeve selected"}
        </span>
      </span>
      <button
        class={["clear-btn", { invisible: !selectedSleeve }]}
        onclick={() => selectedSleeve && selection.setCosmetic("sleeve", null)}
        aria-label="Clear selection"
      >
        <X size={18} />
      </button>
    </div>
  </div>

  <div class="grid-wrap">

    <GridToolbar
      bind:query
      bind:sort
      bind:onlyFavorites
      count={filtered.length}
      total={sleeveList.length}
      placeholder="Filter sleeves & watches..."
      sortLabel="sleeves & watches"
      sorts={["name-asc", "name-desc"]}
    />

    {#if filtered.length === 0}
      <EmptyState
        title={onlyFavorites ? "No favorites here" : query ? "No matches" : "No sleeves or watches"}
        message={onlyFavorites
          ? "Heart entries to collect them here."
          : query
            ? "Try a different filter."
            : "No variants found in the mod files."}
      />
    {:else}
      <div class="option-grid">
        {#each filtered as file, i (file.path)}
          <OptionCard
            title={file.displayName}
            subtitle={sleeveCategory(file)}
            image={sleeveImageUrl(file.name) ?? cosmeticImageUrl(file.displayName)}
            imageFit={watchPaths.has(file.path) ? "cover" : "contain"}
            selected={selection.state.sleeve === file.path}
            favorite={favorites.has(file.path)}
            showFavorite
            index={i}
            onfavorite={() => userData.toggleFavorite(file.path)}
            onselect={() => toggleSleeve(file)}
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
