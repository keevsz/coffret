//! Copias de seguridad y recuperación.

use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::{DialogExt, FilePath};
use vault_core::{BackupInfo, SecretString};

use crate::auto_lock::{self, LockReason};
use crate::error::{CommandError, CommandResult};
use crate::state::AppState;
use crate::{hello, hello_file};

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

fn picked(path: Option<FilePath>) -> Option<PathBuf> {
    path.and_then(|path| path.into_path().ok())
}

fn folder(state: &AppState) -> CommandResult<PathBuf> {
    state
        .backup_folder()
        .ok_or_else(|| CommandError::new("other", "Elige antes una carpeta para las copias"))
}

fn require_open(state: &AppState) -> CommandResult<()> {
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
) -> CommandResult<Option<String>> {
    require_open(&state)?;
    let title = "Carpeta para las copias de seguridad";
    let Some(folder) = picked(app.dialog().file().set_title(title).blocking_pick_folder()) else {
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
pub fn choose_backup_file(app: AppHandle) -> Option<String> {
    let dialog = app.dialog().file().set_title("Copia que quieres recuperar");
    picked(dialog.blocking_pick_file()).map(|path| path.display().to_string())
}

#[tauri::command(async)]
pub fn preview_backup(source: String, master: String) -> CommandResult<PreviewView> {
    let master = SecretString::new(master);
    let preview = vault_core::preview_backup(Path::new(&source), &master)?;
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
    let (source, master) = (Path::new(&source), SecretString::new(master));
    // Se comprueba antes de cerrar nada: un error aquí no debe echarte.
    vault_core::preview_backup(source, &master)?;
    if state.close_vault() {
        auto_lock::notify(&app, LockReason::Manual);
    }
    vault_core::restore_backup(source, &state.vault_path(), &master)?;
    let _ = hello_file::remove(&state.hello_path());
    hello::delete_key();
    Ok(())
}

/// Antes hace una copia nueva. Así nunca se borra todo para quedarse solo con
/// una copia antigua, quizá con la contraseña anterior.
#[tauri::command(async)]
pub fn delete_old_backups(state: State<AppState>) -> CommandResult<usize> {
    require_open(&state)?;
    let folder = folder(&state)?;
    vault_core::create_backup(&state.vault_path(), &folder)?;
    Ok(vault_core::delete_old_backups(&folder)?)
}
