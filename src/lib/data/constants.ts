import type { NavSkinItem } from "#lib/types";

export interface WeaponRef {
  slotCode: string;
  variant: string;
  displayName: string;
  stashSlug: string;
}

export const SLOT_META: Record<string, string> = {
  USP: "KM .45 Tactical",
  "Desert Eagle": "Night Hawk .50C",
  "Five-Seven": "ES Five-Seven",
  M3: "Leone 12 Gauge Super",
  XM1014: "Leone YG1265 Auto Shotgun",
  MP5: "KM Sub-Machine Gun",
  P90: "ES C90",
  M4A1: "Maverick M4A1 Carbine",
  M249: "M249",
};

// Weapons whose model is always part of the base mod; only the skin is chosen.
export const REQUIRED_WEAPON_SKINS: WeaponRef[] = [
  {
    slotCode: "ak-47",
    variant: "ak-47",
    displayName: "AK-47",
    stashSlug: "AK-47",
  },
  { slotCode: "aug", variant: "aug", displayName: "AUG", stashSlug: "AUG" },
  { slotCode: "awp", variant: "awp", displayName: "AWP", stashSlug: "AWP" },
  {
    slotCode: "famas",
    variant: "famas",
    displayName: "FAMAS",
    stashSlug: "FAMAS",
  },
  {
    slotCode: "g3sg-1",
    variant: "g3sg1",
    displayName: "G3SG-1",
    stashSlug: "G3SG1",
  },
  {
    slotCode: "galil",
    variant: "galil ar",
    displayName: "Galil AR",
    stashSlug: "Galil+AR",
  },
  {
    slotCode: "glock 18",
    variant: "glock-18",
    displayName: "Glock-18",
    stashSlug: "Glock-18",
  },
  {
    slotCode: "mac10",
    variant: "mac-10",
    displayName: "MAC-10",
    stashSlug: "MAC-10",
  },
  { slotCode: "p228", variant: "p250", displayName: "P250", stashSlug: "P250" },
  {
    slotCode: "scout",
    variant: "ssg 08",
    displayName: "SSG 08",
    stashSlug: "SSG+08",
  },
  {
    slotCode: "sg-550",
    variant: "scar-20",
    displayName: "SCAR-20",
    stashSlug: "SCAR-20",
  },
  {
    slotCode: "sg-552",
    variant: "sg 553",
    displayName: "SG 553",
    stashSlug: "SG+553",
  },
  { slotCode: "tmp", variant: "mp9", displayName: "MP9", stashSlug: "MP9" },
  {
    slotCode: "ump",
    variant: "ump-45",
    displayName: "UMP-45",
    stashSlug: "UMP-45",
  },
  {
    slotCode: "dual elites",
    variant: "dual berettas",
    displayName: "Dual Berettas",
    stashSlug: "Dual+Berettas",
  },
];

