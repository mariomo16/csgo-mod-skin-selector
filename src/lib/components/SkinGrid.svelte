<script lang="ts">
  import { Target } from "@lucide/svelte";
  import EmptyState from "#lib/components/EmptyState.svelte";
  import GridToolbar from "#lib/components/GridToolbar.svelte";
  import OptionCard from "#lib/components/OptionCard.svelte";
  import { rarityRank } from "#lib/data/rarities";
  import { userData } from "#lib/stores/userData.svelte";
  import type { SkinOption } from "#lib/types";
  import { skinBadge, skinDisplayName, skinImageUrl, skinRarity } from "#lib/utils/names";

  interface Props {
    skins: SkinOption[];
    weaponDisplayName: string;
    selectedPath?: string | null;
    onselect: (skin: SkinOption) => void;
    emptyMessage?: string;
    showToolbar?: boolean;
  }
  let {
    skins,
    weaponDisplayName,
    selectedPath = null,
    onselect,
    emptyMessage = "No skins available for this weapon in the current mod files.",
    showToolbar = true,
  }: Props = $props();

  let query = $state("");
  let sort = $state<"name-asc" | "name-desc" | "rarity">("rarity");
  let onlyFavorites = $state(false);

  const favorites = $derived(new Set(userData.favorites));

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    let list = skins.filter((skin) => {
      if (onlyFavorites && !favorites.has(skin.path)) return false;
      if (q && !skin.displayName.toLowerCase().includes(q)) return false;
      return true;
    });
    // Default/vanilla skins always come first.
    const priority = (skin: SkinOption) => {
      const name = skinDisplayName(weaponDisplayName, skin.displayName).toLowerCase();
      return name === "default" || name === "vanilla" ? 0 : 1;
    };
    list = [...list].sort((a, b) => {
      const byPriority = priority(a) - priority(b);
      if (byPriority !== 0) return byPriority;
      if (sort === "rarity") {
        const byRarity =
          rarityRank(skinRarity(weaponDisplayName, b.displayName)) -
          rarityRank(skinRarity(weaponDisplayName, a.displayName));
        if (byRarity !== 0) return byRarity;
        return a.displayName.localeCompare(b.displayName);
      }
      return sort === "name-asc"
        ? a.displayName.localeCompare(b.displayName)
        : b.displayName.localeCompare(a.displayName);
    });
    return list;
  });

  function toggleFavorite(path: string) {
    userData.toggleFavorite(path);
  }
</script>

{#snippet targetIcon()}
  <Target size={30} strokeWidth={1.75} />
{/snippet}

<div class="skin-grid-wrap">
  {#if showToolbar}
    <GridToolbar
      bind:query
      bind:sort
      bind:onlyFavorites
      count={filtered.length}
      total={skins.length}
      placeholder="Filter skins…"
      sortLabel="skins"
    />
  {/if}

  {#if filtered.length === 0}
    <EmptyState
      icon={targetIcon}
      title={onlyFavorites ? "No favorites here" : query ? "No matches" : "No skins"}
      message={onlyFavorites
        ? "Heart skins to collect them here."
        : query
          ? "Try a different filter."
          : emptyMessage}
    />
  {:else}
    <div class="skin-grid">
      {#each filtered as skin, i (`${skin.path}|${skin.displayName}`)}
        <OptionCard
          title={skinDisplayName(weaponDisplayName, skin.displayName)}
          image={skinImageUrl(weaponDisplayName, skin.displayName)}
          badge={skinBadge(skin.displayName)}
          selected={selectedPath === skin.path}
          favorite={favorites.has(skin.path)}
          showFavorite
          showName={userData.settings.showCardNames}
          index={i}
          rarity={skinRarity(weaponDisplayName, skin.displayName)}
          onselect={() => onselect(skin)}
          onfavorite={() => toggleFavorite(skin.path)}
        />
      {/each}
    </div>
  {/if}
</div>

<style>
  .skin-grid-wrap {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
</style>
