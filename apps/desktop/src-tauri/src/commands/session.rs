//! Crear, abrir y bloquear.

use std::sync::atomic::Ordering;

use serde::Serialize;
use tauri::{AppHandle, Manager, State, WebviewWindow};
use vault_core::{SecretString, Vault, VaultError};

use super::SaveResult;
use crate::auto_lock::{self, LockReason};
use crate::error::{CommandError, CommandResult};
use crate::settings::Preferences;
use crate::state::{AppState, now_ms};
use crate::tray::{self, TrayTexts};
use crate::windows::{self, MAIN, QUICK};
use crate::{autostart, backup_place, hello, hello_file, shortcut};

const DEFAULT_DAYS: u32 = 14;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StateView {
    exists: bool,
    locked: bool,
    /// Falta la bóveda pero quedó su versión anterior: se puede recuperar.
    orphan_backup: Option<String>,
    vault_path: String,
    hello: HelloView,
    backup: BackupView,
    preferences: Preferences,
    shortcut_failed: bool,
    autostart: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HelloView {
    supported: bool,
    enabled: bool,
    master_due: bool,
    max_days: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BackupView {
    folder: Option<String>,
    last_backup_ms: Option<i64>,
    /// Está en el mismo disco que la bóveda, y no en una nube conocida.
    shares_disk: bool,
    settings_damaged: bool,
}

#[tauri::command(async)]
pub fn get_state(app: AppHandle, state: State<AppState>) -> CommandResult<StateView> {
    // Si ya venció el plazo, que las dos ventanas se enteren a la vez.
    auto_lock::check(&app);
    let exists = state
        .vault_exists()
        .map_err(|error| CommandError::from(VaultError::from(error)))?;
    let quick = hello_file::load(&state.hello_path());
    let folder = state.backup_folder();
    // Solo las de esta bóveda: la fecha de otra daría una falsa tranquilidad.
    let last_backup_ms = folder.as_deref().and_then(|folder| {
        let id = vault_core::vault_id(&state.vault_path()).ok()?;
        let backups = vault_core::list_backups(folder).ok()?;
        let own = backups.iter().find(|backup| backup.vault_id == id)?;
        Some(own.created_ms)
    });
    let previous = state.previous_version_path();
    Ok(StateView {
        exists,
        locked: !state.is_open(),
        orphan_backup: (!exists && previous.exists()).then(|| previous.display().to_string()),
        vault_path: state.vault_path().display().to_string(),
        hello: HelloView {
            supported: hello::is_supported(),
            enabled: quick.is_some(),
            master_due: quick
                .as_ref()
                .is_some_and(|quick| quick.master_due(now_ms()).unwrap_or(true)),
            max_days: quick
                .and_then(|quick| quick.max_days().ok())
                .unwrap_or(DEFAULT_DAYS),
        },
        backup: BackupView {
            last_backup_ms,
            shares_disk: folder
                .as_deref()
                .is_some_and(|folder| backup_place::shares_disk(&app, folder, &state.vault_path())),
            settings_damaged: state.settings_damaged,
            folder: folder.map(|folder| folder.display().to_string()),
        },
        preferences: state.preferences(),
        shortcut_failed: state.shortcut_failed.load(Ordering::SeqCst),
        autostart: autostart::is_enabled(),
    })
}

#[tauri::command(async)]
pub fn create_vault(
    app: AppHandle,
    state: State<AppState>,
    master: String,
) -> CommandResult<SaveResult> {
    let master = SecretString::new(master);
    state.open_vault(
        || Vault::create(&state.vault_path(), &master),
        |_| Err(VaultError::AlreadyExists),
    )?;
    auto_lock::notify_unlocked(&app);
    Ok(SaveResult::after_save(&state))
}

#[tauri::command(async)]
pub fn unlock(app: AppHandle, state: State<AppState>, master: String) -> CommandResult<()> {
    let master = SecretString::new(master);
    state.open_vault(
        || Vault::open(&state.vault_path(), &master),
        |vault| vault.verify_master(&master),
    )?;
    auto_lock::notify_unlocked(&app);
    let hello_path = state.hello_path();
    state.with_vault(|vault| {
        hello_file::renew(&hello_path, vault.key(), now_ms());
        Ok(())
    })
}

#[tauri::command(async)]
pub fn unlock_with_hello(window: WebviewWindow, state: State<AppState>) -> CommandResult<()> {
    let quick = hello_file::load(&state.hello_path()).ok_or_else(hello::not_working)?;
    if quick.master_due(now_ms())? {
        return Err(CommandError::new("hello_expired"));
    }
    let (id, challenge) = (hello::window_id(&window)?, quick.challenge()?);
    state.asking_hello.store(true, Ordering::SeqCst);
    let signed = hello::sign(id, &challenge);
    // Windows no siempre devuelve el foco. Antes de quitar la marca, para que la
    // búsqueda rápida no se tome la vuelta como que se han ido a otra ventana.
    if window.label() == QUICK {
        let _ = window.set_focus();
    }
    state.asking_hello.store(false, Ordering::SeqCst);
    let signature = signed?;
    // Aquí «contraseña incorrecta» confundiría: nadie ha escrito ninguna.
    let key = quick.unlock(&signature).map_err(|_| hello::not_working())?;
    state.open_vault(
        || Vault::open_with_key(&state.vault_path(), &key),
        |_| Ok(()),
    )?;
    auto_lock::notify_unlocked(window.app_handle());
    Ok(())
}

#[tauri::command(async)]
pub fn lock(app: AppHandle, state: State<AppState>) {
    if state.close_vault() {
        auto_lock::notify(&app, LockReason::Manual);
    }
}

#[tauri::command(async)]
pub fn report_activity(app: AppHandle, state: State<AppState>) {
    auto_lock::check(&app);
    state.touch();
}

/// No son secretas, así que también se pueden cambiar con la bóveda bloqueada.
#[tauri::command(async)]
pub fn set_preferences(
    app: AppHandle,
    state: State<AppState>,
    preferences: Preferences,
) -> CommandResult<()> {
    if !preferences.is_valid() {
        return Err(CommandError::new("other"));
    }
    let (theme, new) = (preferences.theme, preferences.shortcut.clone());
    let old = state.preferences().shortcut;
    // Uno que falló al arrancar no debe impedir cambiar el resto de ajustes.
    let broken = state.shortcut_failed.load(Ordering::SeqCst);
    let changes = new != old;
    if changes {
        shortcut::replace(&app, old.as_deref(), new.as_deref())?;
    }
    if let Err(error) = state.set_preferences(preferences) {
        if changes {
            let _ = shortcut::replace(&app, new.as_deref(), old.as_deref());
        }
        return Err(error);
    }
    state
        .shortcut_failed
        .store(broken && !changes, Ordering::SeqCst);
    // La página copia el tema de su ventana (`lib/theme.ts`).
    for label in [MAIN, QUICK] {
        if let Some(window) = app.get_webview_window(label) {
            let _ = window.set_theme(theme.for_window());
        }
    }
    tray::refresh(&app);
    Ok(())
}

#[tauri::command(async)]
pub fn set_autostart(enabled: bool) -> CommandResult<()> {
    autostart::set(enabled)
}

#[tauri::command(async)]
pub fn set_tray_texts(app: AppHandle, state: State<AppState>, texts: TrayTexts) {
    state.set_tray_texts(texts);
    tray::refresh(&app);
}

#[tauri::command(async)]
pub fn close_quick_search(app: AppHandle) {
    windows::hide_quick(&app);
}
