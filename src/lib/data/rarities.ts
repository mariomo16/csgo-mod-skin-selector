/** Rarity ids to their CS:GO item colors. */
export const RARITY_COLORS: Record<string, string> = {
  consumer_grade: "#b0c3d9",
  industrial_grade: "#5e98d9",
  mil_spec: "#4b69ff",
  restricted: "#8847ff",
  classified: "#d32ce6",
  covert: "#eb4b4b",
  contraband: "#e4ae39",
  extraordinary: "#eb4b4b",
};

export const DEFAULT_RARITY_COLOR = RARITY_COLORS.consumer_grade;

/** Rarity ids from lowest to highest tier. */
const RARITY_ORDER = [
  "consumer_grade",
  "industrial_grade",
  "mil_spec",
  "restricted",
  "classified",
  "covert",
  "extraordinary",
  "contraband",
];

function normalizeRarity(rarity: string): string {
  return rarity
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "_")
    .replace(/^_+|_+$/g, "");
}

/** Tier rank of a rarity id (higher = rarer); unknown or missing rarities rank lowest. */
export function rarityRank(rarity: string | null | undefined): number {
  if (!rarity) return -1;
  const key = normalizeRarity(rarity);
  const rank = RARITY_ORDER.indexOf(key);
  if (rank !== -1) return rank;
  return RARITY_ORDER.indexOf(key.replace(/_grade$/, ""));
}

/** Color for a rarity id; unknown or missing rarities fall back to consumer grade. */
export function rarityColor(rarity: string | null | undefined): string {
  if (!rarity) return DEFAULT_RARITY_COLOR;
  const key = normalizeRarity(rarity);
  return (
    RARITY_COLORS[key] ??
    RARITY_COLORS[key.replace(/_grade$/, "")] ??
    DEFAULT_RARITY_COLOR
  );
}
