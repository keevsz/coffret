//! Bloqueo automático. Lo decide Rust: aunque la ventana se quede colgada, la
//! bóveda se cierra igual.

use std::thread;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::state::AppState;

const CHECK_EVERY: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LockReason {
    Idle,
    Manual,
}

#[derive(Clone, Serialize)]
struct Locked {
    reason: LockReason,
}

pub fn notify(app: &AppHandle, reason: LockReason) {
    // Si el aviso se pierde, la siguiente orden de la ventana dará `locked`.
    let _ = app.emit("vault-locked", Locked { reason });
}

/// La otra ventana puede estar enseñando la pantalla de bloqueo.
pub fn notify_unlocked(app: &AppHandle) {
    let _ = app.emit("vault-unlocked", ());
}

pub fn start(app: AppHandle) {
    thread::spawn(move || {
        loop {
            thread::sleep(CHECK_EVERY);
            let state = app.state::<AppState>();
            if state.close_if_idle(state.preferences().idle_limit()) {
                notify(&app, LockReason::Idle);
            }
        }
    });
}
