<script lang="ts">
  import { Archive, FolderOpen, Trash } from "@lucide/svelte";
  import Dialog from "#lib/components/Dialog.svelte";
  import { api } from "#lib/api";
  import { dialogs } from "#lib/stores/dialogs.svelte";
  import { toasts } from "#lib/stores/toasts.svelte";
  import { ui } from "#lib/stores/ui.svelte";
  import { userData } from "#lib/stores/userData.svelte";
  import type { ExportScan } from "#lib/types";
  import { formatBytes } from "#lib/utils/format";

  interface Props {
    exportDir: string | null;
  }
  let { exportDir }: Props = $props();

  let scan = $state<ExportScan | null>(null);
  let checked = $state<Set<string>>(new Set());
  let loading = $state(false);
  let busy = $state(false);

  $effect(() => {
    if (!ui.customFolderOpen || !exportDir) return;
    void refresh();
    const interval = setInterval(() => {
      if (!busy) void refresh(true);
    }, 1000);
    return () => clearInterval(interval);
  });

  async function refresh(silent = false) {
    if (!exportDir) return;
    if (!silent) loading = true;
    try {
      const next = await api.scanExportFolder(exportDir);
      if (JSON.stringify(next) !== JSON.stringify(scan)) {
        scan = next;
      }
      const names = new Set(next.files.map((f) => f.name));
      if ([...checked].some((name) => !names.has(name))) {
        checked = new Set([...checked].filter((name) => names.has(name)));
      }
    } catch (err) {
      if (!silent) toasts.error(String(err));
    } finally {
      if (!silent) loading = false;
    }
  }

  const fileEntries = $derived(scan?.files.filter((f) => !f.isDir) ?? []);
  const ourFiles = $derived(fileEntries.filter((f) => f.isOurs).map((f) => f.name) ?? []);
  const cacheFiles = $derived(
    fileEntries.filter((f) => f.isSoundCache).map((f) => f.name),
  );

  function setChecked(names: string[]) {
    checked = new Set(names);
  }

  function toggle(name: string) {
    const next = new Set(checked);
    if (next.has(name)) next.delete(name);
    else next.add(name);
    checked = next;
  }

  async function backupAll() {
    if (!exportDir) return;
    await backup(fileEntries.map((f) => f.name));
  }

  async function backupSelected() {
    await backup([...checked]);
  }

  async function backup(files: string[]) {
    if (!exportDir || files.length === 0) return;
    busy = true;
    try {
      const result = await api.backupExportFiles(exportDir, files, "backup");
      toasts.success(`Backed up ${result.count} file(s) to ${result.backupPath ?? ""}`);
      await refresh(true);
    } catch (err) {
      toasts.error(String(err));
    } finally {
      busy = false;
    }
  }

  async function deleteFiles(names: string[]) {
    if (!exportDir || names.length === 0) return;
    if (userData.settings.confirmBeforeDelete) {
      const confirmation = await dialogs.prompt({
        title: "Delete exported files",
        message: `${names.length} item(s) will be permanently deleted from the custom folder. Type DELETE (uppercase, no spaces) to confirm.`,
        placeholder: "DELETE",
        confirmLabel: "Delete files",
        requiredText: "DELETE",
      });
      if (confirmation === null) return;
      if (confirmation !== "DELETE") {
        toasts.error("Deletion cancelled: the confirmation text did not match.");
        return;
      }
    }
    busy = true;
    try {
      const result = await api.deleteExportFiles(exportDir, names);
      toasts.success(`Deleted ${result.deleted} item(s).`);
      checked = new Set();
      await refresh();
    } catch (err) {
      toasts.error(String(err));
    } finally {
      busy = false;
    }
  }

  async function deleteSelected() {
    await deleteFiles([...checked]);
  }

  async function deleteCache() {
    await deleteFiles(cacheFiles);
  }

  async function openFolder() {
    if (!exportDir) return;
    try {
      await api.openPath(scan?.targetDir ?? exportDir);
    } catch (err) {
      toasts.error(String(err));
    }
  }
</script>

<Dialog
  open={ui.customFolderOpen}
  title="Custom Folder Manager"
  subtitle={scan?.targetDir ?? exportDir ?? "No export folder selected"}
  wide
  onclose={() => (ui.customFolderOpen = false)}
