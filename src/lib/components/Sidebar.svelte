<script lang="ts">
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import { Backpack, Heart, LayoutGrid } from "@lucide/svelte";
  import { fromAction } from "svelte/attachments";
  import { tooltip } from "#lib/actions/tooltip";
  import { NAV_ORDER } from "#lib/data/constants";
  import { pathFor } from "#lib/routes";
  import { catalog } from "#lib/stores/catalog.svelte";
  import { selection } from "#lib/stores/selection.svelte";
  import type { NavSkinItem } from "#lib/types";
  import { navSkinItems } from "#lib/utils/catalog";

  const primaryNav = [
    { key: "/", label: "Overview", icon: LayoutGrid, filled: true, path: pathFor.overview() },
    { key: "/loadouts", label: "Loadouts", icon: Backpack, filled: false, path: pathFor.loadouts() },
    { key: "/favorites", label: "Favorites", icon: Heart, filled: true, path: pathFor.favorites() },
  ] as const;

  const modelsNav = [
    { key: "/weapons", label: "Weapon Models", path: pathFor.weapons() },
    { key: "/arms", label: "Arms", path: pathFor.arms() },
    { key: "/sleeves", label: "Sleeves & Watches", path: pathFor.sleeves() },
  ] as const;

  const cssArms = $derived(selection.state.armMode === "css");

  const skinItems = $derived(catalog.catalog ? navSkinItems(catalog.catalog) : []);
  const GROUP_ITEM_ORDER: Record<string, string[]> = {
    Pistols: [
      "Glock-18",
      "USP-S",
      "P2000",
      "P250",
      "Desert Eagle",
      "R8 Revolver",
      "Dual Berettas",
      "Five-Seven",
      "Tec-9",
      "CZ75-Auto",
    ],
    SMGs: ["MAC-10", "MP9", "MP5-SD", "MP7", "UMP-45", "P90", "PP-Bizon"],
    Rifles: [
      "Galil AR",
      "FAMAS",
      "AK-47",
      "M4A1-S",
      "M4A4",
      "SSG 08",
      "SG 553",
      "AUG",
      "AWP",
      "G3SG-1",
      "SCAR-20",
    ],
    Shotguns: ["Sawed-Off", "Nova", "XM1014", "MAG-7"],
  };
  const groupRanks = new Map(
    Object.entries(GROUP_ITEM_ORDER).map(([group, labels]) => [
      group,
      new Map(labels.map((label, i) => [label, i])),
    ]),
  );
  const groups = $derived.by(() => {
    const order = ["Pistols", "Shotguns", "SMGs", "Rifles", "Machine Guns"];
    const map = new Map<string, NavSkinItem[]>();
    for (const item of skinItems) {
      // Snipers are listed together with rifles in the sidebar.
      const group = item.group === "Snipers" ? "Rifles" : item.group;
      const list = map.get(group) ?? [];
      list.push(item);
      map.set(group, list);
    }
    for (const [group, list] of map) {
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
    }
    return order
      .filter((g) => map.has(g))
      .map((g) => ({ label: g === "SMGs" ? "SMG" : g, items: map.get(g) ?? [] }));
  });

  const completion = $derived(
    catalog.catalog ? selection.completion(catalog.catalog) : { filled: 0, total: 0, missing: [], complete: false },
  );
  const progress = $derived(
    completion.total ? Math.round((completion.filled / completion.total) * 100) : 0,
  );

  function isActive(path: string): boolean {
    const current = page.url.pathname;
    return path === "/" ? current === "/" : current === path || current.startsWith(`${path}/`);
  }
</script>

