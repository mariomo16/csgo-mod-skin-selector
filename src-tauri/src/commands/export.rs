use std::path::Path;

use tauri::AppHandle;

use crate::{
    error::AppResult,
    models::{
        BackupResult, DeleteResult, DiffResult, ExportResult, ExportScan, VerifyResult,
    },
    services::exporter,
};

#[tauri::command]
pub async fn export_files(
    app: AppHandle,
    file_paths: Vec<String>,
    export_dir: String,
) -> AppResult<ExportResult> {
    tauri::async_runtime::spawn_blocking(move || {
        exporter::export_files(&file_paths, Path::new(&export_dir), &app)
    })
    .await
    .map_err(|e| crate::error::AppError::msg(format!("Export task failed: {e}")))?
}

#[tauri::command]
pub async fn scan_export_folder(export_dir: String) -> AppResult<ExportScan> {
    tauri::async_runtime::spawn_blocking(move || {
        exporter::scan_export_folder(Path::new(&export_dir))
    })
    .await
    .map_err(|e| crate::error::AppError::msg(format!("Scan task failed: {e}")))?
}

#[tauri::command]
pub async fn backup_export_files(
    export_dir: String,
    files: Vec<String>,
    backup_name: String,
) -> AppResult<BackupResult> {
    tauri::async_runtime::spawn_blocking(move || {
        exporter::backup_export_files(Path::new(&export_dir), &files, &backup_name)
    })
    .await
    .map_err(|e| crate::error::AppError::msg(format!("Backup task failed: {e}")))?
}

#[tauri::command]
pub async fn delete_export_files(
    export_dir: String,
    files: Vec<String>,
) -> AppResult<DeleteResult> {
    tauri::async_runtime::spawn_blocking(move || {
        exporter::delete_export_files(Path::new(&export_dir), &files)
    })
    .await
    .map_err(|e| crate::error::AppError::msg(format!("Delete task failed: {e}")))?
}

#[tauri::command]
pub async fn verify_export(export_dir: String, expected: Vec<String>) -> AppResult<VerifyResult> {
    tauri::async_runtime::spawn_blocking(move || {
        exporter::verify_export(Path::new(&export_dir), &expected)
    })
    .await
    .map_err(|e| crate::error::AppError::msg(format!("Verify task failed: {e}")))
}

#[tauri::command]
pub async fn smart_export_diff(
    file_paths: Vec<String>,
    export_dir: String,
) -> AppResult<DiffResult> {
    tauri::async_runtime::spawn_blocking(move || {
        exporter::smart_export_diff(&file_paths, Path::new(&export_dir))
    })
    .await
    .map_err(|e| crate::error::AppError::msg(format!("Diff task failed: {e}")))
}
