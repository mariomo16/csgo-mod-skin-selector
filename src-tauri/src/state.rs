use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

use tauri::{AppHandle, Manager};

use crate::{
    error::{AppError, AppResult},
    models::UserData,
};

pub struct AppState {
    base_dir: PathBuf,
    user_data_path: PathBuf,
    lock: Mutex<()>,
}

impl AppState {
    pub fn new(app: &AppHandle) -> AppResult<Self> {
        let base_dir = app
            .path()
            .app_local_data_dir()
            .map_err(|e| AppError::msg(format!("Could not resolve app data directory: {e}")))?;
        fs::create_dir_all(&base_dir)?;
        let loadouts = base_dir.join("loadouts");
        let user_data_path = base_dir.join("user-data.json");
        Ok(Self {
            base_dir,
            user_data_path,
            lock: Mutex::new(()),
        })
    }

    pub fn base_dir(&self) -> &Path {
        &self.base_dir
    }

    pub fn mods_dir(&self) -> PathBuf {
        self.base_dir.join("mod-files")
    }

    pub fn loadouts_dir(&self) -> PathBuf {
        self.base_dir.join("loadouts")
    }

    pub fn export_history_path(&self) -> PathBuf {
        self.base_dir.join("export-history.json")
    }

    pub fn load_user_data(&self) -> UserData {
        let _guard = self.lock.lock().unwrap_or_else(|p| p.into_inner());
        self.read_user_data_unlocked()
    }

    fn read_user_data_unlocked(&self) -> UserData {
        match fs::read_to_string(&self.user_data_path) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            Err(_) => UserData::default(),
        }
    }

    fn write_user_data_unlocked(&self, data: &UserData) -> AppResult<()> {
        if let Some(parent) = self.user_data_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(data)?;
        let tmp = self.user_data_path.with_extension("json.tmp");
        fs::write(&tmp, json)?;
        fs::rename(&tmp, &self.user_data_path)?;
        Ok(())
    }

    pub fn update_user_data<T>(&self, f: impl FnOnce(&mut UserData) -> T) -> AppResult<T> {
        let _guard = self.lock.lock().unwrap_or_else(|p| p.into_inner());
        let mut data = self.read_user_data_unlocked();
        let out = f(&mut data);
        self.write_user_data_unlocked(&data)?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state_in(dir: &Path) -> AppState {
        AppState {
            base_dir: dir.to_path_buf(),
            user_data_path: dir.join("user-data.json"),
            lock: Mutex::new(()),
        }
    }

    #[test]
    fn user_data_roundtrip_and_update() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        assert!(state.load_user_data().loadouts.is_empty());

        state
            .update_user_data(|d| {
                d.favorites.push("ak-47|asiimov".into());
                d.settings.accent = "blue".into();
            })
            .unwrap();

        let loaded = state.load_user_data();
        assert_eq!(loaded.favorites, vec!["ak-47|asiimov"]);
        assert_eq!(loaded.settings.accent, "blue");
    }

    #[test]
    fn corrupt_user_data_falls_back_to_defaults() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        fs::write(tmp.path().join("user-data.json"), "{not json").unwrap();
        assert!(state.load_user_data().favorites.is_empty());
    }
}
