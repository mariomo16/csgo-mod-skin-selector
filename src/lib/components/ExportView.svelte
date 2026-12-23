<script lang="ts">
  import { ArrowRight, CircleCheck, CircleX, FolderOpen, TriangleAlert } from "@lucide/svelte";
  import { onMount } from "svelte";
  import type { UnlistenFn } from "@tauri-apps/api/event";
  import { goto } from "$app/navigation";
  import { open } from "@tauri-apps/plugin-dialog";
  import Dialog from "#lib/components/Dialog.svelte";
  import ProgressBar from "#lib/components/ProgressBar.svelte";
  import { api, onExportProgress } from "#lib/api";
  import { catalog } from "#lib/stores/catalog.svelte";
  import { dialogs } from "#lib/stores/dialogs.svelte";
  import { pathFor } from "#lib/routes";
  import { selection } from "#lib/stores/selection.svelte";
  import { toasts } from "#lib/stores/toasts.svelte";
  import { ui } from "#lib/stores/ui.svelte";
  import { userData } from "#lib/stores/userData.svelte";
  import type { DiffResult, ExportProgress, ExportScan } from "#lib/types";
  import { formatBytes } from "#lib/utils/format";

  const exportDir = $derived(userData.settings.exportDir);
  let scan = $state<ExportScan | null>(null);
  let loadoutSize = $state<number | null>(null);
  let freeBytes = $state<number | null>(null);
  let cssInstalled = $state(false);
  let exporting = $state(false);
  let exportProgress = $state<ExportProgress | null>(null);
  let exportPhase = $state<"idle" | "running" | "success" | "error">("idle");
  let exportError = $state<string | null>(null);
  let exportedCount = $state(0);

  const completion = $derived(
    catalog.catalog
      ? selection.completion(catalog.catalog)
      : { filled: 0, total: 0, missing: [], complete: false },
  );
  const filePaths = $derived(catalog.catalog ? selection.selectedFilePaths(catalog.catalog) : []);
  let exportDiff = $state<DiffResult | null>(null);

  $effect(() => {
    const dir = exportDir;
    const paths = filePaths;
    const manifest = scan?.manifest;
    if (!dir || !manifest) {
      exportDiff = null;
      return;
    }
    let cancelled = false;
    exportDiff = null;
    void api
      .smartExportDiff(paths, dir)
      .then((diff) => {
        if (!cancelled) exportDiff = diff;
      })
      .catch(() => {
        if (!cancelled) exportDiff = null;
      });
    return () => {
      cancelled = true;
    };
  });

  const upToDate = $derived(
    filePaths.length > 0 && exportDiff !== null && exportDiff.changed.length === 0,
  );
  const exportedSize = $derived(scan?.files.reduce((sum, f) => sum + f.size, 0) ?? 0);
  const otherFiles = $derived(scan?.files.filter((f) => !f.isOurs).length ?? 0);

  onMount(() => {
    let unlisten: UnlistenFn | null = null;
    onExportProgress((p) => {
      exportProgress = p;
    }).then((fn) => {
      unlisten = fn;
    });
    void init();
    return () => unlisten?.();
  });

  // Keep the folder scan in sync with the export folder setting.
  $effect(() => {
    const dir = exportDir;
    if (!dir) {
      scan = null;
      loadoutSize = null;
      freeBytes = null;
      return;
    }
    void refresh();
  });

  async function init() {
    cssInstalled = await api.checkCssInstalled().catch(() => false);
    if (!userData.settings.exportDir) {
      const detected = await api.detectCssCustom().catch(() => null);
      if (detected) userData.updateSettings({ exportDir: detected });
    }
  }

  async function refresh() {
    if (!exportDir) return;
    try {
      scan = await api.scanExportFolder(exportDir);
      loadoutSize = await api.fileSizes(filePaths);
      freeBytes = await api.diskFree(exportDir);
    } catch (err) {
      toasts.error(String(err));
    }
  }

  async function chooseFolder() {
    const picked = await open({ directory: true, multiple: false });
    if (typeof picked !== "string") return;
    const validation = await api.validateExportPath(picked);
    if (!validation.valid) {
      toasts.error(validation.message);
      return;
    }
    userData.updateSettings({ exportDir: picked });
    toasts.success("Export folder set.");
  }

  async function detectFolder() {
    const detected = await api.detectCssCustom().catch(() => null);
    if (!detected) {
      toasts.warning("Counter-Strike: Source was not found. Pick the folder manually.");
      return;
    }
    userData.updateSettings({ exportDir: detected });
    toasts.success("CS:S folder detected.");
  }

  async function ensureExportDir(): Promise<string | null> {
    if (exportDir) return exportDir;
    const detected = await api.detectCssCustom().catch(() => null);
    if (detected) {
      userData.updateSettings({ exportDir: detected });
      return detected;
    }
    await chooseFolder();
    return exportDir;
  }

  async function exportNow() {
    if (!catalog.catalog || !completion.complete || exporting) return;
    const dir = await ensureExportDir();
    if (!dir) {
      toasts.warning("Choose your CS:S custom folder first.");
      return;
    }
    const validation = await api.validateExportPath(dir);
    if (!validation.valid) {
      toasts.error(validation.message);
      return;
    }

    const paths = selection.selectedFilePaths(catalog.catalog);
    const targetScan = await api.scanExportFolder(dir).catch(() => null);

    let diff: DiffResult | null = null;
    if (userData.settings.smartReExport && targetScan?.manifest) {
      diff = await api.smartExportDiff(paths, dir);
    }
    const pathsToExport = diff ? diff.changed : paths;
    const removed = diff?.removed ?? [];
    const skipped = paths.length - pathsToExport.length;

    if (pathsToExport.length === 0 && removed.length === 0) {
      toasts.success("Everything is already up to date - nothing to re-export.");
      return;
    }

    const size = await api.fileSizes(pathsToExport);
    const space = await api.diskFree(dir);

    if (pathsToExport.length > 0 && space < size + 1024 ** 3) {
      const proceed = await dialogs.confirm({
        title: "Low disk space",
        message: `The export needs ${formatBytes(size)} but only ${formatBytes(space)} is free on the target drive.`,
        warn: "Exporting may fail halfway. Free some space first if possible.",
        confirmLabel: "Export anyway",
        danger: true,
      });
      if (!proceed) return;
    }

    if (pathsToExport.length > 0 && targetScan && targetScan.files.length > 0) {
      const others = targetScan.files.filter((f) => !f.isOurs);
      const proceed = await dialogs.confirm({
        title: "Files already in the export folder",
        message: `${targetScan.files.length} file(s) already exist${others.length > 0 ? ` (${others.length} not placed by this app)` : ""}. Exporting will overwrite files with the same name.`,
        warn:
          others.length > 0
            ? "Files from other mods could conflict with this mod. Back them up if you care about them."
            : undefined,
        confirmLabel: "Continue",
      });
      if (!proceed) return;
    }

    if (pathsToExport.length > 0 && userData.settings.confirmBeforeExport) {
      const notes = [
        skipped > 0 ? `${skipped} unchanged file(s) will be skipped.` : "",
        removed.length > 0 ? `${removed.length} outdated file(s) will be removed.` : "",
      ]
        .filter(Boolean)
        .join(" ");
      const proceed = await dialogs.confirm({
        title: "Export loadout?",
        message: `${pathsToExport.length} file(s) (${formatBytes(size)}) will be copied into the CS:S custom folder.${notes ? ` ${notes}` : ""}`,
        confirmLabel: "Export now",
      });
      if (!proceed) return;
    }

    exporting = true;
    exportPhase = "running";
    exportProgress = null;
    exportError = null;
    try {
      if (removed.length > 0) {
        await api.deleteExportFiles(dir, removed).catch(() => null);
      }
      if (pathsToExport.length === 0) {
        toasts.success("Loadout updated (only removals were needed).");
        exportPhase = "success";
        exportedCount = 0;
        exporting = false;
        await refresh();
        return;
      }
      if (skipped > 0) {
        toasts.push(`Smart re-export: only ${pathsToExport.length} file(s) changed.`, "info");
      }

      const result = await api.exportFiles(pathsToExport, dir);
      exportedCount = result.count;
      exportPhase = "success";
      userData.rememberExportDir(dir);
      userData.saveSession(selection.toSnapshot(selection.activeLoadoutName ?? undefined));
      toasts.success(`${result.count} file(s) exported.`);
      await refresh();
    } catch (err) {
      exportPhase = "error";
      exportError = String(err);
    } finally {
      exporting = false;
    }
  }

  async function playCss() {
    try {
      const running = await api.checkCssRunning();
      if (running) toasts.warning("Counter-Strike: Source is already running.");
      await api.launchCss();
      toasts.success("Launching CS:S via Steam…");
    } catch (err) {
      toasts.error(String(err));
    }
  }

  async function openExportFolder() {
    if (!exportDir) return;
    try {
      await api.openPath(scan?.targetDir ?? exportDir);
    } catch (err) {
      toasts.error(String(err));
    }
  }
