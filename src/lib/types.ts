export interface ModFile {
  name: string;
  path: string;
  displayName: string;
}

export interface WeaponOption {
  path: string;
  displayName: string;
  variant: string;
  slotCode: string;
}

export interface SkinOption {
  name: string;
  path: string;
  displayName: string;
  variant: string;
}

export interface SleeveCategories {
  sleeves: ModFile[];
  watches: ModFile[];
  none: ModFile[];
}

export interface ModCatalog {
  required: ModFile[];
  pickOne: Record<string, WeaponOption[]>;
  skins: Record<string, SkinOption[]>;
  gloves: ModFile[];
  sleeves: ModFile[];
  sleeveCategories: SleeveCategories;
  arms: ModFile[];
  cssArmsFile: string | null;
  cssArmsInvisible: string | null;
}

export interface ModStatus {
  ready: boolean;
  path: string | null;
  zipFound: string | null;
}

export interface ExtractProgress {
  bytesDone: number;
  bytesTotal: number;
  filesDone: number;
  filesTotal: number;
  currentFile: string;
}

export interface AppInfo {
  version: string;
  baseDir: string;
  modsDir: string;
}

export interface PathValidation {
  valid: boolean;
  message: string;
}

export interface ExportProgress {
  current: number;
  total: number;
  file: string;
}

export interface ExportResult {
  count: number;
}

export interface ExportManifest {
  files: string[];
}

export interface ExportFileInfo {
  name: string;
  size: number;
  isOurs: boolean;
  isSoundCache: boolean;
  isDir: boolean;
}

export interface ExportScan {
  files: ExportFileInfo[];
  manifest: ExportManifest | null;
  targetDir: string;
}

export interface BackupResult {
  backupPath: string | null;
  count: number;
}

export interface DeleteResult {
  deleted: number;
}

export interface DiffResult {
  changed: string[];
  removed: string[];
}

export interface LoadoutFileInfo {
  fileName: string;
  filePath: string;
  loadoutName: string;
  modified: number;
}

export interface Settings {
  exportDir: string | null;
  accent: string;
  cardSize: "normal" | "large";
  reducedMotion: boolean;
  showCardNames: boolean;
  confirmBeforeExport: boolean;
  confirmBeforeDelete: boolean;
  smartReExport: boolean;
}

export interface SavedLoadout {
  data: LoadoutSnapshot;
  savedAt: number;
}

export interface UserData {
  settings: Settings;
  lastSession: LoadoutSnapshot | null;
  favorites: string[];
  lastExportDir: string | null;
}

export interface LoadoutSnapshot {
  weaponPicks: Record<string, string>;
  selectedSkins: Record<string, string>;
  knifePick: string | null;
  knifeSkin: string | null;
  glove: string | null;
  sleeve: string | null;
  arm: string | null;
  cssArmsMode: boolean;
  armModeChosen: boolean;
  /** @deprecated Use c4Mode/grenadesMode. Kept for backward compatibility. */
  grenadeC4Mode?: ArmMode | null;
  c4Mode?: ArmMode | null;
  grenadesMode?: ArmMode | null;
  loadoutName?: string;
}

export interface NavSkinItem {
  key: string;
  label: string;
  slotCode: string;
  variant: string;
  group: string;
  pickOneSlot?: string;
}

export type ArmMode = "csgo" | "css";

export type SortOrder = "name-asc" | "name-desc" | "rarity";
