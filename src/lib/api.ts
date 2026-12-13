import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AppInfo,
  BackupResult,
  DeleteResult,
  DiffResult,
  DiskSpace,
  ExportHistoryEntry,
  ExportProgress,
  ExportResult,
  ExportScan,
  ExtractProgress,
  ExtractSummary,
  LoadoutFileInfo,
  ModCatalog,
  ModStatus,
  PathValidation,
  SizeInfo,
  UserData,
  VerifyResult,
} from "#lib/types";

export const api = {
  // Environment
  appInfo: () => invoke<AppInfo>("app_info"),
  detectCssCustom: () => invoke<string | null>("detect_css_custom"),
  validateExportPath: (path: string) =>
    invoke<PathValidation>("validate_export_path", { chosenPath: path }),
  checkCssInstalled: () => invoke<boolean>("check_css_installed"),
  checkCssRunning: () => invoke<boolean>("check_css_running"),
  launchCss: () => invoke<void>("launch_css"),
  openPath: (path: string) => invoke<void>("open_path_cmd", { path }),
  openUrl: (url: string) => invoke<void>("open_url_cmd", { url }),
  diskFree: (path: string) => invoke<DiskSpace>("disk_free", { path }),
  fileSizes: (paths: string[]) => invoke<SizeInfo>("file_sizes", { paths }),

  // Mod files
  modStatus: (modDir?: string) =>
    invoke<ModStatus>("mod_status", { modDir: modDir ?? null }),
  setModDir: (path: string) => invoke<void>("set_mod_dir", { path }),
  extractModZip: (zipPath: string) =>
    invoke<ExtractSummary>("extract_mod_zip", { zipPath }),
  scanModFiles: (modDir?: string) =>
    invoke<ModCatalog>("scan_mod_files", { modDir: modDir ?? null }),
  deleteModZip: (path: string) => invoke<boolean>("delete_mod_zip", { path }),

  // User data + loadout files
  loadUserData: () => invoke<UserData>("load_user_data"),
  saveUserData: (data: UserData) => invoke<void>("save_user_data", { data }),
  loadExportHistory: () => invoke<ExportHistoryEntry[]>("load_export_history"),
  saveExportHistory: (entries: ExportHistoryEntry[]) =>
    invoke<void>("save_export_history", { entries }),
  listLoadoutFiles: () => invoke<LoadoutFileInfo[]>("list_loadout_files"),
  saveLoadoutFile: (path: string | null, name: string, snapshot: unknown) =>
    invoke<string>("save_loadout_file", { path, name, snapshot }),
  readLoadoutFile: (path: string) =>
    invoke<Record<string, unknown>>("read_loadout_file", { path }),
  deleteLoadoutFile: (path: string) =>
    invoke<boolean>("delete_loadout_file", { path }),
  openLoadoutsDir: () => invoke<void>("open_loadouts_dir"),

  // Export
  exportFiles: (filePaths: string[], exportDir: string) =>
    invoke<ExportResult>("export_files", { filePaths, exportDir }),
  scanExportFolder: (exportDir: string) =>
    invoke<ExportScan>("scan_export_folder", { exportDir }),
  backupExportFiles: (exportDir: string, files: string[], backupName: string) =>
    invoke<BackupResult>("backup_export_files", {
      exportDir,
      files,
      backupName,
    }),
  deleteExportFiles: (exportDir: string, files: string[]) =>
    invoke<DeleteResult>("delete_export_files", { exportDir, files }),
  verifyExport: (exportDir: string, expected: string[]) =>
    invoke<VerifyResult>("verify_export", { exportDir, expected }),
  smartExportDiff: (filePaths: string[], exportDir: string) =>
    invoke<DiffResult>("smart_export_diff", { filePaths, exportDir }),
};

export function onModExtractProgress(
  cb: (progress: ExtractProgress) => void,
): Promise<UnlistenFn> {
  return listen<ExtractProgress>("mod-extract-progress", (event) =>
    cb(event.payload),
  );
}

export function onExportProgress(
  cb: (progress: ExportProgress) => void,
): Promise<UnlistenFn> {
  return listen<ExportProgress>("export-progress", (event) =>
    cb(event.payload),
  );
}
