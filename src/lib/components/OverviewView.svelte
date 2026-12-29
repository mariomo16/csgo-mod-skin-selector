<script lang="ts">
  import { ArrowRight, Dices, X } from '@lucide/svelte';
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { fade } from 'svelte/transition';
  import { api } from '#lib/api';
  import OptionCard from '#lib/components/OptionCard.svelte';
  import { pathFor } from '#lib/routes';
  import { catalog } from '#lib/stores/catalog.svelte';
  import { selection } from '#lib/stores/selection.svelte';
  import { toasts } from '#lib/stores/toasts.svelte';
  import {
    knifeHasSkins,
    knifeVariantMeta,
    labelForKey,
    navItemForKey,
    navSkinItems,
    skinsForKey,
  } from '#lib/utils/catalog';
  import { NAV_ORDER, REQUIRED_WEAPON_SKINS, navGroupFor } from '#lib/data/constants';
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
  } from '#lib/utils/names';

  let cssInstalled = $state(false);

  const completion = $derived(
    catalog.catalog
      ? selection.completion(catalog.catalog)
      : { filled: 0, total: 0, missing: [], complete: false },
  );

  const hasWeaponSelection = $derived(
    Object.keys(selection.state.weaponPicks).length > 0 ||
      Object.keys(selection.state.skins).length > 0 ||
      selection.state.knifePick !== null ||
      selection.state.knifeSkin !== null ||
      selection.state.glove !== null ||
      selection.state.sleeve !== null,
  );

  const exportReady = $derived(
    completion.complete &&
      (selection.state.armMode !== 'css' ||
        (catalog.catalog ? selection.selectedFilePaths(catalog.catalog).length > 0 : false)),
  );

  const orderedSkinItems = $derived.by(() => {
    const cat = catalog.catalog;
    if (!cat) return [] as ReturnType<typeof navSkinItems>;
    const GROUP_ITEM_ORDER: Record<string, string[]> = {
      Pistols: [
        'Glock-18',
        'USP-S',
        'P2000',
        'P250',
        'Desert Eagle',
        'R8 Revolver',
        'Dual Berettas',
        'Five-Seven',
        'Tec-9',
        'CZ75-Auto',
      ],
      SMGs: ['MAC-10', 'MP9', 'MP5-SD', 'MP7', 'UMP-45', 'P90', 'PP-Bizon'],
      Rifles: [
        'Galil AR',
        'FAMAS',
        'AK-47',
        'M4A1-S',
        'M4A4',
        'SSG 08',
        'SG 553',
        'AUG',
        'AWP',
        'G3SG-1',
        'SCAR-20',
      ],
      Shotguns: ['Sawed-Off', 'Nova', 'XM1014', 'MAG-7'],
    };
    const groupRanks = new Map(
      Object.entries(GROUP_ITEM_ORDER).map(([group, labels]) => [
        group,
        new Map(labels.map((label, i) => [label, i])),
      ]),
    );
    const groupOrder = ['Pistols', 'Shotguns', 'SMGs', 'Rifles', 'Machine Guns'];
    const skinItems = navSkinItems(cat);
    const byGroup = new Map<string, typeof skinItems>();
    for (const item of skinItems) {
      const group = item.group === 'Snipers' ? 'Rifles' : item.group;
      const list = byGroup.get(group) ?? [];
      list.push(item);
      byGroup.set(group, list);
    }
    const ordered: typeof skinItems = [];
    for (const group of groupOrder) {
      const list = byGroup.get(group);
      if (!list) continue;
      list.sort((a, b) => {
        const ranks = groupRanks.get(group);
        const ra = ranks?.get(a.label);
        const rb = ranks?.get(b.label);
        if (ra !== undefined || rb !== undefined) {
          const fallback = ranks?.size ?? 0;
          return (ra ?? fallback) - (rb ?? fallback);
        }
        return (NAV_ORDER[a.label] ?? 999) - (NAV_ORDER[b.label] ?? 999);
      });
      ordered.push(...list);
    }
    return ordered;
  });

  const continuePath = $derived.by(() => {
    const cat = catalog.catalog;
    if (!cat) return pathFor.arms();

    const armMode = selection.state.armMode;
    const cssArms = armMode === 'css';
    const armsDone = armMode === null ? false : armMode === 'csgo' ? !!selection.state.arm : true;
    if (!armsDone) return pathFor.arms();

    const weaponModelsDone = Object.keys(cat.pickOne)
      .filter((slot) => slot !== 'Knife')
      .every((slot) => !!selection.state.weaponPicks[slot]);
    const knifeDone = (() => {
      if (!selection.state.knifePick) return false;
      return knifeHasSkins(cat, selection.state.knifePick) ? !!selection.state.knifeSkin : true;
    })();
    const glovesDone = !!selection.state.glove;
    const sleevesDone = !!selection.state.sleeve;
    const grenadeC4Done = selection.state.c4Mode !== null && selection.state.grenadesMode !== null;

    const candidates: { path: string; disabled: boolean; done: boolean }[] = [
      {
        path: pathFor.weapons(),
        disabled: armMode === null,
        done: cssArms ? true : weaponModelsDone,
      },
      { path: pathFor.sleeves(), disabled: armMode !== 'csgo', done: sleevesDone },
      { path: pathFor.grenades(), disabled: !cssArms, done: grenadeC4Done },
      { path: pathFor.knife(), disabled: armMode === null, done: cssArms ? true : knifeDone },
      { path: pathFor.gloves(), disabled: armMode !== 'csgo', done: glovesDone },
    ];

    for (const item of orderedSkinItems) {
      const selected = !!selection.state.skins[item.key];
      const required =
        armMode === 'csgo' &&
        (item.pickOneSlot
          ? selection.state.weaponPicks[item.pickOneSlot]?.toLowerCase() ===
            item.variant.toLowerCase()
          : REQUIRED_WEAPON_SKINS.some(
              (w) => w.slotCode === item.slotCode && w.variant === item.variant,
            ));
      candidates.push({
        path: pathFor.skin(item),
        disabled: armMode === null,
        done: cssArms ? true : !required || selected,
      });
    }

    const next = candidates.find((c) => !c.disabled && !c.done);
    if (next) return next.path;
    if (armMode === 'css' && selection.selectedFilePaths(cat).length === 0) {
      return pathFor.weapons();
    }
    return pathFor.export();
  });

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

    const knifePick = selection.state.knifePick;
    if (knifePick && selection.state.knifeSkin) {
      const label = knifeVariantMeta(knifePick)?.displayName ?? knifePick;
      const skin = catalog
        .skinsFor(weaponKey('knife', knifePick))
        .find((s) => s.path === selection.state.knifeSkin);
      if (skin) {
        cards.push({
          id: 'knife',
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
          id: 'glove',
          title: info?.name ?? glove.displayName,
          subtitle: info?.className ?? 'Gloves',
          image:
            baseWeaponImageUrl(glove.displayName) ??
            baseWeaponImageUrl(fileName(glove.path)) ??
            cosmeticImageUrl(glove.displayName),
          rarity: info?.rarity ?? null,
          target: pathFor.gloves(),
        });
      }
    }

    const skinCards: CurrentCard[] = [];
    const skinOrder = new Map(orderedSkinItems.map((item, i) => [item.key, i]));
    const activeSkinPaths = new Set(selection.activeSkinPaths(cat));

    for (const [key, path] of Object.entries(selection.state.skins)) {
      if (!activeSkinPaths.has(path)) continue;
      const skin = skinsForKey(cat, key).find((s) => s.path === path);
      if (!skin) continue;
      const label = labelForKey(key);
      const [slotCode = '', variant = ''] = key.split('::');
      const item = navItemForKey(key) ?? {
        key,
        label,
        slotCode,
        variant,
        group: navGroupFor(label),
      };
      skinCards.push({
        id: key,
        title: skinDisplayName(label, skin.displayName),
        subtitle: label,
        image: skinImageUrl(label, skin.displayName),
        rarity: skinRarity(label, skin.displayName),
        badge: skinBadge(skin.displayName),
        target: pathFor.skin(item),
      });
    }
    skinCards.sort((a, b) => (skinOrder.get(a.id) ?? 9999) - (skinOrder.get(b.id) ?? 9999));
    cards.push(...skinCards);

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
        toasts.warning('Counter-Strike: Source is already running.');
      }
      await api.launchCss();
      toasts.success('Launching Counter-Strike: Source via Steam…');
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
          Browse the mod's skins, build a loadout and export it straight into Counter-Strike:
          Source.
        </p>
      </div>
    </div>
    <div class="hero-actions">
      <button class="btn btn-primary" onclick={() => goto(continuePath)}>
        <ArrowRight size={13} strokeWidth={2.5} />
        {exportReady
          ? 'Export loadout'
          : selection.state.armMode
            ? 'Continue loadout'
            : 'Start a loadout'}
      </button>
      <button class="btn" onclick={randomize}>
        <Dices size={13} strokeWidth={2.5} /> Randomize all
      </button>
      <button class="btn" disabled={!hasWeaponSelection} onclick={() => selection.clearWeapons()}>
        <X size={13} strokeWidth={2.5} />
        Clear selections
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
        {#if selection.state.armMode === 'csgo' && !!selection.state.arm}
          <span class="chip" transition:fade={{ duration: 150 }}>
            {completion.filled}/{completion.total}
          </span>
        {/if}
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
      radial-gradient(ellipse at 0% 0%, var(--accent-soft), transparent 55%), var(--surface);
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
