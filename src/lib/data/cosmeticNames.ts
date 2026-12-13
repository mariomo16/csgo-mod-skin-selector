import type { ModCatalog, ModFile } from "#lib/types";

export const COSMETIC_DISPLAY_NAMES: Record<string, string> = {
  "balkan sleeves v1 original": "balkan sleeves v1 original",
  "balkan sleeves v2 variant f": "balkan sleeves v2 variant f",
  "balkan sleeves v3 variant g": "balkan sleeves v3 variant g",
  "balkan sleeves v4 variant h": "balkan sleeves v4 variant h",
  "balkan sleeves v5 variant j": "balkan sleeves v5 variant j",
  "balkan sleeves v6 variant k": "balkan sleeves v6 variant k",
  "balkan sleeves v7 variant l": "balkan sleeves v7 variant l",
  "bare arms (no sleeves)": "bare arms (no sleeves)",
  "ct sleeves (rng) (gsg9 base)": "ct sleeves (rng) (gsg9 base)",
  "fbi sleeves v1 - dark": "fbi sleeves v1 - dark",
  "fbi sleeves v2 - gray": "fbi sleeves v2 - gray",
  "fbi sleeves v3 - light green": "fbi sleeves v3 - light green",
  "fbi sleeves v4 - green": "fbi sleeves v4 - green",
  "pirate watch (no sleeves)": "Pirate Watch",
  "professional sleeves": "professional sleeves",
  "professional watch (gold) (no sleeves)": "The Proffesionals Watch (Gold)",
  "professional watch (silver) (no sleeves)": "The Proffesionals Watch (Silver)",
  "sas sleeves - sas ukmtp": "sas sleeves - sas ukmtp",
  "separatist sleeves": "separatist sleeves",
  "st6 sleeves v1 - flektarn": "st6 sleeves v1 - flektarn",
  "st6 sleeves v2 - green": "st6 sleeves v2 - green",
  "st6 sleeves v3 - fragger": "st6 sleeves v3 - fragger",
  "st6 sleeves v4 - fragger variant m": "st6 sleeves v4 - fragger variant m",
  "st6 sleeves v5 - generalist": "st6 sleeves v5 - generalist",
  "st6 sleeves v6 - usaf": "st6 sleeves v6 - usaf",
  "st6 sleeves v7 - variant j": "st6 sleeves v7 - variant j",
  "st6 sleeves v8 - variant l": "st6 sleeves v8 - variant l",
  "swat variant 1 - blue": "swat variant 1 - blue",
  "swat variant 2 - breecher": "swat variant 2 - breecher",
  "swat variant 3 - gasmask green": "swat variant 3 - gasmask green",
  "swat variant 4 - gasmask blue": "swat variant 4 - gasmask blue",
  "swat variant 5 - generic": "swat variant 5 - generic",
  "swat variant 6 - leader": "swat variant 6 - leader",
  "swat variant 7 - medic": "swat variant 7 - medic",
  "swat variant 8 - green": "swat variant 8 - green",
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
