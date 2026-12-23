<script lang="ts">
  import { onMount } from "svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import type { UnlistenFn } from "@tauri-apps/api/event";
  import { Download, ExternalLink, FileArchive, FolderOpen } from "@lucide/svelte";
  import ProgressBar from "#lib/components/ProgressBar.svelte";
  import { onModExtractProgress, api } from "#lib/api";
  import { MOD_DOWNLOAD_URL } from "#lib/data/constants";
  import { catalog } from "#lib/stores/catalog.svelte";
  import { dialogs } from "#lib/stores/dialogs.svelte";
  import { toasts } from "#lib/stores/toasts.svelte";
  import type { ExtractProgress } from "#lib/types";
  import { formatBytes, percent } from "#lib/utils/format";

  // The archive expands to ~8.8 GB, so ~13 GB must be free while installing.
  const REQUIRED_FREE_BYTES = 13 * 1024 ** 3;

  let extractProgress = $state<ExtractProgress | null>(null);
  let working = $state(false);
  let freeBytes = $state<number | null>(null);
  let modDir = $state<string>("");
  let appDir = $state<string>("");

  const lowSpace = $derived(
    freeBytes !== null && freeBytes < REQUIRED_FREE_BYTES,
  );

  const zipName = $derived(
    catalog.status?.zipFound?.split(/[\\/]/).pop() ?? "",
  );

  const extractionPct = $derived(
    extractProgress
      ? extractProgress.bytesTotal > 0
        ? percent(extractProgress.bytesDone, extractProgress.bytesTotal)
        : percent(extractProgress.filesDone, extractProgress.filesTotal)
      : 0,
  );

  onMount(() => {
    let unlisten: UnlistenFn | null = null;
    onModExtractProgress((p) => {
      extractProgress = p;
    }).then((fn) => {
      unlisten = fn;
    });
    api.appInfo().then(async (info) => {
      modDir = catalog.status?.path ?? info.modsDir;
      appDir = info.baseDir;
      try {
        freeBytes = await api.diskFree(modDir);
      } catch {
        freeBytes = null;
      }
    });
    return () => unlisten?.();
  });

  async function openDownloadPage() {
    try {
      await api.openUrl(MOD_DOWNLOAD_URL);
    } catch (err) {
      toasts.error(String(err));
    }
  }

  async function pickZip() {
    const picked = await open({
      multiple: false,
      filters: [{ name: "Mod archive", extensions: ["zip"] }],
    });
    if (typeof picked === "string") await extractZip(picked);
  }

  async function extractFoundZip() {
    if (catalog.status?.zipFound) await extractZip(catalog.status.zipFound);
  }

  async function extractZip(zipPath: string) {
    if (working) return;
    working = true;
    extractProgress = null;
    try {
      await api.extractModZip(zipPath);
      const deleteZip = await dialogs.confirm({
        title: "Extraction complete",
        message:
          "The mod files were extracted successfully. Delete the downloaded zip now to free up several GB of disk space?",
        confirmLabel: "Delete zip",
        cancelLabel: "Keep zip",
      });
      if (deleteZip) {
        try {
          await api.deleteModZip(zipPath);
        } catch (err) {
          toasts.warning(`Could not delete the zip: ${err}`);
        }
      }
      toasts.success("Mod files ready.");
      await catalog.scan();
    } catch (err) {
      toasts.error(`Extraction failed: ${err}`);
    } finally {
      working = false;
      extractProgress = null;
    }
  }

  async function pickFolder() {
    const picked = await open({ directory: true, multiple: false });
    if (typeof picked !== "string") return;
    working = true;
    try {
      // Only remember the folder once it is verified to contain the mod files.
      await catalog.scan(picked);
      if (!catalog.catalog) return;
      await api.setModDir(picked);
      modDir = picked;
      toasts.success("Mod files loaded from folder.");
    } catch (err) {
      toasts.error(String(err));
    } finally {
      working = false;
    }
  }
</script>

