//! Preferencias. No son secretas: viven en `settings.json`, junto a la bóveda.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use vault_core::VaultError;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Dark,
    Light,
    /// El que tenga Windows en cada momento.
    System,
}

impl Theme {
    /// `None` deja que decida Windows.
    pub fn for_window(self) -> Option<tauri::Theme> {
        match self {
            Self::Dark => Some(tauri::Theme::Dark),
            Self::Light => Some(tauri::Theme::Light),
            Self::System => None,
        }
    }
}

/// Minutos sin usarla que se pueden elegir. No hay «nunca»: quedaría abierta.
const AUTOLOCK_MINUTES: [u32; 5] = [1, 5, 15, 30, 60];

/// Aspecto, idioma, bloqueo y segundo plano. Qué idiomas existen lo sabe la ventana: aquí solo se guarda
/// el elegido, y así añadir uno no obliga a tocar Rust.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub theme: Theme,
    pub language: String,
    /// Color de acento, `#rrggbb`. Sin él se usa el neutro.
    pub accent: Option<String>,
    /// Al cerrar la ventana, seguir junto al reloj en vez de terminar.
    pub background: bool,
    /// Atajo de la búsqueda rápida, como `Ctrl+Shift+Space`. Sin él, desactivada.
    pub shortcut: Option<String>,
    /// Minutos sin usarla hasta que se bloquea.
    pub autolock: u32,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            language: "es".into(),
            accent: None,
            background: false,
            shortcut: None,
            autolock: 5,
        }
    }
}

impl Preferences {
    /// Un valor escrito a mano en el archivo no puede alargar el plazo.
    pub fn idle_limit(&self) -> Duration {
        let minutes = match AUTOLOCK_MINUTES.contains(&self.autolock) {
            true => self.autolock,
            false => Self::default().autolock,
        };
        Duration::from_secs(u64::from(minutes) * 60)
    }

    pub fn is_valid(&self) -> bool {
        let language = (2..=16).contains(&self.language.len())
            && (self.language.bytes()).all(|b| b.is_ascii_alphanumeric() || b == b'-');
        let accent = self.accent.as_deref().is_none_or(|accent| {
            accent.strip_prefix('#').is_some_and(|digits| {
                digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit())
            })
        });
        language && accent && AUTOLOCK_MINUTES.contains(&self.autolock)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub backup_folder: Option<PathBuf>,
    #[serde(flatten)]
    pub preferences: Preferences,
}

impl Settings {
    /// Un archivo ilegible no debe impedir abrir la bóveda, pero sí avisarse:
    /// sin carpeta elegida, las copias dejarían de hacerse en silencio.
    /// El segundo valor indica si se perdieron los ajustes.
    pub fn load(path: &Path) -> (Self, bool) {
        let damaged = (Self::default(), true);
        match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_or(damaged, |s| (s, false)),
            Err(error) if error.kind() == ErrorKind::NotFound => (Self::default(), false),
            Err(_) => damaged,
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
        assert_eq!(Settings::load(&path), (Settings::default(), false));

        let settings = Settings {
            backup_folder: Some("C:/copias".into()),
            preferences: Preferences {
                theme: Theme::Light,
                language: "en".into(),
                accent: Some("#5b8def".into()),
                background: true,
                shortcut: Some("Ctrl+Shift+Space".into()),
                autolock: 30,
            },
        };
        settings.save(&path).unwrap();
        assert_eq!(Settings::load(&path), (settings, false));

        // Un archivo de antes de que existieran el tema y el idioma.
        fs::write(&path, r#"{ "backup_folder": "C:/copias" }"#).unwrap();
        let (old, damaged) = Settings::load(&path);
        assert!(!damaged);
        assert_eq!(old.backup_folder, Some("C:/copias".into()));
        assert_eq!(old.preferences, Preferences::default());

        fs::write(&path, "{ roto").unwrap();
        assert_eq!(Settings::load(&path), (Settings::default(), true));
    }

    #[test]
    fn rejects_odd_preferences() {
        let with = |language: &str, accent: Option<&str>| Preferences {
            theme: Theme::Dark,
            language: language.into(),
            accent: accent.map(Into::into),
            ..Preferences::default()
        };
        assert!(with("pt-BR", Some("#12aBff")).is_valid());
        assert!(with("es", None).is_valid());
        assert!(!with("", None).is_valid());
        assert!(!with("../es", None).is_valid());
        let minutes = |autolock| Preferences {
            autolock,
            ..Preferences::default()
        };
        assert!(minutes(60).is_valid());
        assert_eq!(minutes(60).idle_limit(), Duration::from_secs(3600));
        for odd in [0, 7, u32::MAX] {
            assert!(!minutes(odd).is_valid(), "{odd}");
            assert_eq!(minutes(odd).idle_limit(), Duration::from_secs(300));
        }
        for accent in ["red", "#fff", "#12345g", "12345678", "#ñññ"] {
            assert!(!with("es", Some(accent)).is_valid(), "{accent}");
        }
    }
}
