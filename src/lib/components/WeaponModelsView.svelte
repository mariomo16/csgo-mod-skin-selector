<script lang="ts">
  import { ArrowRight } from "@lucide/svelte";
  import { goto } from "$app/navigation";
  import OptionCard from "#lib/components/OptionCard.svelte";
  import { PICK_ONE_VARIANTS, SLOT_META } from "#lib/data/constants";
  import { pathFor } from "#lib/routes";
  import { catalog } from "#lib/stores/catalog.svelte";
  import { selection } from "#lib/stores/selection.svelte";
  import { firstWeaponImage, baseWeaponImageUrl } from "#lib/utils/names";

  const SLOT_ORDER = [
    "usp",
    "desert eagle",
    "five-seven",
    "m3",
    "xm1014",
    "mp5",
    "p90",
    "m4a1",
    "m249"
  ];
  const slotRank = (slot: string) => {
    const index = SLOT_ORDER.indexOf(slot.toLowerCase());
    return index === -1 ? SLOT_ORDER.length : index;
  };

  const slots = $derived(
    catalog.catalog
      ? Object.entries(catalog.catalog.pickOne)
          .filter(([slot]) => slot !== "Knife")
          .sort(([a], [b]) => slotRank(a) - slotRank(b))
      : [],
  );

  function imageFor(slotCode: string, variant: string, displayName: string): string | null {
    if (!catalog.catalog) return null;
    const base = baseWeaponImageUrl(displayName);
    if (base) return base;
    const key = `${slotCode}::${variant}`.toLowerCase();
    const skins = catalog.catalog.skins[key] ?? [];
    return firstWeaponImage(
      displayName,
      skins.map((s) => s.displayName),
    );
  }

  function modelLabel(slot: string, variant: string, fallback: string): string {
    return (
      PICK_ONE_VARIANTS[slot]
        ?.find((v) => v.variant.toLowerCase() === variant.toLowerCase())
        ?.displayName ?? fallback
    );
  }

  function pick(slot: string, variant: string) {
    selection.pickWeapon(slot, variant);
  }

  function openSkins(slotCode: string, variant: string, displayName: string) {
    void goto(
      pathFor.skin({
        key: `${slotCode}::${variant}`,
        label: displayName,
        slotCode,
        variant,
        group: "Rifles",
      }),
    );
  }
</script>

<div class="view">
  {#if slots.length === 0}
    <p class="muted">No pick-one weapon slots were found in the mod files.</p>
  {:else}
    <div class="slot-list">
      {#each slots as [slot, options] (slot)}
        {const picked = $derived(selection.state.weaponPicks[slot])}
        {const pickedOption = $derived(picked ? options.find((o) => o.variant === picked) : undefined)}
        <section class={["slot card", { picked: !!pickedOption }]}>
          <header class="slot-head">
            <div class="slot-title">
              <h3>{SLOT_META[slot] ?? slot}</h3>
              <p class={["slot-status", { picked: !!pickedOption }]}>
                <span class="status-dot"></span>
                {pickedOption
                  ? `Selected: ${modelLabel(slot, pickedOption.variant, pickedOption.displayName)}`
                  : "No model selected yet"}
              </p>
            </div>
            {#if pickedOption}
              <button
                class="btn btn-sm btn-outline"
                onclick={() =>
                  openSkins(
                    pickedOption.slotCode,
                    pickedOption.variant,
                    modelLabel(slot, pickedOption.variant, pickedOption.displayName),
                  )}
              >
                View skins
                <ArrowRight size={13} strokeWidth={2.5} />
              </button>
            {:else}
              <span class="chip chip-warn">Required</span>
            {/if}
          </header>
          <div class="option-grid">
            {#each options as option (option.path)}
              <OptionCard
                title={modelLabel(slot, option.variant, option.displayName)}
                image={imageFor(option.slotCode, option.variant, option.displayName)}
                selected={picked === option.variant}
                onselect={() => pick(slot, option.variant)}
              />
            {/each}
          </div>
        </section>
      {/each}
    </div>
  {/if}
</div>

<style>
  .view {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  .slot-list {
    display: flex;
    flex-direction: column;
    gap: 20px;
    padding-bottom: 40px;
  }
  .slot {
    padding: 28px;
    display: flex;
    flex-direction: column;
    gap: 18px;
  }
  .slot.picked {
    background:
      radial-gradient(560px 200px at 0% 0%, var(--accent-soft), transparent 72%),
      var(--surface-container-low);
  }
  .slot-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    flex-wrap: wrap;
  }
  .slot-title {
    display: flex;
    flex-direction: column;
    gap: 5px;
    min-width: 0;
  }
  .slot-title h3 {
    font-family: var(--font-display);
    font-size: 18px;
    font-weight: 660;
    letter-spacing: -0.02em;
  }
  .slot-status {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 12.5px;
    color: var(--text-3);
  }
  .slot-status.picked {
    color: var(--text-2);
  }
  .status-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--border-strong);
    flex: none;
  }
  .slot-status.picked .status-dot {
    background: var(--success);
    box-shadow: 0 0 0 4px var(--success-soft);
  }
</style>
