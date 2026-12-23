<script lang="ts">
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import {
    ArrowRight,
    Backpack,
    Crosshair,
    Hand,
    Heart,
    LayoutGrid,
    Shirt,
  } from "@lucide/svelte";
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
    { key: "/weapons", label: "Weapon Models", icon: Crosshair, path: pathFor.weapons() },
    { key: "/arms", label: "Arms", icon: Hand, path: pathFor.arms() },
    { key: "/sleeves", label: "Sleeves & Watches", icon: Shirt, path: pathFor.sleeves() },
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

<aside class="drawer">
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
          <span class="nav-text">{item.label}</span>
        </button>
      {/each}
    </div>

    <div class="nav-group">
      <div class="nav-label">Loadout setup</div>
      {#each modelsNav as item (item.key)}
        {const blocked = $derived(cssArms && item.key === "/sleeves")}
        {const NavIcon = $derived(item.icon)}
        <button
          class={["nav-item", { active: isActive(item.key) }]}
          aria-disabled={blocked ? "true" : undefined}
          {@attach fromAction(tooltip, () => (blocked ? "Not available with CS:S arms" : ""))}
          onclick={() => {
            if (!blocked) goto(item.path);
          }}
        >
          <span class="nav-icon">
            <NavIcon size={19} strokeWidth={isActive(item.key) ? 2.4 : 2} />
          </span>
          <span class="nav-text">{item.label}</span>
        </button>
      {/each}
    </div>

    <div class="nav-group">
      <div class="nav-label">Equipment</div>
      <button
        class={["nav-item nav-item-sm", { active: isActive("/knife") }]}
        onclick={() => goto(pathFor.knife())}
      >
        <span class="nav-text">Knife</span>
        {#if selection.state.knifeSkin}
          <span class="nav-dot" aria-label="Selected"></span>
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
        <span class="nav-text">Gloves</span>
        {#if selection.state.glove}
          <span class="nav-dot" aria-label="Selected"></span>
        {/if}
      </button>
    </div>

    {#each groups as group (group.label)}
      <div class="nav-group">
        <div class="nav-label">{group.label}</div>
        {#each group.items as item (item.key)}
          {const path = $derived(pathFor.skin(item))}
          <button
            class={["nav-item nav-item-sm", { active: isActive(path) }]}
            onclick={() => goto(path)}
          >
            <span class="nav-text">{item.label}</span>
            {#if selection.state.skins[item.key]}
              <span class="nav-dot" aria-label="Selected"></span>
            {/if}
          </button>
        {/each}
      </div>
    {/each}
  </nav>

  <footer class="drawer-foot">
    <div class="loadout-card">
      <div class="progress-head">
        <span class="progress-label">Loadout progress</span>
        <span class="progress-value">{progress}%</span>
      </div>
      <div class="progress-track">
        <div class="progress-fill" style:width={`${progress}%`}></div>
      </div>
      <div class="progress-detail">{completion.filled} of {completion.total} slots filled</div>
      <button
        class="btn btn-primary export-btn"
        onclick={() => goto(pathFor.export())}
        title={completion.complete
          ? "Everything is selected - review and export"
          : "Some required selections are missing - review what is left"}
      >
        Export to Game
        <ArrowRight size={16} strokeWidth={2.4} />
      </button>
    </div>
  </footer>
</aside>

<style>
  .drawer {
    width: var(--sidebar-w);
    flex: none;
    display: flex;
    flex-direction: column;
    background: var(--bg-elev);
    border-right: 1px solid var(--border-subtle);
    min-height: 0;
  }
  .nav-scroll {
    flex: 1;
    overflow-y: auto;
    padding: 14px 14px 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-height: 0;
    mask-image: linear-gradient(to bottom, #000 calc(100% - 22px), transparent);
  }
  .nav-group {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .nav-label {
    font-size: 11px;
    letter-spacing: 0.055em;
    text-transform: uppercase;
    color: var(--text-3);
    font-weight: 660;
    padding: 4px 16px 6px;
  }
  .nav-item {
    position: relative;
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    height: 42px;
    padding: 0 16px;
    border: 0;
    border-radius: var(--radius-full);
    background: transparent;
    color: var(--text-2);
    font-family: inherit;
    font-size: 13.5px;
    font-weight: 550;
    text-align: left;
    cursor: pointer;
    transition:
      background 0.18s var(--ease),
      color 0.18s var(--ease);
  }
  .nav-item:hover {
    background: color-mix(in srgb, var(--surface-3) 62%, transparent);
    color: var(--text);
  }
  .nav-item:focus-visible {
    outline: none;
    box-shadow: var(--ring);
  }
  .nav-item.active {
    background: var(--accent-container);
    color: var(--accent-strong);
    font-weight: 650;
  }
  .nav-item[aria-disabled="true"] {
    opacity: 0.38;
    cursor: not-allowed;
  }
  .nav-item[aria-disabled="true"]:hover {
    background: transparent;
    color: var(--text-2);
  }
  .nav-icon {
    width: 20px;
    height: 20px;
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }
  .nav-text {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .nav-item-sm {
    height: 36px;
    padding: 0 16px 0 20px;
    font-size: 13px;
    font-weight: 500;
  }
  .nav-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent);
    flex: none;
  }
  .drawer-foot {
    flex: none;
    padding: 10px 14px 16px;
  }
  .loadout-card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 16px;
    border-radius: var(--radius-lg);
    background: var(--surface-container);
    border: 1px solid var(--border-subtle);
    box-shadow: var(--shadow-sm);
  }
  .progress-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 8px;
  }
  .progress-label {
    font-size: 12.5px;
    font-weight: 620;
    color: var(--text);
  }
  .progress-value {
    font-size: 11.5px;
    font-weight: 650;
    font-variant-numeric: tabular-nums;
    color: var(--accent-strong);
  }
  .progress-track {
    height: 6px;
    border-radius: var(--radius-full);
    background: var(--surface-4);
    overflow: hidden;
  }
  .progress-fill {
    height: 100%;
    border-radius: inherit;
    background: var(--accent);
    transition: width 0.3s var(--ease-out);
  }
  .progress-detail {
    font-size: 11.5px;
    color: var(--text-3);
  }
  .loadout-card .progress-track {
    background: var(--surface-4);
  }
  .loadout-card .progress-fill {
    background: var(--accent);
  }
  .export-btn {
    width: 100%;
    height: 40px;
    margin-top: 6px;
  }
</style>
