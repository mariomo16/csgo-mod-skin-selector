import {
  buildNavSkinItems,
  KNIFE_VARIANTS,
  PICK_ONE_VARIANTS,
} from "#lib/data/constants";
import type {
  ModCatalog,
  ModFile,
  NavSkinItem,
  SkinOption,
  WeaponOption,
} from "#lib/types";
import { weaponKey } from "./names";

export function withPreferredModelOrder(catalog: ModCatalog): ModCatalog {
  const pickOne: Record<string, WeaponOption[]> = {};
  for (const [slot, options] of Object.entries(catalog.pickOne)) {
    const preferred = (PICK_ONE_VARIANTS[slot] ?? []).map((v) =>
      v.variant.toLowerCase(),
    );
    const rank = (option: WeaponOption) => {
      const index = preferred.indexOf(option.variant.toLowerCase());
      return index === -1 ? preferred.length : index;
    };
    pickOne[slot] = [...options].sort((a, b) => rank(a) - rank(b));
  }
  return { ...catalog, pickOne };
}

const canonicalCache = new WeakMap<ModCatalog, Map<string, SkinOption[]>>();

function canonicalKey(key: string): string {
  return key.toLowerCase().replace(/-/g, " ");
}

export function skinsForKey(catalog: ModCatalog, key: string): SkinOption[] {
  const direct = catalog.skins[key];
  if (direct) return direct;
  let index = canonicalCache.get(catalog);
  if (!index) {
    index = new Map();
    for (const [k, list] of Object.entries(catalog.skins)) {
      const ck = canonicalKey(k);
      if (!index.has(ck)) index.set(ck, list);
    }
    canonicalCache.set(catalog, index);
  }
  return index.get(canonicalKey(key)) ?? [];
}

export function findSkin(
  catalog: ModCatalog,
  fileName: string,
  preferredKey?: string,
): { key: string; skin: SkinOption } | null {
  const matches = (s: SkinOption) =>
    s.name.toLowerCase() === fileName.toLowerCase();
  if (preferredKey) {
    const hit = catalog.skins[preferredKey]?.find(matches);
    if (hit) return { key: preferredKey, skin: hit };
  }
  for (const [key, list] of Object.entries(catalog.skins)) {
    const hit = list.find(matches);
    if (hit) return { key, skin: hit };
  }
  return null;
}

export function findModFile(list: ModFile[], fileName: string): ModFile | null {
  return (
    list.find((f) => f.name.toLowerCase() === fileName.toLowerCase()) ?? null
  );
}

export function navSkinItems(catalog: ModCatalog): NavSkinItem[] {
  return buildNavSkinItems().filter(
    (item) => skinsForKey(catalog, item.key).length > 0,
  );
}

export function navItemForKey(key: string): NavSkinItem | undefined {
  return buildNavSkinItems().find((item) => item.key === key);
}

export function labelForKey(key: string): string {
  const item = navItemForKey(key);
  if (item) return item.label;
  const [slot, variant] = key.split("::");
  if (slot === "knife") {
    const label = knifeVariantMeta(variant ?? "")?.displayName ?? variant ?? "";
    return `Knife · ${label}`.trim();
  }
  return variant ? variant.replace(/\b\w/g, (c) => c.toUpperCase()) : key;
}

export function knifeVariantMeta(variant: string) {
  return KNIFE_VARIANTS.find(
    (k) => k.variant.toLowerCase() === variant.toLowerCase(),
  );
}

export function knifeHasSkins(catalog: ModCatalog, variant: string): boolean {
  return skinsForKey(catalog, weaponKey("knife", variant)).length > 0;
}

/** All skin entries flattened with their grid key, for global search. */
export interface IndexedSkin {
  key: string;
  weaponLabel: string;
  skin: SkinOption;
}

export function indexSkins(
  catalog: ModCatalog,
  labelFor: (key: string) => string,
): IndexedSkin[] {
  const out: IndexedSkin[] = [];
  for (const [key, list] of Object.entries(catalog.skins)) {
    const label = labelFor(key);
    for (const skin of list) {
      out.push({ key, weaponLabel: label, skin });
    }
  }
  return out;
}
