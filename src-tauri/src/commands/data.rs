use std::{
    fs,
    path::PathBuf,
    time::UNIX_EPOCH
};

use serde_json::Value;
use tauri::State;

use crate::{
    error::{AppError, AppResult},
    models::{LoadoutFileInfo, UserData},
    state::AppState
};

#[tauri::command]
pub fn load_user_data(state: State<'_, AppState>) -> UserData {
    state.load_user_data()
}

const EXPORT_HISTORY_LIMIT: usize = 10;

#[tauri::command]
pub fn load_export_history(state: State<'_, AppState>) -> AppResult<Vec<Value>> {
    match fs::read_to_string(state.export_history_path()) {
        Ok(raw) => Ok(serde_json::from_str(&raw).unwrap_or_default()),
        Err(_) => Ok(Vec::new())
    }
}

#[tauri::command]
pub fn save_export_history(state: State<'_, AppState>, entries: Vec<Value>) -> AppResult<()> {
    let path = state.export_history_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let capped = &entries[..entries.len().min(EXPORT_HISTORY_LIMIT)];
    fs::write(&path, serde_json::to_string_pretty(&capped)?)?;
    Ok(())
}

fn merge_preserving_mod_dir(current: &mut UserData, incoming: UserData) {
    let mod_dir = current.mod_dir.take();
    *current = incoming;
    current.mod_dir = mod_dir;
}

#[tauri::command]
pub fn save_user_data(state: State<'_, AppState>, data: UserData) -> AppResult<()> {
    state.update_user_data(move |current| merge_preserving_mod_dir(current, data))
}

fn sanitize_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .filter(|c| {
            !matches!(c, '<' | '>' | '&' | '"' | '\'' | '`' | '\\' | '/' | ':' | '*' | '?' | '|')
                && !c.is_control()
        })
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "My Loadout".to_string()
    } else {
        trimmed.chars().take(48).collect()
    }
}

#[tauri::command]
pub fn list_loadout_files(state: State<'_, AppState>) -> AppResult<Vec<LoadoutFileInfo>> {
    let dir = state.loadouts_dir();
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path
            .extension()
            .map(|e| e.eq_ignore_ascii_case("loadout"))
            .unwrap_or(false)
        {
            continue;
        }
        let meta = entry.metadata()?;
        let raw = fs::read_to_string(&path).unwrap_or_default();
        let parsed: Option<Value> = serde_json::from_str(&raw).ok();
        let loadout_name = parsed
            .as_ref()
            .and_then(|v| v.get("loadoutName"))
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| {
                path.file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default()
            });
        let version = parsed
            .as_ref()
            .and_then(|v| v.get("version"))
            .and_then(Value::as_str)
            .map(str::to_string);
        let modified = meta
            .modified()
            .ok()
            .and_then(|m| m.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        out.push(LoadoutFileInfo {
            file_name: entry.file_name().to_string_lossy().to_string(),
            file_path: path.to_string_lossy().to_string(),
            loadout_name,
            version,
            size: meta.len(),
            modified,
        });
    }
    out.sort_by_key(|f| std::cmp::Reverse(f.modified));
    Ok(out)
}

#[tauri::command]
pub fn save_loadout_file(
    state: State<'_, AppState>,
    path: Option<String>,
    name: String,
    snapshot: Value,
) -> AppResult<String> {
    let safe = sanitize_name(&name);
    let target: PathBuf = match path {
        Some(p) => PathBuf::from(p),
        None => {
            let dir = state.loadouts_dir();
            fs::create_dir_all(&dir)?;
            dir.join(format!("{safe}.loadout"))
        }
    };
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    let payload = serde_json::json!({
        "version": env!("CARGO_PKG_VERSION"),
        "id": format!("lo-{}", std::time::SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)),
        "loadoutName": safe,
        "data": snapshot,
    });
    fs::write(&target, serde_json::to_string_pretty(&payload)?)?;
    Ok(target.to_string_lossy().to_string())
}

#[tauri::command]
pub fn read_loadout_file(path: String) -> AppResult<Value> {
    let raw = fs::read_to_string(&path)?;
    let parsed: Value = serde_json::from_str(&raw)?;
    Ok(parsed)
}

#[tauri::command]
pub fn delete_loadout_file(state: State<'_, AppState>, path: String) -> AppResult<bool> {
    let dir = state.loadouts_dir();
    let dir = dir.canonicalize().unwrap_or(dir);
    let target = PathBuf::from(&path);
    let target = target.canonicalize().unwrap_or(target);
    if !target.starts_with(&dir) {
        return Err(AppError::msg(
            "Refusing to delete a file outside of the loadouts folder.",
        ));
    }
    if target.is_file() {
        fs::remove_file(&target)?;
    }
    Ok(true)
}

#[tauri::command]
pub fn open_loadouts_dir(state: State<'_, AppState>) -> AppResult<()> {
    let dir = state.loadouts_dir();
    fs::create_dir_all(&dir)?;
    crate::services::system::open_path(&dir).map_err(AppError::msg)
}

#[cfg(test)]
mod tests {
    use super::{merge_preserving_mod_dir, sanitize_name};
    use crate::models::UserData;

    #[test]
    fn sanitizes_loadout_names() {
        assert_eq!(sanitize_name("My <Loadout>"), "My Loadout");
        assert_eq!(sanitize_name("../../evil"), "....evil");
        assert_eq!(sanitize_name("   "), "My Loadout");
        assert_eq!(sanitize_name("AK-47 Asiimov"), "AK-47 Asiimov");
    }

    #[test]
    fn saving_user_data_keeps_the_backend_owned_mod_dir() {
        let mut current = UserData {
            mod_dir: Some(r"C:\CSGOMod_Files".into()),
            ..UserData::default()
        };
        let mut incoming = UserData::default();
        incoming.settings.accent = "blue".into();

        merge_preserving_mod_dir(&mut current, incoming);

        assert_eq!(current.mod_dir.as_deref(), Some(r"C:\CSGOMod_Files"));
        assert_eq!(current.settings.accent, "blue");
    }
}
