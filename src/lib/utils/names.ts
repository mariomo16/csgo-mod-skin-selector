import { BASE_WEAPON_ALIASES, BASE_WEAPON_FILES } from "#lib/data/baseWeapons";
import mapping from "#lib/data/mapping.json";
import { rareBaseFamily, rareDisplayName, rareImageUrl } from "./rare";

const DISPLAY_NAME_FIXES: Record<string, string> = {
  ashwood: "Ash Wood",
  "sunset storm 1": "Sunset Storm 壱",
  "sunset storm 2": "Sunset Storm 弐",
};

export function fixDisplayName(name: string): string {
  const fixed = DISPLAY_NAME_FIXES[name.trim().toLowerCase()];
  return fixed ?? name;
}

export function norm(input: string): string {
  return (
    input
      .toLowerCase()
      .replace(/['‘’`]/g, "")
      .replace(/[öô]/g, "o")
      .replace(/[!?.,]/g, "")
      .replace(/&/g, "and")
      // biome-ignore lint/suspicious/noControlCharactersInRegex: strips non-ASCII so names match the image mapping keys
      .replace(/[^\x00-\x7F]/g, "")
      .replace(/^\s*\(([^)]+)\)\s*$/, "$1")
      .replace(/[-]/g, " ")
      .replace(/\s+/g, " ")
      .trim()
  );
}

export interface SkinMappingEntry {
  id: string;
  weapon: string;
  name: string;
  rarity: string | null;
  file: string;
  match?: string | string[];
}

const mappingEntries = mapping as SkinMappingEntry[];

function compact(input: string): string {
  return norm(input).replace(/\s+/g, "");
}

const entryByParts = new Map<string, SkinMappingEntry>();
const imagesByWeapon = new Map<string, string[]>();
for (const entry of mappingEntries) {
  const weapon = entry.weapon.toLowerCase();
  const aliases = [
    entry.name,
    ...(Array.isArray(entry.match)
      ? entry.match
      : entry.match
        ? [entry.match]
        : []),
  ];
  for (const alias of aliases) {
    const key = `${weapon}${compact(alias)}`;
    const existing = entryByParts.get(key);
    if (!existing) entryByParts.set(key, entry);
    else if (!existing.rarity && entry.rarity)
      entryByParts.set(key, { ...existing, rarity: entry.rarity });
  }
  const files = imagesByWeapon.get(weapon) ?? [];
  files.push(entry.file);
  imagesByWeapon.set(weapon, files);
}

function assetUrl(fileName: string): string {
  return `/skins/${fileName.replace(/^skins\//, "")}`;
}

const baseWeaponIndex = new Map<string, string>();
for (const file of BASE_WEAPON_FILES) {
  baseWeaponIndex.set(norm(file.replace(/_/g, " ")), file);
}
for (const [alias, file] of Object.entries(BASE_WEAPON_ALIASES)) {
  baseWeaponIndex.set(alias, file);
}

const baseWeaponCompact = new Map<string, Set<string>>();
for (const [key, file] of baseWeaponIndex) {
  const compact = key.replace(/\s+/g, "");
  const set = baseWeaponCompact.get(compact) ?? new Set<string>();
  set.add(file);
  baseWeaponCompact.set(compact, set);
}

export function baseWeaponImageUrl(displayName: string): string | null {
  const normalized = norm(displayName);
  if (!normalized) return null;
  const direct = baseWeaponIndex.get(normalized);
  if (direct) return `/base_weapons/${direct}.webp`;
  const compactMatches = baseWeaponCompact.get(normalized.replace(/\s+/g, ""));
  if (compactMatches?.size === 1)
    return `/base_weapons/${[...compactMatches][0]}.webp`;
  const prefixMatches = [...baseWeaponIndex.entries()].filter(([key]) =>
    key.startsWith(`${normalized} `),
  );
  if (prefixMatches.length === 1)
    return `/base_weapons/${prefixMatches[0][1]}.webp`;
  if (normalized.includes("hardknuckle"))
    return "/base_weapons/Default_CT_Gloves.webp";
  if (normalized.includes("fingerless"))
    return "/base_weapons/Default_T_Gloves.webp";
  return null;
}

function stripRegionQualifier(name: string): string {
  return name
    .replace(/\bperfect world\b/gi, " ")
    .replace(/\(\s*\)/g, " ")
    .replace(/\s+/g, " ")
    .replace(/\(\s+/g, "(")
    .replace(/\s+\)/g, ")")
    .trim();
}

/** Badge text for region-locked variants, e.g. "Perfect World". */
export function skinBadge(skinName: string): string | undefined {
  return stripRegionQualifier(skinName) !== skinName.trim()
    ? "Perfect World"
    : undefined;
}

function lookupSkin(
  weaponDisplayName: string,
  skinName: string,
): SkinMappingEntry | undefined {
  const weapon = compact(weaponDisplayName.replace(/\+/g, " "));
  const skin = compact(fixDisplayName(skinName));
  if (!weapon || !skin) return undefined;
  const entry = entryByParts.get(`${weapon}${skin}`);
  if (entry) return entry;
  const baseWeapon = compact(
    stripRegionQualifier(weaponDisplayName.replace(/\+/g, " ")),
  );
  const baseSkin = compact(stripRegionQualifier(fixDisplayName(skinName)));
  if (!baseWeapon || !baseSkin) return undefined;
  if (baseWeapon === weapon && baseSkin === skin) return undefined;
  return entryByParts.get(`${baseWeapon}${baseSkin}`);
}

export function skinImageUrl(
  weaponDisplayName: string,
  skinName: string,
): string | null {
  const rare = rareImageUrl(weaponDisplayName, skinName);
  if (rare) return rare;
  const entry = lookupSkin(weaponDisplayName, skinName);
  if (entry) return assetUrl(entry.file);
  const skin = compact(stripRegionQualifier(fixDisplayName(skinName)));
  if (skin === "vanilla" || skin === "default" || skin.startsWith("default "))
    return baseWeaponImageUrl(stripRegionQualifier(weaponDisplayName));
  return null;
}

const SKIN_NAME_CASE_FIXES: Record<string, string> = {
  default: "Default",
  vanilla: "Vanilla",
};

function fixSkinNameCase(name: string): string {
  return SKIN_NAME_CASE_FIXES[name.trim().toLowerCase()] ?? name;
}

export function skinDisplayName(
  weaponDisplayName: string,
  skinName: string,
): string {
  const rare = rareDisplayName(skinName);
  if (rare) return rare;
  const entry = lookupSkin(weaponDisplayName, skinName);
  if (entry) return fixSkinNameCase(entry.name);
  return fixSkinNameCase(stripRegionQualifier(skinName) || skinName);
}

export function skinRarity(
  weaponDisplayName: string,
  skinName: string,
): string | null {
  const family = rareBaseFamily(skinName);
  if (family) return lookupSkin(weaponDisplayName, family)?.rarity ?? null;
  return lookupSkin(weaponDisplayName, skinName)?.rarity ?? null;
}

export function cosmeticImageUrl(displayName: string): string | null {
  const normalized = norm(displayName).replace(/\s+l\s+/g, " ");
  if (!normalized) return null;
  const direct = lookupCosmetic(normalized);
  if (direct) return assetUrl(direct);
  const withoutSuffix = normalized.replace(/\s*\([^)]*\)\s*$/, "").trim();
  if (withoutSuffix && withoutSuffix !== normalized) {
    const fallback = lookupCosmetic(withoutSuffix);
    if (fallback) return assetUrl(fallback);
  }
  return null;
}

