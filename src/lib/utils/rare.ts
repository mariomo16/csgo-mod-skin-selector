import { buildNavSkinItems, KNIFE_VARIANTS } from "#lib/data/constants";
import type { ModCatalog, SkinOption } from "#lib/types";

export type RareKind = "blue-gem" | "fire-ice";

export interface RareSkin {
  file: string;
  weapon: string;
  base: string;
  pattern: number;
  name: string;
  kind: RareKind;
}

const RARE_SUFFIX: Record<string, { kind: RareKind; label: string }> = {
  "case hardened": { kind: "blue-gem", label: "Blue Gem" },
  "marble fade": { kind: "fire-ice", label: "Fire & Ice" },
};

function key(input: string): string {
  return input.toLowerCase().replace(/[^a-z0-9]/g, "");
}

function parseRareFile(file: string): RareSkin | null {
  const stem = file.replace(/\.webp$/i, "");
  const body = stem.startsWith("__") ? stem.slice(2) : stem;
  const sep = body.indexOf("___");
  if (sep < 0) return null;
  const weapon = body.slice(0, sep).replace(/_/g, " ");
  const tail = body.slice(sep + 3);
  const match = tail.match(/^(.+?)_(\d+)$/);
  if (!match) return null;
  const base = match[1].replace(/_/g, " ");
  const pattern = Number(match[2]);
  const suffix = RARE_SUFFIX[base.toLowerCase()];
  if (!suffix) return null;
  return {
    file,
    weapon,
    base,
    pattern,
    kind: suffix.kind,
    name: `${base} ${suffix.label} #${pattern}`,
  };
}

const rareFiles: RareSkin[] = Object.keys(
  import.meta.glob("/static/rare/*.webp"),
)
  .map((path) => path.split("/").pop() ?? "")
  .map(parseRareFile)
  .filter((entry): entry is RareSkin => entry !== null);

const rareByKey = new Map<string, RareSkin>();
for (const rare of rareFiles) {
  rareByKey.set(`${key(rare.weapon)}|${key(rare.base)}|${rare.pattern}`, rare);
}

function parseRareName(
  skinName: string,
): { base: string; pattern: number } | null {
  const patternMatch = skinName.match(/#\s*(\d+)/);
  if (!patternMatch) return null;
  let base: string | null = null;
  if (/case hardened|blue gem/i.test(skinName)) base = "Case Hardened";
  else if (/marble fade|fire\s*(?:&|and)\s*ice/i.test(skinName))
    base = "Marble Fade";
  if (!base) return null;
  return { base, pattern: Number(patternMatch[1]) };
}

export function rareDisplayName(skinName: string): string | null {
  const parsed = parseRareName(skinName);
  if (!parsed) return null;
  const suffix = RARE_SUFFIX[parsed.base.toLowerCase()];
  return `${parsed.base} ${suffix.label} #${parsed.pattern}`;
}

export function rareImageUrl(
  weaponDisplayName: string,
  skinName: string,
): string | null {
  const parsed = parseRareName(skinName);
  if (!parsed) return null;
  const rare = rareByKey.get(
    `${key(weaponDisplayName)}|${key(parsed.base)}|${parsed.pattern}`,
  );
  return rare ? `/rare/${rare.file}` : null;
}

export function isRareSkin(skinName: string): boolean {
  return parseRareName(skinName) !== null;
}

export function rareBaseFamily(skinName: string): string | null {
  return parseRareName(skinName)?.base ?? null;
}

function weaponLabels(): Map<string, string> {
  const labels = new Map<string, string>();
  for (const item of buildNavSkinItems()) labels.set(item.key, item.label);
  for (const knife of KNIFE_VARIANTS)
    labels.set(`knife::${knife.variant}`, knife.displayName);
  return labels;
}

export function withRareSkins(catalog: ModCatalog): ModCatalog {
  if (rareFiles.length === 0) return catalog;
  const labels = weaponLabels();
  const skins = { ...catalog.skins };
  for (const [k, list] of Object.entries(skins)) {
    const label = labels.get(k);
    if (!label) continue;
    const extras: SkinOption[] = [];
    for (const rare of rareFiles) {
      if (key(rare.weapon) !== key(label)) continue;
      const exists = list.some((skin) => {
        const parsed = parseRareName(skin.displayName);
        return (
          parsed !== null &&
          key(parsed.base) === key(rare.base) &&
          parsed.pattern === rare.pattern
        );
      });
      if (exists) continue;
      const baseSkin = list.find(
        (skin) => key(skin.displayName) === key(rare.base),
      );
      if (!baseSkin) continue;
      extras.push({ ...baseSkin, displayName: rare.name });
    }
    if (extras.length > 0) skins[k] = [...list, ...extras];
  }
  return { ...catalog, skins };
}
