//! El icono junto al reloj. Solo existe con «seguir en segundo plano» activado.

use serde::Deserialize;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::auto_lock::{self, LockReason};
use crate::state::AppState;
use crate::windows;

const ID: &str = "tray";

/// Los envía la ventana, que es quien conoce los idiomas.
#[derive(Clone, Deserialize)]
pub struct TrayTexts {
    open: String,
    quick: String,
    lock: String,
    quit: String,
}

impl Default for TrayTexts {
    /// Hasta que la ventana carga, para que siempre se pueda salir.
    fn default() -> Self {
        Self {
            open: "Abrir Coffret".into(),
            quick: "Búsqueda rápida".into(),
            lock: "Bloquear".into(),
            quit: "Salir".into(),
        }
    }
}

/// Pone, quita o actualiza el icono según los ajustes.
pub fn refresh(app: &AppHandle) {
    let handle = app.clone();
    // Windows exige crear el icono y su menú en el hilo principal.
    let _ = app.run_on_main_thread(move || {
        if let Err(error) = apply(&handle) {
            eprintln!("No se pudo poner el icono: {error}");
        }
    });
}

fn apply(app: &AppHandle) -> tauri::Result<()> {
    let state = app.state::<AppState>();
    if !state.preferences().background {
        app.remove_tray_by_id(ID);
        return Ok(());
    }
    let menu = menu(app, &state.tray_texts())?;
    if let Some(tray) = app.tray_by_id(ID) {
        return tray.set_menu(Some(menu));
    }
    let mut tray = TrayIconBuilder::with_id(ID)
        .tooltip("Coffret")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => windows::show_main(app),
            "quick" => windows::toggle_quick(app),
            "lock" => {
                if app.state::<AppState>().close_vault() {
                    auto_lock::notify(app, LockReason::Manual);
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                windows::show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

fn menu(app: &AppHandle, texts: &TrayTexts) -> tauri::Result<Menu<Wry>> {
    let item = |id: &str, text: &str| MenuItem::with_id(app, id, text, true, None::<&str>);
    Menu::with_items(
        app,
        &[
            &item("open", &texts.open)?,
            &item("quick", &texts.quick)?,
            &item("lock", &texts.lock)?,
            &PredefinedMenuItem::separator(app)?,
            &item("quit", &texts.quit)?,
        ],
    )
}
