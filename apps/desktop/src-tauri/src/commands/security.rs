//! Contraseña maestra y Windows Hello.

use serde::Serialize;
use tauri::{State, WebviewWindow};
use vault_core::{QuickUnlock, SecretString, VaultError, new_challenge};

use super::SaveResult;
use crate::error::{CommandError, CommandResult};
use crate::state::{AppState, now_ms};
use crate::{hello, hello_file};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeResult {
    #[serde(flatten)]
    save: SaveResult,
    /// `.bak` sigue abriéndose con la contraseña anterior.
    stale_previous_version: bool,
    /// Bóvedas apartadas al recuperar copias, que también la conservan.
    stale_asides: usize,
}

#[tauri::command(async)]
pub fn change_master(
    state: State<AppState>,
    current: String,
    new_master: String,
) -> CommandResult<ChangeResult> {
    let (current, new_master) = (SecretString::new(current), SecretString::new(new_master));
    let change = state.with_vault(|vault| vault.change_master_password(&current, &new_master))?;
    // La llave ha cambiado: lo que guardaba Windows Hello ya no abre nada.
    let _ = hello_file::remove(&state.hello_path());
    hello::delete_key();

    Ok(ChangeResult {
        save: SaveResult::after_save(&state),
        stale_previous_version: change.stale_backup,
        stale_asides: vault_core::list_stale_asides(&state.vault_path())
            .map_or(0, |stale| stale.len()),
    })
}

#[tauri::command(async)]
pub fn delete_stale_asides(state: State<AppState>) -> CommandResult<usize> {
    if !state.is_open() {
        return Err(CommandError::locked());
    }
    Ok(vault_core::delete_stale_asides(&state.vault_path())?)
}

#[tauri::command(async)]
pub fn enable_hello(
    window: WebviewWindow,
    state: State<AppState>,
    master: String,
    max_days: u32,
) -> CommandResult<()> {
    check_days(max_days)?;
    let master = SecretString::new(master);
    let key = state.with_vault(|vault| {
        vault.verify_master(&master)?;
        Ok(vault.key().clone())
    })?;
    let challenge = new_challenge()?;
    // El diálogo puede tardar: la bóveda no se queda ocupada mientras tanto.
    let signature = hello::create_and_sign(hello::window_id(&window)?, &challenge)?;
    let quick = QuickUnlock::create(&challenge, &signature, &key, now_ms(), max_days)?;
    // Mientras el diálogo estaba abierto pudo bloquearse la bóveda o cambiar la
    // contraseña maestra. Se guarda solo si la llave sigue siendo la misma.
    state.with_vault(|vault| {
        if vault.key().expose() != key.expose() {
            return Err(VaultError::Internal(
                "la contraseña maestra cambió mientras tanto; vuelve a intentarlo",
            ));
        }
        hello_file::save(&state.hello_path(), &quick)
    })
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
        Err(CommandError::new("other"))
    }
}
