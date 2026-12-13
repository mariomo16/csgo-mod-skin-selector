import { api } from "#lib/api";
import { withCustomCosmeticNames } from "#lib/data/cosmeticNames";
import type { ModCatalog, ModStatus, SkinOption } from "#lib/types";
import { skinsForKey } from "#lib/utils/catalog";
import { withRareSkins } from "#lib/utils/rare";
import { toasts } from "./toasts.svelte";

class CatalogStore {
  status = $state<ModStatus | null>(null);
  catalog = $state<ModCatalog | null>(null);
  loading = $state(false);
  scanning = $state(false);
  error = $state<string | null>(null);

  get ready(): boolean {
    return !!this.status?.ready;
  }

  async refreshStatus(modDir?: string): Promise<void> {
    try {
      this.status = await api.modStatus(modDir);
      this.error = null;
    } catch (err) {
      this.error = String(err);
    }
  }

  async scan(modDir?: string): Promise<void> {
    this.scanning = true;
    this.error = null;
    try {
      this.catalog = withCustomCosmeticNames(
        withRareSkins(await api.scanModFiles(modDir)),
      );
      await this.refreshStatus(modDir);
    } catch (err) {
      this.catalog = null;
      this.error = String(err);
      toasts.error(String(err));
    } finally {
      this.scanning = false;
    }
  }

  skinsFor(key: string): SkinOption[] {
    return this.catalog ? skinsForKey(this.catalog, key) : [];
  }

  hasSkins(key: string): boolean {
    return this.skinsFor(key).length > 0;
  }

  findSkinByFileName(
    fileName: string,
    preferredKey?: string,
  ): { key: string; skin: SkinOption } | null {
    if (!this.catalog) return null;
    const matchesName = (s: SkinOption) =>
      s.name.toLowerCase() === fileName.toLowerCase();
    if (preferredKey) {
      const hit = skinsForKey(this.catalog, preferredKey).find(matchesName);
      if (hit) return { key: preferredKey, skin: hit };
    }
    for (const [key, list] of Object.entries(this.catalog.skins)) {
      const hit = list.find(matchesName);
      if (hit) return { key, skin: hit };
    }
    return null;
  }

  knifeOptions() {
    return this.catalog?.pickOne.Knife ?? [];
  }
}

export const catalog = new CatalogStore();
