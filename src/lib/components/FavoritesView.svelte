<script lang="ts">
  import { goto } from "$app/navigation";
  import { Heart } from "@lucide/svelte";
  import EmptyState from "#lib/components/EmptyState.svelte";
  import OptionCard from "#lib/components/OptionCard.svelte";
  import { pathFor } from "#lib/routes";
  import { catalog } from "#lib/stores/catalog.svelte";
  import { selection } from "#lib/stores/selection.svelte";
  import { userData } from "#lib/stores/userData.svelte";
  import type { ModFile } from "#lib/types";
  import type { IndexedSkin } from "#lib/utils/catalog";
  import { indexSkins, knifeVariantMeta, labelForKey, navItemForKey } from "#lib/utils/catalog";
  import {
    baseWeaponImageUrl,
    cosmeticImageUrl,
    fileName,
    gloveInfo,
    skinBadge,
    skinDisplayName,
    skinImageUrl,
    skinRarity,
  } from "#lib/utils/names";

  type FavGroup =
    | { kind: "skins"; label: string; items: IndexedSkin[] }
    | { kind: "gloves"; label: string; items: ModFile[] };

  const allSkins = $derived(catalog.catalog ? indexSkins(catalog.catalog, labelForKey) : []);
  const favorites = $derived(new Set(userData.favorites));

  const groups = $derived.by<FavGroup[]>(() => {
    const favEntries = allSkins.filter((entry) => favorites.has(entry.skin.path));
    const map = new Map<string, IndexedSkin[]>();
    for (const entry of favEntries) {
      // Every knife variant shares one "Knife" group; the card title carries the model.
      const label = entry.key.startsWith("knife::") ? "Knife" : entry.weaponLabel;
      const list = map.get(label) ?? [];
      list.push(entry);
      map.set(label, list);
    }
    const result: FavGroup[] = [...map.entries()]
      .map(([label, items]) => ({ kind: "skins" as const, label, items }));
    const gloves = (catalog.catalog?.gloves ?? []).filter((file) => favorites.has(file.path));
    if (gloves.length > 0) result.push({ kind: "gloves", label: "Gloves", items: gloves });
    return result.sort((a, b) => a.label.localeCompare(b.label));
  });

  function gloveImage(file: ModFile): string | null {
    return (
      baseWeaponImageUrl(file.displayName) ??
      baseWeaponImageUrl(fileName(file.path)) ??
      cosmeticImageUrl(file.displayName)
    );
  }

  function openGlove(file: ModFile) {
    void goto(pathFor.gloves());
    selection.setCosmetic("glove", file.path);
  }

  function open(entry: IndexedSkin) {
    const item = navItemForKey(entry.key);
    if (item) {
      void goto(pathFor.skin(item));
      selection.selectSkin(entry.key, entry.skin.path);
    } else if (entry.key.startsWith("knife::")) {
      void goto(pathFor.knife());
      selection.pickKnife(entry.skin.variant);
      selection.pickKnifeSkin(entry.skin.path);
    }
  }

  function lookupWeapon(entry: IndexedSkin): string {
    return entry.key.startsWith("knife::") ? entry.skin.variant : entry.weaponLabel;
  }
</script>

{#snippet heartIcon()}
  <Heart size={30} strokeWidth={1.75} />
{/snippet}

<div class="view">
  {#if groups.length === 0}
    <EmptyState
      icon={heartIcon}
      title="No favorites yet"
      message="Click the heart on any skin card to collect it here."
    />
  {:else}
    {#each groups as group (group.label)}
      <section class="fav-group">
        <h3 class="fav-title">
          {group.label}
          <span class="fav-count">{group.items.length}</span>
        </h3>
        {#if group.kind === "gloves"}
          <div class="skin-grid">
            {#each group.items as file (file.path)}
              {const glove = $derived(gloveInfo(file.displayName))}
              <OptionCard
                title={glove?.name ?? file.displayName}
                subtitle={glove?.className ?? "Gloves"}
                image={gloveImage(file)}
                selected={selection.state.glove === file.path}
                rarity={glove?.rarity ?? null}
                favorite
                showFavorite
                showName={userData.settings.showCardNames}
                onselect={() => openGlove(file)}
                onfavorite={() => userData.toggleFavorite(file.path)}
              />
            {/each}
          </div>
        {:else}
          <div class="skin-grid">
            {#each group.items as entry (`${entry.skin.path}|${entry.skin.displayName}`)}
              <OptionCard
                title={skinDisplayName(lookupWeapon(entry), entry.skin.displayName)}
                subtitle={entry.key.startsWith("knife::")
                  ? knifeVariantMeta(entry.skin.variant)?.displayName
                  : undefined}
                image={skinImageUrl(lookupWeapon(entry), entry.skin.displayName)}
                badge={skinBadge(entry.skin.displayName)}
                selected={selection.state.skins[entry.key] === entry.skin.path}
                favorite
                showFavorite
                showName={userData.settings.showCardNames}
                rarity={skinRarity(lookupWeapon(entry), entry.skin.displayName)}
                onselect={() => open(entry)}
                onfavorite={() => userData.toggleFavorite(entry.skin.path)}
              />
            {/each}
          </div>
        {/if}
      </section>
    {/each}
  {/if}
</div>

<style>
  .view {
    display: flex;
    flex-direction: column;
    gap: 28px;
    padding-bottom: 40px;
  }
  .fav-group {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .fav-title {
    display: flex;
    align-items: center;
    gap: 10px;
    font-family: var(--font-display);
    font-size: 18px;
    letter-spacing: -0.02em;
    color: var(--text);
    font-weight: 660;
  }
  .fav-count {
    font-size: 11px;
    font-weight: 650;
    font-family: var(--font);
    letter-spacing: 0;
    color: var(--accent-strong);
    background: var(--accent-container);
    border-radius: var(--radius-full);
    padding: 2px 10px;
  }
</style>
