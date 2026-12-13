<script lang="ts">
  import EmptyState from "#lib/components/EmptyState.svelte";
  import GridToolbar from "#lib/components/GridToolbar.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import OptionCard from "#lib/components/OptionCard.svelte";
  import SkinGrid from "#lib/components/SkinGrid.svelte";
  import { catalog } from "#lib/stores/catalog.svelte";
  import { selection } from "#lib/stores/selection.svelte";
  import { userData } from "#lib/stores/userData.svelte";
  import type { SkinOption, SortOrder, WeaponOption } from "#lib/types";
  import { knifeVariantMeta } from "#lib/utils/catalog";
  import {
    baseWeaponImageUrl,
    cosmeticImageUrl,
    fileName,
    skinBadge,
    skinDisplayName,
    skinImageUrl,
    skinRarity,
    weaponKey,
  } from "#lib/utils/names";

  let query = $state("");
  let sort = $state<SortOrder>("name-asc");
  let onlyFavorites = $state(false);

  const knifeOptions = $derived(catalog.knifeOptions());
  const orderedKnifeOptions = $derived(
    [...knifeOptions].sort((a, b) => {
      const byDefault = defaultKnifeRank(a) - defaultKnifeRank(b);
      if (byDefault !== 0) return byDefault;
      return sort === "name-asc"
        ? modelLabel(a).localeCompare(modelLabel(b))
        : modelLabel(b).localeCompare(modelLabel(a));
    }),
  );
  const picked = $derived(selection.state.knifePick);
  const pickedOption = $derived(knifeOptions.find((o) => o.variant === picked) ?? null);
  const skins = $derived(picked ? catalog.skinsFor(weaponKey("knife", picked)) : []);
  const selectedSkin = $derived(
    skins.find((s) => s.path === selection.state.knifeSkin) ?? null,
  );
  const selectedFile = $derived(
    selectedSkin
      ? fileName(selectedSkin.path)
      : pickedOption
        ? fileName(pickedOption.path)
        : null,
  );
  const weaponLabel = $derived(pickedOption ? modelLabel(pickedOption) : (picked ?? ""));

  /** Knife whose skin menu stays open after its selection is cleared. */
  let keptVariant = $state<string | null>(null);
  const menuVariant = $derived(picked ?? keptVariant);
  const menuOption = $derived(
    knifeOptions.find((o) => o.variant === menuVariant) ?? null,
  );
  const menuSkins = $derived(
    menuVariant ? catalog.skinsFor(weaponKey("knife", menuVariant)) : [],
  );
  const menuLabel = $derived(
    menuOption ? modelLabel(menuOption) : (menuVariant ?? ""),
  );

  const favorites = $derived(new Set(userData.favorites));
  const filtering = $derived(query.trim() !== "" || onlyFavorites);

  interface KnifeSkinEntry {
    option: WeaponOption;
    label: string;
    skin: SkinOption;
  }

  const allKnifeSkins = $derived.by(() => {
    const out: KnifeSkinEntry[] = [];
    for (const option of knifeOptions) {
      const label = modelLabel(option);
      for (const skin of catalog.skinsFor(weaponKey("knife", option.variant)))
        out.push({ option, label, skin });
    }
    return out;
  });

  const filteredKnives = $derived.by(() => {
    const q = query.trim().toLowerCase();
    let list = allKnifeSkins.filter(({ label, skin }) => {
      if (onlyFavorites && !favorites.has(skin.path)) return false;
      if (!q) return true;
      const name = skinDisplayName(label, skin.displayName).toLowerCase();
      return (
        name.includes(q) ||
        label.toLowerCase().includes(q) ||
        skin.displayName.toLowerCase().includes(q)
      );
    });
    const skinName = (entry: KnifeSkinEntry) =>
      skinDisplayName(entry.label, entry.skin.displayName);
    const isVanilla = (entry: KnifeSkinEntry) => {
      const name = skinName(entry).toLowerCase();
      return name === "default" || name === "vanilla";
    };
    list = [...list].sort((a, b) => {
      const byDefault =
        defaultKnifeRank(a.option) - defaultKnifeRank(b.option);
      if (byDefault !== 0) return byDefault;
      const byModel = a.label.localeCompare(b.label);
      if (byModel !== 0) return sort === "name-asc" ? byModel : -byModel;
      const byVanilla = Number(isVanilla(b)) - Number(isVanilla(a));
      if (byVanilla !== 0) return byVanilla;
      return sort === "name-asc"
        ? skinName(a).localeCompare(skinName(b))
        : skinName(b).localeCompare(skinName(a));
    });
    return list;
  });

  /** CT Knife and T Knife stay pinned first, in this fixed order. */
  function defaultKnifeRank(option: WeaponOption): number {
    const variant = option.variant.toLowerCase();
    if (variant === "ct knife") return 0;
    if (variant === "t knife") return 1;
    return 2;
  }

  /** CT Knife and T Knife have no skin list to show. */
  function hidesSkins(variant: string): boolean {
    const name = variant.toLowerCase();
    return name === "ct knife" || name === "t knife";
  }

  function modelLabel(option: WeaponOption): string {
    return knifeVariantMeta(option.variant)?.displayName ?? option.displayName;
  }

  function modelRarity(option: WeaponOption): string | null {
    const vanilla = catalog
      .skinsFor(weaponKey("knife", option.variant))
      .find((s) => s.displayName.toLowerCase() === "vanilla");
    return vanilla ? skinRarity(modelLabel(option), vanilla.displayName) : null;
  }

  function modelImage(option: WeaponOption): string | null {
    const displayName = modelLabel(option);
    return (
      baseWeaponImageUrl(displayName) ??
      skinImageUrl(displayName, "vanilla") ??
      cosmeticImageUrl(displayName)
    );
  }

  function knifeSkinImage(entry: KnifeSkinEntry): string | null {
    return (
      skinImageUrl(entry.label, entry.skin.displayName) ??
      modelImage(entry.option)
    );
  }

  function onselectSkin(skin: SkinOption) {
    if (selection.state.knifeSkin === skin.path) {
      keptVariant = menuVariant;
      selection.clearKnife();
    } else {
      if (!selection.state.knifePick && menuVariant) selection.pickKnife(menuVariant);
      selection.pickKnifeSkin(skin.path);
    }
  }

  function onselectKnifeSkin(entry: KnifeSkinEntry) {
    const already =
      selection.state.knifePick === entry.option.variant &&
      selection.state.knifeSkin === entry.skin.path;
    if (already) {
      keptVariant = entry.option.variant;
      selection.clearKnife();
      return;
    }
    keptVariant = null;
    selection.pickKnife(entry.option.variant);
    selection.pickKnifeSkin(entry.skin.path);
  }

  function clearAll() {
    keptVariant = null;
    selection.clearKnife();
  }

  function pickModel(option: WeaponOption) {
    const sameModel = (picked ?? keptVariant) === option.variant;
    keptVariant = null;
    selection.pickKnife(option.variant);
    if (sameModel) return;
    if (selection.state.knifeSkin) return;
    const vanilla = catalog
      .skinsFor(weaponKey("knife", option.variant))
      .find((skin) => skin.displayName.toLowerCase() === "vanilla");
    if (vanilla) selection.pickKnifeSkin(vanilla.path);
  }
