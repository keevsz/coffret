//! Órdenes que la ventana puede dar. El contrato está en `docs/desktop-api.md`.
//!
//! Todas usan `command(async)`: derivar la llave tarda, y en el hilo principal
//! congelaría la ventana.

pub mod backups;
pub mod entries;
pub mod security;
pub mod session;

use serde::Serialize;

use crate::error::CommandError;
use crate::state::AppState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveResult {
    backup_warning: Option<String>,
}

impl SaveResult {
    /// Tras cada guardado se hace una copia. Si falla se avisa, pero el
    /// guardado en este equipo ya es válido.
    fn after_save(state: &AppState) -> Self {
        let backup_warning = state.backup_folder().and_then(|folder| {
            vault_core::create_backup(&state.vault_path(), &folder)
                .err()
                .map(|error| {
                    format!(
                        "Se ha guardado, pero no se pudo hacer la copia de seguridad: {}",
                        CommandError::from(error).into_message()
                    )
                })
        });
        Self { backup_warning }
    }
}
