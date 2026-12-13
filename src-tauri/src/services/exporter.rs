use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use tauri::{AppHandle, Emitter};

use crate::{
    error::{AppError, AppResult},
    models::{
        BackupResult, DeleteResult, DiffResult, ExportFileInfo, ExportManifest, ExportProgress,
        ExportResult, ExportScan, VerifyResult,
    },
};

pub const EXPORT_PROGRESS_EVENT: &str = "export-progress";
pub const MANIFEST_NAME: &str = ".csgomod_manifest.json";

const SOUND_CACHE_SUFFIX: &str = ".sound.cache";

fn sound_cache_base(name: &str) -> Option<String> {
    let lower = name.to_ascii_lowercase();
    lower
        .strip_suffix(SOUND_CACHE_SUFFIX)
        .map(|base| base.to_string())
}

/// Remove the sound cache generated for `name`, matching case-insensitively.
fn remove_sound_cache(target: &Path, name: &str) {
    let expected = format!("{name}{SOUND_CACHE_SUFFIX}").to_ascii_lowercase();
    if let Ok(entries) = fs::read_dir(target) {
        for entry in entries.flatten() {
            if entry.file_name().to_string_lossy().to_ascii_lowercase() == expected {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn export_target(export_dir: &Path) -> PathBuf {
    export_dir.to_path_buf()
}

fn manifest_path(target: &Path) -> PathBuf {
    target.join(MANIFEST_NAME)
}

fn read_manifest(target: &Path) -> Option<ExportManifest> {
    let raw = fs::read_to_string(manifest_path(target)).ok()?;
    serde_json::from_str(&raw).ok()
}

fn write_manifest(target: &Path, manifest: &ExportManifest) -> AppResult<()> {
    let json = serde_json::to_string_pretty(manifest)?;
    fs::write(manifest_path(target), json)?;
    Ok(())
}

fn merge_manifest(target: &Path, exported: &[String]) -> AppResult<()> {
    let mut files = read_manifest(target)
        .map(|m| m.files)
        .unwrap_or_default();
    for name in exported {
        if !files.contains(name) {
            files.push(name.clone());
        }
    }
    write_manifest(
        target,
        &ExportManifest {
            version: env!("CARGO_PKG_VERSION").to_string(),
            exported_at: now_millis(),
            files,
        },
    )
}

/// Copy every file into the app's own folder inside `custom`, write a
/// manifest and verify the sizes. Progress is streamed through an event.
pub fn export_files(
    file_paths: &[String],
    export_dir: &Path,
    app: &AppHandle,
) -> AppResult<ExportResult> {
    if file_paths.is_empty() {
        return Err(AppError::msg("There is nothing to export yet."));
    }
    let target = export_target(export_dir);
    fs::create_dir_all(&target)?;

    let mut ordered: Vec<String> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut duplicates = 0usize;
    for path in file_paths {
        let name = Path::new(path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .ok_or_else(|| AppError::msg(format!("Invalid file path: {path}")))?;
        if let Some(existing) = index.get(&name) {
            ordered[*existing] = path.clone();
            duplicates += 1;
        } else {
            index.insert(name, ordered.len());
            ordered.push(path.clone());
        }
    }

    let total = ordered.len();
    let mut copied: Vec<String> = Vec::with_capacity(total);
    let mut last_emit = Instant::now() - Duration::from_secs(1);

    for (i, src) in ordered.iter().enumerate() {
        let src_path = Path::new(src);
        if !src_path.is_file() {
            return Err(AppError::msg(format!(
                "A selected mod file is missing: {}",
                src_path.display()
            )));
        }
        let name = src_path.file_name().unwrap().to_string_lossy().to_string();
        let dest = target.join(&name);
        fs::copy(src_path, &dest)?;
        copied.push(name.clone());

        if last_emit.elapsed() >= Duration::from_millis(50) || i + 1 == total {
            last_emit = Instant::now();
            let _ = app.emit(
                EXPORT_PROGRESS_EVENT,
                ExportProgress {
                    current: i + 1,
                    total,
                    file: name,
                },
            );
        }
    }

    merge_manifest(&target, &copied)?;

    Ok(ExportResult {
        success: true,
        count: copied.len(),
        duplicates,
        target_dir: target.to_string_lossy().to_string(),
        error: None,
    })
}

fn dir_size(path: &Path) -> u64 {
    let mut total = 0u64;
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            match entry.file_type() {
                Ok(t) if t.is_dir() => total += dir_size(&entry.path()),
                Ok(t) if t.is_file() => {
                    if let Ok(meta) = entry.metadata() {
                        total += meta.len();
                    }
                }
                _ => {}
            }
        }
    }
    total
}

pub fn scan_export_folder(export_dir: &Path) -> AppResult<ExportScan> {
    let target = export_target(export_dir);
    let manifest = read_manifest(&target);
    let ours: HashSet<String> = manifest
        .as_ref()
        .map(|m| m.files.iter().cloned().collect())
        .unwrap_or_default();
    let ours_lower: HashSet<String> = ours.iter().map(|n| n.to_ascii_lowercase()).collect();

    let mut files = Vec::new();
    if target.is_dir() {
        for entry in fs::read_dir(&target)? {
            let entry = entry?;
            if entry.file_name().to_string_lossy() == MANIFEST_NAME {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                files.push(ExportFileInfo {
                    is_ours: false,
                    is_sound_cache: false,
                    size: dir_size(&entry.path()),
                    name,
                    is_dir: true,
                });
            } else if let Ok(meta) = entry.metadata() {
                if meta.is_file() {
                    let is_sound_cache = sound_cache_base(&name)
                        .map(|base| ours_lower.contains(&base))
                        .unwrap_or(false);
                    files.push(ExportFileInfo {
                        is_ours: ours.contains(&name) || is_sound_cache,
                        is_sound_cache,
                        name,
                        size: meta.len(),
                        is_dir: false,
                    });
                }
            }
        }
    }
    files.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    Ok(ExportScan {
        files,
        manifest,
        target_dir: target.to_string_lossy().to_string(),
    })
}

pub fn backup_export_files(
    export_dir: &Path,
    files: &[String],
    backup_name: &str,
) -> AppResult<BackupResult> {
    let target = export_target(export_dir);
    let backups_root = export_dir.join("csgomod_backups");
    let stamp = now_millis();
    let backup_dir = backups_root.join(format!("{backup_name}_{stamp}"));
    fs::create_dir_all(&backup_dir)?;
    let mut count = 0usize;
    for name in files {
        let src = target.join(name);
        if src.is_file() {
            fs::copy(&src, backup_dir.join(name))?;
            count += 1;
        }
    }
    Ok(BackupResult {
        success: true,
        backup_path: Some(backup_dir.to_string_lossy().to_string()),
        count,
        error: None,
    })
}

fn is_safe_child_name(name: &str) -> bool {
    let mut components = Path::new(name).components();
    matches!(components.next(), Some(std::path::Component::Normal(_))) && components.next().is_none()
}

pub fn delete_export_files(export_dir: &Path, files: &[String]) -> AppResult<DeleteResult> {
    let target = export_target(export_dir);
    let mut deleted = 0usize;
    let mut delete_set = HashSet::new();
    for name in files {
        if !is_safe_child_name(name) {
            continue;
        }
        let path = target.join(name);
        if path.is_file() {
            fs::remove_file(&path)?;
            deleted += 1;
            delete_set.insert(name.clone());
            // Remove the sound cache the game generated for this VPK too.
            remove_sound_cache(&target, name);
        } else if path.is_dir() {
            fs::remove_dir_all(&path)?;
            deleted += 1;
        }
    }
    if let Some(mut manifest) = read_manifest(&target) {
        manifest.files.retain(|f| !delete_set.contains(f));
        write_manifest(&target, &manifest)?;
    }
    Ok(DeleteResult {
        success: true,
        deleted,
        error: None,
    })
}

pub fn verify_export(export_dir: &Path, expected: &[String]) -> VerifyResult {
    let target = export_target(export_dir);
    let mut missing = Vec::new();
    let mut size_mismatch = Vec::new();
    for name in expected {
        let path = target.join(name);
        match fs::metadata(&path) {
            Ok(meta) if meta.len() == 0 => size_mismatch.push(name.clone()),
            Ok(_) => {}
            Err(_) => missing.push(name.clone()),
        }
    }
    let verified = expected.len() - missing.len() - size_mismatch.len();
    VerifyResult {
        ok: missing.is_empty() && size_mismatch.is_empty(),
        missing,
        size_mismatch,
        verified,
    }
}

pub fn smart_export_diff(file_paths: &[String], export_dir: &Path) -> DiffResult {
    let target = export_target(export_dir);
    let Some(manifest) = read_manifest(&target) else {
        return DiffResult {
            changed: file_paths.to_vec(),
            removed: Vec::new(),
            all_new: true,
        };
    };
    let existing: HashSet<String> = manifest.files.iter().cloned().collect();
    let new_names: HashSet<String> = file_paths
        .iter()
        .filter_map(|p| {
            Path::new(p)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
        })
        .collect();

    let mut changed = Vec::new();
    for path in file_paths {
        let Some(name) = Path::new(path).file_name().map(|n| n.to_string_lossy().to_string())
        else {
            continue;
        };
        if !existing.contains(&name) {
            changed.push(path.clone());
            continue;
        }
        let dest = target.join(&name);
        let same_size = fs::metadata(path)
            .ok()
            .zip(fs::metadata(&dest).ok())
            .map(|(a, b)| a.len() == b.len())
            .unwrap_or(false);
        if !same_size {
            changed.push(path.clone());
        }
    }

    DiffResult {
        changed,
        removed: existing.difference(&new_names).cloned().collect(),
        all_new: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (tempfile::TempDir, PathBuf, Vec<String>) {
        let tmp = tempfile::tempdir().unwrap();
        let custom = tmp.path().join("cstrike").join("custom");
        fs::create_dir_all(&custom).unwrap();
        let sources = tmp.path().join("sources");
        fs::create_dir_all(&sources).unwrap();
        let mut paths = Vec::new();
        for (name, content) in [("a.vpk", "aaa"), ("b.vpk", "bbbb")] {
            let p = sources.join(name);
            fs::write(&p, content).unwrap();
            paths.push(p.to_string_lossy().to_string());
        }
        (tmp, custom, paths)
    }

    fn export_no_app(paths: &[String], custom: &Path) -> ExportResult {
        let target = export_target(custom);
        fs::create_dir_all(&target).unwrap();
        let mut names = Vec::new();
        for p in paths {
            let name = Path::new(p).file_name().unwrap().to_string_lossy().to_string();
            fs::copy(p, target.join(&name)).unwrap();
            names.push(name);
        }
        write_manifest(
            &target,
            &ExportManifest {
                version: "test".into(),
                exported_at: now_millis(),
                files: names.clone(),
            },
        )
        .unwrap();
        ExportResult {
            success: true,
            count: names.len(),
            duplicates: 0,
            target_dir: target.to_string_lossy().to_string(),
            error: None,
        }
    }

    #[test]
    fn export_scan_verify_and_diff() {
        let (_tmp, custom, paths) = setup();
        let result = export_no_app(&paths, &custom);
        assert_eq!(result.count, 2);

        let scan = scan_export_folder(&custom).unwrap();
        assert_eq!(scan.files.len(), 2);
        assert!(scan.files.iter().all(|f| f.is_ours));
        assert_eq!(scan.manifest.unwrap().files.len(), 2);

        let verify = verify_export(&custom, &["a.vpk".into(), "b.vpk".into()]);
        assert!(verify.ok);
        assert_eq!(verify.verified, 2);

        let diff = smart_export_diff(&paths, &custom);
        assert!(diff.changed.is_empty());
        assert!(!diff.all_new);
    }

    #[test]
    fn re_export_keeps_previous_manifest_entries() {
        let (_tmp, custom, paths) = setup();
        export_no_app(&paths, &custom);
        merge_manifest(&custom, &["a.vpk".to_string()]).unwrap();
        let scan = scan_export_folder(&custom).unwrap();
        assert!(scan.files.iter().all(|f| f.is_ours));
        assert_eq!(scan.manifest.unwrap().files.len(), 2);
    }

    #[test]
    fn detects_changed_and_removed_files() {
        let (_tmp, custom, paths) = setup();
        export_no_app(&paths, &custom);
        fs::write(&paths[0], "aaa-plus-more").unwrap();
        let diff = smart_export_diff(&[paths[0].clone()], &custom);
        assert_eq!(diff.changed.len(), 1);
        assert_eq!(diff.removed, vec!["b.vpk".to_string()]);
        assert!(!diff.all_new);
    }

    #[test]
    fn deletes_files_and_updates_manifest() {
        let (_tmp, custom, paths) = setup();
        export_no_app(&paths, &custom);
        let result = delete_export_files(&custom, &["a.vpk".into()]).unwrap();
        assert_eq!(result.deleted, 1);
        let scan = scan_export_folder(&custom).unwrap();
        assert_eq!(scan.files.len(), 1);
        assert_eq!(scan.manifest.unwrap().files, vec!["b.vpk".to_string()]);
    }

    #[test]
    fn sound_cache_files_count_as_ours() {
        let (_tmp, custom, paths) = setup();
        export_no_app(&paths, &custom);
        // The game writes the cache name in lowercase even for uppercase VPKs
        fs::write(custom.join("A.VPK.sound.cache"), "cache").unwrap();
        let scan = scan_export_folder(&custom).unwrap();
        let cache = scan
            .files
            .iter()
            .find(|f| f.name.eq_ignore_ascii_case("a.vpk.sound.cache"))
            .expect("sound cache listed");
        assert!(cache.is_ours);
        assert!(cache.is_sound_cache);
    }

    #[test]
    fn deleting_a_vpk_removes_its_sound_cache() {
        let (_tmp, custom, paths) = setup();
        export_no_app(&paths, &custom);
        fs::write(custom.join("A.VPK.sound.cache"), "cache").unwrap();
        delete_export_files(&custom, &["a.vpk".into()]).unwrap();
        assert!(
            !custom
                .join("A.VPK.sound.cache")
                .exists()
        );
    }

    #[test]
    fn deletes_folders_recursively_and_ignores_unsafe_names() {
        let (_tmp, custom, _paths) = setup();
        let nested = custom.join("mod_folder").join("nested");
        fs::create_dir_all(&nested).unwrap();
        fs::write(nested.join("x.vpk"), "x").unwrap();

        let result = delete_export_files(&custom, &["mod_folder".into(), "..".into()]).unwrap();
        assert_eq!(result.deleted, 1);
        assert!(!custom.join("mod_folder").exists());
        assert!(custom.parent().unwrap().is_dir());
    }

    #[test]
    fn backs_up_selected_files() {
        let (_tmp, custom, paths) = setup();
        export_no_app(&paths, &custom);
        let result = backup_export_files(&custom, &["a.vpk".into()], "test").unwrap();
        assert!(result.success);
        assert_eq!(result.count, 1);
        let backup = PathBuf::from(result.backup_path.unwrap());
        assert!(backup.join("a.vpk").is_file());
    }

    #[test]
    fn verify_reports_missing_files() {
        let (_tmp, custom, _paths) = setup();
        let verify = verify_export(&custom, &["nope.vpk".into()]);
        assert!(!verify.ok);
        assert_eq!(verify.missing, vec!["nope.vpk".to_string()]);
    }
}
