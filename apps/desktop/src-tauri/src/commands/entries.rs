//! Ver, buscar y cambiar entradas.

use serde::{Deserialize, Serialize};
use tauri::State;
use vault_core::{Entry, EntryDraft, EntrySummary, PasswordIssue, SecretString};

use super::SaveResult;
use crate::clipboard::CLEAR_AFTER;
use crate::error::{CommandError, CommandResult};
use crate::state::AppState;
use crate::website;

/// Sin contraseña: solo sale con `reveal_password`.
#[derive(Serialize)]
pub struct EntryDetail {
    #[serde(flatten)]
    summary: EntrySummary,
    notes: String,
}

/// Sin `password`, al editar se conserva la que había.
#[derive(Deserialize)]
pub struct DraftInput {
    name: String,
    username: String,
    website: String,
    notes: String,
    password: Option<SecretString>,
}

impl DraftInput {
    fn into_draft(self, current: Option<&Entry>) -> EntryDraft {
        EntryDraft {
            name: self.name,
            username: self.username,
            website: self.website,
            notes: self.notes,
            password: self
                .password
                .or_else(|| current.map(|entry| entry.password.clone()))
                .unwrap_or_else(|| SecretString::new(String::new())),
        }
    }
}

#[derive(Serialize)]
pub struct AddResult {
    id: u64,
    #[serde(flatten)]
    save: SaveResult,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Field {
    Password,
    Username,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Copied {
    clears_in_seconds: u64,
}

#[tauri::command(async)]
pub fn list_entries(state: State<AppState>, query: String) -> CommandResult<Vec<EntrySummary>> {
    state.with_vault(|vault| Ok(vault.search(&query)))
}

#[tauri::command(async)]
pub fn get_entry(state: State<AppState>, id: u64) -> CommandResult<EntryDetail> {
    state.with_vault(|vault| {
        let entry = vault.get(id)?;
        Ok(EntryDetail {
            summary: entry.into(),
            notes: entry.notes.clone(),
        })
    })
}

#[tauri::command(async)]
pub fn reveal_password(state: State<AppState>, id: u64) -> CommandResult<SecretString> {
    state.with_vault(|vault| Ok(vault.get(id)?.password.clone()))
}

#[tauri::command(async)]
pub fn add_entry(state: State<AppState>, draft: DraftInput) -> CommandResult<AddResult> {
    let id = state.with_vault(|vault| vault.add(&draft.into_draft(None)))?;
    Ok(AddResult {
        id,
        save: SaveResult::after_save(&state),
    })
}

#[tauri::command(async)]
pub fn update_entry(
    state: State<AppState>,
    id: u64,
    draft: DraftInput,
) -> CommandResult<SaveResult> {
    state.with_vault(|vault| {
        let draft = draft.into_draft(Some(vault.get(id)?));
        vault.update(id, &draft)
    })?;
    Ok(SaveResult::after_save(&state))
}

#[tauri::command(async)]
pub fn remove_entry(state: State<AppState>, id: u64) -> CommandResult<SaveResult> {
    state.with_vault(|vault| vault.remove(id))?;
    Ok(SaveResult::after_save(&state))
}

#[tauri::command(async)]
pub fn generate_password(length: usize) -> CommandResult<SecretString> {
    Ok(vault_core::generate_password(length)?)
}

/// Solo dice cuáles y por qué: las contraseñas no salen de Rust.
#[tauri::command(async)]
pub fn password_issues(state: State<AppState>) -> CommandResult<Vec<PasswordIssue>> {
    state.with_vault(|vault| Ok(vault.password_issues()))
}

#[tauri::command(async)]
pub fn open_website(state: State<AppState>, id: u64) -> CommandResult<()> {
    let address = state.with_vault(|vault| Ok(vault.get(id)?.website.clone()))?;
    website::open(&address)
}

/// La contraseña va de Rust al portapapeles sin pasar por la ventana.
#[tauri::command(async)]
pub fn copy_field(state: State<AppState>, id: u64, field: Field) -> CommandResult<Copied> {
    let text = state.with_vault(|vault| {
        let entry = vault.get(id)?;
        Ok(match field {
            Field::Password => entry.password.clone(),
            Field::Username => SecretString::new(entry.username.clone()),
        })
    })?;
    state
        .clipboard
        .copy(text)
        .map_err(|_| CommandError::new("clipboard_busy"))?;
    Ok(Copied {
        clears_in_seconds: CLEAR_AFTER.as_secs(),
    })
}
