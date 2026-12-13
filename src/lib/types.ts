export interface ModFile {
  name: string;
  path: string;
  displayName: string;
}

export interface WeaponOption {
  name: string;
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
  slotCode: string;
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
  totalVpks: number;
}

export interface ModStatus {
  ready: boolean;
  path: string | null;
  zipFound: string | null;
  totalVpks: number;
}

export interface ExtractProgress {
  bytesDone: number;
  bytesTotal: number;
  filesDone: number;
  filesTotal: number;
  currentFile: string;
}

export interface ExtractSummary {
  files: number;
  bytes: number;
  dest: string;
}

export interface AppInfo {
  version: string;
  baseDir: string;
  modsDir: string;
  loadoutsDir: string;
}

export interface PathValidation {
  valid: boolean;
  path: string;
  reason: string | null;
  message: string;
}

export interface DiskSpace {
  path: string;
  freeBytes: number;
}

export interface SizeInfo {
  bytes: number;
  fileCount: number;
}

export interface ExportProgress {
  current: number;
  total: number;
  file: string;
}

export interface ExportResult {
  success: boolean;
  count: number;
  duplicates: number;
  targetDir: string;
  error: string | null;
}

export interface ExportManifest {
  version: string;
  exportedAt: number;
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
  success: boolean;
  backupPath: string | null;
  count: number;
  error: string | null;
}

export interface DeleteResult {
  success: boolean;
  deleted: number;
  error: string | null;
}

export interface VerifyResult {
  ok: boolean;
  missing: string[];
  sizeMismatch: string[];
  verified: number;
}

export interface DiffResult {
  changed: string[];
  removed: string[];
  allNew: boolean;
}

export interface LoadoutFileInfo {
  fileName: string;
  filePath: string;
  loadoutName: string;
  version: string | null;
  size: number;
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
  id: string;
  data: LoadoutSnapshot;
  savedAt: number;
  notes: string;
  locked: boolean;
}

export interface UserData {
  settings: Settings;
  lastSession: LoadoutSnapshot | null;
  loadouts: Record<string, SavedLoadout>;
  favorites: string[];
  exportHistory: ExportHistoryEntry[];
  lastExportDir: string | null;
  modDir: string | null;
}

export interface ExportHistoryEntry {
  id: string;
  timestamp: number;
  loadoutName: string;
  exportDir: string;
  fileCount: number;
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
  modRoot?: string | null;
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
