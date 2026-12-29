<script lang="ts">
  import { goto } from '$app/navigation';
  import { Heart } from '@lucide/svelte';
  import EmptyState from '#lib/components/EmptyState.svelte';
  import OptionCard from '#lib/components/OptionCard.svelte';
  import { pathFor } from '#lib/routes';
  import { catalog } from '#lib/stores/catalog.svelte';
  import { selection } from '#lib/stores/selection.svelte';
  import { userData } from '#lib/stores/userData.svelte';
  import type { ModFile } from '#lib/types';
  import type { IndexedSkin } from '#lib/utils/catalog';
  import { indexSkins, knifeVariantMeta, labelForKey, navItemForKey } from '#lib/utils/catalog';
  import {
    baseWeaponImageUrl,
    cosmeticImageUrl,
    fileName,
    gloveInfo,
    skinBadge,
    skinDisplayName,
    skinImageUrl,
    skinRarity,
    sleeveImageUrl,
  } from '#lib/utils/names';

  type FavGroup =
    | { kind: 'skins'; label: string; items: IndexedSkin[] }
    | { kind: 'gloves'; label: string; items: ModFile[] }
    | { kind: 'sleeves'; label: string; items: ModFile[] };

  const allSkins = $derived(catalog.catalog ? indexSkins(catalog.catalog, labelForKey) : []);
  const favorites = $derived(new Set(userData.favorites));
  const watchPaths = $derived(
    new Set((catalog.catalog?.sleeveCategories.watches ?? []).map((file) => file.path)),
  );

  const groups = $derived.by<FavGroup[]>(() => {
    const favEntries = allSkins.filter((entry) => favorites.has(entry.skin.path));
    const map = new Map<string, IndexedSkin[]>();
    for (const entry of favEntries) {
      // Every knife variant shares one "Knife" group; the card title carries the model.
      const label = entry.key.startsWith('knife::') ? 'Knife' : entry.weaponLabel;
      const list = map.get(label) ?? [];
      list.push(entry);
      map.set(label, list);
    }
    const result: FavGroup[] = [...map.entries()].map(([label, items]) => ({
      kind: 'skins' as const,
      label,
      items,
    }));
    const gloves = (catalog.catalog?.gloves ?? []).filter((file) => favorites.has(file.path));
    if (gloves.length > 0) result.push({ kind: 'gloves', label: 'Gloves', items: gloves });
    const sleeves = (catalog.catalog?.sleeves ?? []).filter((file) => favorites.has(file.path));
    if (sleeves.length > 0)
      result.push({ kind: 'sleeves', label: 'Sleeves & Watches', items: sleeves });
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
    selection.setCosmetic('glove', file.path);
  }

  function isNoSleevesOption(file: ModFile): boolean {
    const lower = `${file.displayName} ${file.name}`.toLowerCase();
    return lower.includes('no sleeves') && !lower.includes('watch');
  }

  function sleeveCategory(file: ModFile): string {
    if (watchPaths.has(file.path)) return 'Watch';
    return isNoSleevesOption(file) ? 'No Sleeves' : 'Sleeves';
  }

  function openSleeve(file: ModFile) {
    void goto(pathFor.sleeves());
    selection.setCosmetic('sleeve', file.path);
  }

  function open(entry: IndexedSkin) {
    const item = navItemForKey(entry.key);
    if (item) {
      void goto(pathFor.skin(item));
      selection.selectSkin(entry.key, entry.skin.path);
    } else if (entry.key.startsWith('knife::')) {
      void goto(pathFor.knife());
      selection.pickKnife(entry.skin.variant);
      selection.pickKnifeSkin(entry.skin.path);
    }
  }

  function lookupWeapon(entry: IndexedSkin): string {
    return entry.key.startsWith('knife::') ? entry.skin.variant : entry.weaponLabel;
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
        <h3 class="fav-title">{group.label} <span class="subtle">({group.items.length})</span></h3>
        {#if group.kind === 'gloves'}
          <div class="skin-grid">
            {#each group.items as file (file.path)}
              {const glove = $derived(gloveInfo(file.displayName))}
              <OptionCard
                title={glove?.name ?? file.displayName}
                subtitle={glove?.className ?? 'Gloves'}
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
        {:else if group.kind === 'sleeves'}
          <div class="skin-grid">
            {#each group.items as file (file.path)}
              <OptionCard
                title={file.displayName}
                subtitle={sleeveCategory(file)}
                image={sleeveImageUrl(file.name) ?? cosmeticImageUrl(file.displayName)}
                imageFit={watchPaths.has(file.path) ? 'cover' : 'contain'}
                selected={selection.state.sleeve === file.path}
                favorite
                showFavorite
                showName={userData.settings.showCardNames}
                onselect={() => openSleeve(file)}
                onfavorite={() => userData.toggleFavorite(file.path)}
              />
            {/each}
          </div>
        {:else}
          <div class="skin-grid">
            {#each group.items as entry (`${entry.skin.path}|${entry.skin.displayName}`)}
              <OptionCard
                title={skinDisplayName(lookupWeapon(entry), entry.skin.displayName)}
                subtitle={entry.key.startsWith('knife::')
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
    gap: 18px;
    padding-bottom: 30px;
  }
  .fav-group {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .fav-title {
    font-size: 13px;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--text-2);
    font-weight: 650;
  }
</style>
