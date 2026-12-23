<script lang="ts">
  import { ArrowRight, Dices, Sparkles, X } from "@lucide/svelte";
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

  const progress = $derived(
    completion.total ? Math.round((completion.filled / completion.total) * 100) : 0,
  );
  const ringRadius = 46;
  const ringCircumference = 2 * Math.PI * ringRadius;
  const ringOffset = $derived(ringCircumference * (1 - Math.min(100, progress) / 100));

  const weaponCount = $derived(Object.keys(selection.state.skins).length);
  const knifeReady = $derived(
    Boolean(selection.state.knifePick || selection.state.knifeSkin),
  );
  const glovesReady = $derived(Boolean(selection.state.glove));

  const hasWeaponSelection = $derived(
    weaponCount > 0 || selection.state.knifeSkin !== null || selection.state.glove !== null,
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
  <div class="overview-top">
    <section class="hero">
      <div class="hero-copy">
        <span class="hero-eyebrow">CS:GO Mod for Counter-Strike: Source</span>
        <h1>Your loadout,<br />your style.</h1>
        <p class="hero-desc">
          Browse the mod's skins, build a loadout and export it straight into
          Counter-Strike: Source.
        </p>
        <div class="hero-meta">
          <span class={["chip", completion.complete ? "chip-success" : "chip-accent"]}>
            {completion.complete
              ? "Loadout complete"
              : `${completion.filled} of ${completion.total} slots filled`}
          </span>
          {#if selection.activeLoadoutName}
            <span class="chip">{selection.activeLoadoutName}</span>
          {/if}
        </div>
      </div>
      <div class="hero-actions">
        <button class="btn btn-primary btn-lg" onclick={() => goto(pathFor.weapons())}>
          {completion.filled ? "Continue loadout" : "Start a loadout"}
          <ArrowRight size={16} strokeWidth={2.4} />
        </button>
        <button class="btn btn-lg hero-secondary" onclick={randomize}>
          <Dices size={17} strokeWidth={2} /> Randomize all
        </button>
        <button
          class="btn btn-lg hero-secondary"
          disabled={!hasWeaponSelection}
          onclick={() => selection.clearWeapons()}
        >
          <X size={17} strokeWidth={2} />
          Clear weapons
        </button>
        {#if cssInstalled}
          <button class="btn btn-lg btn-outline" onclick={playCss}>
            <ArrowRight size={16} strokeWidth={2.4} />
            Play CS:S
          </button>
        {/if}
      </div>
    </section>

    <section class="card progress-card">
      <header class="progress-card-head">
        <div>
          <h3>Loadout progress</h3>
          <p class="subtle small">Everything you need to play</p>
        </div>
        <span class={["chip", completion.complete ? "chip-success" : "chip-accent"]}>
          {progress}%
        </span>
      </header>

      <div class="ring-wrap">
        <svg class="ring" viewBox="0 0 120 120" aria-hidden="true">
          <circle class="ring-track" cx="60" cy="60" r={ringRadius} />
          <circle
            class="ring-fill"
            cx="60"
            cy="60"
            r={ringRadius}
            stroke-dasharray={ringCircumference}
            stroke-dashoffset={ringOffset}
          />
        </svg>
        <div class="ring-center">
          <strong>{completion.filled}<span>/{completion.total}</span></strong>
          <span>slots filled</span>
        </div>
      </div>

      <div class="mini-stats">
        <div class="mini-stat">
          <span class="mini-label">Weapons</span>
          <span class="mini-value">{weaponCount}</span>
        </div>
        <div class="mini-stat">
          <span class="mini-label">Knife</span>
          <span class={["mini-value", { ready: knifeReady }]}>{knifeReady ? "Ready" : "None"}</span>
        </div>
        <div class="mini-stat">
          <span class="mini-label">Gloves</span>
          <span class={["mini-value", { ready: glovesReady }]}>
            {glovesReady ? "Ready" : "None"}
          </span>
        </div>
      </div>
    </section>
  </div>

  <section class="card current-card">
    <header class="side-head">
      <div class="head-titles">
        <h3>Current loadout</h3>
        <p class="subtle small">
          {currentCards.length > 0
            ? `${currentCards.length} item${currentCards.length === 1 ? "" : "s"} selected`
            : "Pick skins to see them here"}
        </p>
      </div>
      <div class="row head-chips">
        {#if selection.activeLoadoutName}
          <span class="chip chip-accent">{selection.activeLoadoutName}</span>
        {/if}
      </div>
    </header>
    {#if currentCards.length === 0}
      <div class="empty-inline">
        <span class="empty-inline-icon"><Sparkles size={22} strokeWidth={2} /></span>
        <div class="empty-inline-text">
          <strong>Nothing selected yet</strong>
          <p class="muted small">
            Pick skins, a knife and gloves and they will show up here.
          </p>
        </div>
        <button class="btn btn-primary" onclick={() => goto(pathFor.weapons())}>
          Browse weapons
          <ArrowRight size={15} strokeWidth={2.4} />
        </button>
      </div>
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
    gap: 20px;
    padding-bottom: 40px;
  }
  .overview-top {
    display: grid;
    grid-template-columns: minmax(0, 1.6fr) minmax(300px, 1fr);
    gap: 20px;
    align-items: stretch;
  }
  @media (max-width: 1080px) {
    .overview-top {
      grid-template-columns: 1fr;
    }
  }
  .hero {
    position: relative;
    overflow: hidden;
    padding: 38px;
    min-height: 336px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 28px;
    border-radius: var(--radius-xl);
    background:
      radial-gradient(620px 360px at 100% 0%, var(--accent-container), transparent 68%),
      radial-gradient(460px 320px at 0% 110%, color-mix(in srgb, var(--accent) 12%, transparent), transparent 70%),
      var(--surface-container);
    box-shadow: 0 0 0 1px var(--border-subtle), var(--shadow-card);
  }
  .hero::before {
    content: "";
    position: absolute;
    right: -70px;
    top: -90px;
    width: 320px;
    height: 320px;
    border-radius: 50%;
    border: 56px solid color-mix(in srgb, var(--accent) 8%, transparent);
    pointer-events: none;
  }
  .hero-copy {
    position: relative;
    max-width: 600px;
  }
  .hero-eyebrow {
    display: inline-flex;
    align-items: center;
    padding: 5px 12px;
    border-radius: var(--radius-full);
    background: var(--accent-container);
    color: var(--accent-strong);
    font-size: 10.5px;
    font-weight: 700;
    letter-spacing: 0.075em;
    text-transform: uppercase;
    margin-bottom: 16px;
  }
  .hero h1 {
    font-size: clamp(32px, 3.6vw, 46px);
    font-weight: 700;
    letter-spacing: -0.04em;
    line-height: 1.04;
  }
  .hero-desc {
    max-width: 480px;
    margin-top: 14px;
    font-size: 14.5px;
    line-height: 1.6;
    color: var(--text-2);
  }
  .hero-meta {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    margin-top: 18px;
  }
  .hero-actions {
    position: relative;
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
  }
  .hero-secondary {
    background: var(--surface-3);
    color: var(--text);
  }
  .hero-secondary:hover:not(:disabled) {
    background: var(--surface-4);
  }
  .progress-card {
    padding: 24px;
    display: flex;
    flex-direction: column;
    gap: 18px;
    border-radius: var(--radius-lg);
  }
  .progress-card-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 10px;
  }
  .progress-card-head h3 {
    font-size: 16px;
  }
  .small {
    font-size: 12px;
  }
  .ring-wrap {
    position: relative;
    width: 148px;
    height: 148px;
    margin: 2px auto;
    flex: none;
  }
  .ring {
    width: 100%;
    height: 100%;
    transform: rotate(-90deg);
  }
  .ring-track {
    fill: none;
    stroke: var(--surface-4);
    stroke-width: 10;
  }
  .ring-fill {
    fill: none;
    stroke: var(--accent);
    stroke-width: 10;
    stroke-linecap: round;
    transition: stroke-dashoffset 0.5s var(--ease-out);
  }
  .ring-center {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
  }
  .ring-center strong {
    font-family: var(--font-display);
    font-size: 28px;
    font-weight: 700;
    line-height: 1;
    letter-spacing: -0.03em;
    font-variant-numeric: tabular-nums;
  }
  .ring-center strong span {
    font-size: 15px;
    font-weight: 600;
    color: var(--text-3);
    letter-spacing: -0.01em;
  }
  .ring-center > span {
    font-size: 11px;
    color: var(--text-3);
    font-weight: 550;
  }
  .mini-stats {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 8px;
    margin-top: auto;
  }
  .mini-stat {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 10px 12px;
    border-radius: 14px;
    background: var(--surface-container-high);
    min-width: 0;
  }
  .mini-label {
    font-size: 10.5px;
    font-weight: 600;
    color: var(--text-3);
  }
  .mini-value {
    font-size: 14px;
    font-weight: 650;
    color: var(--text-2);
    font-variant-numeric: tabular-nums;
  }
  .mini-value.ready {
    color: var(--success);
  }
  .current-card {
    padding: 26px;
    display: flex;
    flex-direction: column;
    gap: 18px;
    border-radius: var(--radius-lg);
  }
  .head-titles {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .head-titles h3 {
    font-size: 17px;
  }
  .head-chips {
    gap: 6px;
    flex: none;
  }
  .current-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
    gap: 16px 14px;
  }
  .side-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  .empty-inline {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 18px;
    border-radius: 18px;
    background: var(--surface-container-high);
  }
  .empty-inline-icon {
    width: 46px;
    height: 46px;
    border-radius: 14px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    background: var(--accent-container);
    color: var(--accent-strong);
  }
  .empty-inline-text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .empty-inline-text strong {
    font-size: 14px;
    font-weight: 640;
  }
  @media (max-width: 640px) {
    .hero {
      padding: 26px;
    }
    .empty-inline {
      flex-wrap: wrap;
    }
  }
</style>
