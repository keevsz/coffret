//! Órdenes que la ventana puede dar. El contrato está en `docs/desktop-api.md`.
//!
//! Todas usan `command(async)`: derivar la llave tarda, y en el hilo principal
//! congelaría la ventana.

pub mod backups;
pub mod entries;
pub mod import;
pub mod security;
pub mod session;

use serde::Serialize;

use crate::error::CommandError;
use crate::state::AppState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveResult {
    /// El código del error, si lo hubo.
    backup_warning: Option<&'static str>,
}

impl SaveResult {
    /// Tras cada guardado se hace una copia. Si falla se avisa, pero el
    /// guardado en este equipo ya es válido.
    fn after_save(state: &AppState) -> Self {
        let backup_warning = state.backup_folder().and_then(|folder| {
            vault_core::create_backup(&state.vault_path(), &folder)
                .err()
                .map(|error| CommandError::from(error).code())
        });
        Self { backup_warning }
    }
}
