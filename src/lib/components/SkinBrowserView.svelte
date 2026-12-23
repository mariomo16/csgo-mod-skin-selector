<script lang="ts">
  import { Check, FileText, Target, X } from "@lucide/svelte";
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

  <div class="selection-bar">
    <div class={["selection-main", { "has-value": selectedSkin }]}>
      <span class="selection-icon"><Check size={15} strokeWidth={2.5} /></span>
      <div class="selection-text">
        <span class="selection-label">Selected skin</span>
        <span class="selection-value ellipsis">
          {selectedSkin ? skinDisplayName(item.label, selectedSkin.displayName) : "None"}
        </span>
      </div>
    </div>
    <div class="selection-file">
      <span class="selection-file-icon"><FileText size={14} /></span>
      <span class="selection-file-name mono">
        {selectedSkin ? fileName(selectedSkin.path) : "No skin selected"}
      </span>
      <button
        class={["selection-clear", { invisible: !selectedSkin }]}
        onclick={() => selectedSkin && selection.toggleSkin(item.key, selectedSkin.path)}
        aria-label="Clear selection"
      >
        <X size={15} />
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
    gap: 20px;
    padding-bottom: 40px;
  }
</style>
