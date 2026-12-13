<script lang="ts">
  import { onMount } from "svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import type { UnlistenFn } from "@tauri-apps/api/event";
  import arrowDownTrayIcon from "#lib/assets/icons/arrow-down-tray.svg";
  import arrowTopRightIcon from "#lib/assets/icons/arrow-top-right-on-square.svg";
  import ProgressBar from "#lib/components/ProgressBar.svelte";
  import { onModExtractProgress, api } from "#lib/api";
  import { MOD_DOWNLOAD_URL } from "#lib/data/constants";
  import { catalog } from "#lib/stores/catalog.svelte";
  import { dialogs } from "#lib/stores/dialogs.svelte";
  import { toasts } from "#lib/stores/toasts.svelte";
  import { userData } from "#lib/stores/userData.svelte";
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
        const space = await api.diskFree(modDir);
        freeBytes = space.freeBytes;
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
      if (userData.data) userData.data.modDir = picked;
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
      <img src="/icon.png" alt="" class="hero-logo" />
      <h1>Welcome to the CS:GO Mod Skin Selector</h1>
      <p class="muted">
        Your personal CS:GO skin loadout for Counter-Strike: Source.
      </p>
    </header>

    <section class="download card">
      <span class="download-icon" aria-hidden="true">
        <span
          class="download-glyph"
          style:--icon-url={`url("${arrowDownTrayIcon}")`}
        ></span>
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
            <span class="chip" class:chip-warn={lowSpace}>
              {lowSpace ? "Low space" : "Drive free"} · {formatBytes(freeBytes)}
            </span>
          {:else}
            <span class="chip">Needs ~13 GB free</span>
          {/if}
        </div>
      </div>
      <button class="btn btn-outline" onclick={openDownloadPage}>
        <span
          class="download-arrow"
          style:--icon-url={`url("${arrowTopRightIcon}")`}
          aria-hidden="true"
        ></span>
        Download
      </button>
    </section>

    <div class="pickers">
      <button class="pick" onclick={pickZip} disabled={working}>
        <span class="pick-title">📦 Select zip</span>
        <span class="pick-sub">The downloaded archive - the app extracts it for you.</span>
      </button>
      <button class="pick" onclick={pickFolder} disabled={working}>
        <span class="pick-title">📁 Select folder</span>
        <span class="pick-sub">Already extracted mod files.</span>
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
    padding: 40px 24px 120px;
    background:
      radial-gradient(560px 360px at 50% -80px, var(--accent-soft), transparent 70%),
      radial-gradient(720px 420px at 50% 115%, rgba(77, 159, 255, 0.06), transparent 70%);
  }
  .setup {
    width: 100%;
    max-width: 700px;
    margin: auto;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .hero {
    text-align: center;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    margin-bottom: 4px;
  }
  .hero-logo {
    width: 76px;
    height: 76px;
    border-radius: 18px;
    box-shadow: var(--shadow);
  }
  .hero h1 {
    font-size: 26px;
  }
  .hero p {
    max-width: 480px;
    font-size: 13.5px;
  }

  .download {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 16px 18px;
    background:
      linear-gradient(120deg, var(--accent-soft), transparent 45%),
      var(--surface);
    border-color: color-mix(in srgb, var(--accent) 28%, var(--border));
  }
  .download-icon {
    width: 42px;
    height: 42px;
    border-radius: 12px;
    display: flex;
    align-items: center;
    justify-content: center;
    flex: none;
    color: var(--accent-strong);
    background: var(--accent-soft);
    border: 1px solid color-mix(in srgb, var(--accent) 40%, transparent);
  }
  .download-main {
    flex: 1;
    min-width: 0;
  }
  .download-main h3 {
    margin-bottom: 1px;
  }
  .facts {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    margin-top: 9px;
  }
  .download-arrow,
  .download-glyph {
    background-color: currentColor;
    -webkit-mask: var(--icon-url) center / contain no-repeat;
    mask: var(--icon-url) center / contain no-repeat;
  }
  .download-arrow {
    width: 14px;
    height: 14px;
    flex: none;
  }
  .download-glyph {
    width: 19px;
    height: 19px;
  }

  .pickers {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
    gap: 12px;
  }
  .pick {
    font-family: inherit;
    text-align: left;
    cursor: pointer;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 5px;
    padding: 18px;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    transition:
      background 0.15s ease,
      border-color 0.15s ease
  }
  .pick:hover:not(:disabled) {
    background: var(--surface-2);
    border-color: color-mix(in srgb, var(--accent) 55%, transparent);
  }
  .pick:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  .pick:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  .pick-title {
    font-weight: 650;
    font-size: 14px;
  }
  .pick-sub {
    font-size: 12px;
    color: var(--text-3);
  }

  .found {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 9px 12px;
  }
  .found-label {
    flex: none;
  }
  .found-name {
    flex: 1;
    min-width: 0;
  }

  .working {
    padding: 16px 18px;
  }
  .error {
    padding: 14px 18px;
    border-color: color-mix(in srgb, var(--danger) 45%, transparent);
    background: var(--danger-soft);
  }
  .small {
    font-size: 12px;
  }

  .foot {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    color: var(--text-3);
    font-size: 11.5px;
    min-width: 0;
    margin-top: 12px;
  }
  .foot > span {
    min-width: 0;
  }
</style>