// Slots where exactly one weapon model must be picked.
export const PICK_ONE_VARIANTS: Record<string, WeaponRef[]> = {
  USP: [
    {
      slotCode: "usp",
      variant: "usp-s",
      displayName: "USP-S",
      stashSlug: "USP-S",
    },
    {
      slotCode: "usp",
      variant: "p2000",
      displayName: "P2000",
      stashSlug: "P2000",
    },
  ],
  "Desert Eagle": [
    {
      slotCode: "desert eagle",
      variant: "desert eagle",
      displayName: "Desert Eagle",
      stashSlug: "Desert+Eagle",
    },
    {
      slotCode: "desert eagle",
      variant: "r8 revolver",
      displayName: "R8 Revolver",
      stashSlug: "R8+Revolver",
    },
  ],
  "Five-Seven": [
    {
      slotCode: "five-seven",
      variant: "five seven",
      displayName: "Five-Seven",
      stashSlug: "Five-SeveN",
    },
    {
      slotCode: "five-seven",
      variant: "tec-9",
      displayName: "Tec-9",
      stashSlug: "Tec-9",
    },
    {
      slotCode: "five-seven",
      variant: "cz75",
      displayName: "CZ75-Auto",
      stashSlug: "CZ75-Auto",
    },
  ],
  M3: [
    {
      slotCode: "m3",
      variant: "sawed-off",
      displayName: "Sawed-Off",
      stashSlug: "Sawed-Off",
    },
    { slotCode: "m3", variant: "nova", displayName: "Nova", stashSlug: "Nova" },
  ],
  XM1014: [
    {
      slotCode: "xm1014",
      variant: "xm1014",
      displayName: "XM1014",
      stashSlug: "XM1014",
    },
    {
      slotCode: "xm1014",
      variant: "mag-7",
      displayName: "MAG-7",
      stashSlug: "MAG-7",
    },
  ],
  MP5: [
    {
      slotCode: "mp5",
      variant: "mp5-sd",
      displayName: "MP5-SD",
      stashSlug: "MP5-SD",
    },
    { slotCode: "mp5", variant: "mp7", displayName: "MP7", stashSlug: "MP7" },
  ],
  P90: [
    { slotCode: "p90", variant: "p90", displayName: "P90", stashSlug: "P90" },
    {
      slotCode: "p90",
      variant: "pp-bizon",
      displayName: "PP-Bizon",
      stashSlug: "PP-Bizon",
    },
  ],
  M4A1: [
    {
      slotCode: "m4a1",
      variant: "m4a1-s",
      displayName: "M4A1-S",
      stashSlug: "M4A1-S",
    },
    {
      slotCode: "m4a1",
      variant: "m4a4",
      displayName: "M4A4",
      stashSlug: "M4A4",
    },
  ],
  M249: [
    {
      slotCode: "m249",
      variant: "m249",
      displayName: "M249",
      stashSlug: "M249",
    },
    {
      slotCode: "m249",
      variant: "negev",
      displayName: "Negev",
      stashSlug: "Negev",
    },
  ],
};

export interface KnifeVariant {
  variant: string;
  displayName: string;
  stashSlug: string;
}

export const KNIFE_VARIANTS: KnifeVariant[] = [
  { variant: "bayonet", displayName: "Bayonet", stashSlug: "Bayonet" },
  {
    variant: "bowie knife",
    displayName: "Bowie Knife",
    stashSlug: "Bowie+Knife",
  },
  {
    variant: "butterfly knife",
    displayName: "Butterfly Knife",
    stashSlug: "Butterfly+Knife",
  },
  {
    variant: "classic knife",
    displayName: "Classic Knife",
    stashSlug: "Classic+Knife",
  },
  { variant: "ct knife", displayName: "CT Knife", stashSlug: "CT+Knife" },
  {
    variant: "falchion knife",
    displayName: "Falchion Knife",
    stashSlug: "Falchion+Knife",
  },
  { variant: "flip knife", displayName: "Flip Knife", stashSlug: "Flip+Knife" },
  { variant: "gut knife", displayName: "Gut Knife", stashSlug: "Gut+Knife" },
  {
    variant: "huntsman knife",
    displayName: "Huntsman Knife",
    stashSlug: "Huntsman+Knife",
  },
  { variant: "karambit", displayName: "Karambit", stashSlug: "Karambit" },
  { variant: "m9 bayonet", displayName: "M9 Bayonet", stashSlug: "M9+Bayonet" },
  {
    variant: "navaja knife",
    displayName: "Navaja Knife",
    stashSlug: "Navaja+Knife",
  },
  {
    variant: "nomad knife",
    displayName: "Nomad Knife",
    stashSlug: "Nomad+Knife",
  },
  {
    variant: "paracord knife",
    displayName: "Paracord Knife",
    stashSlug: "Paracord+Knife",
  },
  {
    variant: "shadow daggers",
    displayName: "Shadow Daggers",
    stashSlug: "Shadow+Daggers",
  },
  {
    variant: "skeleton knife",
    displayName: "Skeleton Knife",
    stashSlug: "Skeleton+Knife",
  },
  {
    variant: "stiletto knife",
    displayName: "Stiletto Knife",
    stashSlug: "Stiletto+Knife",
  },
  {
    variant: "survival knife",
    displayName: "Survival Knife",
    stashSlug: "Survival+Knife",
  },
  { variant: "t knife", displayName: "T Knife", stashSlug: "T+Knife" },
  {
    variant: "talon knife",
    displayName: "Talon Knife",
    stashSlug: "Talon+Knife",
  },
  {
    variant: "ursus knife",
    displayName: "Ursus Knife",
    stashSlug: "Ursus+Knife",
  },
];