<aside class="sidebar">
  <header class="brand">
    <img src="/icon.png" alt="" class="brand-logo" />
    <div class="brand-text">
      <span class="brand-title">Skin Selector</span>
      <span class="brand-sub">CS:GO Mod for CS:S</span>
    </div>
  </header>

  <nav class="nav-scroll" aria-label="Main navigation">
    <div class="nav-group">
      {#each primaryNav as item (item.key)}
        {const NavIcon = $derived(item.icon)}
        <button
          class={["nav-item", { active: isActive(item.key) }]}
          onclick={() => goto(item.path)}
        >
          <span class="nav-icon">
            <NavIcon
              size={20}
              fill={item.filled && isActive(item.key) ? "currentColor" : "none"}
              strokeWidth={isActive(item.key) && !item.filled ? 2.5 : 2}
            />
          </span>
          <span>{item.label}</span>
        </button>
      {/each}
    </div>

    <div class="nav-group">
      <div class="nav-label">Models</div>
      {#each modelsNav as item (item.key)}
        {const blocked = $derived(cssArms && item.key === "/sleeves")}
        <button
          class={["nav-item nav-item-sm", { active: isActive(item.key) }]}
          aria-disabled={blocked ? "true" : undefined}
          {@attach fromAction(tooltip, () => (blocked ? "Not available with CS:S arms" : ""))}
          onclick={() => {
            if (!blocked) goto(item.path);
          }}
        >
          <span>{item.label}</span>
        </button>
      {/each}
    </div>

    <div class="nav-group">
      <div class="group-head">
        <span>Equipment</span>
      </div>
      <button
        class={["nav-item nav-item-sm", { active: isActive("/knife") }]}
        onclick={() => goto(pathFor.knife())}
      >
        <span>Knife</span>
        {#if selection.state.knifeSkin}
          <span class="nav-dot"></span>
        {/if}
      </button>
      <button
        class={["nav-item nav-item-sm", { active: isActive("/gloves") }]}
        aria-disabled={cssArms ? "true" : undefined}
        {@attach fromAction(tooltip, () => (cssArms ? "Not available with CS:S arms" : ""))}
        onclick={() => {
          if (!cssArms) goto(pathFor.gloves());
        }}
      >
        <span>Gloves</span>
        {#if selection.state.glove}
          <span class="nav-dot"></span>
        {/if}
      </button>
      {#each groups as group (group.label)}
        <div class="group-head">
          <span>{group.label}</span>
        </div>
        {#each group.items as item (item.key)}
          {const path = $derived(pathFor.skin(item))}
          <button
            class={["nav-item nav-item-sm", { active: isActive(path) }]}
            onclick={() => goto(path)}
          >
            <span>{item.label}</span>
            {#if selection.state.skins[item.key]}
              <span class="nav-dot"></span>
            {/if}
          </button>
        {/each}
      {/each}
    </div>
  </nav>

  <footer class="sidebar-foot">
    <div class="progress-line">
      <span class="progress-label">Loadout</span>
      <span class="progress-value">{completion.filled}/{completion.total}</span>
    </div>
    <div class="progress-track">
      <div class="progress-fill" style:width={`${progress}%`}></div>
    </div>
    <button
      class="btn btn-primary continue-btn"
      onclick={() => goto(pathFor.export())}
      title={completion.complete
        ? "Everything is selected - review and export"
        : "Some required selections are missing - review what is left"}
    >
      Export to Game
    </button>
  </footer>
</aside>

<style>
  .sidebar {
    width: var(--sidebar-w);
    flex: none;
    display: flex;
    flex-direction: column;
    background:
      linear-gradient(
        180deg,
        color-mix(in srgb, var(--surface) 30%, transparent),
        transparent 240px
      ),
      var(--bg-elev);
    border-right: 1px solid var(--border);
    min-height: 0;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 18px 18px 14px;
  }
  .brand-logo {
    width: 32px;
    height: 32px;
    border-radius: 9px;
    object-fit: contain;
    box-shadow: 0 2px 10px rgba(0, 0, 0, 0.35);
  }
  .brand-text {
    display: flex;
    flex-direction: column;
    line-height: 1.25;
    min-width: 0;
  }
  .brand-title {
    font-weight: 650;
    font-size: 13.5px;
    letter-spacing: -0.01em;
    color: var(--text);
  }
  .brand-sub {
    font-size: 10.5px;
    color: var(--text-3);
    letter-spacing: 0.01em;
  }
  .nav-scroll {
    flex: 1;
    overflow-y: auto;
    padding: 2px 12px 16px;
    display: flex;
    flex-direction: column;
    gap: 16px;
    min-height: 0;
    mask-image: linear-gradient(to bottom, #000 calc(100% - 18px), transparent);
  }
  .nav-scroll::-webkit-scrollbar {
    width: 8px;
  }
  .nav-scroll::-webkit-scrollbar-thumb {
    background: color-mix(in srgb, var(--border-strong) 65%, transparent);
    border: 2px solid transparent;
    background-clip: padding-box;
    border-radius: 999px;
  }
  .nav-scroll::-webkit-scrollbar-thumb:hover {
    background: var(--border-strong);
    background-clip: padding-box;
  }
  .nav-group {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .nav-label {
    font-size: 10.5px;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--text-3);
    font-weight: 650;
    padding: 6px 10px;
  }
  .nav-item {
    position: relative;
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 8px 10px;
    border: 0;
    border-radius: 9px;
    background: transparent;
    color: var(--text-2);
    font-size: 13.5px;
    font-weight: 500;
    font-family: inherit;
    cursor: pointer;
    text-align: left;
    transition:
      background 0.16s cubic-bezier(0.2, 0.6, 0.2, 1),
      color 0.16s ease,
      box-shadow 0.16s ease;
  }
  .nav-item:hover {
    background: color-mix(in srgb, var(--surface-2) 70%, transparent);
    color: var(--text);
  }
  .nav-item:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
  .nav-item.active {
    background: var(--accent-soft);
    color: var(--accent-strong);
    font-weight: 600;
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 18%, transparent);
  }
  .nav-item[aria-disabled="true"] {
    opacity: 0.42;
    cursor: not-allowed;
  }
  .nav-item[aria-disabled="true"]:hover {
    background: transparent;
    color: var(--text-2);
  }
  .nav-icon {
    width: 18px;
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-size: 12px;
  }
  .nav-item-sm {
    padding: 6.5px 10px;
    font-size: 13px;
    justify-content: space-between;
  }
  .nav-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
    flex: none;
  }
  .group-head {
    display: flex;
    align-items: center;
    gap: 6px;
    border-top: 1px solid color-mix(in srgb, var(--border) 72%, transparent);
    color: var(--text-3);
    font-size: 10.5px;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    font-weight: 650;
    padding: 14px 10px 6px;
    margin-top: 8px;
  }
  .group-head:first-child {
    border-top: 0;
    padding-top: 6px;
    margin-top: 0;
  }
  .sidebar-foot {
    padding: 13px 16px 16px;
    border-top: 1px solid color-mix(in srgb, var(--border) 80%, transparent);
    display: flex;
    flex-direction: column;
    gap: 9px;
    background: linear-gradient(
      180deg,
      transparent,
      color-mix(in srgb, var(--surface) 28%, transparent)
    );
  }
  .progress-line {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    font-size: 11px;
    color: var(--text-2);
  }
  .progress-label {
    font-weight: 600;
    letter-spacing: 0.01em;
  }
  .progress-value {
    font-variant-numeric: tabular-nums;
    color: var(--text-3);
    font-size: 10.5px;
    font-weight: 600;
  }
  .progress-track {
    height: 6px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--surface-3) 80%, transparent);
    overflow: hidden;
    box-shadow: inset 0 1px 2px rgba(0, 0, 0, 0.35);
  }
  .progress-fill {
    height: 100%;
    border-radius: inherit;
    background: linear-gradient(90deg, var(--accent), var(--accent-strong));
    box-shadow: 0 0 10px color-mix(in srgb, var(--accent) 45%, transparent);
    transition: width 0.25s cubic-bezier(0.2, 0.6, 0.2, 1);
  }
  .continue-btn {
    width: 100%;
    padding: 10px;
    border-radius: 10px;
    border-color: transparent;
    background: linear-gradient(180deg, var(--accent-strong), var(--accent));
    box-shadow:
      0 6px 18px color-mix(in srgb, var(--accent) 22%, transparent),
      inset 0 1px 0 rgba(255, 255, 255, 0.18);
    transition:
      transform 0.16s ease,
      box-shadow 0.16s ease,
      filter 0.16s ease;
  }
  .continue-btn:hover:not(:disabled) {
    transform: translateY(-1px);
    background: linear-gradient(180deg, var(--accent-strong), var(--accent));
    border-color: transparent;
    filter: brightness(1.05) saturate(1.04);
    box-shadow:
      0 9px 24px color-mix(in srgb, var(--accent) 32%, transparent),
      inset 0 1px 0 rgba(255, 255, 255, 0.22);
  }
  .continue-btn:active:not(:disabled) {
    transform: translateY(0);
    box-shadow:
      0 4px 12px color-mix(in srgb, var(--accent) 20%, transparent),
      inset 0 1px 0 rgba(255, 255, 255, 0.12);
  }
</style>
