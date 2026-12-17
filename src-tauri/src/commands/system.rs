use std::path::Path;

use tauri::State;

use crate::{
    models::{AppInfo, PathValidation},
    services::system,
    state::AppState,
};

#[tauri::command]
pub fn app_info(state: State<'_, AppState>) -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        base_dir: state.base_dir().to_string_lossy().to_string(),
        mods_dir: state.mods_dir().to_string_lossy().to_string(),
    }
}

#[tauri::command]
pub fn detect_css_custom() -> Option<String> {
    system::detect_custom_folder().map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
pub fn validate_export_path(chosen_path: String) -> PathValidation {
    let normalized = chosen_path
        .replace('\\', "/")
        .to_lowercase()
        .trim_end_matches('/')
        .to_string();
    let ends_with_custom = normalized.ends_with("/cstrike/custom");
    let inside_custom = normalized.contains("/cstrike/custom/");
    let has_cstrike = normalized.contains("/cstrike/");

    if ends_with_custom {
        return PathValidation {
            valid: true,
            message: String::new(),
        };
    }
    let message = if inside_custom {
        "You selected a folder INSIDE of custom. Please select the \"custom\" folder itself, not a subfolder."
    } else if has_cstrike {
        "That's inside cstrike but not the custom folder. Please navigate to Counter-Strike Source\\cstrike\\custom\\ and select that folder."
    } else {
        "That doesn't look like a Counter-Strike: Source folder. Please navigate to Counter-Strike Source\\cstrike\\custom\\ and select the custom folder."
    };
    PathValidation {
        valid: false,
        message: message.to_string(),
    }
}

#[tauri::command]
pub fn check_css_installed() -> bool {
    system::detect_custom_folder().is_some()
}

#[tauri::command]
pub fn check_css_running() -> bool {
    system::is_css_running()
}

#[tauri::command]
pub fn launch_css() -> Result<(), String> {
    system::launch_css()
}

#[tauri::command]
pub fn open_path_cmd(path: String) -> Result<(), String> {
    system::open_path(Path::new(&path))
}

#[tauri::command]
pub fn open_url_cmd(url: String) -> Result<(), String> {
    system::open_url(&url)
}

#[tauri::command]
pub fn disk_free(path: String) -> u64 {
    system::disk_free(Path::new(&path))
}

#[tauri::command]
pub fn file_sizes(paths: Vec<String>) -> u64 {
    paths
        .iter()
        .filter_map(|path| std::fs::metadata(path).ok())
        .filter(|meta| meta.is_file())
        .map(|meta| meta.len())
        .sum()
}