function lookupCosmetic(normalized: string): string | null {
  return entryByParts.get(normalized.replace(/\s+/g, ""))?.file ?? null;
}

const GLOVE_CLASSES: Record<string, string> = {
  bloodhoundgloves: "Bloodhound Gloves",
  brokenfanggloves: "Broken Fang Gloves",
  drivergloves: "Driver Gloves",
  handwraps: "Hand Wraps",
  hydragloves: "Hydra Gloves",
  motogloves: "Moto Gloves",
  specialistgloves: "Specialist Gloves",
  sportgloves: "Sport Gloves",
};

const gloveEntries: Array<{
  key: string;
  name: string;
  className: string;
  rarity: string | null;
}> = [];
for (const entry of mappingEntries) {
  const weapon = entry.weapon.toLowerCase();
  const className = GLOVE_CLASSES[weapon];
  if (className)
    gloveEntries.push({
      key: `${weapon}${compact(entry.name)}`,
      name: entry.name,
      className,
      rarity: entry.rarity,
    });
}

const DEFAULT_GLOVES: Array<{ key: string; name: string; className: string }> =
  [
    { key: "hardknuckle", name: "CT", className: "Default Gloves" },
    { key: "fingerless", name: "T", className: "Default Gloves" },
    { key: "fullfinger", name: "T Fullfinger", className: "Default Gloves" },
    { key: "barehands", name: "Bare Hands", className: "No Gloves" },
  ];

export interface GloveInfo {
  name: string;
  className: string;
  rarity: string | null;
}

export function gloveInfo(displayName: string): GloveInfo | null {
  const normalized = compact(displayName.replace(/\s+l\s+/gi, " "));
  for (const glove of gloveEntries) {
    if (normalized.includes(glove.key))
      return {
        name: glove.name,
        className: glove.className,
        rarity: glove.rarity,
      };
  }
  for (const glove of DEFAULT_GLOVES) {
    if (normalized.includes(glove.key))
      return { name: glove.name, className: glove.className, rarity: null };
  }
  return null;
}

export function firstWeaponImage(
  weaponDisplayName: string,
  availableSkins: string[],
): string | null {
  for (const skin of availableSkins) {
    const url = skinImageUrl(weaponDisplayName, skin);
    if (url) return url;
  }
  const files = imagesByWeapon.get(compact(weaponDisplayName));
  return files?.[0] ? assetUrl(files[0]) : null;
}

const SLEEVE_IMAGE_OVERRIDES: Record<string, string> = {
  "1 - csgo mod - professional watch (gold) (no sleeves)": "watch_gold",
  "1 - csgo mod - professional watch (silver) (no sleeves)": "watch_silver",
};

export function sleeveImageUrl(modFileName: string): string | null {
  const base = modFileName.replace(/\.vpk$/i, "").trim();
  if (!base) return null;
  const override = SLEEVE_IMAGE_OVERRIDES[base.toLowerCase()];
  return `/sleeves/${override ?? base}.webp`;
}

export function weaponKey(slotCode: string, variant: string): string {
  return `${slotCode.toLowerCase()}::${variant.toLowerCase()}`;
}

export function fileName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}