>
  {#if !exportDir}
    <p class="muted">Pick an export folder first.</p>
  {:else}
    <div class="cfm-toolbar">
      <button class="btn btn-sm" onclick={() => setChecked(ourFiles)}>Select app files</button>
      <button class="btn btn-sm" onclick={() => setChecked((scan?.files ?? []).map((f) => f.name))}>
        Select all
      </button>
      <button class="btn btn-sm" onclick={() => setChecked([])}>Deselect all</button>
      <span class="spacer"></span>
      <button class="btn btn-sm" onclick={openFolder}>
        <FolderOpen size={13} strokeWidth={2.5} /> Open folder
      </button>
      <button class="btn btn-sm" onclick={backupSelected} disabled={busy || checked.size === 0}>
        <Archive size={13} strokeWidth={2.5} /> Backup selected
      </button>
      <button class="btn btn-sm" onclick={backupAll} disabled={busy || fileEntries.length === 0}>
        <Archive size={13} strokeWidth={2.5} /> Backup all
      </button>
      <button
        class="btn btn-sm btn-danger"
        onclick={deleteCache}
        disabled={busy || cacheFiles.length === 0}
        title="Delete the .vpk.sound.cache files generated by the game"
      >
        <Trash size={13} strokeWidth={2.5} />
        Delete cache
      </button>
      <button
        class="btn btn-sm btn-danger"
        onclick={deleteSelected}
        disabled={busy || checked.size === 0}
      >
        <Trash size={13} strokeWidth={2.5} />
        Delete selected
      </button>
    </div>

    {#if loading}
      <div class="row pad">
        <span class="spinner"></span>
        <span class="muted">Scanning folder…</span>
      </div>
    {:else if !scan || scan.files.length === 0}
      <p class="muted pad">This folder is empty - nothing exported yet.</p>
    {:else}
      <div class="cfm-list">
        {#each scan.files as file (file.name)}
          <label class={["cfm-row", { "other-row": !file.isDir && !file.isOurs }]}>
            <input
              type="checkbox"
              checked={checked.has(file.name)}
              onchange={() => toggle(file.name)}
            />
            <span class="cfm-name ellipsis" title={file.name}>{file.name}</span>
            <span class="cfm-size subtle">{formatBytes(file.size)}</span>
            {#if file.isDir}
              <span class="chip">folder</span>
            {:else if file.isSoundCache}
              <span class="chip" title="Sound cache generated by CS:S">cache</span>
            {:else}
              <span class={["chip", { "chip-accent": file.isOurs, "chip-warn": !file.isOurs }]}>
                {file.isOurs ? "app" : "other"}
              </span>
            {/if}
          </label>
        {/each}
      </div>
    {/if}

    <p class="cfm-note subtle small">
      Files marked <strong>app</strong> were placed by this program. You never need to back those up -
      delete them and re-export from a saved loadout any time. Only back up files marked
      <strong>other</strong> if you care about them.
    </p>
  {/if}
</Dialog>

<style>
  .cfm-toolbar {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    align-items: center;
    margin-bottom: 14px;
    padding: 12px;
    border: 0;
    border-radius: 18px;
    background: var(--surface-container);
  }
  .cfm-list {
    max-height: 320px;
    overflow-y: auto;
    border: 0;
    border-radius: 18px;
    background: var(--surface-container);
  }
  .cfm-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 14px;
    border-bottom: 1px solid var(--border-subtle);
    font-size: 13px;
    cursor: pointer;
    transition: background 0.14s var(--ease);
  }
  .cfm-row:last-child {
    border-bottom: 0;
  }
  .cfm-row:hover {
    background: var(--surface-container-highest);
  }
  .cfm-row input[type="checkbox"] {
    width: 16px;
    height: 16px;
    cursor: pointer;
  }
  .cfm-row.other-row {
    background: color-mix(in srgb, var(--warn) 5%, transparent);
  }
  .cfm-name {
    flex: 1;
    min-width: 0;
  }
  .cfm-size {
    font-variant-numeric: tabular-nums;
    font-size: 11.5px;
  }
  .cfm-note {
    margin-top: 14px;
    padding: 12px 14px;
    border-radius: 16px;
    background: var(--surface-container);
    border: 0;
    line-height: 1.6;
  }
  .pad {
    padding: 22px 4px;
  }
  .small {
    font-size: 11.5px;
  }
</style>
