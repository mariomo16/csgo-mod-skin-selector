<script lang="ts">
  import { Info } from "@lucide/svelte";
  import { selection } from "#lib/stores/selection.svelte";
  import type { ArmMode } from "#lib/types";

  const c4Mode = $derived(selection.state.c4Mode);
  const grenadesMode = $derived(selection.state.grenadesMode);
  const cssArms = $derived(selection.state.armMode === "css");

  function setC4Mode(next: ArmMode) {
    if (!cssArms) return;
    selection.setC4Mode(next);
  }
  function setGrenadesMode(next: ArmMode) {
    if (!cssArms) return;
    selection.setGrenadesMode(next);
  }
</script>

<div class="view">
  {#if !cssArms}
    <section class="card block">
      <div class="note">
        <span class="note-icon"><Info size={16} /></span>
        <div>
          <strong>Only available with CS:S arms</strong>
          <p class="muted small">
            C4 &amp; Grenades selection is disabled when using CS:GO arms. Switch to CS:S arms to
            choose them.
          </p>
        </div>
      </div>
    </section>
  {:else}
    <section class="card block">
      <div class="note">
        <span class="note-icon"><Info size={16} /></span>
        <div>
          <strong>Independent choices</strong>
          <p class="muted small">
            You can mix them, for example CS:GO C4 with CS:S grenades.
          </p>
        </div>
      </div>
    </section>

    <section class="card block">
      <h3 class="block-title">C4</h3>
      <div class="mode-grid">
        <button class={["mode-card", { selected: c4Mode === "csgo" }]} onclick={() => setC4Mode("csgo")}>
          <span class="mode-name">CS:GO (mod)</span>
          <span class="mode-desc">Uses the mod C4 model.</span>
        </button>
        <button class={["mode-card", { selected: c4Mode === "css" }]} onclick={() => setC4Mode("css")}>
          <span class="mode-name">CS:S (original)</span>
          <span class="mode-desc">Keeps the default CS:S C4 model.</span>
        </button>
      </div>
    </section>

    <section class="card block">
      <h3 class="block-title">Grenades</h3>
      <div class="mode-grid">
        <button
          class={["mode-card", { selected: grenadesMode === "csgo" }]}
          onclick={() => setGrenadesMode("csgo")}
        >
          <span class="mode-name">CS:GO (mod)</span>
          <span class="mode-desc">Uses the mod grenade models.</span>
        </button>
        <button
          class={["mode-card", { selected: grenadesMode === "css" }]}
          onclick={() => setGrenadesMode("css")}
        >
          <span class="mode-name">CS:S (original)</span>
          <span class="mode-desc">Keeps the default CS:S grenade models.</span>
        </button>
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
    box-shadow: 0 0 0 1px var(--accent), 0 0 22px var(--accent-soft);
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
