//! Crear, abrir y bloquear.

use serde::Serialize;
use tauri::{AppHandle, State, WebviewWindow};
use vault_core::{SecretString, Vault, VaultError};

use super::SaveResult;
use crate::auto_lock::{self, LockReason};
use crate::error::{CommandError, CommandResult};
use crate::settings::Preferences;
use crate::state::{AppState, now_ms};
use crate::{hello, hello_file};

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
    settings_damaged: bool,
}

#[tauri::command(async)]
pub fn get_state(state: State<AppState>) -> CommandResult<StateView> {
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
            settings_damaged: state.settings_damaged,
            folder: folder.map(|folder| folder.display().to_string()),
        },
        preferences: state.preferences(),
    })
}

#[tauri::command(async)]
pub fn create_vault(state: State<AppState>, master: String) -> CommandResult<SaveResult> {
    let master = SecretString::new(master);
    state.open_vault(
        || Vault::create(&state.vault_path(), &master),
        |_| Err(VaultError::AlreadyExists),
    )?;
    Ok(SaveResult::after_save(&state))
}

#[tauri::command(async)]
pub fn unlock(state: State<AppState>, master: String) -> CommandResult<()> {
    let master = SecretString::new(master);
    state.open_vault(
        || Vault::open(&state.vault_path(), &master),
        |vault| vault.verify_master(&master),
    )?;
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
    let signature = hello::sign(hello::window_id(&window)?, &quick.challenge()?)?;
    // Aquí «contraseña incorrecta» confundiría: nadie ha escrito ninguna.
    let key = quick.unlock(&signature).map_err(|_| hello::not_working())?;
    state.open_vault(
        || Vault::open_with_key(&state.vault_path(), &key),
        |_| Ok(()),
    )
}

#[tauri::command(async)]
pub fn lock(app: AppHandle, state: State<AppState>) {
    if state.close_vault() {
        auto_lock::notify(&app, LockReason::Manual);
    }
}

#[tauri::command(async)]
pub fn report_activity(state: State<AppState>) {
    state.touch();
}

/// No son secretas, así que también se pueden cambiar con la bóveda bloqueada.
#[tauri::command(async)]
pub fn set_preferences(
    window: WebviewWindow,
    state: State<AppState>,
    preferences: Preferences,
) -> CommandResult<()> {
    if !preferences.is_valid() {
        return Err(CommandError::new("other"));
    }
    let theme = preferences.theme;
    state.set_preferences(preferences)?;
    // La página copia el tema de su ventana (`lib/theme.ts`).
    let _ = window.set_theme(theme.for_window());
    Ok(())
}
