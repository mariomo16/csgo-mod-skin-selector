<script lang="ts">
  import { Check } from "@lucide/svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import Dialog from "#lib/components/Dialog.svelte";
  import { api } from "#lib/api";
  import { dialogs } from "#lib/stores/dialogs.svelte";
  import { toasts } from "#lib/stores/toasts.svelte";
  import { ui } from "#lib/stores/ui.svelte";
  import { DEFAULT_SETTINGS, userData } from "#lib/stores/userData.svelte";

  const settings = $derived(userData.settings);
  let appVersion = $state("");

  $effect(() => {
    if (ui.settingsOpen && !appVersion) {
      api.appInfo().then((info) => (appVersion = info.version)).catch(() => {});
    }
  });

  const accents = [
    ["orange", "Orange (default)", "#f08a24"],
    ["blue", "Blue", "#7ab3ff"],
    ["green", "Green", "#5dd39e"],
    ["purple", "Purple", "#b6a0ff"],
    ["red", "Red", "#ff858b"],
    ["gold", "Gold", "#e5b95f"],
    ["pink", "Pink", "#ff9bd0"],
    ["teal", "Teal", "#5cdbd0"],
  ] as const;

  async function chooseExportDir() {
    const picked = await open({ directory: true, multiple: false });
    if (typeof picked !== "string") return;
    const validation = await api.validateExportPath(picked);
    if (!validation.valid) {
      toasts.error(validation.message);
      return;
    }
    userData.updateSettings({ exportDir: picked });
    toasts.success("Export folder updated.");
  }

  async function detectExportDir() {
    const detected = await api.detectCssCustom().catch(() => null);
    if (!detected) {
      toasts.warning("Counter-Strike: Source was not found.");
      return;
    }
    userData.updateSettings({ exportDir: detected });
    toasts.success("CS:S folder detected.");
  }

  async function openDataFolder() {
    const info = await api.appInfo();
    await api.openPath(info.baseDir).catch((err) => toasts.error(String(err)));
  }

  async function resetSettings() {
    const ok = await dialogs.confirm({
      title: "Reset all settings?",
      message: "Appearance and export settings go back to their defaults.",
      confirmLabel: "Reset",
      danger: true,
    });
    if (!ok || !userData.data) return;
    userData.data.settings = { ...DEFAULT_SETTINGS };
    userData.scheduleSave(0);
    toasts.success("Settings reset.");
  }
</script>

<Dialog
  open={ui.settingsOpen}
  title="Settings"
  wide
  onclose={() => (ui.settingsOpen = false)}
