<script lang="ts">
  import OptionCard from "#lib/components/OptionCard.svelte";
  import { catalog } from "#lib/stores/catalog.svelte";
  import { selection } from "#lib/stores/selection.svelte";
  import type { ModFile } from "#lib/types";
  import { cosmeticImageUrl, sleeveImageUrl } from "#lib/utils/names";

  let sleeveTab = $state<"sleeves" | "watches">("sleeves");

  const mode = $derived(selection.state.armMode);
  const sleeveLists = $derived(
    catalog.catalog?.sleeveCategories ?? { sleeves: [], watches: [], none: [] },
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

  function toggleSleeve(file: ModFile) {
    selection.setCosmetic("sleeve", selection.state.sleeve === file.path ? null : file.path);
  }
</script>

<div class="view">
  {#if mode === "css"}
    <section class="card block">
      <div class="note">
        <span class="note-icon">ℹ</span>
        <div>
          <strong>CS:S arms mode</strong>
          <p class="muted small">
            Sleeves are ignored in this mode. Switch back to CS:GO arms to use them.
          </p>
        </div>
      </div>
    </section>
  {:else if mode === null}
    <section class="card block">
      <span class="chip chip-warn">Pick an arm mode in Arms first</span>
    </section>
  {:else}
    <section class="card block">
      <h3 class="block-title">Sleeves</h3>
      <div class="tabs">
        {#each [["sleeves", "Sleeves"], ["watches", "Watches"]] as const as [key, label] (key)}
          <button
            class="tab"
            class:active={sleeveTab === key}
            onclick={() => (sleeveTab = key)}
          >
            {label}
            <span class="tab-count">{tabLists[key].length}</span>
          </button>
        {/each}
      </div>
      {#if sleeveList.length === 0}
        <p class="muted small">No entries in this category.</p>
      {:else}
        <div class="option-grid">
          {#each sleeveList as file (file.path)}
            <OptionCard
              title={file.displayName}
              image={sleeveImageUrl(file.name) ?? cosmeticImageUrl(file.displayName)}
              imageFit={sleeveTab === "watches" ? "cover" : "contain"}
              selected={selection.state.sleeve === file.path}
              onselect={() => toggleSleeve(file)}
            />
          {/each}
        </div>
      {/if}
    </section>
  {/if}
</div>

<style>
  .view {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding-bottom: 30px;
  }
  .block {
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .block-title {
    font-size: 13px;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--text-3);
    font-weight: 650;
  }
  .note {
    display: flex;
    gap: 10px;
    align-items: flex-start;
  }
  .note-icon {
    color: var(--accent);
    font-size: 16px;
  }
  .small {
    font-size: 12px;
  }
  .tabs {
    display: flex;
    gap: 4px;
    background: var(--bg-elev);
    border: 1px solid var(--border);
    border-radius: 8px;
    padding: 3px;
    width: fit-content;
  }
  .tab {
    border: 0;
    background: transparent;
    color: var(--text-2);
    padding: 5px 12px;
    border-radius: 6px;
    font-size: 12px;
    cursor: pointer;
    font-family: inherit;
  }
  .tab.active {
    background: var(--surface-3);
    color: var(--text);
    font-weight: 600;
  }
  .tab-count {
    margin-left: 5px;
    font-size: 10px;
    color: var(--text-3);
  }
</style>
