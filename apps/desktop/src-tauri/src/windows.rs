//! Las dos ventanas: la principal y la búsqueda rápida, que se abre con el atajo.
//!
//! Las dos existen desde el arranque y solo se muestran u ocultan. Comparten la
//! bóveda y el bloqueo: ocultarse no cambia cuándo se cierra.

use std::sync::atomic::Ordering;

use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewWindow, Window, WindowEvent};

use crate::state::AppState;

pub const MAIN: &str = "main";
pub const QUICK: &str = "quick";

pub fn show_main(app: &AppHandle) {
    hide_quick(app);
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// Lo que hace el atajo: abrirla, o cerrarla si ya se está viendo.
pub fn toggle_quick(app: &AppHandle) {
    let Some(window) = app.get_webview_window(QUICK) else {
        return;
    };
    if window.is_visible().unwrap_or(false) {
        return hide_quick(app);
    }
    // Sin bóveda no hay nada que buscar: primero hay que crearla.
    if !app.state::<AppState>().vault_exists().unwrap_or(false) {
        return show_main(app);
    }
    let _ = place(&window);
    let _ = window.show();
    let _ = window.set_focus();
    tell_page(app, true);
}

pub fn hide_quick(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(QUICK)
        && window.is_visible().unwrap_or(false)
    {
        let _ = window.hide();
        // La página se vacía: oculta no guarda ni la búsqueda ni los resultados.
        tell_page(app, false);
    }
}

fn tell_page(app: &AppHandle, visible: bool) {
    let _ = app.emit_to(QUICK, "quick-visible", visible);
}

/// Centrada, algo por encima de la mitad, en la pantalla donde está el ratón.
fn place(window: &WebviewWindow) -> tauri::Result<()> {
    let cursor = window.cursor_position()?;
    let Some(monitor) = window.monitor_from_point(cursor.x, cursor.y)? else {
        return window.center();
    };
    // Cada pantalla puede tener su escala, y con ella cambia el tamaño.
    let size = window
        .outer_size()?
        .to_logical::<f64>(window.scale_factor()?)
        .to_physical::<i32>(monitor.scale_factor());
    let area = monitor.work_area();
    let width = i32::try_from(area.size.width).unwrap_or(i32::MAX);
    let height = i32::try_from(area.size.height).unwrap_or(i32::MAX);
    window.set_position(PhysicalPosition::new(
        area.position.x + (width - size.width) / 2,
        area.position.y + (height - size.height) * 2 / 5,
    ))
}

pub fn on_event(window: &Window, event: &WindowEvent) {
    let app = window.app_handle();
    match (window.label(), event) {
        (MAIN, WindowEvent::CloseRequested { api, .. }) => {
            api.prevent_close();
            if app.state::<AppState>().preferences().background {
                let _ = window.hide();
            } else {
                // La búsqueda rápida sigue existiendo aunque no se vea: sin
                // esto, cerrar la principal no terminaría el programa.
                app.exit(0);
            }
        }
        (QUICK, WindowEvent::CloseRequested { api, .. }) => {
            api.prevent_close();
            hide_quick(app);
        }
        // Al irse a otra ventana se quita de en medio, salvo que quien tiene el
        // foco sea el diálogo de Windows Hello que ella misma ha pedido.
        (QUICK, WindowEvent::Focused(false)) => {
            if !app.state::<AppState>().asking_hello.load(Ordering::SeqCst) {
                hide_quick(app);
            }
        }
        _ => {}
    }
}
