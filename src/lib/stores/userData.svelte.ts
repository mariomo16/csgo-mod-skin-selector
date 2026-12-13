import { api } from "#lib/api";
import type {
  ExportHistoryEntry,
  LoadoutSnapshot,
  SavedLoadout,
  Settings,
  UserData,
} from "#lib/types";

const EXPORT_HISTORY_LIMIT = 10;

export const DEFAULT_SETTINGS: Settings = {
  exportDir: null,
  accent: "orange",
  cardSize: "normal",
  reducedMotion: false,
  showCardNames: true,
  confirmBeforeExport: true,
  confirmBeforeDelete: true,
  smartReExport: true,
};

class UserDataStore {
  data = $state<UserData | null>(null);
  loadouts = $state<Record<string, SavedLoadout>>({});
  exportHistory = $state<ExportHistoryEntry[]>([]);
  loaded = $state(false);
  private timer: ReturnType<typeof setTimeout> | null = null;
  /** Loadout name -> .loadout file path, so saves overwrite the same file. */
  private loadoutPaths = new Map<string, string>();

  async load(): Promise<void> {
    this.data = await api.loadUserData();
    await this.loadSavedLoadouts();
    await this.loadExportHistory();
    this.loaded = true;
  }

  /** Export history lives in its own JSON file, not in user-data.json. */
  private async loadExportHistory(): Promise<void> {
    this.exportHistory = (await api.loadExportHistory().catch(() => [])).slice(
      0,
      EXPORT_HISTORY_LIMIT,
    );
    // One-time migration from user-data.json.
    const legacy = this.data?.exportHistory ?? [];
    if (this.data && legacy.length > 0) {
      this.exportHistory = [...this.exportHistory, ...legacy].slice(
        0,
        EXPORT_HISTORY_LIMIT,
      );
      this.data.exportHistory = [];
      await this.saveNow();
      await this.persistExportHistory();
    }
  }

  private async persistExportHistory(): Promise<void> {
    try {
      await api.saveExportHistory([...this.exportHistory]);
    } catch (err) {
      console.error("Could not save export history", err);
    }
  }

  /** Saved loadouts live as .loadout files in the loadouts folder. */
  private async loadSavedLoadouts(): Promise<void> {
    const files = await api.listLoadoutFiles().catch(() => []);
    const loadouts: Record<string, SavedLoadout> = {};
    const paths = new Map<string, string>();
    for (const file of files) {
      try {
        const parsed = await api.readLoadoutFile(file.filePath);
        if (!parsed.data || typeof parsed.data !== "object") {
          console.error(`Loadout file has no data: ${file.filePath}`);
          continue;
        }
        const name =
          file.loadoutName || file.fileName.replace(/\.loadout$/i, "");
        loadouts[name] = {
          id: typeof parsed.id === "string" ? parsed.id : file.fileName,
          data: parsed.data as LoadoutSnapshot,
          savedAt: file.modified || Date.now(),
          notes: typeof parsed.notes === "string" ? parsed.notes : "",
          locked: parsed.locked === true,
        };
        paths.set(name, file.filePath);
      } catch (err) {
        console.error(`Could not read loadout file ${file.filePath}`, err);
      }
    }

    // One-time migration: loadouts used to be stored inside user-data.json.
    const legacy = this.data?.loadouts ?? {};
    for (const [name, entry] of Object.entries(legacy)) {
      if (loadouts[name]) continue;
      try {
        const path = await api.saveLoadoutFile(null, name, entry.data);
        loadouts[name] = entry;
        paths.set(name, path);
      } catch (err) {
        console.error(`Could not migrate loadout "${name}"`, err);
      }
    }
    if (this.data && Object.keys(legacy).length > 0) {
      this.data.loadouts = {};
      await this.saveNow();
    }

    this.loadouts = loadouts;
    this.loadoutPaths = paths;
  }

