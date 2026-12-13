<script lang="ts">
  import { goto } from "$app/navigation";
  import Icon from "#lib/components/Icon.svelte";
  import { pathFor } from "#lib/routes";
  import { catalog } from "#lib/stores/catalog.svelte";
  import { selection } from "#lib/stores/selection.svelte";
  import { ui } from "#lib/stores/ui.svelte";
  import type { ModFile } from "#lib/types";
  import type { IndexedSkin } from "#lib/utils/catalog";
  import {
    indexSkins,
    knifeVariantMeta,
    labelForKey,
    navItemForKey,
  } from "#lib/utils/catalog";
  import {
    cosmeticImageUrl,
    gloveInfo,
    skinDisplayName,
    skinImageUrl,
    sleeveImageUrl,
  } from "#lib/utils/names";

  let query = $state("");
  let inputEl = $state<HTMLInputElement | null>(null);

  const q = $derived(query.trim().toLowerCase());
  
  function lookupWeapon(entry: IndexedSkin): string {
    return entry.key.startsWith("knife::") ? entry.skin.variant : entry.weaponLabel;
  }

  interface Result {
    id: string;
    kind: "Skin" | "Knife" | "Glove" | "Sleeve";
    title: string;
    subtitle: string;
    image: string | null;
    action: () => void;
  }

  const GROUP_TITLES: Record<Result["kind"], string> = {
    Skin: "Skins",
    Knife: "Knives",
    Glove: "Gloves",
    Sleeve: "Sleeves",
  };

  function knifeModelLabel(variant: string): string {
    return knifeVariantMeta(variant)?.displayName ?? variant;
  }

  const results = $derived.by<Result[]>(() => {
    if (!catalog.catalog || q.length < 1) return [];
    const out: Result[] = [];
    const cat = catalog.catalog;

    for (const entry of indexSkins(cat, labelForKey)) {
      const isKnife = entry.key.startsWith("knife::");
      const weapon = lookupWeapon(entry);
      const displayName = skinDisplayName(weapon, entry.skin.displayName);
      if (
        displayName.toLowerCase().includes(q) ||
        entry.skin.displayName.toLowerCase().includes(q) ||
        entry.weaponLabel.toLowerCase().includes(q)
      ) {
        out.push({
          id: `skin:${entry.skin.path}:${entry.skin.displayName}`,
          kind: isKnife ? "Knife" : "Skin",
          title: displayName,
          subtitle: isKnife
            ? knifeModelLabel(entry.skin.variant)
            : entry.weaponLabel,
          image: skinImageUrl(weapon, entry.skin.displayName),
          action: () => {
            const item = navItemForKey(entry.key);
            if (item) {
              void goto(pathFor.skin(item));
              selection.selectSkin(entry.key, entry.skin.path);
            } else if (isKnife) {
              void goto(pathFor.knife());
              selection.pickKnife(entry.skin.variant);
              selection.pickKnifeSkin(entry.skin.path);
            }
            ui.searchOpen = false;
          },
        });
      }
      if (out.length > 90) break;
    }

    const cosmeticFiles: Array<{ kind: "glove" | "sleeve"; label: string; file: ModFile }> = [
      ...cat.gloves.map((file) => ({ kind: "glove" as const, label: "Gloves", file })),
      ...cat.sleeves.map((file) => ({ kind: "sleeve" as const, label: "Sleeve", file })),
    ];
    for (const entry of cosmeticFiles) {
      const glove = entry.kind === "glove" ? gloveInfo(entry.file.displayName) : null;
      const title = glove?.name ?? entry.file.displayName;
      if (!title.toLowerCase().includes(q) && !entry.file.displayName.toLowerCase().includes(q))
        continue;
      out.push({
        id: `cos:${entry.kind}:${entry.file.path}`,
        kind: entry.kind === "glove" ? "Glove" : "Sleeve",
        title,
        subtitle: glove?.className ?? entry.label,
        image:
          entry.kind === "sleeve"
            ? (sleeveImageUrl(entry.file.name) ?? cosmeticImageUrl(entry.file.displayName))
            : cosmeticImageUrl(entry.file.displayName),
        action: () => {
          selection.setArmMode("csgo");
          selection.setCosmetic(entry.kind, entry.file.path);
          void goto(entry.kind === "glove" ? pathFor.gloves() : pathFor.sleeves());
          ui.searchOpen = false;
        },
      });
    }

    return out.slice(0, 60);
  });

  const grouped = $derived.by(() => {
    const order: Result["kind"][] = ["Skin", "Knife", "Glove", "Sleeve"];
    const map = new Map<string, Result[]>();
    for (const result of results) {
      const list = map.get(result.kind) ?? [];
      list.push(result);
      map.set(result.kind, list);
    }
    return order
      .filter((kind) => map.has(kind))
      .map((kind) => ({ kind, items: (map.get(kind) ?? []).slice(0, 24) }));
  });

  $effect(() => {
    if (ui.searchOpen) {
      query = "";
      queueMicrotask(() => inputEl?.focus());
    }
  });