</script>

<div class="view">
  <div class="selection-row">
    <span class="foot-field selected-field">
      <span class="subtle small selected-label">Selected:</span>
      <span class="small ellipsis selected-value" class:selected-name={selectedSkin || picked}>
        {selectedSkin
          ? `${weaponLabel} ${skinDisplayName(weaponLabel, selectedSkin.displayName)}`
          : picked
            ? weaponLabel
            : "none"}
      </span>
    </span>
    <div class="selection-foot card">
      <span class="foot-field file-field">
        <span class="subtle small">File:</span>
        <span class="mono small ellipsis">
          {selectedFile ?? "No knife selected"}
        </span>
      </span>
      <button
        class="clear-btn"
        class:invisible={!picked && !selectedSkin}
        onclick={clearAll}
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
      count={filteredKnives.length}
      total={allKnifeSkins.length}
      placeholder="Search all knife skins…"
      sortLabel="knife skins"
      sorts={["name-asc", "name-desc"]}
    />

    {#if filtering}
      {#if filteredKnives.length === 0}
        <EmptyState
          title={onlyFavorites ? "No favorites here" : "No matches"}
          message={onlyFavorites
            ? "Star knife skins to collect them here."
            : "Try a different filter."}
        />
      {:else}
        <div class="option-grid">
          {#each filteredKnives as entry, i (`${entry.skin.path}|${entry.skin.displayName}`)}
            <OptionCard
              title={skinDisplayName(entry.label, entry.skin.displayName)}
              subtitle={entry.label}
              image={knifeSkinImage(entry)}
              badge={skinBadge(entry.skin.displayName)}
              selected={selection.state.knifePick === entry.option.variant &&
                selection.state.knifeSkin === entry.skin.path}
              favorite={favorites.has(entry.skin.path)}
              showFavorite
              showName={userData.settings.showCardNames}
              index={i}
              onselect={() => onselectKnifeSkin(entry)}
              onfavorite={() => userData.toggleFavorite(entry.skin.path)}
            />
          {/each}
        </div>
      {/if}
    {:else if knifeOptions.length === 0}
      <EmptyState
        title="No knife models"
        message="No knife models were found in the mod files."
      />
    {:else}
      <div class="option-grid">
        {#each orderedKnifeOptions as option, i (option.path)}
          <OptionCard
            title={modelLabel(option)}
            image={modelImage(option)}
            rarity={modelRarity(option)}
            selected={menuVariant === option.variant}
            index={i}
            onselect={() => pickModel(option)}
          />
        {/each}
      </div>
    {/if}
  </div>

  {#if menuVariant && !filtering && !hidesSkins(menuVariant)}
    <div class="grid-wrap">
      <h3 class="block-title">Skins · {menuLabel}</h3>
      {#if menuSkins.length === 0}
        <p class="muted small">No skins available for this knife in the current mod files.</p>
      {:else}
        <SkinGrid
          skins={menuSkins}
          weaponDisplayName={menuLabel}
          selectedPath={selection.state.knifeSkin}
          onselect={onselectSkin}
          showToolbar={false}
        />
      {/if}
    </div>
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
  .grid-wrap {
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
</style>
