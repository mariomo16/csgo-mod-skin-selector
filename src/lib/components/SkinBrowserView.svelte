<script lang="ts">
  import { Target, X } from "@lucide/svelte";
  import EmptyState from "#lib/components/EmptyState.svelte";
  import SkinGrid from "#lib/components/SkinGrid.svelte";
  import { catalog } from "#lib/stores/catalog.svelte";
  import { selection } from "#lib/stores/selection.svelte";
  import type { NavSkinItem, SkinOption } from "#lib/types";
  import { fileName, skinDisplayName } from "#lib/utils/names";

  interface Props {
    item: NavSkinItem;
  }
  let { item }: Props = $props();

  const skins = $derived(catalog.skinsFor(item.key));
  const selectedPath = $derived(selection.state.skins[item.key] ?? null);
  const selectedSkin = $derived(skins.find((s) => s.path === selectedPath) ?? null);
  const modelPicked = $derived(
    item.pickOneSlot ? selection.state.weaponPicks[item.pickOneSlot] : undefined,
  );

  function onselect(skin: SkinOption) {
    selection.toggleSkin(item.key, skin.path);
  }
</script>

{#snippet targetIcon()}
  <Target size={30} strokeWidth={1.75} />
{/snippet}

<div class="view">
  {#if item.pickOneSlot && !modelPicked}
    <span class="chip chip-warn">Pick a model first</span>
  {/if}

  <div class="selection-row">
    <span class="foot-field selected-field">
      <span class="subtle small selected-label">Selected:</span>
      <span class="small ellipsis selected-value" class:selected-name={selectedSkin}>
        {selectedSkin ? skinDisplayName(item.label, selectedSkin.displayName) : "none"}
      </span>
    </span>
    <div class="selection-foot card">
      <span class="foot-field file-field">
        <span class="subtle small">File:</span>
        <span class="mono small ellipsis">
          {selectedSkin ? fileName(selectedSkin.path) : "No skin selected"}
        </span>
      </span>
      <button
        class="clear-btn"
        class:invisible={!selectedSkin}
        onclick={() => selectedSkin && selection.toggleSkin(item.key, selectedSkin.path)}
        aria-label="Clear selection"
      >
        <X size={18} />
      </button>
    </div>
  </div>

  {#if skins.length === 0}
    <EmptyState
      icon={targetIcon}
      title="No skins for this weapon"
      message="The current mod files do not include skins for this weapon variant."
    />
  {:else}
    <SkinGrid
      {skins}
      weaponDisplayName={item.label}
      {selectedPath}
      {onselect}
    />
  {/if}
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
</style>
