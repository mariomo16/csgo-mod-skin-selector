import { api } from "#lib/api";
import { withCustomCosmeticNames } from "#lib/data/cosmeticNames";
import type { ModCatalog, ModStatus, SkinOption } from "#lib/types";
import { skinsForKey, withPreferredModelOrder } from "#lib/utils/catalog";
import { withRareSkins } from "#lib/utils/rare";
import { toasts } from "./toasts.svelte";

class CatalogStore {
  status = $state<ModStatus | null>(null);
  catalog = $state<ModCatalog | null>(null);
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
    this.error = null;
    try {
      this.catalog = withCustomCosmeticNames(
        withRareSkins(withPreferredModelOrder(await api.scanModFiles(modDir))),
      );
      await this.refreshStatus(modDir);
    } catch (err) {
      this.catalog = null;
      this.error = String(err);
      toasts.error(String(err));
    }
  }

  skinsFor(key: string): SkinOption[] {
    return this.catalog ? skinsForKey(this.catalog, key) : [];
  }

  knifeOptions() {
    return this.catalog?.pickOne.Knife ?? [];
  }
}

export const catalog = new CatalogStore();
