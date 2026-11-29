pub mod export;
pub mod fs_commands;
pub mod plugins_and_session;

use export::export_document;
use fs_commands::{browse_dialog, list_directory, read_file, write_file_atomic};
use plugins_and_session::{
    delete_installed_plugin, delete_installed_theme, get_template_catalog, install_template,
    list_installed_plugins, list_installed_themes, load_session, save_installed_plugin,
    save_installed_theme, save_session,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            read_file,
            write_file_atomic,
            list_directory,
            browse_dialog,
            export_document,
            list_installed_plugins,
            save_installed_plugin,
            delete_installed_plugin,
            list_installed_themes,
            save_installed_theme,
            delete_installed_theme,
            get_template_catalog,
            install_template,
            save_session,
            load_session,
        ])
        .run(tauri::generate_context!())
        .expect("error while running aura-md tauri application");
}
