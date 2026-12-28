import {
  isC4File,
  isGrenadesFile,
  REQUIRED_WEAPON_SKINS,
} from "#lib/data/constants";
import type { ArmMode, LoadoutSnapshot, ModCatalog } from "#lib/types";
import {
  findModFile,
  findSkin,
  knifeHasSkins,
  navSkinItems,
  skinsForKey,
} from "#lib/utils/catalog";
import { fileName, weaponKey } from "#lib/utils/names";

export interface SelectionState {
  weaponPicks: Record<string, string>;
  skins: Record<string, string>;
  knifePick: string | null;
  knifeSkin: string | null;
  armMode: ArmMode | null;
  arm: string | null;
  glove: string | null;
  sleeve: string | null;
  c4Mode: ArmMode | null;
  grenadesMode: ArmMode | null;
}

export interface Completion {
  filled: number;
  total: number;
  missing: string[];
  complete: boolean;
}

function emptySelection(): SelectionState {
  return {
    weaponPicks: {},
    skins: {},
    knifePick: null,
    knifeSkin: null,
    armMode: null,
    arm: null,
    glove: null,
    sleeve: null,
    c4Mode: null,
    grenadesMode: null,
  };
}

function sameText(
  a: string | null,
  b: string | null,
  ignoreCase = false,
): boolean {
  if (a === null || b === null) return a === b;
  return ignoreCase ? a.toLowerCase() === b.toLowerCase() : a === b;
}

function samePicks(
  a: Record<string, string>,
  b: Record<string, string>,
  ignoreCase = false,
): boolean {
  const keys = Object.keys(a);
  if (keys.length !== Object.keys(b).length) return false;
  return keys.every((key) => {
    const left = a[key];
    const right = b[key];
    if (left === undefined || right === undefined) return left === right;
    return ignoreCase
      ? left.toLowerCase() === right.toLowerCase()
      : left === right;
  });
}

function sameSelection(a: LoadoutSnapshot, b: LoadoutSnapshot): boolean {
  const aC4 = a.c4Mode ?? a.grenadeC4Mode ?? null;
  const bC4 = b.c4Mode ?? b.grenadeC4Mode ?? null;
  const aGrenades = a.grenadesMode ?? a.grenadeC4Mode ?? null;
  const bGrenades = b.grenadesMode ?? b.grenadeC4Mode ?? null;
  return (
    samePicks(a.weaponPicks, b.weaponPicks, true) &&
    samePicks(a.selectedSkins, b.selectedSkins) &&
    sameText(a.knifePick, b.knifePick, true) &&
    sameText(a.knifeSkin, b.knifeSkin) &&
    sameText(a.glove, b.glove) &&
    sameText(a.sleeve, b.sleeve) &&
    sameText(a.arm, b.arm) &&
    a.cssArmsMode === b.cssArmsMode &&
    a.armModeChosen === b.armModeChosen &&
    sameText(aC4, bC4) &&
    sameText(aGrenades, bGrenades)
  );
}

class SelectionStore {
  state = $state<SelectionState>(emptySelection());
  #activeLoadout = $state<string | null>(null);
  #activeBaseline = $state<LoadoutSnapshot | null>(null);

