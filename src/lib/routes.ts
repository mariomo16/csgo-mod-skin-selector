import type { NavSkinItem } from "#lib/types";

export const pathFor = {
  overview: () => "/",
  weapons: () => "/weapons",
  skin: (item: NavSkinItem) => `/skins/${encodeURIComponent(item.key)}`,
  knife: () => "/knife",
  arms: () => "/arms",
  sleeves: () => "/sleeves",
  gloves: () => "/gloves",
  grenades: () => "/grenades",
  loadouts: () => "/loadouts",
  export: () => "/export",
  favorites: () => "/favorites",
};
