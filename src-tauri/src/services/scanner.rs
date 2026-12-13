use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use walkdir::WalkDir;

use crate::{
    error::{AppError, AppResult},
    models::{ModCatalog, ModFile, SkinOption, SleeveCategories, WeaponOption},
};

pub const MIN_VPK_COUNT: usize = 1700;

pub fn find_files_root(mod_root: &Path) -> AppResult<PathBuf> {
    if mod_root.join("Required Files + Weapons").is_dir() || mod_root.join("skins").is_dir() {
        return Ok(mod_root.to_path_buf());
    }
    let candidates = [
        mod_root.join("files"),
        mod_root.join("CSGOMod_Files").join("files"),
        mod_root.join("ModFiles").join("CSGOMod_Files").join("files"),
    ];
    for candidate in candidates {
        if candidate.is_dir() {
            return Ok(candidate);
        }
    }
    Err(AppError::msg(
        "Could not find the mod files. Select either the CSGOMod_Files folder (it contains a 'files' subfolder) or a parent folder that contains CSGOMod_Files.",
    ))
}

pub fn count_vpks(dir: &Path) -> usize {
    if !dir.exists() {
        return 0;
    }
    WalkDir::new(dir)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file() && is_vpk(e.path()))
        .count()
}

pub fn scan_mod_files(mod_root: &Path) -> AppResult<ModCatalog> {
    let files_root = find_files_root(mod_root)?;
    let total_vpks = count_vpks(&files_root);
    if total_vpks < MIN_VPK_COUNT {
        return Err(AppError::msg(format!(
            "Only {total_vpks} .vpk files found (expected at least {MIN_VPK_COUNT}). \
             Your mod files may be corrupt or incomplete - please re-download them."
        )));
    }
    let mut catalog = build_catalog(&files_root)?;
    catalog.total_vpks = total_vpks;
    Ok(catalog)
}

