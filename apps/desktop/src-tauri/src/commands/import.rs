//! Importar contraseñas exportadas por otro programa.

use std::path::Path;

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use super::SaveResult;
use super::backups::{picked, require_open};
use crate::error::CommandResult;
use crate::state::AppState;

#[derive(Serialize)]
pub struct ImportPreview {
    new: usize,
    repeated: usize,
    /// Sin contraseña: notas o tarjetas.
    skipped: usize,
}

#[derive(Serialize)]
pub struct ImportResult {
    added: usize,
    #[serde(flatten)]
    save: SaveResult,
}

#[tauri::command(async)]
pub fn choose_import_file(
    app: AppHandle,
    state: State<AppState>,
    title: String,
) -> CommandResult<Option<String>> {
    require_open(&state)?;
    let dialog = app.dialog().file().set_title(title);
    let path = picked(dialog.add_filter("CSV", &["csv"]).blocking_pick_file());
    Ok(path.map(|path| path.display().to_string()))
}

#[tauri::command(async)]
pub fn preview_import(state: State<AppState>, source: String) -> CommandResult<ImportPreview> {
    require_open(&state)?;
    let list = vault_core::read_password_list(Path::new(&source))?;
    let new = state.with_vault(|vault| Ok(vault.count_missing(&list.drafts)))?;
    Ok(ImportPreview {
        new,
        repeated: list.drafts.len() - new,
        skipped: list.skipped,
    })
}

#[tauri::command(async)]
pub fn import_entries(state: State<AppState>, source: String) -> CommandResult<ImportResult> {
    require_open(&state)?;
    let list = vault_core::read_password_list(Path::new(&source))?;
    let added = state.with_vault(|vault| vault.add_missing(&list.drafts))?;
    Ok(ImportResult {
        added,
        save: SaveResult::after_save(&state),
    })
}
