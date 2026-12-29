<script lang="ts">
  import { Info } from '@lucide/svelte';
  import OptionCard from '#lib/components/OptionCard.svelte';
  import { catalog } from '#lib/stores/catalog.svelte';
  import { selection } from '#lib/stores/selection.svelte';
  import type { ArmMode, ModFile } from '#lib/types';
  import { cosmeticImageUrl } from '#lib/utils/names';

  const mode = $derived(selection.state.armMode);
  const armList = $derived(catalog.catalog?.arms ?? []);

  function toggleArm(file: ModFile) {
    if (selection.state.arm === file.path) return;
    selection.setCosmetic('arm', file.path);
  }

  function setMode(next: ArmMode) {
    selection.setArmMode(next);
  }
</script>

<div class="view">
  <section class="card block">
    <h3 class="block-title">Arm mode</h3>
    <div class="mode-grid">
      <button class={['mode-card', { selected: mode === 'csgo' }]} onclick={() => setMode('csgo')}>
        <span class="mode-name">CS:GO Arms</span>
        <span class="mode-desc">Custom arms, sleeves and gloves (pick one of each).</span>
      </button>
      <button class={['mode-card', { selected: mode === 'css' }]} onclick={() => setMode('css')}>
        <span class="mode-name">CS:S Arms (original)</span>
        <span class="mode-desc">Uses the original CS:S arms.</span>
      </button>
    </div>
    {#if mode === null}
      <span class="chip chip-warn">Pick one to continue</span>
    {/if}
  </section>

  {#if mode === 'css'}
    <section class="card block">
      <div class="note">
        <span class="note-icon"><Info size={16} /></span>
        <div>
          <strong>CS:S arms mode</strong>
          <p class="muted small">
            The game's original arms will be used. Sleeves & Watches and Gloves are disabled in this
            mode.
          </p>
        </div>
      </div>
    </section>
  {:else if mode === 'csgo'}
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
    <section class="card block">
      <div class="note">
        <span class="note-icon"><Info size={16} /></span>
        <div>
          <strong>CS:GO arms mode</strong>
          <p class="muted small">CS:GO arms are enabled. C4 & Grenades is disabled in this mode.</p>
        </div>
      </div>
    </section>
  {/if}
</div>

<style>
  .view {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding-bottom: 30px;
  }
  .block {
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .block-title {
    font-size: 13px;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--text-3);
    font-weight: 650;
  }
  .mode-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: 10px;
  }
  .mode-card {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 4px;
    text-align: left;
    padding: 16px;
    border-radius: var(--radius);
    border: 1px solid var(--border);
    background: var(--surface-2);
    color: var(--text);
    cursor: pointer;
    font-family: inherit;
    transition:
      border-color 0.15s ease,
      box-shadow 0.15s ease;
  }
  .mode-card:hover {
    border-color: var(--border-strong);
  }
  .mode-card.selected {
    border-color: var(--accent);
    box-shadow:
      0 0 0 1px var(--accent),
      0 0 22px var(--accent-soft);
    background: var(--accent-soft);
  }
  .mode-name {
    font-weight: 650;
    font-size: 14px;
  }
  .mode-desc {
    font-size: 12px;
    color: var(--text-2);
  }
  .note {
    display: flex;
    gap: 10px;
    align-items: flex-start;
  }
  .note-icon {
    color: var(--accent);
    display: inline-flex;
  }
  .small {
    font-size: 12px;
  }
</style>
