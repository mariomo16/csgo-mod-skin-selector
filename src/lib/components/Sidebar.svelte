<script lang="ts">
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import { Backpack, Heart, LayoutGrid } from "@lucide/svelte";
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
      <span class="brand-sub">for [CS:GO Mod] For CS:S</span>
    </div>
  </header>

  <nav class="nav-scroll" aria-label="Main navigation">
    <div class="nav-group">
      {#each primaryNav as item (item.key)}
        {@const NavIcon = item.icon}
        <button
          class="nav-item"
          class:active={isActive(item.key)}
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
        {@const blocked = cssArms && item.key === "/sleeves"}
        <button
          class="nav-item nav-item-sm"
          class:active={isActive(item.key)}
          aria-disabled={blocked ? "true" : undefined}
          use:tooltip={blocked ? "Not available with CS:S arms" : ""}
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
        class="nav-item nav-item-sm"
        class:active={isActive("/knife")}
        onclick={() => goto(pathFor.knife())}
      >
        <span>Knife</span>
        {#if selection.state.knifeSkin}
          <span class="nav-dot"></span>
        {/if}
      </button>
      <button
        class="nav-item nav-item-sm"
        class:active={isActive("/gloves")}
        aria-disabled={cssArms ? "true" : undefined}
        use:tooltip={cssArms ? "Not available with CS:S arms" : ""}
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
          <span class="group-count">{group.items.length}</span>
        </div>
        {#each group.items as item (item.key)}
          {@const path = pathFor.skin(item)}
          <button
            class="nav-item nav-item-sm"
            class:active={isActive(path)}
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
    background: var(--bg-elev);
    border-right: 1px solid var(--border);
    min-height: 0;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 16px 16px 12px;
  }
  .brand-logo {
    width: 34px;
    height: 34px;
    border-radius: 8px;
    object-fit: contain;
  }
  .brand-text {
    display: flex;
    flex-direction: column;
    line-height: 1.2;
  }
  .brand-title {
    font-weight: 700;
    font-size: 14px;
    letter-spacing: 0.01em;
  }
  .brand-sub {
    font-size: 11px;
    color: var(--text-3);
  }
  .nav-scroll {
    flex: 1;
    overflow-y: auto;
    padding: 4px 10px 12px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-height: 0;
  }
  .nav-group {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .nav-label {
    font-size: 10.5px;
    text-transform: uppercase;
    letter-spacing: 0.09em;
    color: var(--text-3);
    font-weight: 650;
    padding: 8px 8px 4px;
  }
  .nav-item {
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    padding: 7px 9px;
    border: 0;
    border-radius: 7px;
    background: transparent;
    color: var(--text-2);
    font-size: 14px;
    font-family: inherit;
    cursor: pointer;
    text-align: left;
    transition:
      background 0.12s ease,
      color 0.12s ease;
  }
  .nav-item:hover {
    background: var(--surface);
    color: var(--text);
  }
  .nav-item.active {
    background: var(--accent-soft);
    color: var(--accent-strong);
    font-weight: 600;
  }
  .nav-item[aria-disabled="true"] {
    opacity: 0.45;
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
    padding-left: 20px;
    font-size: 13.5px;
    justify-content: space-between;
  }
  .nav-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent);
    flex: none;
  }
  .group-head {
    display: flex;
    align-items: center;
    gap: 6px;
    border-top: 1px solid var(--border);
    color: var(--text-3);
    font-size: 10.5px;
    text-transform: uppercase;
    letter-spacing: 0.09em;
    font-weight: 650;
    padding: 10px 8px 4px;
    margin-top: 4px;
  }
  .group-count {
    margin-left: auto;
    font-variant-numeric: tabular-nums;
  }
  .sidebar-foot {
    padding: 12px 16px 16px;
    border-top: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    gap: 8px;
    background: var(--bg-elev);
  }
  .progress-line {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
    color: var(--text-2);
  }
  .progress-value {
    font-variant-numeric: tabular-nums;
    color: var(--text-3);
  }
  .continue-btn {
    width: 100%;
    padding: 10px;
  }
</style>
