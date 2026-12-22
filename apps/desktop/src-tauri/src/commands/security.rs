//! Contraseña maestra y Windows Hello.

use tauri::State;
use vault_core::{QuickUnlock, SecretString, VaultError, new_challenge};

use super::SaveResult;
use crate::error::{CommandError, CommandResult};
use crate::state::{AppState, now_ms};
use crate::{hello, hello_file};

#[tauri::command(async)]
pub fn change_master(
    state: State<AppState>,
    current: String,
    new_master: String,
) -> CommandResult<SaveResult> {
    let (current, new_master) = (SecretString::new(current), SecretString::new(new_master));
    let change = state.with_vault(|vault| vault.change_master_password(&current, &new_master))?;
    // La llave ha cambiado: lo que guardaba Windows Hello ya no abre nada.
    let _ = hello_file::remove(&state.hello_path());
    hello::delete_key();

    let mut result = SaveResult::after_save(&state);
    if change.stale_backup && result.backup_warning.is_none() {
        result.backup_warning = Some(
            "La contraseña ha cambiado, pero no se pudo borrar personal.vault.bak, \
             que aún se abre con la anterior. Bórralo a mano"
                .to_owned(),
        );
    }
    Ok(result)
}

#[tauri::command(async)]
pub fn enable_hello(state: State<AppState>, master: String, max_days: u32) -> CommandResult<()> {
    check_days(max_days)?;
    let master = SecretString::new(master);
    let key = state.with_vault(|vault| {
        vault.verify_master(&master)?;
        Ok(vault.key().clone())
    })?;
    let challenge = new_challenge()?;
    // El diálogo puede tardar: la bóveda no se queda ocupada mientras tanto.
    let signature = hello::create_and_sign(&challenge)?;
    let quick = QuickUnlock::create(&challenge, &signature, &key, now_ms(), max_days)?;
    hello_file::save(&state.hello_path(), &quick)?;
    Ok(())
}

#[tauri::command(async)]
pub fn disable_hello(state: State<AppState>) -> CommandResult<()> {
    if !state.is_open() {
        return Err(CommandError::locked());
    }
    hello_file::remove(&state.hello_path()).map_err(VaultError::from)?;
    hello::delete_key();
    Ok(())
}

#[tauri::command(async)]
pub fn set_hello_days(state: State<AppState>, master: String, max_days: u32) -> CommandResult<()> {
    check_days(max_days)?;
    let master = SecretString::new(master);
    let path = state.hello_path();
    let quick = hello_file::load(&path).ok_or_else(hello::not_working)?;
    state.with_vault(|vault| {
        vault.verify_master(&master)?;
        hello_file::save(&path, &quick.renewed(vault.key(), now_ms(), max_days)?)
    })
}

fn check_days(days: u32) -> CommandResult<()> {
    if [7, 14, 30].contains(&days) {
        Ok(())
    } else {
        Err(CommandError::new(
            "other",
            "El plazo debe ser 7, 14 o 30 días",
        ))
    }
}
