//! Copias de seguridad y recuperación.

use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;
use vault_core::{BackupInfo, SecretString};

use crate::auto_lock::{self, LockReason};
use crate::backup_place::Suggestion;
use crate::error::{CommandError, CommandResult};
use crate::state::AppState;
use crate::{hello, hello_file, picker};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupView {
    path: String,
    file_name: String,
    created_ms: i64,
}

impl From<BackupInfo> for BackupView {
    fn from(backup: BackupInfo) -> Self {
        Self {
            path: backup.path.display().to_string(),
            file_name: backup.file_name,
            created_ms: backup.created_ms,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewView {
    entries: usize,
    created_ms: Option<i64>,
}

fn folder(state: &AppState) -> CommandResult<PathBuf> {
    state
        .backup_folder()
        .ok_or_else(|| CommandError::new("no_backup_folder"))
}

pub(super) fn require_open(state: &AppState) -> CommandResult<()> {
    if state.is_open() {
        Ok(())
    } else {
        Err(CommandError::locked())
    }
}

#[tauri::command(async)]
pub fn choose_backup_folder(
    app: AppHandle,
    state: State<AppState>,
    title: String,
) -> CommandResult<Option<String>> {
    require_open(&state)?;
    let suggestion = Suggestion::new(&app);
    let mut dialog = app.dialog().file().set_title(title);
    if let Some(suggestion) = &suggestion {
        dialog = dialog.set_directory(&suggestion.folder);
    }
    let folder = picker::folder(dialog);
    if let Some(suggestion) = suggestion.filter(|s| folder.as_ref() != Some(&s.folder)) {
        suggestion.discard();
    }
    let Some(folder) = folder else {
        return Ok(None);
    };
    require_open(&state)?;
    state.set_backup_folder(Some(folder.clone()))?;
    Ok(Some(folder.display().to_string()))
}

#[tauri::command(async)]
pub fn clear_backup_folder(state: State<AppState>) -> CommandResult<()> {
    require_open(&state)?;
    state.set_backup_folder(None)
}

#[tauri::command(async)]
pub fn backup_now(state: State<AppState>) -> CommandResult<i64> {
    require_open(&state)?;
    let backup = vault_core::create_backup(&state.vault_path(), &folder(&state)?)?;
    Ok(backup.created_ms)
}

#[tauri::command(async)]
pub fn list_backups(state: State<AppState>) -> CommandResult<Vec<BackupView>> {
    match state.backup_folder() {
        Some(folder) => Ok(vault_core::list_backups(&folder)?
            .into_iter()
            .map(BackupView::from)
            .collect()),
        None => Ok(Vec::new()),
    }
}

#[tauri::command(async)]
pub fn choose_backup_file(app: AppHandle, state: State<AppState>, title: String) -> Option<String> {
    let path = picker::file(app.dialog().file().set_title(title));
    state.chosen_backup.remember(path)
}

/// Solo una copia de tu carpeta o el archivo que hayas elegido.
fn known_backup(state: &AppState, shown: &str) -> CommandResult<PathBuf> {
    let listed = state
        .backup_folder()
        .and_then(|folder| vault_core::list_backups(&folder).ok())
        .unwrap_or_default();
    let listed = listed.into_iter().map(|backup| backup.path);
    picker::allowed(shown, listed.chain(state.chosen_backup.get()))
}

#[tauri::command(async)]
pub fn preview_backup(
    state: State<AppState>,
    source: String,
    master: String,
) -> CommandResult<PreviewView> {
    let master = SecretString::new(master);
    let preview = vault_core::preview_backup(&known_backup(&state, &source)?, &master)?;
    Ok(PreviewView {
        entries: preview.entries,
        created_ms: preview.created_ms,
    })
}

#[tauri::command(async)]
pub fn restore_backup(
    app: AppHandle,
    state: State<AppState>,
    source: String,
    master: String,
) -> CommandResult<()> {
    let master = SecretString::new(master);
    let source = known_backup(&state, &source)?;
    // Se comprueba antes de cerrar nada: un error aquí no debe echarte.
    vault_core::preview_backup(&source, &master)?;
    if state.close_vault() {
        auto_lock::notify(&app, LockReason::Manual);
    }
    vault_core::restore_backup(&source, &state.vault_path(), &master)?;
    let _ = hello_file::remove(&state.hello_path());
    hello::delete_key();
    Ok(())
}

/// Hace una copia nueva y borra las demás de esta bóveda.
#[tauri::command(async)]
pub fn delete_old_backups(state: State<AppState>) -> CommandResult<usize> {
    require_open(&state)?;
    let folder = folder(&state)?;
    Ok(vault_core::replace_backups(&state.vault_path(), &folder)?)
}
