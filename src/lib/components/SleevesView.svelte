<script lang="ts">
  import { Check, FileText, X } from "@lucide/svelte";
  import EmptyState from "#lib/components/EmptyState.svelte";
  import GridToolbar from "#lib/components/GridToolbar.svelte";
  import OptionCard from "#lib/components/OptionCard.svelte";
  import { catalog } from "#lib/stores/catalog.svelte";
  import { selection } from "#lib/stores/selection.svelte";
  import { userData } from "#lib/stores/userData.svelte";
  import type { ModFile, SortOrder } from "#lib/types";
  import { cosmeticImageUrl, fileName, sleeveImageUrl } from "#lib/utils/names";

  let sleeveTab = $state<"sleeves" | "watches">("sleeves");
  let query = $state("");
  let sort = $state<SortOrder>("name-asc");
  let onlyFavorites = $state(false);

  const mode = $derived(selection.state.armMode);
  const sleeveLists = $derived(
    catalog.catalog?.sleeveCategories ?? { sleeves: [], watches: [], none: [] },
  );
  const favorites = $derived(new Set(userData.favorites));
  const selectedSleeve = $derived(
    (catalog.catalog?.sleeves ?? []).find(
      (file) => file.path === selection.state.sleeve,
    ) ?? null,
  );

  function isNoSleevesOption(file: ModFile): boolean {
    const lower = `${file.displayName} ${file.name}`.toLowerCase();
    return lower.includes("no sleeves") && !lower.includes("watch");
  }

  const tabLists = $derived.by<Record<"sleeves" | "watches", ModFile[]>>(() => {
    const noSleeves = sleeveLists.none.filter(isNoSleevesOption);
    return {
      sleeves: [...noSleeves, ...sleeveLists.sleeves],
      watches: sleeveLists.watches,
    };
  });
  const sleeveList = $derived<ModFile[]>(tabLists[sleeveTab] ?? []);

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    const list = sleeveList.filter((file) => {
      if (onlyFavorites && !favorites.has(file.path)) return false;
      if (q && !file.displayName.toLowerCase().includes(q)) return false;
      return true;
    });
    // No-sleeves options always come first.
    const priority = (file: ModFile) => (isNoSleevesOption(file) ? 0 : 1);
    return [...list].sort((a, b) => {
      const byPriority = priority(a) - priority(b);
      if (byPriority !== 0) return byPriority;
      const cmp = a.displayName.localeCompare(b.displayName);
      return sort === "name-asc" ? cmp : -cmp;
    });
  });

  function sleeveCategory(file: ModFile): string {
    if (sleeveTab === "watches") return "Watch";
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

  <div class="selection-bar">
    <div class={["selection-main", { "has-value": selectedSleeve }]}>
      <span class="selection-icon"><Check size={15} strokeWidth={2.5} /></span>
      <div class="selection-text">
        <span class="selection-label">Selected sleeve</span>
        <span class="selection-value ellipsis">
          {selectedSleeve ? selectedSleeve.displayName : "None"}
        </span>
      </div>
    </div>
    <div class="selection-file">
      <span class="selection-file-icon"><FileText size={14} /></span>
      <span class="selection-file-name mono">
        {selectedSleeve ? fileName(selectedSleeve.path) : "No sleeve selected"}
      </span>
      <button
        class={["selection-clear", { invisible: !selectedSleeve }]}
        onclick={() => selectedSleeve && selection.setCosmetic("sleeve", null)}
        aria-label="Clear selection"
      >
        <X size={15} />
      </button>
    </div>
  </div>

  <div class="grid-wrap">
    <div class="tabs">
      {#each [["sleeves", "Sleeves"], ["watches", "Watches"]] as const as [key, label] (key)}
        <button
          class={["tab", { active: sleeveTab === key }]}
          onclick={() => (sleeveTab = key)}
        >
          {label}
          <span class="tab-count">{tabLists[key].length}</span>
        </button>
      {/each}
    </div>

    <GridToolbar
      bind:query
      bind:sort
      bind:onlyFavorites
      count={filtered.length}
      total={sleeveList.length}
      placeholder={sleeveTab === "watches" ? "Filter watches…" : "Filter sleeves…"}
      sortLabel={sleeveTab === "watches" ? "watches" : "sleeves"}
      sorts={["name-asc", "name-desc"]}
    />

    {#if filtered.length === 0}
      <EmptyState
        title={onlyFavorites
          ? "No favorites here"
          : query
            ? "No matches"
            : sleeveTab === "watches"
              ? "No watches"
              : "No sleeves"}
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
            imageFit={sleeveTab === "watches" ? "cover" : "contain"}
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
    gap: 20px;
    padding-bottom: 40px;
  }
  .grid-wrap {
    display: flex;
    flex-direction: column;
    gap: 18px;
  }
  .tabs {
    display: inline-flex;
    gap: 4px;
    background: var(--surface-container-high);
    border: 0;
    border-radius: var(--radius-full);
    padding: 4px;
    width: fit-content;
  }
  .tab {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 36px;
    border: 0;
    background: transparent;
    color: var(--text-2);
    padding: 0 18px;
    border-radius: var(--radius-full);
    font-size: 13px;
    font-weight: 580;
    cursor: pointer;
    font-family: inherit;
    transition:
      background 0.18s var(--ease),
      color 0.18s var(--ease);
  }
  .tab:hover {
    color: var(--text);
  }
  .tab.active {
    background: var(--accent-container);
    color: var(--accent-strong);
    font-weight: 650;
  }
  .tab-count {
    font-size: 10.5px;
    font-weight: 650;
    color: var(--text-3);
    padding: 1px 6px;
    border-radius: var(--radius-full);
    background: var(--surface-2);
  }
  .tab.active .tab-count {
    color: var(--accent-strong);
    background: color-mix(in srgb, var(--accent) 22%, transparent);
  }
</style>
