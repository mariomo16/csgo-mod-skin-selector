<script lang="ts">
  import { ArrowRight, Dices, X } from "@lucide/svelte";
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { api } from "#lib/api";
  import OptionCard from "#lib/components/OptionCard.svelte";
  import { pathFor } from "#lib/routes";
  import { catalog } from "#lib/stores/catalog.svelte";
  import { selection } from "#lib/stores/selection.svelte";
  import { toasts } from "#lib/stores/toasts.svelte";
  import {
    knifeVariantMeta,
    labelForKey,
    navItemForKey,
    skinsForKey,
  } from "#lib/utils/catalog";
  import { navGroupFor } from "#lib/data/constants";
  import {
    baseWeaponImageUrl,
    cosmeticImageUrl,
    fileName,
    gloveInfo,
    skinBadge,
    skinDisplayName,
    skinImageUrl,
    skinRarity,
    weaponKey,
  } from "#lib/utils/names";

  let cssInstalled = $state(false);

  const completion = $derived(
    catalog.catalog
      ? selection.completion(catalog.catalog)
      : { filled: 0, total: 0, missing: [], complete: false },
  );

  const hasWeaponSelection = $derived(
    Object.keys(selection.state.skins).length > 0 ||
      selection.state.knifeSkin !== null ||
      selection.state.glove !== null,
  );

  interface CurrentCard {
    id: string;
    title: string;
    subtitle: string;
    image: string | null;
    rarity: string | null;
    badge?: string;
    target: string;
  }

  const currentCards = $derived.by(() => {
    const cat = catalog.catalog;
    if (!cat) return [];
    const cards: CurrentCard[] = [];

    for (const [key, path] of Object.entries(selection.state.skins)) {
      // Knife skins are tracked separately (knifePick/knifeSkin); stale knife
      // keys in the skins map must not show up as current loadout cards.
      if (key.startsWith("knife::")) continue;
      const skin = skinsForKey(cat, key).find((s) => s.path === path);
      if (!skin) continue;
      const label = labelForKey(key);
      const [slotCode = "", variant = ""] = key.split("::");
      const item = navItemForKey(key) ?? {
        key,
        label,
        slotCode,
        variant,
        group: navGroupFor(label),
      };
      cards.push({
        id: key,
        title: skinDisplayName(label, skin.displayName),
        subtitle: label,
        image: skinImageUrl(label, skin.displayName),
        rarity: skinRarity(label, skin.displayName),
        badge: skinBadge(skin.displayName),
        target: pathFor.skin(item),
      });
    }

    const knifePick = selection.state.knifePick;
    if (knifePick && selection.state.knifeSkin) {
      const label = knifeVariantMeta(knifePick)?.displayName ?? knifePick;
      const skin = catalog
        .skinsFor(weaponKey("knife", knifePick))
        .find((s) => s.path === selection.state.knifeSkin);
      if (skin) {
        cards.push({
          id: "knife",
          title: skinDisplayName(label, skin.displayName),
          subtitle: label,
          image: skinImageUrl(label, skin.displayName),
          rarity: skinRarity(label, skin.displayName),
          badge: skinBadge(skin.displayName),
          target: pathFor.knife(),
        });
      }
    }

    if (selection.state.glove) {
      const glove = (cat.gloves ?? []).find((f) => f.path === selection.state.glove);
      if (glove) {
        const info = gloveInfo(glove.displayName);
        cards.push({
          id: "glove",
          title: info?.name ?? glove.displayName,
          subtitle: info?.className ?? "Gloves",
          image:
            baseWeaponImageUrl(glove.displayName) ??
            baseWeaponImageUrl(fileName(glove.path)) ??
            cosmeticImageUrl(glove.displayName),
          rarity: info?.rarity ?? null,
          target: pathFor.gloves(),
        });
      }
    }

    return cards;
  });

  onMount(async () => {
    cssInstalled = await api.checkCssInstalled().catch(() => false);
  });

  function randomize() {
    if (!catalog.catalog) return;
    selection.randomize(catalog.catalog);
  }

  async function playCss() {
    try {
      const running = await api.checkCssRunning();
      if (running) {
        toasts.warning("Counter-Strike: Source is already running.");
      }
      await api.launchCss();
      toasts.success("Launching Counter-Strike: Source via Steam…");
    } catch (err) {
      toasts.error(String(err));
    }
  }
</script>

<div class="overview">
  <section class="hero card">
    <div class="hero-main">
      <img src="/icon.png" alt="" class="hero-logo" />
      <div>
        <h1>Your loadout, your style</h1>
        <p class="muted">
          Browse the mod's skins, build a loadout and export it straight into
          Counter-Strike: Source.
        </p>
      </div>
    </div>
    <div class="hero-actions">
      <button class="btn btn-primary" onclick={() => goto(pathFor.weapons())}>
        <ArrowRight size={13} strokeWidth={2.5} />
        {completion.filled ? "Continue loadout" : "Start a loadout"}
      </button>
      <button class="btn" onclick={randomize}>
        <Dices size={13} strokeWidth={2.5} /> Randomize all
      </button>
      <button
        class="btn"
        disabled={!hasWeaponSelection}
        onclick={() => selection.clearWeapons()}
      >
        <X size={13} strokeWidth={2.5} />
        Clear weapons
      </button>
      {#if cssInstalled}
        <button class="btn btn-outline" onclick={playCss}>
          <ArrowRight size={13} strokeWidth={2.5} />
          Play CS:S
        </button>
      {/if}
    </div>
  </section>

  <section class="card current-card">
    <header class="side-head">
      <h3>Current loadout</h3>
      <div class="row head-chips">
        {#if selection.activeLoadoutName}
          <span class="chip chip-accent">{selection.activeLoadoutName}</span>
        {/if}
        <span class="chip">{completion.filled}/{completion.total}</span>
      </div>
    </header>
    {#if currentCards.length === 0}
      <p class="muted small">
        Nothing selected yet - pick skins, a knife and gloves and they will show up here.
      </p>
    {:else}
      <div class="current-grid">
        {#each currentCards as card, i (card.id)}
          <OptionCard
            title={card.title}
            subtitle={card.subtitle}
            image={card.image}
            rarity={card.rarity}
            badge={card.badge}
            index={i}
            onselect={() => goto(card.target)}
          />
        {/each}
      </div>
    {/if}
  </section>
</div>

<style>
  .overview {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding-bottom: 30px;
  }
  .hero {
    padding: 22px;
    display: flex;
    flex-direction: column;
    gap: 18px;
    background:
      radial-gradient(ellipse at 0% 0%, var(--accent-soft), transparent 55%),
      var(--surface);
  }
  .hero-main {
    display: flex;
    gap: 16px;
    align-items: center;
  }
  .hero-logo {
    width: 58px;
    height: 58px;
    border-radius: 13px;
  }
  .hero-main p {
    max-width: 560px;
    margin-top: 3px;
  }
  .hero-actions {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
  .current-card {
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .head-chips {
    gap: 6px;
  }
  .current-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(130px, 1fr));
    gap: 10px;
  }
  .side-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .small {
    font-size: 12px;
  }
</style>