</script>

<div class="view">
  {#if !completion.complete}
    <section class="card banner-warn">
      <div class="row">
        <span class="banner-icon"><TriangleAlert size={17} /></span>
        <div>
          <strong>Your loadout is not complete yet.</strong>
          <p class="secondary small">
            Missing: {completion.missing.slice(0, 5).join(", ")}{completion.missing.length > 5
              ? ` and ${completion.missing.length - 5} more`
              : ""}
          </p>
        </div>
      </div>
    </section>
  {/if}

  <div class="export-grid">
    <div class="main-col">
      <section class="card folder-card">
        <h3 class="block-title">Export folder</h3>
        <div class="path-row">
          <span class="path-icon"><FolderOpen size={15} /></span>
          <span class="mono small ellipsis" title={exportDir ?? ""}>
            {exportDir ?? "No folder selected yet"}
          </span>
        </div>
        <div class="row wrap">
          <button class="btn btn-sm" onclick={chooseFolder}>Choose folder…</button>
          <button class="btn btn-sm" onclick={detectFolder}>Auto-detect CS:S</button>
          {#if exportDir}
            <button class="btn btn-sm btn-ghost" onclick={openExportFolder}>Open folder</button>
          {/if}
        </div>
      </section>

      <section class="card export-hero">
        <header class="hero-head">
          <div class="hero-titles">
            <h3 class="hero-title">Export loadout</h3>
            <p class="muted small">Copy your selected mod files into the CS:S custom folder.</p>
          </div>
          {#if selection.activeLoadoutName}
            <span class="chip chip-accent">{selection.activeLoadoutName}</span>
          {:else}
            <span class="chip chip-warn">Loadout not saved</span>
          {/if}
        </header>

        <div class="stat-grid">
          <div class="stat">
            <span class="stat-label">Loadout size</span>
            <span class="stat-value">{loadoutSize !== null ? formatBytes(loadoutSize) : "…"}</span>
          </div>
          <div class="stat">
            <span class="stat-label">Free on target drive</span>
            <span class="stat-value">{freeBytes !== null ? formatBytes(freeBytes) : "…"}</span>
          </div>
          <div class="stat">
            <span class="stat-label">In custom folder</span>
            <span class="stat-value">
              {#if scan?.manifest}
                {scan.files.length} files
              {:else}
                nothing yet
              {/if}
            </span>
          </div>
        </div>

        <div class="hero-actions">
          <button
            class="btn btn-primary btn-lg export-cta"
            disabled={!completion.complete || exporting || upToDate}
            onclick={exportNow}
          >
            <ArrowRight size={13} strokeWidth={2.5} />
            Export loadout
          </button>
          {#if userData.lastExportDir && userData.lastExportDir !== exportDir}
            <button
              class="btn btn-outline"
              disabled={!completion.complete || exporting}
              onclick={() => {
                userData.updateSettings({ exportDir: userData.lastExportDir });
                void exportNow();
              }}
            >
              Re-export to last folder
            </button>
          {/if}
          {#if cssInstalled}
            <button class="btn btn-outline" onclick={playCss}>
              <ArrowRight size={13} strokeWidth={2.5} />
              Play CS:S
            </button>
          {/if}
          {#if upToDate}
            <span class="export-note ok small">No changes since your last export.</span>
          {:else if exportDiff}
            <span class="export-note warn small">Differs from loadout.</span>
          {/if}
        </div>
      </section>
    </div>

    <aside class="side-col">
      <section class="card side-card">
        <h3 class="block-title">Custom folder</h3>
        <div class="custom-size">
          <span class="custom-size-value">{formatBytes(exportedSize)}</span>
          <span class="subtle small">exported · {scan?.files.length ?? 0} files</span>
        </div>
        {#if otherFiles > 0}
          <p class="warn-text small">{otherFiles} file(s) come from other sources.</p>
        {:else}
          <p class="subtle small">
            {exportedSize > 0
              ? "Everything in the folder was placed by this app."
              : "Nothing exported yet."}
          </p>
        {/if}
        <div class="side-actions">
          <button
            class="btn btn-sm"
            onclick={() => (ui.customFolderOpen = true)}
            disabled={!exportDir}
          >
            Manage custom folder
          </button>
          <button class="btn btn-sm btn-ghost" onclick={() => goto(pathFor.loadouts())}>
            Save / share loadout
          </button>
        </div>
      </section>
    </aside>
  </div>
</div>

<Dialog
  open={exportPhase !== "idle"}
  title={exportPhase === "running" ? "Exporting…" : exportPhase === "success" ? "Export complete" : "Export failed"}
  onclose={() => {
    if (!exporting) exportPhase = "idle";
  }}
>
  {#if exportPhase === "running"}
    <div class="col">
      <ProgressBar
        value={exportProgress?.current ?? 0}
        max={exportProgress?.total ?? 1}
        label={exportProgress?.file ?? "Preparing files…"}
        detail={`${exportProgress?.current ?? 0} / ${exportProgress?.total ?? 0}`}
      />
      <p class="muted small">Copying mod files into your CS:S custom folder. Please wait…</p>
    </div>
  {:else if exportPhase === "success"}
    <div class="col">
      <p class="success-line"><CircleCheck size={15} /> {exportedCount} file(s) exported successfully.</p>
      <p class="muted small">Your loadout is ready in the game.</p>
      <div class="row wrap">
        {#if cssInstalled}
          <button class="btn btn-primary" onclick={playCss}>
            <ArrowRight size={13} strokeWidth={2.5} />
            Play CS:S
          </button>
        {/if}
        <button class="btn" onclick={openExportFolder}>Open folder</button>
        <button class="btn btn-ghost" onclick={() => (exportPhase = "idle")}>Close</button>
      </div>
    </div>
  {:else if exportPhase === "error"}
    <div class="col">
      <p class="error-line"><CircleX size={15} /> Export failed</p>
      <p class="muted small">{exportError}</p>
      <div class="row">
        <button class="btn" onclick={() => (exportPhase = "idle")}>Close</button>
        <button class="btn btn-primary" onclick={exportNow}>Retry</button>
      </div>
    </div>
  {/if}
</Dialog>

<style>
  .view {
    display: flex;
    flex-direction: column;
    gap: 20px;
    padding-bottom: 40px;
  }
  .banner-warn {
    padding: 16px 20px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    border: 0;
    border-radius: 22px;
    background: var(--warn-soft);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--warn) 24%, transparent);
  }
  .banner-warn .row {
    align-items: center;
    gap: 14px;
  }
  .banner-warn strong {
    font-size: 14px;
  }
  .banner-icon {
    width: 42px;
    height: 42px;
    border-radius: 14px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    color: var(--warn);
    background: color-mix(in srgb, var(--warn) 15%, transparent);
  }
  .secondary {
    color: var(--text-2);
  }
  .export-grid {
    display: grid;
    grid-template-columns: minmax(0, 1.55fr) minmax(0, 1fr);
    gap: 20px;
    align-items: start;
  }
  @media (max-width: 1080px) {
    .export-grid {
      grid-template-columns: 1fr;
    }
  }
  .main-col,
  .side-col {
    display: flex;
    flex-direction: column;
    gap: 20px;
    min-width: 0;
  }
  .folder-card,
  .side-card {
    padding: 24px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .block-title {
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--text-2);
    font-weight: 680;
  }
  .path-row {
    background: var(--surface-container);
    border: 0;
    border-radius: 16px;
    padding: 12px 16px;
    min-height: 46px;
    display: flex;
    align-items: center;
    gap: 11px;
  }
  .path-icon {
    display: inline-flex;
    flex: none;
    color: var(--accent-strong);
  }
  .export-hero {
    position: relative;
    overflow: hidden;
    padding: 30px;
    display: flex;
    flex-direction: column;
    gap: 24px;
    border: 0;
    border-radius: 28px;
    background:
      radial-gradient(560px 280px at 100% 0%, var(--accent-container), transparent 68%),
      var(--surface-container);
    box-shadow: 0 0 0 1px var(--border-subtle);
  }
  .hero-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 14px;
    flex-wrap: wrap;
  }
  .hero-titles {
    display: flex;
    flex-direction: column;
    gap: 5px;
    min-width: 0;
  }
  .hero-title {
    font-family: var(--font-display);
    font-size: 24px;
    font-weight: 680;
    letter-spacing: -0.03em;
  }
  .stat-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: 12px;
  }
  .stat {
    background: var(--surface-container-high);
    border: 0;
    border-radius: 18px;
    padding: 14px 16px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }
  .stat-label {
    font-size: 10.5px;
    font-weight: 650;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--text-3);
  }
  .stat-value {
    font-family: var(--font-display);
    font-size: 20px;
    font-weight: 680;
    letter-spacing: -0.02em;
    font-variant-numeric: tabular-nums;
    color: var(--text);
  }
  .hero-actions {
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
    align-items: center;
  }
  .export-cta {
    min-width: 220px;
  }
  .export-note {
    margin-left: auto;
    font-weight: 550;
  }
  .export-note.ok {
    color: var(--success);
  }
  .export-note.warn {
    color: var(--warn);
  }
  .custom-size {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .custom-size-value {
    font-family: var(--font-display);
    font-size: 36px;
    font-weight: 700;
    letter-spacing: -0.035em;
    line-height: 1.05;
    font-variant-numeric: tabular-nums;
    color: var(--accent-strong);
  }
  .side-actions {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-top: 4px;
  }
  .side-actions .btn {
    justify-content: flex-start;
  }
  .small {
    font-size: 12.5px;
  }
  .warn-text {
    color: var(--warn);
  }
  .success-line {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--success);
    font-weight: 600;
  }
  .error-line {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--danger);
    font-weight: 600;
  }
</style>
