use std::{
    fs,
    path::{Path, PathBuf},
};

use tauri::{AppHandle, State};

use crate::{
    error::{AppError, AppResult},
    models::{ModCatalog, ModStatus},
    services::{archiver::{self, ExtractSummary}, scanner},
    state::AppState,
};

fn current_mod_dir(state: &AppState) -> PathBuf {
    state
        .load_user_data()
        .mod_dir
        .map(PathBuf::from)
        .unwrap_or_else(|| state.mods_dir())
}

fn find_zip_near(dir: &Path) -> Option<PathBuf> {
    let mut candidates = vec![
        dir.join("CSGOMod_Files.zip"),
        dir.parent()
            .map(|p| p.join("CSGOMod_Files.zip"))
            .unwrap_or_default(),
    ];
    for parent in [Some(dir), dir.parent()].into_iter().flatten() {
        if let Ok(entries) = fs::read_dir(parent) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_lowercase();
                if name.starts_with("csgomod_files") && name.ends_with(".zip") {
                    candidates.push(entry.path());
                }
            }
        }
    }
    candidates
        .into_iter()
        .find(|candidate| !candidate.as_os_str().is_empty() && candidate.is_file())
}

#[tauri::command]
pub fn mod_status(state: State<'_, AppState>, mod_dir: Option<String>) -> ModStatus {
    let dir = mod_dir
        .map(PathBuf::from)
        .unwrap_or_else(|| current_mod_dir(&state));
    let mut status = ModStatus {
        ready: false,
        path: Some(dir.to_string_lossy().to_string()),
        zip_found: find_zip_near(&dir).map(|p| p.to_string_lossy().to_string()),
        total_vpks: 0,
    };
    if let Ok(files_root) = scanner::find_files_root(&dir) {
        let total = scanner::count_vpks(&files_root);
        status.total_vpks = total;
        status.ready = total >= scanner::MIN_VPK_COUNT;
    }
    status
}

#[tauri::command]
pub fn set_mod_dir(state: State<'_, AppState>, path: String) -> AppResult<()> {
    state.update_user_data(|data| {
        data.mod_dir = Some(path);
    })
}

#[tauri::command]
pub async fn extract_mod_zip(
    app: AppHandle,
    state: State<'_, AppState>,
    zip_path: String,
) -> AppResult<ExtractSummary> {
    let dest = current_mod_dir(&state);
    tauri::async_runtime::spawn_blocking(move || {
        archiver::extract_zip(Path::new(&zip_path), &dest, &app)
    })
    .await
    .map_err(|e| AppError::msg(format!("Extraction task failed: {e}")))?
}

#[tauri::command]
pub async fn scan_mod_files(
    state: State<'_, AppState>,
    mod_dir: Option<String>,
) -> AppResult<ModCatalog> {
    let dir = mod_dir
        .map(PathBuf::from)
        .unwrap_or_else(|| current_mod_dir(&state));
    tauri::async_runtime::spawn_blocking(move || scanner::scan_mod_files(&dir))
        .await
        .map_err(|e| AppError::msg(format!("Scan task failed: {e}")))?
}

#[tauri::command]
pub fn delete_mod_zip(path: String) -> AppResult<bool> {
    let path = PathBuf::from(path);
    if path.is_file() {
        fs::remove_file(&path)?;
    }
    Ok(true)
}
