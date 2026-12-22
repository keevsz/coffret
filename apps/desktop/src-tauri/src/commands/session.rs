//! Crear, abrir y bloquear.

use serde::Serialize;
use tauri::{AppHandle, State};
use vault_core::{SecretString, Vault};

use super::SaveResult;
use crate::auto_lock::{self, LockReason};
use crate::error::{CommandError, CommandResult};
use crate::state::{AppState, now_ms};
use crate::{hello, hello_file};

const DEFAULT_DAYS: u32 = 14;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StateView {
    exists: bool,
    locked: bool,
    vault_path: String,
    hello: HelloView,
    backup: BackupView,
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
}

#[tauri::command(async)]
pub fn get_state(state: State<AppState>) -> CommandResult<StateView> {
    let exists = state
        .vault_exists()
        .map_err(|error| CommandError::from(vault_core::VaultError::from(error)))?;
    let quick = hello_file::load(&state.hello_path());
    let folder = state.backup_folder();
    Ok(StateView {
        exists,
        locked: !state.is_open(),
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
            last_backup_ms: folder
                .as_deref()
                .and_then(|folder| vault_core::list_backups(folder).ok())
                .and_then(|backups| backups.first().map(|backup| backup.created_ms)),
            folder: folder.map(|folder| folder.display().to_string()),
        },
    })
}

#[tauri::command(async)]
pub fn create_vault(state: State<AppState>, master: String) -> CommandResult<SaveResult> {
    let master = SecretString::new(master);
    state.open_vault(|| Vault::create(&state.vault_path(), &master))?;
    Ok(SaveResult::after_save(&state))
}

#[tauri::command(async)]
pub fn unlock(state: State<AppState>, master: String) -> CommandResult<()> {
    let master = SecretString::new(master);
    state.open_vault(|| Vault::open(&state.vault_path(), &master))?;
    let hello_path = state.hello_path();
    state.with_vault(|vault| {
        hello_file::renew(&hello_path, vault.key(), now_ms());
        Ok(())
    })
}

#[tauri::command(async)]
pub fn unlock_with_hello(state: State<AppState>) -> CommandResult<()> {
    let quick = hello_file::load(&state.hello_path()).ok_or_else(hello::not_working)?;
    if quick.master_due(now_ms())? {
        return Err(CommandError::new(
            "hello_expired",
            "Toca escribir la contraseña maestra",
        ));
    }
    let signature = hello::sign(&quick.challenge()?)?;
    // Aquí «contraseña incorrecta» confundiría: nadie ha escrito ninguna.
    let key = quick.unlock(&signature).map_err(|_| hello::not_working())?;
    state.open_vault(|| Vault::open_with_key(&state.vault_path(), &key))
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
