//! Copias de seguridad y recuperación.
//!
//! Una copia es el archivo ya cifrado, tal cual. Para este módulo la carpeta
//! de destino es una carpeta normal; si la sube iCloud, es cosa de iCloud.

use std::fs;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::TimeZone;

use crate::storage::{self, VaultLock};
use crate::{SecretString, VaultError, format, vault};

pub const KEPT_BACKUPS: usize = 10;
const PREFIX: &str = "vault-";
const EXTENSION: &str = ".vault";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupInfo {
    pub path: PathBuf,
    pub file_name: String,
    pub created_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupPreview {
    pub entries: usize,
    /// Solo se conoce si el archivo conserva el nombre que le dimos.
    pub created_ms: Option<i64>,
}

/// Copia la versión guardada a `folder` y borra las más antiguas de las
/// nuestras. Comprueba lo escrito en la carpeta, no que haya llegado a la nube.
pub fn create_backup(vault_path: &Path, folder: &Path) -> Result<BackupInfo, VaultError> {
    create_backup_at(vault_path, folder, Timestamp::now().as_millisecond())
}

fn create_backup_at(
    vault_path: &Path,
    folder: &Path,
    mut created_ms: i64,
) -> Result<BackupInfo, VaultError> {
    let bytes = storage::read(vault_path)?;
    format::parse_header(&bytes)?;

    let info = loop {
        let file_name = name_for(created_ms)?;
        let path = folder.join(&file_name);
        match storage::create_new(&path, &bytes) {
            Ok(()) => {
                break BackupInfo {
                    path,
                    file_name,
                    created_ms,
                };
            }
            // Dos copias en el mismo milisegundo.
            Err(VaultError::AlreadyExists) => created_ms += 1,
            Err(e) => return Err(e),
        }
    };
    if storage::read(&info.path)? != bytes {
        return Err(VaultError::Internal("la copia no coincide con la bóveda"));
    }

    // La recién creada se excluye: con el reloj atrasado parecería la más
    // antigua y se borraría a sí misma. Si no se puede borrar una vieja, la
    // copia sigue siendo buena.
    let others = list_backups(folder)?;
    for old in others
        .iter()
        .filter(|backup| backup.path != info.path)
        .skip(KEPT_BACKUPS - 1)
    {
        let _ = fs::remove_file(&old.path);
    }
    Ok(info)
}

/// Copias con nuestro patrón de nombre, la más reciente primero.
pub fn list_backups(folder: &Path) -> Result<Vec<BackupInfo>, VaultError> {
    let mut backups = Vec::new();
    for item in fs::read_dir(folder)? {
        let item = item?;
        let Ok(file_name) = item.file_name().into_string() else {
            continue;
        };
        if let Some(created_ms) = parse_name(&file_name)
            && item.file_type()?.is_file()
        {
            backups.push(BackupInfo {
                path: item.path(),
                file_name,
                created_ms,
            });
        }
    }
    backups.sort_by_key(|backup| std::cmp::Reverse(backup.created_ms));
    Ok(backups)
}

/// Conserva solo la más reciente. Se usa tras cambiar la contraseña maestra,
/// porque las anteriores siguen abriéndose con la vieja.
pub fn delete_old_backups(folder: &Path) -> Result<usize, VaultError> {
    let old = list_backups(folder)?;
    for backup in old.iter().skip(1) {
        fs::remove_file(&backup.path)?;
    }
    Ok(old.len().saturating_sub(1))
}

pub fn preview_backup(source: &Path, master: &SecretString) -> Result<BackupPreview, VaultError> {
    let entries = vault::count_entries(&storage::read(source)?, master)?;
    Ok(BackupPreview {
        entries,
        created_ms: source
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(parse_name),
    })
}

/// Sustituye la bóveda por una copia, después de comprobar que abre.
/// Devuelve dónde quedó la bóveda anterior, si había una.
pub fn restore_backup(
    source: &Path,
    vault_path: &Path,
    master: &SecretString,
) -> Result<Option<PathBuf>, VaultError> {
    let bytes = storage::read(source)?;
    vault::count_entries(&bytes, master)?;

    let _lock = VaultLock::acquire(vault_path)?;
    if !vault_path.try_exists()? {
        storage::create_new(vault_path, &bytes)?;
        return Ok(None);
    }
    // `.bak` no basta: el siguiente guardado la pisaría.
    let kept = keep_aside(vault_path)?;
    storage::replace(vault_path, &bytes, &|written| match written == bytes {
        true => Ok(()),
        false => Err(VaultError::Internal("lo recuperado no coincide")),
    })?;
    Ok(Some(kept))
}

/// Se copia byte a byte aunque esté dañada: quizá aún sirva para algo.
fn keep_aside(vault_path: &Path) -> Result<PathBuf, VaultError> {
    let mut stamp = Timestamp::now().as_millisecond();
    loop {
        let path = vault_path.with_file_name(format!("before-restore-{}", name_for(stamp)?));
        match fs::File::create_new(&path) {
            Ok(mut target) => {
                std::io::copy(&mut fs::File::open(vault_path)?, &mut target)?;
                target.sync_all()?;
                return Ok(path);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => stamp += 1,
            Err(e) => return Err(e.into()),
        }
    }
}

/// En hora universal, para que el cambio de hora no altere el orden.
fn name_for(created_ms: i64) -> Result<String, VaultError> {
    let time = Timestamp::from_millisecond(created_ms)
        .map_err(|_| VaultError::Internal("la fecha del equipo no es válida"))?
        .to_zoned_datetime(TimeZone::UTC);
    Ok(format!(
        "{PREFIX}{:04}{:02}{:02}T{:02}{:02}{:02}{:03}Z{EXTENSION}",
        time.year(),
        time.month(),
        time.day(),
        time.hour(),
        time.minute(),
        time.second(),
        time.millisecond()
    ))
}

/// Estricto a propósito: lo que no encaje exactamente no es nuestro y no se
/// puede borrar.
fn parse_name(file_name: &str) -> Option<i64> {
    let stamp = file_name.strip_prefix(PREFIX)?.strip_suffix(EXTENSION)?;
    let digits: String = stamp.chars().filter(char::is_ascii_digit).collect();
    if stamp.len() != 19 || digits.len() != 17 {
        return None;
    }
    let part = |start: usize, end: usize| digits[start..end].parse::<i16>().ok();
    let small = |start: usize| digits[start..start + 2].parse::<i8>().ok();
    let created_ms = DateTime::new(
        part(0, 4)?,
        small(4)?,
        small(6)?,
        small(8)?,
        small(10)?,
        small(12)?,
        i32::from(part(14, 17)?) * 1_000_000,
    )
    .ok()?
    .to_zoned_datetime(TimeZone::UTC)
    .ok()?
    .timestamp()
    .as_millisecond();
    // Volver a escribirlo confirma que las letras están en su sitio.
    (name_for(created_ms).ok()? == file_name).then_some(created_ms)
}

#[cfg(test)]
mod tests {
    use tempfile::{TempDir, tempdir};

    use super::*;
    use crate::{EntryDraft, Vault};

    const T0: i64 = 1_800_000_000_000;

    fn master() -> SecretString {
        SecretString::new("contraseña de prueba".into())
    }

    fn vault_with_entry(dir: &TempDir) -> (Vault, PathBuf) {
        let path = dir.path().join("personal.vault");
        let mut vault = Vault::create(&path, &master()).unwrap();
        let draft = EntryDraft {
            name: "Foro demo".into(),
            username: "ana".into(),
            website: String::new(),
            notes: String::new(),
            password: SecretString::new("clave ficticia".into()),
        };
        vault.add(&draft).unwrap();
        (vault, path)
    }

    #[test]
    fn names_round_trip_and_foreign_names_are_ignored() {
        let name = name_for(T0 + 7).unwrap();
        assert_eq!(name, "vault-20270115T080000007Z.vault");
        assert_eq!(parse_name(&name), Some(T0 + 7));
        for foreign in [
            "vault.vault",
            "vault-20270115T080000007Z.vault.bak",
            "vault-20271315T080000007Z.vault",
            "vault-T2027011508000000Z7.vault",
            "vault-ñññññññññ1.vault",
            "vault-20270115T080000007Z (1).vault",
        ] {
            assert_eq!(parse_name(foreign), None, "{foreign}");
        }
    }

    #[test]
    fn keeps_the_ten_newest_and_never_touches_other_files() {
        let (home, cloud) = (tempdir().unwrap(), tempdir().unwrap());
        let (_vault, path) = vault_with_entry(&home);
        let foreign = cloud.path().join("mis-fotos.vault");
        fs::write(&foreign, b"ajeno").unwrap();

        for i in 0..13 {
            create_backup_at(&path, cloud.path(), T0 + i).unwrap();
        }
        let kept: Vec<i64> = list_backups(cloud.path())
            .unwrap()
            .iter()
            .map(|backup| backup.created_ms - T0)
            .collect();
        assert_eq!(kept, [12, 11, 10, 9, 8, 7, 6, 5, 4, 3]);

        // Con el reloj atrasado, la nueva no se borra a sí misma.
        let late = create_backup_at(&path, cloud.path(), T0 - 5000).unwrap();
        assert!(late.path.exists());
        assert_eq!(list_backups(cloud.path()).unwrap().len(), KEPT_BACKUPS);

        assert_eq!(delete_old_backups(cloud.path()).unwrap(), 9);
        assert_eq!(list_backups(cloud.path()).unwrap()[0].created_ms, T0 + 12);
        assert_eq!(fs::read(&foreign).unwrap(), b"ajeno");
    }

    #[test]
    fn two_backups_in_the_same_instant_do_not_collide() {
        let (home, cloud) = (tempdir().unwrap(), tempdir().unwrap());
        let (_vault, path) = vault_with_entry(&home);
        create_backup_at(&path, cloud.path(), T0).unwrap();
        create_backup_at(&path, cloud.path(), T0).unwrap();
        assert_eq!(list_backups(cloud.path()).unwrap().len(), 2);
    }

    #[test]
    fn restores_on_a_new_computer() {
        let (home, cloud, new_home) = (tempdir().unwrap(), tempdir().unwrap(), tempdir().unwrap());
        let (_vault, path) = vault_with_entry(&home);
        let backup = create_backup_at(&path, cloud.path(), T0).unwrap();

        let preview = preview_backup(&backup.path, &master()).unwrap();
        assert_eq!((preview.entries, preview.created_ms), (1, Some(T0)));

        let restored = new_home.path().join("personal.vault");
        let kept = restore_backup(&backup.path, &restored, &master()).unwrap();
        assert_eq!(kept, None);
        let vault = Vault::open(&restored, &master()).unwrap();
        let id = vault.list()[0].id;
        assert_eq!(vault.get(id).unwrap().password.expose(), "clave ficticia");
    }

    #[test]
    fn restoring_keeps_the_current_vault_aside() {
        let (home, cloud) = (tempdir().unwrap(), tempdir().unwrap());
        let (mut vault, path) = vault_with_entry(&home);
        let backup = create_backup_at(&path, cloud.path(), T0).unwrap();
        let id = vault.list()[0].id;
        vault.remove(id).unwrap();

        // Con la bóveda abierta no se puede sustituir.
        assert!(matches!(
            restore_backup(&backup.path, &path, &master()),
            Err(VaultError::InUse)
        ));
        drop(vault);

        let kept = restore_backup(&backup.path, &path, &master())
            .unwrap()
            .unwrap();
        assert_eq!(Vault::open(&path, &master()).unwrap().list().len(), 1);
        assert_eq!(preview_backup(&kept, &master()).unwrap().entries, 0);
    }

    #[test]
    fn a_bad_backup_never_replaces_the_vault() {
        let (home, cloud) = (tempdir().unwrap(), tempdir().unwrap());
        let (vault, path) = vault_with_entry(&home);
        let backup = create_backup_at(&path, cloud.path(), T0).unwrap();
        drop(vault);
        let before = fs::read(&path).unwrap();

        let wrong = SecretString::new("otra contraseña".into());
        assert!(restore_backup(&backup.path, &path, &wrong).is_err());

        let mut bytes = fs::read(&backup.path).unwrap();
        *bytes.last_mut().unwrap() ^= 1;
        fs::write(&backup.path, bytes).unwrap();
        assert!(restore_backup(&backup.path, &path, &master()).is_err());

        assert_eq!(fs::read(&path).unwrap(), before);
    }

    #[test]
    fn an_unavailable_folder_is_an_error_but_the_vault_is_fine() {
        let home = tempdir().unwrap();
        let (vault, path) = vault_with_entry(&home);
        assert!(create_backup(&path, &home.path().join("no-existe")).is_err());
        drop(vault);
        assert_eq!(Vault::open(&path, &master()).unwrap().list().len(), 1);
    }
}
