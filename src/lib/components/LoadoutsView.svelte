<script lang="ts">
  import { FileInput, FolderOpen, Save, SquarePen } from "@lucide/svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import EmptyState from "#lib/components/EmptyState.svelte";
  import { api } from "#lib/api";
  import { catalog } from "#lib/stores/catalog.svelte";
  import { dialogs } from "#lib/stores/dialogs.svelte";
  import { selection } from "#lib/stores/selection.svelte";
  import { toasts } from "#lib/stores/toasts.svelte";
  import { userData } from "#lib/stores/userData.svelte";
  import type { LoadoutSnapshot } from "#lib/types";
  import { knifeVariantMeta } from "#lib/utils/catalog";
  import { formatRelative } from "#lib/utils/format";

  const loadouts = $derived(
    Object.entries(userData.loadouts)
      .map(([name, entry]) => ({ name, ...entry }))
      .sort((a, b) => b.savedAt - a.savedAt),
  );

  function skinCount(snapshot: LoadoutSnapshot): number {
    return Object.keys(snapshot.selectedSkins ?? {}).length;
  }

  function detailParts(snapshot: LoadoutSnapshot): string[] {
    const parts: string[] = [];
    if (snapshot.knifePick) {
      parts.push(knifeVariantMeta(snapshot.knifePick)?.displayName ?? "Knife");
    }
    if (snapshot.cssArmsMode) {
      parts.push("CS:S arms");
    } else {
      if (snapshot.armModeChosen) parts.push("CS:GO arms");
      if (snapshot.arm) parts.push("Arms");
      if (snapshot.glove) parts.push("Gloves");
      if (snapshot.sleeve) parts.push("Sleeves");
    }
    return parts;
  }

  function loadLoadout(name: string) {
    if (!catalog.catalog) return;
    const entry = userData.loadouts[name];
    if (!entry) return;
    const warnings = selection.applySnapshot(entry.data, catalog.catalog);
    selection.setActiveLoadout(name);
    for (const warning of warnings) toasts.warning(warning);
    toasts.success(`Loaded "${name}".`);
  }

  async function saveCurrent() {
    if (!catalog.catalog) return;
    const name = await dialogs.prompt({
      title: "Save loadout",
      message: "Give this loadout a name.",
      placeholder: "My Loadout",
      defaultValue: selection.activeLoadoutName ?? "",
      maxLength: 24,
      confirmLabel: "Save",
    });
    if (!name) return;
    if (userData.loadouts[name]) {
      const overwrite = await dialogs.confirm({
        title: "Overwrite loadout?",
        message: `"${name}" already exists. Replace it with the current selections?`,
        confirmLabel: "Overwrite",
      });
      if (!overwrite) return;
    }
    userData.upsertLoadout(name, selection.toSnapshot(name));
    selection.setActiveLoadout(name);
    toasts.success(`Saved "${name}".`);
  }

  async function renameLoadout(name: string) {
    const next = await dialogs.prompt({
      title: "Rename loadout",
      message: `Rename "${name}".`,
      defaultValue: name,
      maxLength: 24,
      confirmLabel: "Rename",
    });
    if (!next || next === name) return;
    const result = userData.renameLoadout(name, next);
    if (result === "exists") toasts.error(`"${next}" already exists.`);
    else if (result === "ok") {
      selection.renameActiveLoadout(name, next);
      toasts.success(`Renamed to "${next}".`);
    }
  }

  async function deleteLoadout(name: string) {
    const ok = await dialogs.confirm({
      title: "Delete loadout?",
      message: `"${name}" will be permanently removed.`,
      confirmLabel: "Delete",
      danger: true,
    });
    if (!ok) return;
    userData.deleteLoadout(name);
    selection.clearActiveLoadout(name);
    toasts.success(`Deleted "${name}".`);
  }

  async function overwriteLoadout(name: string) {
    const ok = await dialogs.confirm({
      title: "Overwrite loadout?",
      message: `"${name}" will be replaced with the current selections.`,
      confirmLabel: "Overwrite",
    });
    if (!ok) return;
    userData.upsertLoadout(name, selection.toSnapshot(name));
    selection.setActiveLoadout(name);
    toasts.success(`Overwrote "${name}".`);
  }

  async function importFile(path?: string) {
    const target =
      path ??
      (await open({
        multiple: false,
        filters: [{ name: "Loadout", extensions: ["loadout"] }],
      }));
    if (typeof target !== "string" || !catalog.catalog) return;
    try {
      const parsed = await api.readLoadoutFile(target);
      const snapshot = parsed.data as LoadoutSnapshot;
      const warnings = selection.applySnapshot(snapshot, catalog.catalog);
      for (const warning of warnings) toasts.warning(warning);
      toasts.success(
        parsed.loadoutName ? `Imported "${String(parsed.loadoutName)}".` : "Loadout imported.",
      );
    } catch (err) {
      toasts.error(`Could not import: ${err}`);
    }
  }

  async function openFolder() {
    try {
      await api.openLoadoutsDir();
    } catch (err) {
      toasts.error(String(err));
    }
  }
</script>

