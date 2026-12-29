use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModFile {
    pub name: String,
    pub path: String,
    pub display_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponOption {
    pub path: String,
    pub display_name: String,
    pub variant: String,
    pub slot_code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkinOption {
    pub name: String,
    pub path: String,
    pub display_name: String,
    pub variant: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SleeveCategories {
    pub sleeves: Vec<ModFile>,
    pub watches: Vec<ModFile>,
    pub none: Vec<ModFile>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModCatalog {
    pub required: Vec<ModFile>,
    pub pick_one: BTreeMap<String, Vec<WeaponOption>>,
    pub skins: BTreeMap<String, Vec<SkinOption>>,
    pub gloves: Vec<ModFile>,
    pub sleeves: Vec<ModFile>,
    pub sleeve_categories: SleeveCategories,
    pub arms: Vec<ModFile>,
    pub css_arms_file: Option<String>,
    pub css_arms_invisible: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModStatus {
    pub ready: bool,
    pub path: Option<String>,
    pub zip_found: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtractProgress {
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub files_done: usize,
    pub files_total: usize,
    pub current_file: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportProgress {
    pub current: usize,
    pub total: usize,
    pub file: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportFileInfo {
    pub name: String,
    pub size: u64,
    pub is_ours: bool,
    pub is_sound_cache: bool,
    pub is_dir: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportManifest {
    pub files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportScan {
    pub files: Vec<ExportFileInfo>,
    pub manifest: Option<ExportManifest>,
    pub target_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupResult {
    pub backup_path: Option<String>,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteResult {
    pub deleted: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffResult {
    pub changed: Vec<String>,
    pub removed: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub base_dir: String,
    pub mods_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathValidation {
    pub valid: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadoutFileInfo {
    pub file_name: String,
    pub file_path: String,
    pub loadout_name: String,
    pub modified: u64,
}

fn default_accent() -> String {
    "orange".to_string()
}

fn default_card_size() -> String {
    "normal".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub export_dir: Option<String>,
    pub accent: String,
    pub card_size: String,
    pub reduced_motion: bool,
    pub show_card_names: bool,
    pub confirm_before_export: bool,
    pub confirm_before_delete: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            export_dir: None,
            accent: default_accent(),
            card_size: default_card_size(),
            reduced_motion: false,
            show_card_names: true,
            confirm_before_export: true,
            confirm_before_delete: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UserData {
    pub settings: Settings,
    pub last_session: Option<Value>,
    pub favorites: Vec<String>,
    pub last_export_dir: Option<String>,
    pub mod_dir: Option<String>,
}

impl Default for UserData {
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            last_session: None,
            favorites: Vec::new(),
            last_export_dir: None,
            mod_dir: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_data_defaults_fill_missing_fields() {
        let parsed: UserData = serde_json::from_str(r#"{"favorites":["a"]}"#).unwrap();
        assert_eq!(parsed.favorites, vec!["a"]);
        assert!(parsed.settings.confirm_before_export);
        assert!(parsed.settings.confirm_before_delete);
        assert_eq!(parsed.settings.accent, "orange");
        assert!(parsed.last_session.is_none());
    }

    #[test]
    fn settings_roundtrip() {
        let s = Settings::default();
        let json = serde_json::to_string(&s).unwrap();
        let back: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(back.accent, s.accent);
        assert_eq!(back.confirm_before_export, s.confirm_before_export);
        assert_eq!(back.confirm_before_delete, s.confirm_before_delete);
    }
}
