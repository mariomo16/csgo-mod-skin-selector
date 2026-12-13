// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

mod commands;
mod error;
mod models;
mod services;
mod state;

use state::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let state = AppState::new(app.handle())?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // System / paths
            commands::system::app_info,
            commands::system::detect_css_custom,
            commands::system::validate_export_path,
            commands::system::check_css_installed,
            commands::system::check_css_running,
            commands::system::launch_css,
            commands::system::open_path_cmd,
            commands::system::open_url_cmd,
            commands::system::disk_free,
            commands::system::file_sizes,
            // Mod files
            commands::mods::mod_status,
            commands::mods::set_mod_dir,
            commands::mods::extract_mod_zip,
            commands::mods::scan_mod_files,
            commands::mods::delete_mod_zip,
            // User data & loadout files
            commands::data::load_user_data,
            commands::data::save_user_data,
            commands::data::load_export_history,
            commands::data::save_export_history,
            commands::data::list_loadout_files,
            commands::data::save_loadout_file,
            commands::data::read_loadout_file,
            commands::data::delete_loadout_file,
            commands::data::open_loadouts_dir,
            // Export
            commands::export::export_files,
            commands::export::scan_export_folder,
            commands::export::backup_export_files,
            commands::export::delete_export_files,
            commands::export::verify_export,
            commands::export::smart_export_diff,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
