//! Preferencias. No son secretas: viven en `settings.json`, junto a la bóveda.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use vault_core::VaultError;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub backup_folder: Option<PathBuf>,
}

impl Settings {
    /// Un archivo ilegible equivale a no tener preferencias: no debe impedir
    /// abrir la bóveda.
    pub fn load(path: &Path) -> Result<Self, VaultError> {
        match fs::read(path) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes).unwrap_or_default()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error.into()),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), VaultError> {
        let json = serde_json::to_vec_pretty(self)
            .map_err(|_| VaultError::Internal("no se pudieron preparar los ajustes"))?;
        vault_core::write_atomic(path, &json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survives_missing_and_damaged_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        assert_eq!(Settings::load(&path).unwrap(), Settings::default());

        let settings = Settings {
            backup_folder: Some("C:/copias".into()),
        };
        settings.save(&path).unwrap();
        assert_eq!(Settings::load(&path).unwrap(), settings);

        fs::write(&path, "{ roto").unwrap();
        assert_eq!(Settings::load(&path).unwrap(), Settings::default());
    }
}