pub fn build_catalog(files_root: &Path) -> AppResult<ModCatalog> {
    let mut catalog = ModCatalog::default();

    // Required files + weapons.
    let required_dir = files_root.join("Required Files + Weapons");
    if required_dir.is_dir() {
        for entry in fs::read_dir(&required_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() && is_vpk(&path) {
                catalog.required.push(mod_file(&path));
            }
        }
        catalog
            .required
            .sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    }

    // Required pick-one weapons.
    let pick_one_root = files_root.join("Required Pick-One Weapons");
    if pick_one_root.is_dir() {
        for entry in fs::read_dir(&pick_one_root)? {
            let entry = entry?;
            let slot_path = entry.path();
            if !slot_path.is_dir() {
                continue;
            }
            let slot_name = entry
                .file_name()
                .to_string_lossy()
                .replace(" (pick ONE)", "")
                .trim()
                .to_string();
            let mut options = Vec::new();
            for file in fs::read_dir(&slot_path)? {
                let file = file?;
                let path = file.path();
                if !path.is_file() || !is_vpk(&path) {
                    continue;
                }
                let parsed = parse_vpk_name(&file.file_name().to_string_lossy());
                options.push(WeaponOption {
                    name: file.file_name().to_string_lossy().to_string(),
                    path: path.to_string_lossy().to_string(),
                    display_name: parsed.display_name,
                    variant: parsed.variant,
                    slot_code: parsed.slot_code,
                });
            }
            options.sort_by(|a, b| {
                a.display_name
                    .to_lowercase()
                    .cmp(&b.display_name.to_lowercase())
            });
            catalog.pick_one.insert(slot_name, options);
        }
    }

    // Skins
    let skins_root = files_root.join("skins");
    if skins_root.is_dir() {
        let cosmetics_root = skins_root.join("ARMS SLEEVES GLOVES");
        let gloves_dir = cosmetics_root.join("gloves");
        if gloves_dir.is_dir() {
            collect_vpks_recursive(&gloves_dir, &mut catalog.gloves);
        }

        let sleeves_dir = cosmetics_root.join("sleeves");
        if sleeves_dir.is_dir() {
            collect_vpks_recursive(&sleeves_dir, &mut catalog.sleeves);
            let mut categories = SleeveCategories::default();
            for sleeve in &catalog.sleeves {
                match categorise_sleeve(&sleeve.display_name, &sleeve.path) {
                    "watch" => categories.watches.push(sleeve.clone()),
                    "none" => categories.none.push(sleeve.clone()),
                    _ => categories.sleeves.push(sleeve.clone()),
                }
            }
            catalog.sleeve_categories = categories;
        }

        let arms_dir = cosmetics_root.join("arms");
        if arms_dir.is_dir() {
            for entry in fs::read_dir(&arms_dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.is_file() && is_vpk(&path) {
                    catalog.arms.push(mod_file(&path));
                }
            }
            catalog.arms.sort_by(|a, b| {
                a.display_name
                    .to_lowercase()
                    .cmp(&b.display_name.to_lowercase())
            });

            let css_dir = arms_dir.join("cssarms (may or may not work)");
            if css_dir.is_dir() {
                for entry in fs::read_dir(&css_dir)? {
                    let entry = entry?;
                    let path = entry.path();
                    if !path.is_file() || !is_vpk(&path) {
                        continue;
                    }
                    let lower = entry.file_name().to_string_lossy().to_lowercase();
                    if lower.contains("invisible") {
                        catalog.css_arms_invisible = Some(path.to_string_lossy().to_string());
                    } else if lower.contains("css arms") {
                        catalog.css_arms_file = Some(path.to_string_lossy().to_string());
                    }
                }
            }
        }

        for folder in ["GUN", "KNIFE"] {
            let dir = skins_root.join(folder);
            if !dir.is_dir() {
                continue;
            }
            let mut files = Vec::new();
            collect_vpks_recursive_paths(&dir, &mut files);
            for path in files {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                let parsed = parse_vpk_name(&name);
                if parsed.skin_name.is_empty() {
                    continue;
                }
                let key = build_weapon_key(&parsed.slot_code, &parsed.variant);
                catalog.skins.entry(key).or_default().push(SkinOption {
                    name,
                    path: path.to_string_lossy().to_string(),
                    display_name: parsed.skin_name,
                    variant: parsed.variant,
                    slot_code: parsed.slot_code,
                });
            }
        }
    }

    merge_canonical_keys(&mut catalog.skins);
    for list in catalog.skins.values_mut() {
        list.sort_by(|a, b| {
            a.display_name
                .to_lowercase()
                .cmp(&b.display_name.to_lowercase())
        });
    }

    Ok(catalog)
}

fn merge_canonical_keys(skins: &mut BTreeMap<String, Vec<SkinOption>>) {
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for key in skins.keys() {
        groups
            .entry(key.replace('-', " "))
            .or_default()
            .push(key.clone());
    }
    for originals in groups.into_values() {
        if originals.len() <= 1 {
            continue;
        }
        let mut sorted = originals;
        sorted.sort_by_key(|k| std::cmp::Reverse(skins.get(k).map(Vec::len).unwrap_or(0)));
        let primary = sorted[0].clone();
        for other in sorted.iter().skip(1) {
            let extra = skins.remove(other).unwrap_or_default();
            if let Some(list) = skins.get_mut(&primary) {
                list.extend(extra);
            }
        }
    }
}

pub fn build_weapon_key(slot_code: &str, variant: &str) -> String {
    format!("{}::{}", slot_code.to_lowercase(), variant.to_lowercase())
}

#[derive(Debug, Default)]
pub struct ParsedVpkName {
    pub slot_code: String,
    pub variant: String,
    pub skin_name: String,
    pub display_name: String,
}

pub fn parse_vpk_name(filename: &str) -> ParsedVpkName {
    let base = strip_vpk_ext(filename);
    let no_prefix = strip_number_prefix(&base);
    let (slot_code, after_slot) = parse_slot_prefix(&no_prefix);
    let (variant, skin_name) = split_variant_and_skin(&after_slot);
    ParsedVpkName {
        display_name: if skin_name.is_empty() {
            variant.clone()
        } else {
            skin_name.clone()
        },
        slot_code,
        variant,
        skin_name,
    }
}

