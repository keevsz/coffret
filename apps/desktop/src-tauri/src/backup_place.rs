//! Dónde conviene guardar las copias: mejor fuera de este disco.

use std::fs;
use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};
use windows_registry::CURRENT_USER;

const NAME: &str = "Coffret";
const ONEDRIVE: &str = r"Software\Microsoft\OneDrive\Accounts";

/// Una carpeta propuesta. Se crea para que el diálogo pueda abrirse en ella.
pub struct Suggestion {
    pub folder: PathBuf,
    created: bool,
}

impl Suggestion {
    pub fn new(app: &AppHandle) -> Option<Self> {
        let folder = suggested(&clouds(app), app.path().document_dir().ok())?;
        let created = !folder.exists();
        fs::create_dir_all(&folder).ok()?;
        Some(Self { folder, created })
    }

    /// Si al final se eligió otra, no se deja una carpeta vacía por ahí.
    pub fn discard(self) {
        if self.created {
            // `remove_dir` solo borra carpetas vacías.
            let _ = fs::remove_dir(self.folder);
        }
    }
}

/// Si un fallo del disco se llevaría la bóveda y las copias a la vez.
pub fn shares_disk(app: &AppHandle, folder: &Path, vault: &Path) -> bool {
    shares_disk_with(&clouds(app), folder, vault)
}

fn suggested(clouds: &[PathBuf], documents: Option<PathBuf>) -> Option<PathBuf> {
    let place = clouds.first().cloned().or(documents)?;
    Some(place.join(NAME))
}

fn shares_disk_with(clouds: &[PathBuf], folder: &Path, vault: &Path) -> bool {
    let in_cloud = clouds.iter().any(|cloud| is_inside(folder, cloud));
    let disk = |path: &Path| {
        path.components()
            .next()
            .map(|c| c.as_os_str().to_ascii_lowercase())
    };
    !in_cloud && disk(folder) == disk(vault)
}

/// Windows no distingue mayúsculas en las rutas; `starts_with`, sí.
fn is_inside(path: &Path, parent: &Path) -> bool {
    let lower = |path: &Path| PathBuf::from(path.to_string_lossy().to_lowercase());
    lower(path).starts_with(lower(parent))
}

/// Carpetas que se suben solas, por orden de preferencia.
fn clouds(app: &AppHandle) -> Vec<PathBuf> {
    let icloud = app
        .path()
        .home_dir()
        .ok()
        .map(|home| home.join("iCloudDrive"));
    (icloud.into_iter().chain(onedrive()))
        .filter(|folder| folder.is_dir())
        .collect()
}

/// Windows trae la carpeta de `OneDrive` aunque nadie haya iniciado sesión, y
/// entonces no se sube nada. Las cuentas de verdad están en el registro.
fn onedrive() -> Vec<PathBuf> {
    let Ok(accounts) = CURRENT_USER.open(ONEDRIVE) else {
        return Vec::new();
    };
    let Ok(names) = accounts.keys() else {
        return Vec::new();
    };
    names
        .filter_map(|name| accounts.open(name).ok()?.get_string("UserFolder").ok())
        .filter(|folder| !folder.is_empty())
        .map(PathBuf::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_a_folder_that_leaves_this_disk() {
        let documents = || Some(PathBuf::from(r"C:\Users\ana\Documents"));
        let cloud = [PathBuf::from(r"C:\Users\ana\iCloudDrive")];
        assert_eq!(
            suggested(&cloud, documents()),
            Some(r"C:\Users\ana\iCloudDrive\Coffret".into())
        );
        assert_eq!(
            suggested(&[], documents()),
            Some(r"C:\Users\ana\Documents\Coffret".into())
        );
        assert_eq!(suggested(&[], None), None);
    }

    #[test]
    fn knows_when_one_failure_takes_both() {
        let vault = Path::new(r"C:\Users\ana\Vault\personal.vault");
        let cloud = [PathBuf::from(r"C:\Users\ana\iCloudDrive")];
        let check = |folder: &str| shares_disk_with(&cloud, Path::new(folder), vault);
        assert!(check(r"C:\Users\ana\Desktop\copias"));
        assert!(check(r"c:\copias"));
        assert!(check(r"C:\Users\ana\iCloudDrive viejo"));
        assert!(!check(r"c:\users\ana\iclouddrive\Coffret"));
        assert!(!check(r"E:\copias"));
        assert!(!check(r"\\servidor\copias"));
    }
}
