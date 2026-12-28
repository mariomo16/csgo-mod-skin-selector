<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { open } from "@tauri-apps/plugin-dialog";
  import Dialog from "#lib/components/Dialog.svelte";
  import { api } from "#lib/api";
  import { GITHUB_LATEST_RELEASE_URL } from "#lib/data/constants";
  import { dialogs } from "#lib/stores/dialogs.svelte";
  import { toasts } from "#lib/stores/toasts.svelte";
  import { ui } from "#lib/stores/ui.svelte";
  import { DEFAULT_SETTINGS, userData } from "#lib/stores/userData.svelte";

  const accents = [
    ["orange", "Orange (default)", "#f08a24"],
    ["blue", "Blue", "#4d9fff"],
    ["green", "Green", "#3ecf8e"],
    ["purple", "Purple", "#a78bfa"],
    ["red", "Red", "#f0565e"],
    ["gold", "Gold", "#d9a441"],
    ["pink", "Pink", "#f472b6"],
    ["teal", "Teal", "#2dd4bf"],
  ] as const;

  const cardSizes = [
    ["normal", "Normal"],
    ["large", "Large"],
  ] as const;

  const settings = $derived(userData.settings);
  let appVersion = $state("");
  let latestVersion = $state<string | null>(null);
  let latestReleaseUrl = $state<string | null>(null);
  let latestVersionFetched = false;

  const updateAvailable = $derived(
    latestVersion !== null && appVersion !== "" && !isSameVersion(appVersion, latestVersion),
  );

  $effect(() => {
    if (!appVersion) {
      api.appInfo().then((info) => (appVersion = info.version)).catch(() => {});
    }
    if (!latestVersionFetched) {
      latestVersionFetched = true;
      void checkForUpdates();
    }
  });

  async function checkForUpdates() {
    try {
      const res = await fetch(GITHUB_LATEST_RELEASE_URL);
      if (!res.ok) return;
      const data = (await res.json()) as { tag_name?: unknown; html_url?: unknown };
      if (typeof data.tag_name === "string" && data.tag_name) {
        latestVersion = data.tag_name.replace(/^v/, "");
      }
      if (typeof data.html_url === "string" && data.html_url) {
        latestReleaseUrl = data.html_url;
      }
    } catch {
      // Network or parse failure: keep previous result.
    }
  }

  function openLatestRelease() {
    const url =
      latestReleaseUrl ??
      "https://github.com/mariomo16/csgo-mod-skin-selector/releases/latest";
    invoke("open_url_cmd", { url }).catch(console.error);
  }

  function versionNumbers(version: string): number[] {
    return version
      .trim()
      .replace(/^v/i, "")
      .split(".")
      .map((part) => parseInt(part, 10) || 0);
  }

  function isSameVersion(a: string, b: string): boolean {
    const pa = versionNumbers(a);
    const pb = versionNumbers(b);
    for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
      if ((pa[i] ?? 0) !== (pb[i] ?? 0)) return false;
    }
    return true;
  }

  function openLink(event: MouseEvent) {
    event.preventDefault();
    const { href } = event.currentTarget as HTMLAnchorElement;
    invoke("open_url_cmd", { url: href }).catch(console.error);
  }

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
        <div class="swatches" role="group" aria-label="Accent color">
          {#each accents as [value, label, color] (value)}
            <button
              type="button"
              class={["swatch", { active: settings.accent === value }]}
              style={`--swatch: ${color}`}
              title={label}
              aria-label={label}
              aria-pressed={settings.accent === value}
              onclick={() => userData.updateSettings({ accent: value })}
            ></button>
          {/each}
        </div>
      </div>
      <div class="setting-row">
        <div class="setting-info">
          <span class="setting-label">Card size</span>
          <span class="setting-desc">How large skin cards render in the grids.</span>
        </div>
        <div class="segmented" role="group" aria-label="Card size">
          {#each cardSizes as [value, label] (value)}
            <button
              type="button"
              class={["segment", { active: settings.cardSize === value }]}
              aria-pressed={settings.cardSize === value}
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
      <h3 class="section-title">About & Updates</h3>
      <p class="muted small">
        <strong>Skin Selector for CS:GO Mod</strong> by <a href="https://github.com/mariomo16" onclick={openLink}>mariomo16</a>.<br />
        Unofficial community tool. <a href="https://gamebanana.com/mods/217513" onclick={openLink}>[CS:GO Mod] for CS:S</a> by TheZombieDon. Skin data & images from <a href="https://github.com/ByMykel/CSGO-API" onclick={openLink}>ByMykel/CSGO-API</a>.<br />
        Not affiliated with Valve Corporation.
      </p>
      <div class="version-row">
        <div class="version-block">
          {#if appVersion}
            <p class="small">Version {appVersion}</p>
          {/if}
          {#if latestVersion !== null && appVersion}
            {#if isSameVersion(appVersion, latestVersion)}
              <p class="muted small">You're up to date</p>
            {:else}
              <p class="version-warning">Version {latestVersion} is available</p>
            {/if}
          {/if}
        </div>
        {#if updateAvailable}
          <button class="btn btn-sm" onclick={openLatestRelease}>Update</button>
        {/if}
      </div>
    </section>
  </div>
</Dialog>

<style>
  .settings {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  .setting-section {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .section-title {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--text-3);
    font-weight: 700;
    margin-bottom: 6px;
  }
  .setting-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 18px;
    padding: 10px 0;
    border-bottom: 1px solid var(--border);
  }
  .setting-row:last-child {
    border-bottom: 0;
  }
  .setting-info {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
  }
  .setting-label {
    font-weight: 600;
    font-size: 13px;
  }
  .setting-desc {
    font-size: 11.5px;
    color: var(--text-3);
    max-width: 400px;
  }
  .setting-path {
    max-width: none;
    overflow-wrap: anywhere;
  }
  .swatches {
    display: flex;
    flex: none;
    align-items: center;
    gap: 8px;
  }
  .swatch {
    position: relative;
    width: 24px;
    height: 24px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: var(--swatch);
    cursor: pointer;
    transition:
      transform 0.15s ease,
      box-shadow 0.15s ease;
  }
  .swatch:hover {
    transform: scale(1.1);
  }
  .swatch.active {
    box-shadow: 0 0 0 2px var(--surface), 0 0 0 4px var(--swatch);
  }
  .swatch.active::after {
    content: "";
    position: absolute;
    left: 8px;
    top: 4px;
    width: 5px;
    height: 10px;
    border: solid var(--accent-contrast);
    border-width: 0 2px 2px 0;
    transform: rotate(45deg);
  }
  .swatch:focus-visible {
    outline: 2px solid var(--text);
    outline-offset: 5px;
  }
  .segmented {
    display: inline-flex;
    flex: none;
    gap: 2px;
    padding: 3px;
    background: var(--bg-elev);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
  }
  .segment {
    border: 0;
    background: transparent;
    color: var(--text-2);
    font-family: inherit;
    font-size: 12px;
    font-weight: 600;
    padding: 5px 14px;
    border-radius: 5px;
    cursor: pointer;
    transition:
      background 0.15s ease,
      color 0.15s ease;
  }
  .segment:hover:not(.active) {
    background: var(--surface-2);
    color: var(--text);
  }
  .segment.active {
    background: var(--accent);
    color: var(--accent-contrast);
  }
  .segment:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  .toggle {
    position: relative;
    width: 38px;
    height: 21px;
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
    background: var(--surface-3);
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    transition: background 0.15s ease;
  }
  .knob::after {
    content: "";
    position: absolute;
    width: 15px;
    height: 15px;
    border-radius: 50%;
    background: var(--text-2);
    top: 2px;
    left: 2px;
    transition:
      transform 0.15s ease,
      background 0.15s ease;
  }
  .toggle input:checked + .knob {
    background: var(--accent);
    border-color: var(--accent);
  }
  .toggle input:checked + .knob::after {
    transform: translateX(17px);
    background: var(--accent-contrast);
  }
  .toggle input:focus-visible + .knob {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  .about {
    padding-top: 4px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .version-row {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
  }
  .version-block {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }
  .version-row > .btn {
    flex: none;
  }
  .version-warning {
    font-size: 12px;
    color: color-mix(in srgb, var(--danger) 70%, var(--text-3));
  }
  .invisible {
    visibility: hidden;
  }
  .small {
    font-size: 12px;
  }
</style>