fn split_variant_and_skin(s: &str) -> (String, String) {
    if let Some(idx) = find_variant_separator(s) {
        let variant = s[..idx].trim().to_string();
        let rest = &s[idx..];
        let skin = rest.trim_start();
        // Drop the leading "L" separator itself.
        let skin = skin
            .strip_prefix(['l', 'L'])
            .map(str::trim_start)
            .unwrap_or(skin)
            .trim()
            .to_string();
        (variant, skin)
    } else {
        (s.trim().to_string(), String::new())
    }
}

fn find_variant_separator(s: &str) -> Option<usize> {
    let chars: Vec<(usize, char)> = s.char_indices().collect();
    for i in 0..chars.len() {
        if chars[i].1 != ' ' && chars[i].1 != '\t' {
            continue;
        }
        let mut j = i;
        while j < chars.len() && (chars[j].1 == ' ' || chars[j].1 == '\t') {
            j += 1;
        }
        if j < chars.len() && (chars[j].1 == 'l' || chars[j].1 == 'L') {
            let mut k = j + 1;
            while k < chars.len() && (chars[k].1 == ' ' || chars[k].1 == '\t') {
                k += 1;
            }
            if k > j + 1 && k < chars.len() {
                return Some(chars[i].0);
            }
        }
    }
    None
}

fn parse_slot_prefix(s: &str) -> (String, String) {
    let trimmed = s.trim_start();
    if let Some(rest) = trimmed.strip_prefix('(') {
        if let Some(end) = rest.find(')') {
            let slot = rest[..end].trim().to_lowercase();
            let after = rest[end + 1..].trim_start().to_string();
            return (slot, after);
        }
    }
    (String::new(), s.to_string())
}

fn strip_vpk_ext(name: &str) -> String {
    let lower = name.to_lowercase();
    if lower.ends_with(".vpk") {
        name[..name.len() - 4].to_string()
    } else {
        name.to_string()
    }
}

fn strip_number_prefix(s: &str) -> String {
    let trimmed = s.trim_start();
    let mut chars = trimmed.char_indices().peekable();
    let mut digits_end = 0;
    while let Some((idx, c)) = chars.peek().copied() {
        if c.is_ascii_digit() {
            digits_end = idx + c.len_utf8();
            chars.next();
        } else {
            break;
        }
    }
    if digits_end == 0 {
        return trimmed.to_string();
    }
    let rest = trimmed[digits_end..].trim_start();
    if let Some(after_dash) = rest.strip_prefix('-') {
        return after_dash.trim_start().to_string();
    }
    trimmed.to_string()
}

fn strip_prefix_ci(s: &str, prefix: &str) -> String {
    if s.len() >= prefix.len() && s[..prefix.len()].eq_ignore_ascii_case(prefix) {
        s[prefix.len()..].to_string()
    } else {
        s.to_string()
    }
}

pub fn cosmetic_display_name(filename: &str) -> String {
    let name = strip_vpk_ext(filename);
    let name = strip_number_prefix(&name);
    let name = strip_prefix_ci(&name, "csgo mod - ");
    let name = strip_prefix_ci(&name, "css ");
    name.trim().to_string()
}

pub fn categorise_sleeve(display_name: &str, file_path: &str) -> &'static str {
    let lower = display_name.to_lowercase();
    let path_lower = file_path.to_lowercase().replace('\\', "/");
    let in_watch_folder = path_lower.contains("/watch/") || path_lower.contains("/watches/");
    let in_none_folder = path_lower.contains("/no sleeve")
        || path_lower.contains("/bare")
        || path_lower.contains("/none/");
    if in_watch_folder || (lower.contains("watch") && lower.contains("no sleeves")) {
        return "watch";
    }
    if in_none_folder
        || lower.contains("no sleeves")
        || lower.contains("bare arms")
        || lower.contains("no sleeve")
    {
        return "none";
    }
    "sleeve"
}

fn is_vpk(path: &Path) -> bool {
    path.extension()
        .map(|e| e.to_string_lossy().eq_ignore_ascii_case("vpk"))
        .unwrap_or(false)
}

fn mod_file(path: &Path) -> ModFile {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    ModFile {
        display_name: cosmetic_display_name(&name),
        name,
        path: path.to_string_lossy().to_string(),
    }
}

