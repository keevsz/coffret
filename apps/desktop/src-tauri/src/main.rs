//! Aplicación de escritorio: conecta la ventana con el motor.

// Sin esto, Windows abriría además una consola.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod auto_lock;
mod clipboard;
mod commands;
mod error;
mod hello;
mod hello_file;
mod navigation;
mod settings;
mod state;

use tauri::{Manager, RunEvent};

use crate::state::AppState;

fn main() {
    let app = tauri::Builder::default()
        // Debe ir el primero: una segunda copia solo trae al frente la que hay.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(navigation::only_our_pages())
        .setup(|app| {
            let state = AppState::load(state::data_dir(app.handle())?)?;
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_theme(state.preferences().theme.for_window());
            }
            app.manage(state);
            auto_lock::start(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::session::get_state,
            commands::session::create_vault,
            commands::session::unlock,
            commands::session::unlock_with_hello,
            commands::session::lock,
            commands::session::report_activity,
            commands::session::set_preferences,
            commands::entries::list_entries,
            commands::entries::get_entry,
            commands::entries::reveal_password,
            commands::entries::add_entry,
            commands::entries::update_entry,
            commands::entries::remove_entry,
            commands::entries::generate_password,
            commands::entries::copy_field,
            commands::security::change_master,
            commands::security::enable_hello,
            commands::security::disable_hello,
            commands::security::set_hello_days,
            commands::backups::choose_backup_folder,
            commands::backups::clear_backup_folder,
            commands::backups::backup_now,
            commands::backups::list_backups,
            commands::backups::choose_backup_file,
            commands::backups::preview_backup,
            commands::backups::restore_backup,
            commands::backups::delete_old_backups,
        ])
        .build(tauri::generate_context!());

    match app {
        Ok(app) => app.run(|app, event| {
            if let RunEvent::Exit = event
                && let Some(state) = app.try_state::<AppState>()
            {
                state.close_vault();
                state.clipboard.clear_now();
            }
        }),
        Err(error) => {
            eprintln!("No se pudo iniciar la aplicación: {error}");
            std::process::exit(1);
        }
    }
}
