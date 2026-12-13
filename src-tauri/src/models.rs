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
    pub name: String,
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
    pub slot_code: String,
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
    pub total_vpks: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModStatus {
    pub ready: bool,
    pub path: Option<String>,
    pub zip_found: Option<String>,
    pub total_vpks: usize,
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
    pub success: bool,
    pub count: usize,
    pub duplicates: usize,
    pub target_dir: String,
    pub error: Option<String>,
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
    pub version: String,
    pub exported_at: u64,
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
    pub success: bool,
    pub backup_path: Option<String>,
    pub count: usize,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteResult {
    pub success: bool,
    pub deleted: usize,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyResult {
    pub ok: bool,
    pub missing: Vec<String>,
    pub size_mismatch: Vec<String>,
    pub verified: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffResult {
    pub changed: Vec<String>,
    pub removed: Vec<String>,
    pub all_new: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SizeInfo {
    pub bytes: u64,
    pub file_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub base_dir: String,
    pub mods_dir: String,
    pub loadouts_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathValidation {
    pub valid: bool,
    pub path: String,
    pub reason: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskSpace {
    pub path: String,
    pub free_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadoutFileInfo {
    pub file_name: String,
    pub file_path: String,
    pub loadout_name: String,
    pub version: Option<String>,
    pub size: u64,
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
    pub show_favorite_star: bool,
    pub confirm_before_export: bool,
    pub confirm_before_delete: bool,
    pub smart_re_export: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            export_dir: None,
            accent: default_accent(),
            card_size: default_card_size(),
            reduced_motion: false,
            show_card_names: true,
            show_favorite_star: true,
            confirm_before_export: true,
            confirm_before_delete: true,
            smart_re_export: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedLoadout {
    pub id: String,
    pub data: Value,
    pub saved_at: u64,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub locked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UserData {
    pub settings: Settings,
    pub last_session: Option<Value>,
    pub loadouts: BTreeMap<String, SavedLoadout>,
    pub favorites: Vec<String>,
    pub export_history: Vec<Value>,
    pub last_export_dir: Option<String>,
    pub mod_dir: Option<String>,
}

impl Default for UserData {
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            last_session: None,
            loadouts: BTreeMap::new(),
            favorites: Vec::new(),
            export_history: Vec::new(),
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
        assert!(parsed.loadouts.is_empty());
    }

    #[test]
    fn settings_roundtrip() {
        let s = Settings::default();
        let json = serde_json::to_string(&s).unwrap();
        let back: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(back.accent, s.accent);
        assert_eq!(back.smart_re_export, s.smart_re_export);
    }
}
