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
/// Además, la última de cada uno de estos días: diez cambios seguidos no deben
/// llevarse por delante la copia de ayer.
pub const KEPT_DAYS: usize = 30;
const DAY_MS: i64 = 24 * 60 * 60 * 1000;
const PREFIX: &str = "vault-";
const ASIDE_PREFIX: &str = "before-restore-";
const EXTENSION: &str = ".vault";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupInfo {
    pub path: PathBuf,
    pub file_name: String,
    pub created_ms: i64,
    /// De qué bóveda es. Ver [`vault_id`].
    pub vault_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupPreview {
    pub entries: usize,
    /// Solo se conoce si el archivo conserva el nombre que le dimos.
    pub created_ms: Option<i64>,
}

/// Ocho letras que identifican la bóveda. Van en el nombre de cada copia para
/// no borrar nunca las de otra bóveda que use la misma carpeta, y para no tener
/// que descargarlas de la nube solo para saber de quién son.
pub fn vault_id(vault_path: &Path) -> Result<String, VaultError> {
    id_from(&storage::read(vault_path)?)
}

fn id_from(bytes: &[u8]) -> Result<String, VaultError> {
    let [a, b, c, d, ..] = format::parse_header(bytes)?.id;
    Ok(format!("{a:02x}{b:02x}{c:02x}{d:02x}"))
}

/// Copia la versión guardada a `folder` y borra las más antiguas de esta
/// bóveda. Comprueba lo escrito en la carpeta, no que haya llegado a la nube.
pub fn create_backup(vault_path: &Path, folder: &Path) -> Result<BackupInfo, VaultError> {
    create_backup_at(vault_path, folder, Timestamp::now().as_millisecond())
}

fn create_backup_at(
    vault_path: &Path,
    folder: &Path,
    mut created_ms: i64,
) -> Result<BackupInfo, VaultError> {
    let bytes = storage::read(vault_path)?;
    let vault_id = id_from(&bytes)?;

    let info = loop {
        let file_name = name_for(&vault_id, created_ms)?;
        let path = folder.join(&file_name);
        match storage::create_new(&path, &bytes) {
            Ok(()) => {
                break BackupInfo {
                    path,
                    file_name,
                    created_ms,
                    vault_id,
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
    let mut others = list_backups(folder)?;
    others.retain(|backup| backup.vault_id == info.vault_id && backup.path != info.path);
    for old in surplus(&others) {
        let _ = fs::remove_file(&old.path);
    }
    Ok(info)
}

/// Las que sobran, sin contar la recién creada. `others` va de nueva a vieja.
fn surplus(others: &[BackupInfo]) -> Vec<&BackupInfo> {
    let mut last_day = None;
    let mut days = 0;
    let mut surplus = Vec::new();
    for (index, backup) in others.iter().enumerate() {
        let day = backup.created_ms.div_euclid(DAY_MS);
        let last_of_its_day = last_day != Some(day);
        if last_of_its_day {
            last_day = Some(day);
            days += 1;
        }
        if index >= KEPT_BACKUPS - 1 && !(last_of_its_day && days <= KEPT_DAYS) {
            surplus.push(backup);
        }
    }
    surplus
}

/// Copias con nuestro patrón de nombre, la más reciente primero.
pub fn list_backups(folder: &Path) -> Result<Vec<BackupInfo>, VaultError> {
    let mut backups = Vec::new();
    for item in fs::read_dir(folder)? {
        let item = item?;
        let Ok(file_name) = item.file_name().into_string() else {
            continue;
        };
        if let Some((vault_id, created_ms)) = parse_name(&file_name)
            && item.file_type()?.is_file()
        {
            backups.push(BackupInfo {
                path: item.path(),
                file_name,
                created_ms,
                vault_id,
            });
        }
    }
    backups.sort_by_key(|backup| std::cmp::Reverse(backup.created_ms));
    Ok(backups)
}

/// Crea una copia nueva y borra las demás de esta bóveda. Se usa tras cambiar
/// la contraseña maestra, porque las anteriores siguen abriéndose con la vieja.
///
/// Conserva la recién creada, no «la de fecha más reciente»: si el reloj estuvo
/// adelantado, esa podría ser una antigua.
pub fn replace_backups(vault_path: &Path, folder: &Path) -> Result<usize, VaultError> {
    replace_backups_at(vault_path, folder, Timestamp::now().as_millisecond())
}

fn replace_backups_at(
    vault_path: &Path,
    folder: &Path,
    created_ms: i64,
) -> Result<usize, VaultError> {
    let new = create_backup_at(vault_path, folder, created_ms)?;
    let mut deleted = 0;
    for backup in list_backups(folder)? {
        if backup.vault_id == new.vault_id && backup.path != new.path {
            fs::remove_file(&backup.path)?;
            deleted += 1;
        }
    }
    Ok(deleted)
}

pub fn preview_backup(source: &Path, master: &SecretString) -> Result<BackupPreview, VaultError> {
    let entries = vault::count_entries(&storage::read(source)?, master)?;
    Ok(BackupPreview {
        entries,
        created_ms: source
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(parse_name)
            .map(|(_, created_ms)| created_ms),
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
    // Se apartan las dos. Si la bóveda está dañada, `.bak` puede ser la versión
    // buena más reciente, y el siguiente guardado la pisaría.
    let kept = match vault_path.try_exists()? {
        true => Some(copy_aside(vault_path, vault_path)?),
        false => None,
    };
    move_backup_aside(vault_path)?;
    storage::overwrite(vault_path, &bytes, &|written| match written == bytes {
        true => Ok(()),
        false => Err(VaultError::Internal("lo recuperado no coincide")),
    })?;
    Ok(kept)
}

/// Cambia de nombre a `.bak`, si existe, para que nada lo sobrescriba.
pub(crate) fn move_backup_aside(vault_path: &Path) -> Result<(), VaultError> {
    let backup = storage::backup_path(vault_path);
    if backup.try_exists()? {
        copy_aside(&backup, vault_path)?;
        fs::remove_file(&backup)?;
    }
    Ok(())
}

/// Se copia byte a byte aunque esté dañada: quizá aún sirva para algo.
fn copy_aside(source: &Path, vault_path: &Path) -> Result<PathBuf, VaultError> {
    let mut stamp = Timestamp::now().as_millisecond();
    loop {
        let name = format!("{ASIDE_PREFIX}{}{EXTENSION}", stamp_for(stamp)?);
        let path = vault_path.with_file_name(name);
        match fs::File::create_new(&path) {
            Ok(mut target) => {
                std::io::copy(&mut fs::File::open(source)?, &mut target)?;
                target.sync_all()?;
                return Ok(path);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => stamp += 1,
            Err(e) => return Err(e.into()),
        }
    }
}

/// Bóvedas apartadas al recuperar una copia que se abren con una contraseña
/// maestra anterior. Las de otra bóveda y las ilegibles no cuentan: nada indica
/// que sean de esta, y podrían ser lo único que queda de algo.
pub fn list_stale_asides(vault_path: &Path) -> Result<Vec<PathBuf>, VaultError> {
    let current = format::parse_header(&storage::read(vault_path)?)?;
    let folder = vault_path
        .parent()
        .ok_or(VaultError::Internal("la bóveda no está en una carpeta"))?;
    let mut stale = Vec::new();
    for item in fs::read_dir(folder)? {
        let path = item?.path();
        let name = path.file_name().and_then(|name| name.to_str());
        if !name.is_some_and(|name| name.starts_with(ASIDE_PREFIX) && name.ends_with(EXTENSION)) {
            continue;
        }
        let Ok(header) = storage::read(&path).and_then(|bytes| format::parse_header(&bytes)) else {
            continue;
        };
        // Cambiar la contraseña maestra siempre genera una sal nueva.
        if header.id == current.id && header.salt != current.salt {
            stale.push(path);
        }
    }
    Ok(stale)
}

pub fn delete_stale_asides(vault_path: &Path) -> Result<usize, VaultError> {
    let stale = list_stale_asides(vault_path)?;
    for path in &stale {
        fs::remove_file(path)?;
    }
    Ok(stale.len())
}

fn name_for(vault_id: &str, created_ms: i64) -> Result<String, VaultError> {
    let stamp = stamp_for(created_ms)?;
    Ok(format!("{PREFIX}{vault_id}-{stamp}{EXTENSION}"))
}

/// En hora universal, para que el cambio de hora no altere el orden.
fn stamp_for(created_ms: i64) -> Result<String, VaultError> {
    let time = Timestamp::from_millisecond(created_ms)
        .map_err(|_| VaultError::Internal("la fecha del equipo no es válida"))?
        .to_zoned_datetime(TimeZone::UTC);
    Ok(format!(
        "{:04}{:02}{:02}T{:02}{:02}{:02}{:03}Z",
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
fn parse_name(file_name: &str) -> Option<(String, i64)> {
    let (vault_id, stamp) = file_name
        .strip_prefix(PREFIX)?
        .strip_suffix(EXTENSION)?
        .split_once('-')?;
    let is_hex = |c: char| matches!(c, '0'..='9' | 'a'..='f');
    if vault_id.len() != 8 || !vault_id.chars().all(is_hex) {
        return None;
    }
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
    (stamp_for(created_ms).ok()? == stamp).then(|| (vault_id.to_owned(), created_ms))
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
        let name = name_for("0a1b2c3d", T0 + 7).unwrap();
        assert_eq!(name, "vault-0a1b2c3d-20270115T080000007Z.vault");
        assert_eq!(parse_name(&name), Some(("0a1b2c3d".into(), T0 + 7)));
        for foreign in [
            "vault.vault",
            "vault-20270115T080000007Z.vault",
            "vault-0A1B2C3D-20270115T080000007Z.vault",
            "vault-0a1b2c3d-20270115T080000007Z.vault.bak",
            "vault-0a1b2c3d-20271315T080000007Z.vault",
            "vault-0a1b2c3d-T2027011508000000Z7.vault",
            "vault-0a1b2c3d-ñññññññññ1.vault",
            "vault-0a1b2c3d-20270115T080000007Z (1).vault",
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

        // Al sustituirlas queda la nueva, aunque las viejas digan ser del futuro.
        let deleted = replace_backups_at(&path, cloud.path(), T0 - 9000).unwrap();
        assert_eq!(deleted, KEPT_BACKUPS - 1);
        let left = list_backups(cloud.path()).unwrap();
        assert_eq!((left.len(), left[0].created_ms), (1, T0 - 9000));
        assert_eq!(fs::read(&foreign).unwrap(), b"ajeno");
    }

    #[test]
    fn keeps_the_last_one_of_each_day() {
        let (home, cloud) = (tempdir().unwrap(), tempdir().unwrap());
        let (_vault, path) = vault_with_entry(&home);
        let first = create_backup_at(&path, cloud.path(), T0 - DAY_MS).unwrap();
        let yesterday = create_backup_at(&path, cloud.path(), T0 - DAY_MS + 1).unwrap();
        for i in 0..25 {
            create_backup_at(&path, cloud.path(), T0 + i).unwrap();
        }
        assert!(yesterday.path.exists(), "un día de cambios no la borra");
        assert!(!first.path.exists(), "de ayer basta la última");
        assert_eq!(list_backups(cloud.path()).unwrap().len(), KEPT_BACKUPS + 1);

        // El historial no crece sin fin.
        for day in 1..60 {
            create_backup_at(&path, cloud.path(), T0 + day * DAY_MS).unwrap();
        }
        assert_eq!(list_backups(cloud.path()).unwrap().len(), KEPT_DAYS + 1);
        // Al cambiar la contraseña maestra se van todas, también las diarias.
        replace_backups_at(&path, cloud.path(), T0 + 60 * DAY_MS).unwrap();
        assert_eq!(list_backups(cloud.path()).unwrap().len(), 1);
    }

    #[test]
    fn finds_what_still_opens_with_the_old_master() {
        let (home, cloud, other_home) =
            (tempdir().unwrap(), tempdir().unwrap(), tempdir().unwrap());
        let (vault, path) = vault_with_entry(&home);
        drop(vault);
        let backup = create_backup_at(&path, cloud.path(), T0).unwrap();
        let aside = restore_backup(&backup.path, &path, &master())
            .unwrap()
            .unwrap();
        assert!(
            list_stale_asides(&path).unwrap().is_empty(),
            "aún es la misma"
        );

        let (_other, other_path) = vault_with_entry(&other_home);
        let foreign = home.path().join("before-restore-otra.vault");
        fs::copy(&other_path, &foreign).unwrap();
        let broken = home.path().join("before-restore-rota.vault");
        fs::write(&broken, b"rota").unwrap();

        let new = SecretString::new("contraseña nueva de prueba".into());
        let mut vault = Vault::open(&path, &master()).unwrap();
        vault.change_master_password(&master(), &new).unwrap();
        // Son dos: también se apartó `.bak`.
        let stale = list_stale_asides(&path).unwrap();
        assert!(stale.len() == 2 && stale.contains(&aside));
        assert_eq!(delete_stale_asides(&path).unwrap(), 2);
        assert!(list_stale_asides(&path).unwrap().is_empty());
        assert!(!aside.exists() && foreign.exists() && broken.exists());
        drop(vault);
        assert_eq!(Vault::open(&path, &new).unwrap().list().len(), 1);
    }

    #[test]
    fn never_deletes_the_backups_of_another_vault() {
        let (old_home, home, cloud) = (tempdir().unwrap(), tempdir().unwrap(), tempdir().unwrap());
        let (_old, old_path) = vault_with_entry(&old_home);
        let precious = create_backup_at(&old_path, cloud.path(), T0).unwrap();

        let (_new, path) = vault_with_entry(&home);
        for i in 1..15 {
            create_backup_at(&path, cloud.path(), T0 + i).unwrap();
        }
        replace_backups_at(&path, cloud.path(), T0 + 20).unwrap();
        assert!(precious.path.exists());
        assert_eq!(list_backups(cloud.path()).unwrap().len(), 2);
    }

    /// La bóveda se daña y `.bak` está sano: recuperar una copia vieja no debe
    /// destruir la única versión reciente.
    #[test]
    fn restoring_over_a_damaged_vault_keeps_a_good_bak() {
        let (home, cloud) = (tempdir().unwrap(), tempdir().unwrap());
        let (mut vault, path) = vault_with_entry(&home);
        let old = create_backup_at(&path, cloud.path(), T0).unwrap();
        let id = vault.list()[0].id;
        vault.remove(id).unwrap();
        drop(vault);
        let bak = fs::read(storage::backup_path(&path)).unwrap();
        // Dañada y, además, demasiado grande para leerla.
        fs::write(&path, vec![0; format::MAX_FILE_LEN + 1]).unwrap();

        restore_backup(&old.path, &path, &master()).unwrap();
        assert_eq!(Vault::open(&path, &master()).unwrap().list().len(), 1);
        let kept_bak = fs::read_dir(home.path())
            .unwrap()
            .any(|file| fs::read(file.unwrap().path()).unwrap() == bak);
        assert!(kept_bak);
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