  get activeLoadoutName(): string | null {
    if (!this.#activeLoadout || !this.#activeBaseline) return null;
    return sameSelection(this.toSnapshot(), this.#activeBaseline)
      ? this.#activeLoadout
      : null;
  }

  setActiveLoadout(name: string): void {
    this.#activeLoadout = name;
    this.#activeBaseline = this.toSnapshot();
  }

  clearActiveLoadout(name?: string): void {
    if (name !== undefined && this.#activeLoadout !== name) return;
    this.#activeLoadout = null;
    this.#activeBaseline = null;
  }

  renameActiveLoadout(oldName: string, newName: string): void {
    if (this.#activeLoadout === oldName) this.#activeLoadout = newName;
  }

  clearWeapons(): void {
    this.state.weaponPicks = {};
    this.state.skins = {};
    this.state.knifePick = null;
    this.state.knifeSkin = null;
    this.state.glove = null;
    this.state.sleeve = null;
  }

  pickWeapon(slot: string, variant: string): void {
    if (this.state.weaponPicks[slot] === variant) {
      if (this.state.armMode !== "css") return;
      const next = { ...this.state.weaponPicks };
      delete next[slot];
      this.state.weaponPicks = next;
      return;
    }
    this.state.weaponPicks = { ...this.state.weaponPicks, [slot]: variant };
  }

  toggleSkin(key: string, path: string): boolean {
    const next = { ...this.state.skins };
    if (next[key] === path) {
      delete next[key];
      this.state.skins = next;
      return false;
    }
    next[key] = path;
    this.state.skins = next;
    return true;
  }

  selectSkin(key: string, path: string): void {
    this.state.skins = { ...this.state.skins, [key]: path };
  }

  isSkinSelected(key: string, path: string): boolean {
    return this.state.skins[key] === path;
  }

  pickKnife(variant: string): void {
    if (this.state.knifePick === variant) return;
    this.state.knifePick = variant;
    this.state.knifeSkin = null;
  }

  pickKnifeSkin(path: string | null): void {
    this.state.knifeSkin = path;
  }

  clearKnife(): void {
    this.state.knifePick = null;
    this.state.knifeSkin = null;
  }

  setArmMode(mode: ArmMode): void {
    this.state.armMode = mode;
  }

  setC4Mode(mode: ArmMode): void {
    this.state.c4Mode = mode;
  }

  setGrenadesMode(mode: ArmMode): void {
    this.state.grenadesMode = mode;
  }

  setCosmetic(kind: "arm" | "glove" | "sleeve", path: string | null): void {
    this.state[kind] = path;
  }

  toSnapshot(loadoutName?: string): LoadoutSnapshot {
    const selectedSkins: Record<string, string> = {};
    for (const [key, path] of Object.entries(this.state.skins)) {
      selectedSkins[key] = fileName(path);
    }
    return {
      weaponPicks: { ...this.state.weaponPicks },
      selectedSkins,
      knifePick: this.state.knifePick,
      knifeSkin: this.state.knifeSkin ? fileName(this.state.knifeSkin) : null,
      glove: this.state.glove ? fileName(this.state.glove) : null,
      sleeve: this.state.sleeve ? fileName(this.state.sleeve) : null,
      arm: this.state.arm ? fileName(this.state.arm) : null,
      cssArmsMode: this.state.armMode === "css",
      armModeChosen: this.state.armMode !== null,
      c4Mode: this.state.c4Mode,
      grenadesMode: this.state.grenadesMode,
      loadoutName,
    };
  }

  applySnapshot(snapshot: LoadoutSnapshot, catalog: ModCatalog): string[] {
    const warnings: string[] = [];
    const next = emptySelection();

    for (const [slot, variant] of Object.entries(snapshot.weaponPicks)) {
      const option = catalog.pickOne[slot]?.find(
        (o) => o.variant.toLowerCase() === variant.toLowerCase(),
      );
      if (option) next.weaponPicks[slot] = option.variant;
      else warnings.push(`Weapon slot "${slot}" is not available in this mod.`);
    }

    for (const [key, file] of Object.entries(snapshot.selectedSkins)) {
      const hit = findSkin(catalog, file, key);
      if (hit) next.skins[hit.key] = hit.skin.path;
      else warnings.push(`Skin "${file}" was not found in this mod.`);
    }

    if (snapshot.knifePick) {
      const option = catalog.pickOne.Knife?.find(
        (o) => o.variant.toLowerCase() === snapshot.knifePick?.toLowerCase(),
      );
      if (option) {
        next.knifePick = option.variant;
        if (snapshot.knifeSkin) {
          const hit = findSkin(
            catalog,
            snapshot.knifeSkin,
            weaponKey("knife", option.variant),
          );
          if (hit) next.knifeSkin = hit.skin.path;
          else
            warnings.push(`Knife skin "${snapshot.knifeSkin}" was not found.`);
        }
      } else {
        warnings.push(
          `Knife "${snapshot.knifePick}" is not available in this mod.`,
        );
      }
    }

    if (snapshot.arm) {
      const hit = findModFile(catalog.arms, snapshot.arm);
      if (hit) next.arm = hit.path;
    }
    if (snapshot.glove) {
      const hit = findModFile(catalog.gloves, snapshot.glove);
      if (hit) next.glove = hit.path;
    }
    if (snapshot.sleeve) {
      const hit = findModFile(catalog.sleeves, snapshot.sleeve);
      if (hit) next.sleeve = hit.path;
    }

    if (snapshot.armModeChosen) {
      next.armMode = snapshot.cssArmsMode ? "css" : "csgo";
    }
    // Old snapshots predate these fields; keep previous behavior (mod files exported).
    const legacyGrenadeC4 = snapshot.grenadeC4Mode;
    next.c4Mode =
      snapshot.c4Mode !== undefined
        ? snapshot.c4Mode
        : legacyGrenadeC4 !== undefined
          ? legacyGrenadeC4
          : "csgo";
    next.grenadesMode =
      snapshot.grenadesMode !== undefined
        ? snapshot.grenadesMode
        : legacyGrenadeC4 !== undefined
          ? legacyGrenadeC4
          : "csgo";

    this.state = next;
    return warnings;
  }

  selectedFilePaths(catalog: ModCatalog): string[] {
    const paths: string[] = [];

    // In CS:GO arms mode export all required base files.
    // In CS:S arms mode export only explicitly selected items (+ CSS arms file below).
    if (this.state.armMode === "csgo") {
      for (const file of catalog.required) paths.push(file.path);
    } else if (this.state.armMode === "css") {
      const neededBases: { slotCode: string; label: string }[] = [];
      for (const item of navSkinItems(catalog)) {
        if (!this.state.skins[item.key]) continue;
        if (item.pickOneSlot) continue;
        neededBases.push({ slotCode: item.slotCode, label: item.label });
      }

      for (const file of catalog.required) {
        if (isC4File(file.name)) {
          if (this.state.c4Mode === "csgo") paths.push(file.path);
          continue;
        }
        if (isGrenadesFile(file.name)) {
          if (this.state.grenadesMode === "csgo") paths.push(file.path);
          continue;
        }

        const n = (s: string) => s.toLowerCase().replace(/[^a-z0-9]/g, "");
        const fn = n(file.displayName);
        const fn2 = n(file.name);
        const needed = neededBases.some(({ slotCode, label }) => {
          const sc = n(slotCode);
          const lb = n(label);
          return (
            (sc.length > 0 && (fn.includes(sc) || fn2.includes(sc))) ||
            (lb.length > 0 &&
              (fn.includes(lb) || lb.includes(fn) || fn2.includes(lb)))
          );
        });
        if (needed) paths.push(file.path);
      }
    }

    for (const [slot, variant] of Object.entries(this.state.weaponPicks)) {
      const option = catalog.pickOne[slot]?.find((o) => o.variant === variant);
      if (option) paths.push(option.path);
    }

    if (this.state.knifePick) {
      const knife = catalog.pickOne.Knife?.find(
        (o) => o.variant === this.state.knifePick,
      );
      if (knife) paths.push(knife.path);
    }
    if (this.state.knifeSkin) paths.push(this.state.knifeSkin);
    paths.push(...this.activeSkinPaths(catalog));

    if (this.state.armMode === "css") {
      if (paths.length > 0) {
        const scriptsAndSounds = catalog.required.find((f) =>
          f.name.toLowerCase().includes("scripts and sounds"),
        );
        if (scriptsAndSounds && !paths.includes(scriptsAndSounds.path)) {
          paths.push(scriptsAndSounds.path);
        }
        if (catalog.cssArmsFile && !paths.includes(catalog.cssArmsFile)) {
          paths.push(catalog.cssArmsFile);
        }
      }
    } else {
      if (catalog.cssArmsInvisible) paths.push(catalog.cssArmsInvisible);
      for (const path of [
        this.state.arm,
        this.state.glove,
        this.state.sleeve,
      ]) {
        if (path) paths.push(path);
      }
    }
    return paths;
  }

  activeSkinPaths(catalog: ModCatalog): string[] {
    const navByKey = new Map(
      navSkinItems(catalog).map((item) => [item.key, item]),
    );
    const out: string[] = [];
    for (const [key, path] of Object.entries(this.state.skins)) {
      const item = navByKey.get(key);
      if (!item) continue;
      if (item.pickOneSlot) {
        const picked = this.state.weaponPicks[item.pickOneSlot];
        if (!picked || picked.toLowerCase() !== item.variant.toLowerCase())
          continue;
      }
      out.push(path);
    }
    return out;
  }

  randomize(catalog: ModCatalog): void {
    const next = emptySelection();
    const randomOf = <T>(list: T[]): T | undefined =>
      list.length > 0
        ? list[Math.floor(Math.random() * list.length)]
        : undefined;

    for (const [slot, options] of Object.entries(catalog.pickOne)) {
      const pick = randomOf(options);
      if (!pick) continue;
      if (slot === "Knife") next.knifePick = pick.variant;
      else next.weaponPicks[slot] = pick.variant;
    }

    for (const item of navSkinItems(catalog)) {
      if (item.pickOneSlot) {
        const picked = next.weaponPicks[item.pickOneSlot];
        if (!picked || picked.toLowerCase() !== item.variant.toLowerCase())
          continue;
      }
      const skin = randomOf(catalog.skins[item.key] ?? []);
      if (skin) next.skins[item.key] = skin.path;
    }

    if (next.knifePick) {
      const knifeOption = catalog.pickOne.Knife?.find(
        (o) => o.variant === next.knifePick,
      );
      if (knifeOption) {
        const knifeSkins = skinsForKey(
          catalog,
          weaponKey("knife", knifeOption.variant),
        );
        const skin = randomOf(knifeSkins);
        if (skin) next.knifeSkin = skin.path;
      }
    }

    next.armMode = Math.random() < 0.5 ? "csgo" : "css";
    if (next.armMode === "csgo") {
      next.arm = randomOf(catalog.arms)?.path ?? null;
      next.glove = randomOf(catalog.gloves)?.path ?? null;
      next.sleeve = randomOf(catalog.sleeves)?.path ?? null;
    } else {
      next.c4Mode = Math.random() < 0.5 ? "csgo" : "css";
      next.grenadesMode = Math.random() < 0.5 ? "csgo" : "css";
    }

    this.state = next;
  }

  completion(catalog: ModCatalog): Completion {
    const missing: string[] = [];
    let total = 0;
    let filled = 0;
    const check = (ok: boolean, label: string, count = true) => {
      if (count) {
        total += 1;
        if (ok) filled += 1;
      }
      if (!ok) missing.push(label);
    };

    check(this.state.armMode !== null, "Arm mode", false);

    if (this.state.armMode === "css") {
      const hasExportableSelection = this.selectedFilePaths(catalog).length > 0;
      check(
        hasExportableSelection,
        "Select at least one mod item to export",
        false,
      );
    }

    if (this.state.armMode === "csgo") {
      for (const slot of Object.keys(catalog.pickOne)) {
        if (slot === "Knife") continue;
        check(!!this.state.weaponPicks[slot], `Weapon model: ${slot}`, false);
      }

      const navItems = navSkinItems(catalog);

      for (const item of navItems) {
        if (item.pickOneSlot) continue;
        const needsSkin = REQUIRED_WEAPON_SKINS.some(
          (w) => w.slotCode === item.slotCode && w.variant === item.variant,
        );
        if (!needsSkin) continue;
        check(!!this.state.skins[item.key], item.label);
      }

      for (const slot of Object.keys(catalog.pickOne)) {
        if (slot === "Knife") continue;
        const picked = this.state.weaponPicks[slot];
        const pickedItem = picked
          ? navItems.find(
              (i) =>
                i.pickOneSlot?.toLowerCase() === slot.toLowerCase() &&
                i.variant.toLowerCase() === picked.toLowerCase(),
            )
          : undefined;
        const ok = !!(pickedItem && this.state.skins[pickedItem.key]);
        const label = pickedItem?.label ?? slot;
        check(ok, label);
      }

      if (this.state.knifePick) {
        const hasSkins = knifeHasSkins(catalog, this.state.knifePick);
        if (hasSkins) check(!!this.state.knifeSkin, "Knife skin");
      } else {
        check(false, "Knife model");
      }

      check(!!this.state.arm, "Arms", false);
      check(!!this.state.glove, "Gloves");
      check(!!this.state.sleeve, "Sleeves");
    }

    return { filled, total, missing, complete: missing.length === 0 };
  }
}

export const selection = new SelectionStore();