  get settings(): Settings {
    return this.data?.settings ?? DEFAULT_SETTINGS;
  }

  get favorites(): string[] {
    return this.data?.favorites ?? [];
  }

  get lastExportDir(): string | null {
    return this.data?.lastExportDir ?? null;
  }

  isFavorite(path: string): boolean {
    return this.favorites.includes(path);
  }

  toggleFavorite(path: string): boolean {
    if (!this.data) return false;
    const has = this.data.favorites.includes(path);
    this.data.favorites = has
      ? this.data.favorites.filter((f) => f !== path)
      : [...this.data.favorites, path];
    this.scheduleSave();
    return !has;
  }

  updateSettings(patch: Partial<Settings>): void {
    if (!this.data) return;
    this.data.settings = { ...this.data.settings, ...patch };
    this.scheduleSave();
  }

  saveSession(snapshot: LoadoutSnapshot): void {
    if (!this.data) return;
    this.data.lastSession = snapshot;
    this.scheduleSave(800);
  }

  upsertLoadout(name: string, snapshot: LoadoutSnapshot, notes = ""): void {
    const existing = this.loadouts[name];
    const entry: SavedLoadout = {
      id:
        existing?.id ??
        `lo-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
      data: snapshot,
      savedAt: Date.now(),
      notes: notes || existing?.notes || "",
      locked: existing?.locked ?? false,
    };
    this.loadouts = { ...this.loadouts, [name]: entry };
    void this.persistLoadout(name, entry);
  }

  private async persistLoadout(
    name: string,
    entry: SavedLoadout,
  ): Promise<void> {
    try {
      const path = await api.saveLoadoutFile(
        this.loadoutPaths.get(name) ?? null,
        name,
        entry.data,
      );
      this.loadoutPaths.set(name, path);
    } catch (err) {
      console.error(`Could not save loadout "${name}"`, err);
    }
  }

  deleteLoadout(name: string): void {
    const path = this.loadoutPaths.get(name);
    const next = { ...this.loadouts };
    delete next[name];
    this.loadouts = next;
    this.loadoutPaths.delete(name);
    if (path)
      void api
        .deleteLoadoutFile(path)
        .catch((err) =>
          console.error(`Could not delete loadout "${name}"`, err),
        );
  }

  renameLoadout(oldName: string, newName: string): "ok" | "exists" | "missing" {
    const entry = this.loadouts[oldName];
    if (!entry) return "missing";
    if (newName !== oldName && this.loadouts[newName]) return "exists";
    const next = { ...this.loadouts };
    delete next[oldName];
    next[newName] = entry;
    this.loadouts = next;
    const oldPath = this.loadoutPaths.get(oldName);
    this.loadoutPaths.delete(oldName);
    void this.persistLoadout(newName, entry).then(() => {
      const newPath = this.loadoutPaths.get(newName);
      if (!oldPath || oldPath === newPath) return;
      void api
        .deleteLoadoutFile(oldPath)
        .catch((err) =>
          console.error(`Could not delete loadout "${oldName}"`, err),
        );
    });
    return "ok";
  }

  recordExport(entry: ExportHistoryEntry): void {
    if (!this.data) return;
    this.exportHistory = [entry, ...this.exportHistory].slice(
      0,
      EXPORT_HISTORY_LIMIT,
    );
    this.data.lastExportDir = entry.exportDir;
    this.scheduleSave();
    void this.persistExportHistory();
  }

  scheduleSave(delay = 400): void {
    if (this.timer) clearTimeout(this.timer);
    this.timer = setTimeout(() => {
      this.timer = null;
      void this.saveNow();
    }, delay);
  }

  async saveNow(): Promise<void> {
    if (!this.data) return;
    try {
      await api.saveUserData($state.snapshot(this.data) as UserData);
    } catch (err) {
      console.error("Could not save user data", err);
    }
  }
}

export const userData = new UserDataStore();