<div class="setup-wrap">
  <div class="setup">
    <header class="hero">
      <div class="hero-logo-wrap">
        <img src="/icon.png" alt="" class="hero-logo" />
      </div>
      <span class="hero-eyebrow">CS:GO Mod for Counter-Strike: Source</span>
      <h1>Welcome to the CS:GO Mod Skin Selector</h1>
      <p class="muted">
        Your personal CS:GO skin loadout for Counter-Strike: Source.
      </p>
    </header>

    <section class="download card">
      <span class="download-icon" aria-hidden="true">
        <Download size={19} strokeWidth={2} />
      </span>
      <div class="download-main">
        <h3>Get the mod files</h3>
        <p class="muted small">
          Download the archive from the official share page, then select it below.
        </p>
        <div class="facts">
          <span class="chip">Zip · 3.6 GB</span>
          <span class="chip">Extracted · 8.8 GB</span>
          {#if freeBytes !== null}
            <span class={["chip", { "chip-warn": lowSpace }]}>
              {lowSpace ? "Low space" : "Drive free"} · {formatBytes(freeBytes)}
            </span>
          {:else}
            <span class="chip">Needs ~13 GB free</span>
          {/if}
        </div>
      </div>
      <button class="btn btn-outline" onclick={openDownloadPage}>
        <ExternalLink size={14} strokeWidth={2.25} aria-hidden="true" />
        Download
      </button>
    </section>

    <div class="pickers">
      <button class="pick" onclick={pickZip} disabled={working}>
        <span class="pick-icon"><FileArchive size={20} strokeWidth={2} /></span>
        <span class="pick-main">
          <span class="pick-title">Select zip</span>
          <span class="pick-sub">The downloaded archive - the app extracts it for you.</span>
        </span>
        <span class="pick-arrow">→</span>
      </button>
      <button class="pick" onclick={pickFolder} disabled={working}>
        <span class="pick-icon"><FolderOpen size={20} strokeWidth={2} /></span>
        <span class="pick-main">
          <span class="pick-title">Select folder</span>
          <span class="pick-sub">Already extracted mod files.</span>
        </span>
        <span class="pick-arrow">→</span>
      </button>
    </div>

    {#if catalog.status?.zipFound}
      <div class="found card">
        <span class="found-label subtle small">Found a mod zip nearby</span>
        <span class="found-name mono small ellipsis" title={catalog.status.zipFound}>
          {zipName}
        </span>
        <button class="btn btn-sm" onclick={extractFoundZip} disabled={working}>
          Extract
        </button>
      </div>
    {/if}

    {#if working}
      <div class="working card">
        {#if extractProgress}
          <ProgressBar
            value={extractProgress.bytesTotal > 0
              ? extractProgress.bytesDone
              : extractProgress.filesDone}
            max={extractProgress.bytesTotal > 0
              ? extractProgress.bytesTotal
              : extractProgress.filesTotal}
            label={extractProgress.currentFile || "Extracting mod files…"}
            detail={`${extractionPct}% · ${formatBytes(extractProgress.bytesDone)} / ${formatBytes(extractProgress.bytesTotal)}`}
          />
        {:else}
          <div class="row">
            <span class="spinner"></span>
            <span class="muted small">
              Working… this can take a few minutes for the full mod.
            </span>
          </div>
        {/if}
      </div>
    {/if}

    {#if catalog.error}
      <div class="error card">
        <strong>Could not load the mod files</strong>
        <p class="muted small">{catalog.error}</p>
      </div>
    {/if}

    <footer class="foot">
      <span class="ellipsis">
        App data: <span class="mono">{appDir || "not set"}</span>
      </span>
    </footer>
  </div>
</div>

<style>
  .setup-wrap {
    height: 100%;
    overflow-y: auto;
    display: flex;
    padding: 48px 24px 120px;
    background:
      radial-gradient(760px 460px at 50% -140px, var(--accent-container), transparent 72%),
      var(--bg);
  }
  .setup {
    width: 100%;
    max-width: 760px;
    margin: auto;
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  .hero {
    text-align: center;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    margin-bottom: 8px;
  }
  .hero-logo-wrap {
    padding: 5px;
    border-radius: 30px;
    margin-bottom: 6px;
    background: linear-gradient(160deg, var(--accent), transparent 72%);
    box-shadow: 0 24px 48px -16px rgba(0, 0, 0, 0.7);
  }
  .hero-logo {
    display: block;
    width: 84px;
    height: 84px;
    border-radius: 26px;
  }
  .hero-eyebrow {
    font-size: 11px;
    font-weight: 680;
    letter-spacing: 0.09em;
    text-transform: uppercase;
    color: var(--accent-strong);
  }
  .hero h1 {
    font-family: var(--font-display);
    font-size: clamp(28px, 3.4vw, 36px);
    letter-spacing: -0.035em;
    max-width: 600px;
    line-height: 1.12;
  }
  .hero p {
    max-width: 500px;
    font-size: 14px;
    line-height: 1.6;
  }

  .download {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 22px 24px;
    border-radius: 28px;
    background:
      radial-gradient(420px 200px at 0% 0%, var(--accent-container), transparent 72%),
      var(--surface-container);
    box-shadow: 0 0 0 1px var(--border-subtle);
  }
  .download-icon {
    width: 52px;
    height: 52px;
    border-radius: 18px;
    display: flex;
    align-items: center;
    justify-content: center;
    flex: none;
    color: var(--accent-strong);
    background: var(--accent-container);
  }
  .download-main {
    flex: 1;
    min-width: 0;
  }
  .download-main h3 {
    font-family: var(--font-display);
    font-size: 17px;
    font-weight: 650;
    letter-spacing: -0.02em;
    margin-bottom: 4px;
  }
  .facts {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    margin-top: 12px;
  }

  .pickers {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
    gap: 16px;
  }
  .pick {
    font-family: inherit;
    text-align: left;
    cursor: pointer;
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 22px;
    color: var(--text);
    background: var(--surface-container-low);
    border: 0;
    border-radius: 24px;
    box-shadow: 0 0 0 1px var(--border-subtle);
    transition:
      background 0.2s var(--ease),
      transform 0.2s var(--ease),
      box-shadow 0.2s var(--ease);
  }
  .pick:hover:not(:disabled) {
    background: var(--surface-container-high);
    transform: translateY(-2px);
    box-shadow:
      0 0 0 1px var(--border-subtle),
      0 18px 34px -22px rgba(0, 0, 0, 0.8);
  }
  .pick:focus-visible {
    outline: none;
    box-shadow: var(--ring);
  }
  .pick:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  .pick-icon {
    width: 48px;
    height: 48px;
    border-radius: 16px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    background: var(--accent-container);
    color: var(--accent-strong);
  }
  .pick-main {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
    flex: 1;
  }
  .pick-title {
    font-family: var(--font-display);
    font-weight: 650;
    font-size: 16px;
    letter-spacing: -0.015em;
  }
  .pick-sub {
    font-size: 13px;
    line-height: 1.5;
    color: var(--text-2);
  }
  .pick-arrow {
    color: var(--text-3);
    font-size: 18px;
    flex: none;
    transition:
      transform 0.2s var(--ease),
      color 0.2s var(--ease);
  }
  .pick:hover:not(:disabled) .pick-arrow {
    color: var(--accent-strong);
    transform: translateX(3px);
  }

  .found {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 16px;
    border-radius: 20px;
    background: var(--surface-container);
    box-shadow: 0 0 0 1px var(--border-subtle);
  }
  .found-label {
    flex: none;
  }
  .found-name {
    flex: 1;
    min-width: 0;
    color: var(--text-2);
  }

  .working {
    padding: 20px 24px;
    border-radius: 24px;
  }
  .error {
    padding: 18px 24px;
    border-radius: 24px;
    border: 0;
    background: var(--danger-soft);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--danger) 30%, transparent);
  }
  .error strong {
    font-size: 14px;
  }
  .small {
    font-size: 13px;
    line-height: 1.5;
  }

  .foot {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    color: var(--text-3);
    font-size: 11.5px;
    min-width: 0;
    margin-top: 10px;
  }
  @media (max-width: 560px) {
    .download {
      flex-wrap: wrap;
    }
  }
  .foot > span {
    min-width: 0;
  }
</style>
