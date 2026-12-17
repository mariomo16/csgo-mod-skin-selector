<script lang="ts">
  import { ArrowRight, CircleCheck, CircleX, TriangleAlert } from "@lucide/svelte";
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
  import type { DiffResult, ExportProgress, ExportScan, SizeInfo } from "#lib/types";
  import { formatBytes, formatRelative } from "#lib/utils/format";
  import { fileName } from "#lib/utils/names";

  const exportDir = $derived(userData.settings.exportDir);
  let scan = $state<ExportScan | null>(null);
  let loadoutSize = $state<SizeInfo | null>(null);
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

  const currentNames = $derived(new Set(filePaths.map(fileName)));
  const manifestNames = $derived(new Set(scan?.manifest?.files ?? []));
  const matchesExport = $derived(
    !!scan?.manifest &&
      currentNames.size === manifestNames.size &&
      [...currentNames].every((n) => manifestNames.has(n)),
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
      const space = await api.diskFree(exportDir);
      freeBytes = space.freeBytes;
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

    if (pathsToExport.length > 0 && space.freeBytes < size.bytes + 1024 ** 3) {
      const proceed = await dialogs.confirm({
        title: "Low disk space",
        message: `The export needs ${formatBytes(size.bytes)} but only ${formatBytes(space.freeBytes)} is free on the target drive.`,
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
        message: `${targetScan.files.length} file(s) already exist (${others.length} not placed by this app). Exporting will overwrite files with the same name.`,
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
        message: `${pathsToExport.length} file(s) (${formatBytes(size.bytes)}) will be copied into the CS:S custom folder.${notes ? ` ${notes}` : ""}`,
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
      userData.recordExport({
        id: `exp-${Date.now()}`,
        timestamp: Date.now(),
        loadoutName: selection.activeLoadoutName ?? "Unnamed loadout",
        exportDir: dir,
        fileCount: result.count,
      });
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
        <span class="banner-icon"><TriangleAlert size={18} /></span>
        <div>
          <strong>Your loadout is not complete yet.</strong>
          <p class="muted small">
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
            <span class="stat-value">{loadoutSize ? formatBytes(loadoutSize.bytes) : "…"}</span>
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
            {#if scan?.manifest}
              <span class="stat-status" class:ok={matchesExport}>
                {matchesExport ? "up to date" : "differs from loadout"}
              </span>
            {/if}
          </div>
        </div>

        <div class="hero-actions">
          <button
            class="btn btn-primary btn-lg export-cta"
            disabled={!completion.complete || exporting}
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

      <section class="card side-card">
        <h3 class="block-title">Export history</h3>
        {#if userData.exportHistory.length > 0}
          <ul class="history">
            {#each userData.exportHistory.slice(0, 6) as entry (entry.id)}
              <li>
                <span class="history-dot"></span>
                <div class="history-main">
                  <span class="history-name ellipsis">{entry.loadoutName}</span>
                  <span class="subtle tiny">
                    {formatRelative(entry.timestamp)} · {entry.fileCount} files
                  </span>
                </div>
              </li>
            {/each}
          </ul>
        {:else}
          <p class="muted small">No exports yet.</p>
        {/if}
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
    gap: 14px;
    padding-bottom: 30px;
  }
  .banner-warn {
    padding: 14px 16px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    border-color: color-mix(in srgb, var(--warn) 45%, transparent);
    background: var(--warn-soft);
  }
  .banner-icon {
    display: inline-flex;
    color: var(--warn);
  }
  .export-grid {
    display: grid;
    grid-template-columns: minmax(0, 1.5fr) minmax(0, 1fr);
    gap: 12px;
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
    gap: 12px;
    min-width: 0;
  }
  .folder-card,
  .side-card {
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .block-title {
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--text-3);
    font-weight: 650;
  }
  .path-row {
    background: var(--bg-elev);
    border: 1px solid var(--border);
    border-radius: 7px;
    padding: 8px 10px;
    min-height: 34px;
    display: flex;
    align-items: center;
  }
  .export-hero {
    padding: 18px;
    display: flex;
    flex-direction: column;
    gap: 16px;
    background:
      radial-gradient(ellipse at 100% 0%, var(--accent-soft), transparent 55%),
      var(--surface);
  }
  .hero-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }
  .hero-titles {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }
  .hero-title {
    font-size: 16px;
    font-weight: 650;
  }
  .stat-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(140px, 1fr));
    gap: 8px;
  }
  .stat {
    background: var(--bg-elev);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 10px 12px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .stat-label {
    font-size: 10.5px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-3);
  }
  .stat-value {
    font-size: 15px;
    font-weight: 650;
    font-variant-numeric: tabular-nums;
  }
  .stat-status {
    font-size: 11px;
    color: var(--warn);
  }
  .stat-status.ok {
    color: var(--success);
  }
  .hero-actions {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    align-items: center;
  }
  .export-cta {
    min-width: 200px;
  }
  .custom-size {
    display: flex;
    align-items: baseline;
    gap: 8px;
  }
  .custom-size-value {
    font-size: 22px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }
  .side-actions {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .side-actions .btn {
    justify-content: flex-start;
  }
  .small {
    font-size: 12px;
  }
  .tiny {
    font-size: 11px;
  }
  .warn-text {
    color: var(--warn);
  }
  .history {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .history li {
    display: flex;
    align-items: flex-start;
    gap: 9px;
    padding: 7px 2px;
    border-bottom: 1px solid var(--border);
  }
  .history li:last-child {
    border-bottom: 0;
  }
  .history-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--success);
    flex: none;
    margin-top: 6px;
  }
  .history-main {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .history-name {
    font-size: 12.5px;
    font-weight: 600;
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