fn collect_vpks_recursive(dir: &Path, out: &mut Vec<ModFile>) {
    for entry in WalkDir::new(dir).into_iter().filter_map(Result::ok) {
        if entry.file_type().is_file() && is_vpk(entry.path()) {
            out.push(mod_file(entry.path()));
        }
    }
}

fn collect_vpks_recursive_paths(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in WalkDir::new(dir).into_iter().filter_map(Result::ok) {
        if entry.file_type().is_file() && is_vpk(entry.path()) {
            out.push(entry.path().to_path_buf());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;

    fn touch(path: &Path) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        File::create(path).unwrap();
    }

    #[test]
    fn parses_vpk_names() {
        let p = parse_vpk_name("001 - (ak-47) AK-47 L Asiimov.vpk");
        assert_eq!(p.slot_code, "ak-47");
        assert_eq!(p.variant, "AK-47");
        assert_eq!(p.skin_name, "Asiimov");

        let p = parse_vpk_name("(m4a1) M4A1-S.vpk");
        assert_eq!(p.slot_code, "m4a1");
        assert_eq!(p.variant, "M4A1-S");
        assert_eq!(p.skin_name, "");

        let p = parse_vpk_name("00 - CSGO Mod - gloves - sport gloves L Pandora's Box.vpk");
        assert_eq!(p.slot_code, "");
        assert_eq!(p.variant, "CSGO Mod - gloves - sport gloves");
        assert_eq!(p.skin_name, "Pandora's Box");
    }

    #[test]
    fn cosmetic_names_are_cleaned() {
        assert_eq!(
            cosmetic_display_name("00 - CSGO Mod - Sport Gloves.vpk"),
            "Sport Gloves"
        );
        assert_eq!(cosmetic_display_name("CSS Arms.vpk"), "Arms");
    }

    #[test]
    fn sleeve_categories() {
        assert_eq!(categorise_sleeve("No Sleeves", "x.vpk"), "none");
        assert_eq!(categorise_sleeve("No Sleeves Gold Watch", "x.vpk"), "watch");
        assert_eq!(
            categorise_sleeve("Something", "C:/m/sleeves/watches/x.vpk"),
            "watch"
        );
        assert_eq!(categorise_sleeve("Red Sleeve", "x.vpk"), "sleeve");
    }

    #[test]
    fn builds_catalog_from_synthetic_tree() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("CSGOMod_Files");
        let files = root.join("files");

        touch(&files.join("Required Files + Weapons").join("base.vpk"));
        touch(
            &files
                .join("Required Pick-One Weapons")
                .join("M4A1 (pick ONE)")
                .join("(m4a1) M4A4.vpk"),
        );
        touch(
            &files
                .join("skins")
                .join("GUN")
                .join("(ak-47) AK-47 L Asiimov.vpk"),
        );
        touch(
            &files
                .join("skins")
                .join("GUN")
                .join("(ak 47) AK-47 L Redline.vpk"),
        );
        touch(
            &files
                .join("skins")
                .join("ARMS SLEEVES GLOVES")
                .join("gloves")
                .join("glove.vpk"),
        );
        touch(
            &files
                .join("skins")
                .join("ARMS SLEEVES GLOVES")
                .join("sleeves")
                .join("watches")
                .join("watch.vpk"),
        );
        touch(
            &files
                .join("skins")
                .join("ARMS SLEEVES GLOVES")
                .join("arms")
                .join("cssarms (may or may not work)")
                .join("CSS Arms.vpk"),
        );

        let catalog = build_catalog(&files).unwrap();
        assert_eq!(catalog.required.len(), 1);
        assert!(catalog.pick_one.contains_key("M4A1"));
        // hyphen and space keys merge into a single list
        assert_eq!(catalog.skins.len(), 1);
        let ak = catalog.skins.values().next().expect("ak skins");
        assert_eq!(ak.len(), 2);
        assert_eq!(catalog.gloves.len(), 1);
        assert_eq!(catalog.sleeve_categories.watches.len(), 1);
        assert!(catalog.css_arms_file.is_some());
    }

    #[test]
    fn find_files_root_reports_missing_structure() {
        let tmp = tempfile::tempdir().unwrap();
        let err = find_files_root(tmp.path()).unwrap_err();
        assert!(err.to_string().contains("Could not find the mod files"));
    }
}