export const NAV_ORDER: Record<string, number> = {
  "AK-47": 0,
  AUG: 1,
  FAMAS: 2,
  "Galil AR": 3,
  "SG 553": 4,
  "M4A1-S": 5,
  M4A4: 6,
  AWP: 10,
  "SSG 08": 11,
  "G3SG-1": 12,
  "SCAR-20": 13,
  MP9: 20,
  "MAC-10": 21,
  "UMP-45": 22,
  "MP5-SD": 23,
  MP7: 24,
  P90: 25,
  "PP-Bizon": 26,
  "Glock-18": 30,
  P250: 31,
  "Dual Berettas": 32,
  "Desert Eagle": 33,
  "R8 Revolver": 34,
  "Five-Seven": 35,
  "CZ75-Auto": 36,
  "Tec-9": 37,
  "USP-S": 38,
  P2000: 39,
  M249: 40,
  Negev: 41,
  Nova: 42,
  "Sawed-Off": 43,
  XM1014: 44,
  "MAG-7": 45,
};

const SHOTGUN_WEAPONS = new Set(["Nova", "Sawed-Off", "XM1014", "MAG-7"]);

export function navGroupFor(displayName: string): string {
  if (SHOTGUN_WEAPONS.has(displayName)) return "Shotguns";
  const order = NAV_ORDER[displayName] ?? 99;
  if (order >= 40) return "Machine Guns";
  if (order >= 30) return "Pistols";
  if (order >= 20) return "SMGs";
  if (order >= 10) return "Snipers";
  return "Rifles";
}

export function buildNavSkinItems(): NavSkinItem[] {
  const items: NavSkinItem[] = [];
  for (const w of REQUIRED_WEAPON_SKINS) {
    items.push({
      key: `${w.slotCode}::${w.variant}`,
      label: w.displayName,
      slotCode: w.slotCode,
      variant: w.variant,
      group: navGroupFor(w.displayName),
    });
  }
  for (const [slot, variants] of Object.entries(PICK_ONE_VARIANTS)) {
    for (const v of variants) {
      items.push({
        key: `${v.slotCode}::${v.variant}`,
        label: v.displayName,
        slotCode: v.slotCode,
        variant: v.variant,
        group: navGroupFor(v.displayName),
        pickOneSlot: slot,
      });
    }
  }
  return items;
}

export const MOD_DOWNLOAD_URL =
  "https://1drv.ms/u/c/080206807860f8f2/IQBkidnUnkF-S5wm1xbIJQcgAXIfeI79sy9u-j3tE1iXqT0";

export const GITHUB_LATEST_RELEASE_URL =
  "https://api.github.com/repos/mariomo16/csgo-mod-skin-selector/releases/latest";

function normalizeVpkBase(name: string): string {
  return name
    .toLowerCase()
    .trim()
    .replace(/\.vpk$/i, "")
    .trim();
}

export function isC4File(name: string): boolean {
  const base = normalizeVpkBase(name);
  return base === "c4" || /(?:^|[\s_-])c4$/i.test(base) || /\bc4\b/i.test(base);
}

export function isGrenadesFile(name: string): boolean {
  const base = normalizeVpkBase(name);
  return (
    base === "grenades" ||
    /(?:^|[\s_-])grenades$/i.test(base) ||
    /\bgrenades?\b/i.test(base)
  );
}

export function isGrenadeC4File(name: string): boolean {
  return isC4File(name) || isGrenadesFile(name);
}
