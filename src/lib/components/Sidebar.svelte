<script lang="ts">
  import { goto } from "$app/navigation";
  import { fade, slide } from "svelte/transition";
  import { page } from "$app/state";
  import { Backpack, CircleCheck, CircleDashed, CircleDashedCheck, Heart, LayoutGrid } from "@lucide/svelte";
  import { fromAction } from "svelte/attachments";
  import { tooltip } from "#lib/actions/tooltip";
  import { NAV_ORDER, REQUIRED_WEAPON_SKINS } from "#lib/data/constants";
  import { pathFor } from "#lib/routes";
  import { catalog } from "#lib/stores/catalog.svelte";
  import { selection } from "#lib/stores/selection.svelte";
  import type { NavSkinItem } from "#lib/types";
  import { knifeHasSkins, navSkinItems } from "#lib/utils/catalog";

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

  const weaponModelsDone = $derived.by(() => {
    const cat = catalog.catalog;
    if (!cat) return false;
    const slots = Object.keys(cat.pickOne).filter((slot) => slot !== "Knife");
    return slots.length > 0 && slots.every((slot) => !!selection.state.weaponPicks[slot]);
  });

  const armsDone = $derived.by(() => {
    if (selection.state.armMode === null) return false;
    if (selection.state.armMode === "csgo") return !!selection.state.arm;
    return true;
  });

  const armsHasUse = $derived.by(() => {
    if (!armsDone) return false;
    if (selection.state.armMode === "csgo") return true;
    const cat = catalog.catalog;
    if (!cat) return false;
    if (selection.state.knifePick || selection.state.knifeSkin) return true;
    if (selection.state.c4Mode === "csgo" || selection.state.grenadesMode === "csgo") return true;
    for (const item of navSkinItems(cat)) {
      if (!selection.state.skins[item.key]) continue;
      const activeVariant =
        !item.pickOneSlot ||
        selection.state.weaponPicks[item.pickOneSlot]?.toLowerCase() === item.variant.toLowerCase();
      if (activeVariant) return true;
    }
    return false;
  });

  const sleevesRequired = $derived(selection.state.armMode === "csgo");
  const sleevesDone = $derived(!!selection.state.sleeve);

  const knifeDone = $derived.by(() => {
    if (!selection.state.knifePick) return false;
    const cat = catalog.catalog;
    if (!cat) return !!selection.state.knifeSkin;
    const hasSkins = knifeHasSkins(cat, selection.state.knifePick);
    return hasSkins ? !!selection.state.knifeSkin : true;
  });

  const glovesRequired = $derived(selection.state.armMode === "csgo");
  const glovesDone = $derived(!!selection.state.glove);


  function skinRequired(item: NavSkinItem): boolean {
    if (item.pickOneSlot) {
      return (
        selection.state.weaponPicks[item.pickOneSlot]?.toLowerCase() ===
        item.variant.toLowerCase()
      );
    }
    return REQUIRED_WEAPON_SKINS.some(
      (weapon) => weapon.slotCode === item.slotCode && weapon.variant === item.variant,
    );
  }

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
      <span class="brand-sub">[CS:GO Mod] For CS:S</span>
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
        {const blocked = $derived(
          item.key === "/arms"
            ? false
            : !armsDone
              ? true
              : cssArms && item.key === "/sleeves",
        )}
        {const required = $derived(
          item.key === "/sleeves"
            ? selection.state.armMode === "csgo" && armsDone
            : item.key === "/arms"
              ? selection.state.armMode !== "css"
              : selection.state.armMode === "csgo" && armsDone,
        )}
        {const done = $derived(
          item.key === "/weapons" ? weaponModelsDone : item.key === "/arms" ? armsDone : sleevesDone,
        )}
        <button
          class={["nav-item nav-item-sm", { active: isActive(item.key) }]}
          aria-disabled={blocked ? "true" : undefined}
          {@attach fromAction(tooltip, () =>
            blocked
              ? !armsDone
                ? selection.state.armMode === "csgo"
                  ? "Select an arm variant first"
                  : "Select an arm mode first"
                : "Not available with CS:S arms"
              : "",
          )}
          onclick={() => {
            if (!blocked) goto(item.path);
          }}
        >
          <span>{item.label}</span>
          {#if !blocked && done}
            <CircleCheck
              size={14}
              class={`nav-status ${item.key === "/arms" ? (armsHasUse ? "done" : "needed") : "done"}`}
            />
          {:else if !blocked && item.key === "/weapons" && Object.keys(selection.state.weaponPicks).length > 0}
            <CircleDashedCheck size={14} class="nav-status done" />
          {:else if !blocked && required}
            <CircleDashed size={14} class="nav-status needed" />
          {/if}
        </button>
      {/each}
    </div>

    <div class="nav-group">
      <div class="group-head">
        <span>Equipment</span>
      </div>
      <button
        class={["nav-item nav-item-sm", { active: isActive("/grenades") }]}
        aria-disabled={!cssArms ? "true" : undefined}
        {@attach fromAction(tooltip, () =>
          !cssArms
            ? !armsDone
              ? selection.state.armMode === "csgo"
                ? "Select an arm variant first"
                : "Select an arm mode first"
              : "Only available with CS:S arms"
            : "",
        )}
        onclick={() => {
          if (cssArms) goto(pathFor.grenades());
        }}
      >
        <span>C4 &amp; Grenades</span>
        {#if cssArms && (selection.state.c4Mode !== null || selection.state.grenadesMode !== null)}
          {#if selection.state.c4Mode === "csgo" && selection.state.grenadesMode === "csgo"}
            <CircleCheck size={14} class="nav-status done" />
          {:else if selection.state.c4Mode === "css" && selection.state.grenadesMode === "css"}
            <CircleCheck size={14} class="nav-status needed" />
          {:else}
            <CircleDashedCheck size={14} class="nav-status done" />
          {/if}
        {/if}
      </button>
      <button
        class={["nav-item nav-item-sm", { active: isActive("/knife") }]}
        aria-disabled={!armsDone ? "true" : undefined}
        {@attach fromAction(tooltip, () =>
          !armsDone
            ? selection.state.armMode === "csgo"
              ? "Select an arm variant first"
              : "Select an arm mode first"
            : "",
        )}
        onclick={() => {
          if (armsDone) goto(pathFor.knife());
        }}
      >
        <span>Knife</span>
        {#if knifeDone}
          <CircleCheck size={14} class="nav-status done" />
        {:else if selection.state.armMode === "csgo" && armsDone}
          <CircleDashed size={14} class="nav-status needed" />
        {/if}
      </button>
      <button
        class={["nav-item nav-item-sm", { active: isActive("/gloves") }]}
        aria-disabled={!armsDone || cssArms ? "true" : undefined}
        {@attach fromAction(tooltip, () =>
          !armsDone
            ? selection.state.armMode === "csgo"
              ? "Select an arm variant first"
              : "Select an arm mode first"
            : cssArms
              ? "Not available with CS:S arms"
              : "",
        )}
        onclick={() => {
          if (armsDone && !cssArms) goto(pathFor.gloves());
        }}
      >
        <span>Gloves</span>
        {#if selection.state.armMode === "csgo" && armsDone && glovesDone}
          <CircleCheck size={14} class="nav-status done" />
        {:else if selection.state.armMode === "csgo" && armsDone && glovesRequired}
          <CircleDashed size={14} class="nav-status needed" />
        {/if}
      </button>
      {#each groups as group (group.label)}
        <div class="group-head">
          <span>{group.label}</span>
        </div>
        {#each group.items as item (item.key)}
          {const path = $derived(pathFor.skin(item))}
          {const selected = $derived(!!selection.state.skins[item.key])}
          {const required = $derived(
            (selection.state.armMode === "csgo" && armsDone && skinRequired(item)) ||
              (cssArms &&
                armsDone &&
                !!item.pickOneSlot &&
                selection.state.weaponPicks[item.pickOneSlot]?.toLowerCase() ===
                  item.variant.toLowerCase()),
          )}
          {const activeVariant = $derived(
            !item.pickOneSlot ||
              selection.state.weaponPicks[item.pickOneSlot]?.toLowerCase() ===
                item.variant.toLowerCase(),
          )}
          <button
            class={["nav-item nav-item-sm", { active: isActive(path) }]}
            aria-disabled={!armsDone ? "true" : undefined}
            {@attach fromAction(tooltip, () =>
              !armsDone
                ? selection.state.armMode === "csgo"
                  ? "Select an arm variant first"
                  : "Select an arm mode first"
                : "",
            )}
            onclick={() => {
              if (armsDone) goto(path);
            }}
          >
            <span>{item.label}</span>
            {#if selected}
              <CircleCheck size={14} class={`nav-status ${activeVariant ? "done" : "needed"}`} />
            {:else if required}
              <CircleDashed size={14} class="nav-status needed" />
            {/if}
          </button>
        {/each}
      {/each}
    </div>
  </nav>

  <footer class="sidebar-foot">
    {#if selection.state.armMode === "csgo" && !!selection.state.arm}
      <div class="progress-wrap" transition:slide={{ duration: 180 }}>
        <div class="progress-content" transition:fade={{ duration: 150 }}>
          <div class="progress-line">
            <span class="progress-label">Loadout</span>
            <span class="progress-value">{completion.filled}/{completion.total}</span>
          </div>
          <div class="progress-track">
            <div class="progress-fill" style:width={`${progress}%`}></div>
          </div>
        </div>
      </div>
    {/if}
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
  .nav-item :global(.nav-status) {
    flex: none;
  }
  .nav-item :global(.nav-status.needed) {
    color: var(--text-3);
  }
  .nav-item :global(.nav-status.done) {
    color: var(--accent);
  }
  .group-head {
    display: flex;
    align-items: center;
    gap: 6px;
    border-top: 1px solid color-mix(in srgb, var(--border) 45%, transparent);
    color: var(--text-3);
    font-size: 10.5px;
    text-transform: uppercase;
    letter-spacing: 0.09em;
    font-weight: 650;
    padding: 10px 0 4px;
    margin: 4px 9px 0 8px;
  }
  .sidebar-foot {
    padding: 12px 16px 16px;
    border-top: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    gap: 8px;
    background: var(--bg-elev);
  }
  .progress-wrap {
    overflow: hidden;
  }
  .progress-content {
    display: flex;
    flex-direction: column;
    gap: 6px;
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
