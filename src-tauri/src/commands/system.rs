use std::path::Path;

use tauri::State;

use crate::{
    models::{AppInfo, DiskSpace, PathValidation, SizeInfo},
    services::system,
    state::AppState,
};

#[tauri::command]
pub fn app_info(state: State<'_, AppState>) -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        base_dir: state.base_dir().to_string_lossy().to_string(),
        mods_dir: state.mods_dir().to_string_lossy().to_string(),
        loadouts_dir: state.loadouts_dir().to_string_lossy().to_string(),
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
            path: chosen_path,
            reason: None,
            message: String::new(),
        };
    }
    let (reason, message) = if inside_custom {
        (
            "subfolder",
            "You selected a folder INSIDE of custom. Please select the \"custom\" folder itself, not a subfolder.",
        )
    } else if has_cstrike {
        (
            "wrong-cstrike-folder",
            "That's inside cstrike but not the custom folder. Please navigate to Counter-Strike Source\\cstrike\\custom\\ and select that folder.",
        )
    } else {
        (
            "not-cs-folder",
            "That doesn't look like a Counter-Strike: Source folder. Please navigate to Counter-Strike Source\\cstrike\\custom\\ and select the custom folder.",
        )
    };
    PathValidation {
        valid: false,
        path: chosen_path,
        reason: Some(reason.to_string()),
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
pub fn disk_free(path: String) -> DiskSpace {
    let free_bytes = system::disk_free(Path::new(&path));
    DiskSpace { path, free_bytes }
}

#[tauri::command]
pub fn file_sizes(paths: Vec<String>) -> SizeInfo {
    let mut bytes = 0u64;
    for path in &paths {
        if let Ok(meta) = std::fs::metadata(path) {
            if meta.is_file() {
                bytes += meta.len();
            }
        }
    }
    SizeInfo {
        bytes,
        file_count: paths.len(),
    }
}