>
  <div class="settings">
    <section class="setting-section">
      <h3 class="section-title">Counter-Strike: Source</h3>
      <div class="setting-row">
        <div class="setting-info">
          <span class="setting-label">Export folder</span>
          <span class="setting-desc setting-path mono" title={settings.exportDir ?? ""}>
            {settings.exportDir ?? "Not set - will be detected or picked when exporting"}
          </span>
        </div>
        <div class="row">
          <button
            class={["btn btn-sm btn-ghost", { invisible: !settings.exportDir }]}
            disabled={!settings.exportDir}
            onclick={() => userData.updateSettings({ exportDir: null })}
          >
            Clear
          </button>
          <button class="btn btn-sm" onclick={chooseExportDir}>Change…</button>
          <button class="btn btn-sm" onclick={detectExportDir}>Detect</button>
        </div>
      </div>
    </section>

    <section class="setting-section">
      <h3 class="section-title">Appearance</h3>
      <div class="setting-row">
        <div class="setting-info">
          <span class="setting-label">Accent color</span>
          <span class="setting-desc">The highlight color used across the app.</span>
        </div>
        <div class="accent-swatches" role="radiogroup" aria-label="Accent color">
          {#each accents as [value, label, color] (value)}
            <button
              class={["accent-swatch", { active: settings.accent === value }]}
              style:--swatch={color}
              role="radio"
              aria-checked={settings.accent === value}
              aria-label={label}
              title={label}
              onclick={() => userData.updateSettings({ accent: value })}
            >
              {#if settings.accent === value}<Check size={13} strokeWidth={3} />{/if}
            </button>
          {/each}
        </div>
      </div>
      <div class="setting-row">
        <div class="setting-info">
          <span class="setting-label">Card size</span>
          <span class="setting-desc">How large skin cards render in the grids.</span>
        </div>
        <div class="segmented" role="radiogroup" aria-label="Card size">
          {#each [["normal", "Normal"], ["large", "Large"]] as const as [value, label] (value)}
            <button
              class={["segment", { active: settings.cardSize === value }]}
              role="radio"
              aria-checked={settings.cardSize === value}
              onclick={() => userData.updateSettings({ cardSize: value })}
            >
              {label}
            </button>
          {/each}
        </div>
      </div>
      <div class="setting-row">
        <div class="setting-info">
          <span class="setting-label">Show skin names</span>
          <span class="setting-desc">Display the name under each card.</span>
        </div>
        <label class="toggle">
          <input
            type="checkbox"
            checked={settings.showCardNames}
            onchange={(e) => userData.updateSettings({ showCardNames: e.currentTarget.checked })}
          />
          <span class="knob"></span>
        </label>
      </div>
      <div class="setting-row">
        <div class="setting-info">
          <span class="setting-label">Reduced motion</span>
          <span class="setting-desc">Disable transitions and animations.</span>
        </div>
        <label class="toggle">
          <input
            type="checkbox"
            checked={settings.reducedMotion}
            onchange={(e) => userData.updateSettings({ reducedMotion: e.currentTarget.checked })}
          />
          <span class="knob"></span>
        </label>
      </div>
    </section>

    <section class="setting-section">
      <h3 class="section-title">Export & safety</h3>
      <div class="setting-row">
        <div class="setting-info">
          <span class="setting-label">Confirm before exporting</span>
          <span class="setting-desc">Ask before copying files into the game folder.</span>
        </div>
        <label class="toggle">
          <input
            type="checkbox"
            checked={settings.confirmBeforeExport}
            onchange={(e) => userData.updateSettings({ confirmBeforeExport: e.currentTarget.checked })}
          />
          <span class="knob"></span>
        </label>
      </div>
      <div class="setting-row">
        <div class="setting-info">
          <span class="setting-label">Confirm before deleting</span>
          <span class="setting-desc">Ask for typed confirmation before deleting files from the custom folder.</span>
        </div>
        <label class="toggle">
          <input
            type="checkbox"
            checked={settings.confirmBeforeDelete}
            onchange={(e) => userData.updateSettings({ confirmBeforeDelete: e.currentTarget.checked })}
          />
          <span class="knob"></span>
        </label>
      </div>
      <div class="setting-row">
        <div class="setting-info">
          <span class="setting-label">Smart re-export</span>
          <span class="setting-desc">Only copy files that changed since the last export.</span>
        </div>
        <label class="toggle">
          <input
            type="checkbox"
            checked={settings.smartReExport}
            onchange={(e) => userData.updateSettings({ smartReExport: e.currentTarget.checked })}
          />
          <span class="knob"></span>
        </label>
      </div>
    </section>

    <section class="setting-section">
      <h3 class="section-title">Data</h3>
      <div class="setting-row">
        <div class="setting-info">
          <span class="setting-label">App data folder</span>
          <span class="setting-desc">Loadouts, settings and mod files live here.</span>
        </div>
        <button class="btn btn-sm" onclick={openDataFolder}>Open folder</button>
      </div>
      <div class="setting-row">
        <div class="setting-info">
          <span class="setting-label">Reset settings</span>
          <span class="setting-desc">Return everything to defaults. Loadouts are kept.</span>
        </div>
        <button class="btn btn-sm btn-danger" onclick={resetSettings}>Reset</button>
      </div>
    </section>

    <section class="setting-section about">
      <h3 class="section-title">About</h3>
      <p class="muted small">
        <strong>[CS:GO Mod] for CS:S - Skin Selector</strong> v{appVersion || "0.1.0"} ·
        unofficial community tool. Mod by TheZombieDon. Skin data & images from bymykel/CSGO-API.
        Not affiliated with Valve Corporation.
      </p>
      <p class="muted small">Built with ❤️ by <a href="https://github.com/mariomo16" target="_blank" rel="noopener noreferrer">mariomo16</a>.</p>
    </section>
  </div>
</Dialog>

<style>
  .settings {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .setting-section {
    display: flex;
    flex-direction: column;
    gap: 0;
    padding: 16px 18px;
    border: 0;
    border-radius: 20px;
    background: var(--surface-container);
  }
  .section-title {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--accent-strong);
    font-weight: 680;
    margin-bottom: 4px;
  }
  .setting-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 18px;
    padding: 12px 0;
    border-bottom: 1px solid var(--border-subtle);
  }
  .setting-row:last-child {
    border-bottom: 0;
    padding-bottom: 2px;
  }
  .section-title + .setting-row {
    padding-top: 8px;
  }
  .setting-info {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .setting-label {
    font-weight: 600;
    font-size: 13.5px;
    color: var(--text);
  }
  .setting-desc {
    font-size: 12px;
    line-height: 1.45;
    color: var(--text-3);
    max-width: 420px;
  }
  .setting-path {
    max-width: none;
    overflow-wrap: anywhere;
    font-size: 11px;
    color: var(--text-2);
  }
  .accent-swatches {
    display: flex;
    gap: 7px;
    flex-wrap: wrap;
    justify-content: flex-end;
    max-width: 220px;
  }
  .accent-swatch {
    width: 30px;
    height: 30px;
    border-radius: 50%;
    border: 0;
    padding: 0;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: #10131a;
    background: var(--swatch);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.3);
    transition:
      transform 0.16s var(--ease),
      box-shadow 0.16s var(--ease);
  }
  .accent-swatch:hover {
    transform: scale(1.1);
  }
  .accent-swatch.active {
    box-shadow:
      0 0 0 3px var(--surface-container),
      0 0 0 5px var(--swatch),
      inset 0 1px 0 rgba(255, 255, 255, 0.3);
  }
  .accent-swatch:focus-visible {
    outline: none;
    box-shadow:
      0 0 0 3px var(--surface-container),
      0 0 0 5px var(--swatch);
  }
  .accent-swatch :global(svg) {
    filter: drop-shadow(0 1px 1px rgba(255, 255, 255, 0.25));
  }
  .segmented {
    display: inline-flex;
    gap: 4px;
    padding: 4px;
    border-radius: 14px;
    background: var(--surface-container-low);
  }
  .segment {
    border: 0;
    background: transparent;
    color: var(--text-2);
    font-family: inherit;
    font-size: 12.5px;
    font-weight: 560;
    padding: 7px 16px;
    border-radius: 10px;
    cursor: pointer;
    transition:
      background 0.16s var(--ease),
      color 0.16s var(--ease);
  }
  .segment:hover {
    color: var(--text);
  }
  .segment.active {
    background: var(--surface-4);
    color: var(--text);
    font-weight: 650;
  }
  .segment:focus-visible {
    outline: none;
    box-shadow: var(--ring);
  }
  .toggle {
    position: relative;
    width: 44px;
    height: 24px;
    flex: none;
    cursor: pointer;
  }
  .toggle input {
    opacity: 0;
    width: 0;
    height: 0;
  }
  .knob {
    position: absolute;
    inset: 0;
    background: var(--surface-4);
    border: 1.5px solid var(--border-strong);
    border-radius: 999px;
    transition:
      background 0.18s var(--ease),
      border-color 0.18s var(--ease);
  }
  .knob::after {
    content: "";
    position: absolute;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: var(--text-2);
    top: 2.5px;
    left: 2.5px;
    transition:
      transform 0.2s var(--ease-out),
      background 0.2s var(--ease-out),
      width 0.2s var(--ease-out),
      height 0.2s var(--ease-out),
      top 0.2s var(--ease-out),
      left 0.2s var(--ease-out);
  }
  .toggle input:checked + .knob {
    background: var(--accent);
    border-color: var(--accent);
  }
  .toggle input:checked + .knob::after {
    width: 19px;
    height: 19px;
    top: 1px;
    left: 1px;
    transform: translateX(20px);
    background: var(--accent-contrast);
  }
  .toggle input:focus-visible + .knob {
    outline: none;
    box-shadow: var(--ring);
  }
  .about {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .about .section-title {
    margin-bottom: 2px;
  }
  .invisible {
    visibility: hidden;
  }
  .small {
    font-size: 12px;
    line-height: 1.55;
  }
</style>