</script>

{#if ui.searchOpen}
  <div class="search-layer">
    <button class="search-backdrop" aria-label="Close search" onclick={() => (ui.searchOpen = false)}></button>
    <div class="search-dialog fade-in" role="dialog" aria-modal="true" aria-label="Search">
      <div class="search-input-row">
        <span class="search-icon"><Icon name="search" size={16} /></span>
        <input
          bind:this={inputEl}
          bind:value={query}
          class="search-input"
          placeholder="Search skins, weapons, gloves…"
          onkeydown={(e) => {
            if (e.key === "Escape") ui.searchOpen = false;
            if (e.key === "Enter") results[0]?.action();
          }}
        />
        <span class="kbd">Esc</span>
      </div>
      <div class="search-results">
        {#if q.length === 0}
          <p class="search-hint subtle">Type to search across the whole mod.</p>
        {:else if results.length === 0}
          <p class="search-hint subtle">No matches for “{query}”.</p>
        {:else}
          {#each grouped as group (group.kind)}
            <div class="result-group">
              <div class="result-group-title">{GROUP_TITLES[group.kind]}</div>
              {#each group.items as result (result.id)}
                <button class="result" onclick={result.action}>
                  <span class="result-thumb">
                    {#if result.image}
                      <img src={result.image} alt="" />
                    {:else}
                      <span class="result-no-image">NO IMAGE</span>
                    {/if}
                  </span>
                  <span class="result-text">
                    <span class="result-title ellipsis">{result.title}</span>
                    <span class="result-sub ellipsis">{result.subtitle}</span>
                  </span>
                </button>
              {/each}
            </div>
          {/each}
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .search-layer {
    position: fixed;
    inset: 0;
    z-index: 320;
    display: flex;
    justify-content: center;
    padding-top: 12vh;
  }
  .search-backdrop {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    border: 0;
    padding: 0;
    background: rgba(4, 6, 10, 0.66);
    backdrop-filter: blur(3px);
    cursor: default;
  }
  .search-dialog {
    position: relative;
    width: min(640px, calc(100vw - 48px));
    max-height: 64vh;
    display: flex;
    flex-direction: column;
    background: var(--surface);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow);
    overflow: hidden;
  }
  .search-input-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 13px 16px;
    border-bottom: 1px solid var(--border);
  }
  .search-icon {
    display: flex;
    align-items: center;
    color: var(--text-3);
  }
  .search-input {
    flex: 1;
    border: 0;
    outline: none;
    background: transparent;
    color: var(--text);
    font-size: 14px;
    font-family: inherit;
  }
  .search-input::placeholder {
    color: var(--text-3);
  }
  .search-results {
    overflow-y: auto;
    padding: 8px;
  }
  .search-hint {
    padding: 22px;
    text-align: center;
    font-size: 13px;
  }
  .result-group {
    margin-bottom: 6px;
  }
  .result-group-title {
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 0.09em;
    color: var(--text-3);
    font-weight: 700;
    padding: 8px 10px 4px;
  }
  .result {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 6px 10px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: var(--text);
    cursor: pointer;
    text-align: left;
    font-family: inherit;
  }
  .result:hover {
    background: var(--surface-2);
  }
  .result-thumb {
    width: 44px;
    height: 30px;
    border-radius: 6px;
    background: var(--bg-elev);
    border: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
    flex: none;
    font-size: 11px;
    font-weight: 700;
    color: var(--text-3);
  }
  .result-thumb img {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
  }
  .result-no-image {
    font-size: 8px;
    letter-spacing: 0.04em;
  }
  .result-text {
    display: flex;
    flex-direction: column;
    min-width: 0;
    flex: 1;
  }
  .result-title {
    font-size: 13px;
    font-weight: 600;
  }
  .result-sub {
    font-size: 11px;
    color: var(--text-3);
  }
</style>
