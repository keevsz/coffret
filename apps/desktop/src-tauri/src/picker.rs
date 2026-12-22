//! Archivos y carpetas elegidos en el diálogo de Windows.
//!
//! La ventana solo puede nombrar un archivo que tú hayas elegido: Rust recuerda
//! cuál fue y no abre ningún otro. Así, aunque alguien controlara la página, no
//! podría leer cualquier archivo ni conectarse a otro equipo con una ruta de red.

use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use tauri::Wry;
use tauri_plugin_dialog::{FileDialogBuilder, FilePath};

use crate::error::{CommandError, CommandResult};

/// El último archivo elegido para una tarea.
#[derive(Default)]
pub struct Chosen(Mutex<Option<PathBuf>>);

impl Chosen {
    /// Si se canceló, sigue valiendo el anterior: la ventana aún lo muestra.
    pub fn remember(&self, path: Option<PathBuf>) -> Option<String> {
        let path = path?;
        let shown = path.display().to_string();
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(path);
        Some(shown)
    }

    pub fn get(&self) -> Option<PathBuf> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// Busca entre las rutas permitidas. La de la ventana solo sirve para comparar.
pub fn allowed(shown: &str, known: impl IntoIterator<Item = PathBuf>) -> CommandResult<PathBuf> {
    known
        .into_iter()
        .find(|path| path.display().to_string() == shown)
        .ok_or_else(|| CommandError::new("not_found"))
}

pub fn file(dialog: FileDialogBuilder<Wry>) -> Option<PathBuf> {
    #[cfg(debug_assertions)]
    if let Some(answer) = test_answer() {
        return answer;
    }
    local(dialog.blocking_pick_file())
}

pub fn folder(dialog: FileDialogBuilder<Wry>) -> Option<PathBuf> {
    #[cfg(debug_assertions)]
    if let Some(answer) = test_answer() {
        return answer;
    }
    local(dialog.blocking_pick_folder())
}

fn local(path: Option<FilePath>) -> Option<PathBuf> {
    path.and_then(|path| path.into_path().ok())
}

/// Las pruebas no pueden manejar el diálogo: contestan con un archivo que
/// contiene la ruta. Vacío es cancelar. En la versión normal no existe.
#[cfg(debug_assertions)]
fn test_answer() -> Option<Option<PathBuf>> {
    let answer = std::fs::read_to_string(std::env::var_os("VAULT_DEV_PICK")?).ok()?;
    Some(Some(PathBuf::from(answer)).filter(|path| !path.as_os_str().is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_chosen_file_is_allowed() {
        let chosen = Chosen::default();
        assert!(allowed("C:/a.csv", chosen.get()).is_err());
        assert_eq!(
            chosen.remember(Some("C:/a.csv".into())).as_deref(),
            Some("C:/a.csv")
        );
        assert_eq!(chosen.remember(None), None);
        assert_eq!(
            allowed("C:/a.csv", chosen.get()).unwrap(),
            PathBuf::from("C:/a.csv")
        );
        for other in ["C:/b.csv", r"\\otro-equipo\a.csv", "C:/x/../a.csv", ""] {
            assert!(allowed(other, chosen.get()).is_err(), "{other}");
        }
    }
}
