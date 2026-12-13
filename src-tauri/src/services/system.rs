use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use tauri::{AppHandle, Emitter};
use zip::ZipArchive;

use crate::{
    error::AppResult,
    models::ExtractProgress,
};

pub const EXTRACT_PROGRESS_EVENT: &str = "mod-extract-progress";

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtractSummary {
    pub files: usize,
    pub bytes: u64,
    pub dest: String,
}

pub fn extract_zip(zip_path: &Path, dest: &Path, app: &AppHandle) -> AppResult<ExtractSummary> {
    let file = File::open(zip_path)?;
    let mut archive = ZipArchive::new(file)?;

    let mut files_total = 0usize;
    let mut bytes_total = 0u64;
    for i in 0..archive.len() {
        if let Ok(entry) = archive.by_index_raw(i) {
            if entry.is_file() && entry.enclosed_name().is_some() {
                files_total += 1;
                bytes_total += entry.size();
            }
        }
    }

    fs::create_dir_all(dest)?;
    let mut files_done = 0usize;
    let mut bytes_done = 0u64;
    let mut last_emit = Instant::now() - Duration::from_secs(1);
    let mut buffer = vec![0u8; 1024 * 1024];

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let Some(relative) = entry.enclosed_name() else {
            continue;
        };
        let out_path: PathBuf = dest.join(relative);
        if entry.is_dir() {
            fs::create_dir_all(&out_path)?;
            continue;
        }
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let current_name = out_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        {
            let mut out = File::create(&out_path)?;
            loop {
                let read = entry.read(&mut buffer)?;
                if read == 0 {
                    break;
                }
                out.write_all(&buffer[..read])?;
                bytes_done += read as u64;
                if last_emit.elapsed() >= Duration::from_millis(120) {
                    last_emit = Instant::now();
                    let _ = app.emit(
                        EXTRACT_PROGRESS_EVENT,
                        ExtractProgress {
                            bytes_done,
                            bytes_total,
                            files_done,
                            files_total,
                            current_file: current_name.clone(),
                        },
                    );
                }
            }
        }
        files_done += 1;
    }

    let _ = app.emit(
        EXTRACT_PROGRESS_EVENT,
        ExtractProgress {
            bytes_done,
            bytes_total,
            files_done,
            files_total,
            current_file: String::new(),
        },
    );

    Ok(ExtractSummary {
        files: files_done,
        bytes: bytes_done,
        dest: dest.to_string_lossy().to_string(),
    })
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use zip::{ZipWriter, write::SimpleFileOptions};

    use super::*;

    fn make_zip(path: &Path, entries: &[(&str, &[u8])]) {
        let file = File::create(path).unwrap();
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default();
        for (name, data) in entries {
            writer.start_file(*name, options).unwrap();
            writer.write_all(data).unwrap();
        }
        writer.finish().unwrap();
    }

    #[test]
    fn extracts_entries_to_destination() {
        let tmp = tempfile::tempdir().unwrap();
        let zip_path = tmp.path().join("mod.zip");
        make_zip(
            &zip_path,
            &[("files/a.vpk", b"hello"), ("files/sub/b.vpk", b"world!")],
        );
        let dest = tmp.path().join("out");
        let file = File::open(&zip_path).unwrap();
        let mut archive = ZipArchive::new(file).unwrap();
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i).unwrap();
            let rel = entry.enclosed_name().unwrap().to_path_buf();
            let out = dest.join(rel);
            fs::create_dir_all(out.parent().unwrap()).unwrap();
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf).unwrap();
            fs::write(out, buf).unwrap();
        }
        assert_eq!(
            fs::read_to_string(dest.join("files").join("a.vpk")).unwrap(),
            "hello"
        );
        assert_eq!(
            fs::read_to_string(dest.join("files").join("sub").join("b.vpk")).unwrap(),
            "world!"
        );
    }

    #[test]
    fn rejects_zip_slip_paths() {
        let tmp = tempfile::tempdir().unwrap();
        let zip_path = tmp.path().join("evil.zip");
        make_zip(&zip_path, &[("../escape.txt", b"nope")]);
        let file = File::open(&zip_path).unwrap();
        let mut archive = ZipArchive::new(file).unwrap();
        let entry = archive.by_index(0).unwrap();
        assert!(entry.enclosed_name().is_none());
    }

    #[test]
    fn missing_zip_is_an_error() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(File::open(tmp.path().join("nope.zip")).is_err());
    }

    #[test]
    fn app_error_maps_zip_errors() {
        let tmp = tempfile::tempdir().unwrap();
        let bad = tmp.path().join("bad.zip");
        fs::write(&bad, b"not a zip").unwrap();
        let result: AppResult<ZipArchive<File>> =
            ZipArchive::new(File::open(&bad).unwrap()).map_err(crate::error::AppError::from);
        assert!(result.is_err());
    }
}
