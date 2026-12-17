import type { ModCatalog, ModFile } from "#lib/types";

export const COSMETIC_DISPLAY_NAMES: Record<string, string> = {
  "pirate watch (no sleeves)": "Pirate Watch",
  "professional watch (gold) (no sleeves)": "The Proffesionals Watch (Gold)",
  "professional watch (silver) (no sleeves)":
    "The Proffesionals Watch (Silver)",
};

function normalizedKeys(file: ModFile): string[] {
  const name = file.name.trim().toLowerCase();
  return [
    file.displayName.trim().toLowerCase(),
    name,
    name.replace(/\.vpk$/, ""),
  ];
}

function rename(file: ModFile): ModFile {
  for (const key of normalizedKeys(file)) {
    const custom = COSMETIC_DISPLAY_NAMES[key];
    if (custom) return { ...file, displayName: custom };
  }
  return file;
}

export function withCustomCosmeticNames(catalog: ModCatalog): ModCatalog {
  return {
    ...catalog,
    sleeves: catalog.sleeves.map(rename),
    sleeveCategories: {
      sleeves: catalog.sleeveCategories.sleeves.map(rename),
      watches: catalog.sleeveCategories.watches.map(rename),
      none: catalog.sleeveCategories.none.map(rename),
    },
  };
}
