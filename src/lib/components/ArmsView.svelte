<script lang="ts">
  import { Check, Gamepad2, Info, Sparkles } from "@lucide/svelte";
  import OptionCard from "#lib/components/OptionCard.svelte";
  import { catalog } from "#lib/stores/catalog.svelte";
  import { selection } from "#lib/stores/selection.svelte";
  import type { ArmMode, ModFile } from "#lib/types";
  import { cosmeticImageUrl } from "#lib/utils/names";

  const mode = $derived(selection.state.armMode);
  const armList = $derived(catalog.catalog?.arms ?? []);

  function toggleArm(file: ModFile) {
    selection.setCosmetic("arm", selection.state.arm === file.path ? null : file.path);
  }

  function setMode(next: ArmMode) {
    selection.setArmMode(next);
  }
</script>

<div class="view">
  <section class="card block">
    <h3 class="block-title">Arm mode</h3>
    <div class="mode-grid">
      <button class={["mode-card", { selected: mode === "csgo" }]} onclick={() => setMode("csgo")}>
        <span class="mode-icon"><Sparkles size={18} strokeWidth={2} /></span>
        <span class="mode-text">
          <span class="mode-name">CS:GO Arms</span>
          <span class="mode-desc">Custom arms, sleeves and gloves (pick one of each).</span>
        </span>
        <span class="mode-radio">
          {#if mode === "csgo"}<Check size={12} strokeWidth={3} />{/if}
        </span>
      </button>
      <button class={["mode-card", { selected: mode === "css" }]} onclick={() => setMode("css")}>
        <span class="mode-icon"><Gamepad2 size={18} strokeWidth={2} /></span>
        <span class="mode-text">
          <span class="mode-name">CS:S Arms (original)</span>
          <span class="mode-desc">Uses the original CS:S arms.</span>
        </span>
        <span class="mode-radio">
          {#if mode === "css"}<Check size={12} strokeWidth={3} />{/if}
        </span>
      </button>
    </div>
    {#if mode === null}
      <span class="chip chip-warn">Pick one to continue</span>
    {/if}
  </section>

  {#if mode === "css"}
    <section class="card block">
      <div class="note">
        <span class="note-icon"><Info size={16} /></span>
        <div>
          <strong>CS:S arms mode</strong>
          <p class="muted small">
            The game's original arms will be used. Arms, sleeves and gloves selections are ignored
            in this mode - you can switch back to CS:GO arms at any time.
          </p>
        </div>
      </div>
    </section>
  {:else if mode === "csgo"}
    <section class="card block">
      <h3 class="block-title">Arm variants</h3>
      {#if armList.length === 0}
        <p class="muted small">No arm variants found.</p>
      {:else}
        <div class="option-grid">
          {#each armList as file (file.path)}
            <OptionCard
              title={file.displayName}
              image={cosmeticImageUrl(file.displayName)}
              selected={selection.state.arm === file.path}
              onselect={() => toggleArm(file)}
            />
          {/each}
        </div>
      {/if}
    </section>
  {/if}
</div>

<style>
  .view {
    display: flex;
    flex-direction: column;
    gap: 20px;
    padding-bottom: 40px;
  }
  .block {
    padding: 28px;
    display: flex;
    flex-direction: column;
    gap: 18px;
  }
  .block-title {
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--text-2);
    font-weight: 680;
  }
  .mode-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: 14px;
  }
  .mode-card {
    position: relative;
    display: flex;
    align-items: flex-start;
    gap: 16px;
    text-align: left;
    padding: 22px;
    border-radius: 24px;
    border: 0;
    background: var(--surface-container-high);
    color: var(--text);
    cursor: pointer;
    font-family: inherit;
    transition:
      background 0.2s var(--ease),
      box-shadow 0.2s var(--ease),
      transform 0.2s var(--ease);
  }
  .mode-card:hover {
    background: var(--surface-container-highest);
    transform: translateY(-2px);
  }
  .mode-card:focus-visible {
    outline: none;
    box-shadow: var(--ring);
  }
  .mode-card.selected {
    background:
      radial-gradient(300px 150px at 0% 0%, var(--accent-container), transparent 72%),
      var(--surface-container-high);
    box-shadow: inset 0 0 0 2px var(--accent);
  }
  .mode-icon {
    width: 46px;
    height: 46px;
    border-radius: 16px;
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: var(--surface-3);
    color: var(--text-2);
    transition:
      background 0.2s var(--ease),
      color 0.2s var(--ease);
  }
  .mode-card.selected .mode-icon {
    background: var(--accent);
    color: var(--accent-contrast);
  }
  .mode-text {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
    flex: 1;
  }
  .mode-name {
    font-family: var(--font-display);
    font-weight: 650;
    font-size: 15.5px;
    letter-spacing: -0.015em;
  }
  .mode-desc {
    font-size: 13px;
    line-height: 1.5;
    color: var(--text-2);
  }
  .mode-radio {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: 2px solid var(--border-strong);
    color: var(--accent-contrast);
    background: transparent;
    transition:
      background 0.2s var(--ease),
      border-color 0.2s var(--ease);
  }
  .mode-card.selected .mode-radio {
    background: var(--accent);
    border-color: var(--accent);
  }
  .note {
    display: flex;
    gap: 14px;
    align-items: flex-start;
  }
  .note-icon {
    width: 42px;
    height: 42px;
    border-radius: 14px;
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: var(--accent-container);
    color: var(--accent-strong);
  }
  .note strong {
    font-size: 14.5px;
    font-weight: 640;
  }
  .small {
    font-size: 13px;
    line-height: 1.55;
    margin-top: 2px;
  }
</style>
