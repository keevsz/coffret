//! Aplicación de escritorio: conecta la ventana con el motor.

// Sin esto, Windows abriría además una consola.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod auto_lock;
mod autostart;
mod backup_place;
mod clipboard;
mod commands;
mod error;
mod hello;
mod hello_file;
mod navigation;
mod picker;
mod settings;
mod shortcut;
mod state;
mod tray;
mod website;
mod windows;

use std::sync::atomic::Ordering;

use tauri::{Manager, RunEvent};
use tauri_plugin_global_shortcut::ShortcutState;

use crate::state::AppState;

fn main() {
    let app = tauri::Builder::default()
        // Debe ir el primero: una segunda copia solo trae al frente la que hay.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            windows::show_main(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(navigation::only_our_pages())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _, event| {
                    if event.state() == ShortcutState::Pressed {
                        windows::toggle_quick(app);
                    }
                })
                .build(),
        )
        .on_window_event(windows::on_event)
        .setup(|app| {
            let state = AppState::load(state::data_dir(app.handle())?)?;
            let preferences = state.preferences();
            for window in app.webview_windows().values() {
                let _ = window.set_theme(preferences.theme.for_window());
            }
            // Si otro programa se quedó el atajo, se avisa en vez de no arrancar.
            let failed =
                shortcut::replace(app.handle(), None, preferences.shortcut.as_deref()).is_err();
            state.shortcut_failed.store(failed, Ordering::SeqCst);
            app.manage(state);
            tray::refresh(app.handle());
            auto_lock::start(app.handle().clone());
            // Sin icono junto al reloj no habría forma de llegar a la ventana.
            let hidden = std::env::args().any(|arg| arg == autostart::HIDDEN);
            if !(hidden && preferences.background) {
                windows::show_main(app.handle());
            }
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
            commands::session::set_autostart,
            commands::session::set_tray_texts,
            commands::session::close_quick_search,
            commands::entries::list_entries,
            commands::entries::get_entry,
            commands::entries::reveal_password,
            commands::entries::add_entry,
            commands::entries::update_entry,
            commands::entries::remove_entry,
            commands::entries::generate_password,
            commands::entries::copy_field,
            commands::entries::open_website,
            commands::entries::password_issues,
            commands::import::choose_import_file,
            commands::import::preview_import,
            commands::import::import_entries,
            commands::security::change_master,
            commands::security::delete_stale_asides,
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