{#snippet saveIcon()}
  <Save size={30} strokeWidth={1.75} />
{/snippet}

<div class="view">
  <div class="row wrap">
    <button class="btn btn-primary" onclick={saveCurrent} disabled={!catalog.catalog}>
      <Save size={13} strokeWidth={2.5} /> Save current
    </button>
    <button class="btn" onclick={() => importFile()} disabled={!catalog.catalog}>
      <FileInput size={13} strokeWidth={2.5} /> Import file
    </button>
    <button class="btn" onclick={openFolder}>
      <FolderOpen size={13} strokeWidth={2.5} /> Open folder
    </button>
  </div>

  {#if loadouts.length === 0}
    <EmptyState
      icon={saveIcon}
      title="No saved loadouts yet"
      message="Build a loadout and save it here to re-export it any time."
    />
  {:else}
    <div class="loadout-grid">
      {#each loadouts as loadout (loadout.name)}
        {const parts = $derived(detailParts(loadout.data))}
        {const skins = $derived(skinCount(loadout.data))}
        <article
          class={["loadout-card card", { active: selection.activeLoadoutName === loadout.name }]}
        >
          <header class="loadout-head">
            <div class="head-main">
              <div class="name-wrap">
                <h3 class="loadout-name ellipsis" title={loadout.name}>{loadout.name}</h3>
                <button
                  class="btn btn-ghost name-edit"
                  title="Rename loadout"
                  aria-label="Rename loadout"
                  onclick={() => renameLoadout(loadout.name)}
                >
                  <SquarePen size={14} strokeWidth={2.5} />
                </button>
              </div>
              <span class="saved subtle tiny">{formatRelative(loadout.savedAt)}</span>
            </div>
            {#if selection.activeLoadoutName === loadout.name}
              <span class="chip chip-accent active-chip">Active</span>
            {/if}
          </header>

          <div class="loadout-body">
            <div class="skin-stat">
              <span class="skin-stat-value">{skins}</span>
              <span class="skin-stat-label">skins</span>
            </div>
            <div class="loadout-tags">
              {#if parts.length === 0}
                <span class="subtle tiny">No cosmetics</span>
              {:else}
                {#each parts as part (part)}
                  <span class="loadout-tag">{part}</span>
                {/each}
              {/if}
            </div>
          </div>

          <footer class="loadout-actions">
            <button class="btn btn-sm btn-primary" onclick={() => loadLoadout(loadout.name)}>
              Load
            </button>
            <button class="btn btn-sm btn-outline" onclick={() => overwriteLoadout(loadout.name)}>
              Overwrite
            </button>
            <button class="btn btn-sm btn-danger" onclick={() => deleteLoadout(loadout.name)}>
              Delete
            </button>
          </footer>
        </article>
      {/each}
    </div>
  {/if}

</div>

<style>
  .view {
    display: flex;
    flex-direction: column;
    gap: 22px;
    padding-bottom: 40px;
  }
  .loadout-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(310px, 1fr));
    gap: 18px;
  }
  .loadout-card {
    position: relative;
    overflow: hidden;
    padding: 24px;
    display: flex;
    flex-direction: column;
    gap: 18px;
    border-radius: 28px;
    background: var(--surface-container-low);
    box-shadow: 0 0 0 1px var(--border-subtle);
    transition:
      background 0.2s var(--ease),
      box-shadow 0.2s var(--ease),
      transform 0.2s var(--ease);
  }
  .loadout-card:hover {
    background: var(--surface-container);
    transform: translateY(-2px);
    box-shadow:
      0 0 0 1px var(--border-subtle),
      0 18px 36px -22px rgba(0, 0, 0, 0.75);
  }
  .loadout-card.active {
    background:
      radial-gradient(360px 180px at 0% 0%, var(--accent-container), transparent 70%),
      var(--surface-container);
    box-shadow:
      0 0 0 2px var(--accent),
      0 20px 40px -24px color-mix(in srgb, var(--accent) 55%, transparent);
  }
  .loadout-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 10px;
    min-width: 0;
  }
  .head-main {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }
  .name-wrap {
    display: flex;
    align-items: center;
    gap: 2px;
    min-width: 0;
  }
  .loadout-name {
    font-family: var(--font-display);
    font-size: 18px;
    font-weight: 660;
    letter-spacing: -0.02em;
    min-width: 0;
  }
  .saved {
    font-variant-numeric: tabular-nums;
  }
  .active-chip {
    flex: none;
  }
  .name-edit {
    width: 30px;
    height: 30px;
    padding: 6px;
    flex: none;
    color: var(--text-3);
    opacity: 0;
    transition:
      opacity 0.15s ease,
      background 0.15s ease,
      color 0.15s ease;
  }
  .loadout-card:hover .name-edit,
  .name-edit:focus-visible {
    opacity: 1;
  }
  .name-edit:hover:not(:disabled) {
    background: var(--surface-4);
    color: var(--text);
  }
  .loadout-body {
    display: flex;
    align-items: center;
    gap: 16px;
    min-height: 40px;
    min-width: 0;
  }
  .skin-stat {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
    flex: none;
    padding-right: 16px;
    border-right: 1px solid var(--border-subtle);
  }
  .skin-stat-value {
    font-family: var(--font-display);
    font-size: 30px;
    font-weight: 700;
    line-height: 1;
    letter-spacing: -0.03em;
    font-variant-numeric: tabular-nums;
    color: var(--accent-strong);
  }
  .skin-stat-label {
    font-size: 10px;
    font-weight: 660;
    letter-spacing: 0.07em;
    text-transform: uppercase;
    color: var(--text-3);
  }
  .loadout-tags {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    min-width: 0;
    align-items: center;
  }
  .loadout-tag {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.01em;
    color: var(--text-2);
    background: var(--surface-container-high);
    border: 0;
    border-radius: var(--radius-full);
    padding: 4px 11px;
    white-space: nowrap;
  }
  .loadout-actions {
    display: flex;
    gap: 8px;
    padding-top: 16px;
    border-top: 1px solid var(--border-subtle);
    margin-top: auto;
  }
  .loadout-actions .btn {
    flex: 1;
    min-width: 0;
    padding-inline: 8px;
    height: 34px;
  }
  .tiny {
    font-size: 12px;
  }
</style>
