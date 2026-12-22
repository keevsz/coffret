//! Leer y guardar archivos sin corromperlos.
//!
//! Nunca se escribe encima del original: se prepara un archivo temporal, se
//! comprueba y solo entonces se intercambia. Un corte de luz a mitad deja la
//! versión anterior o la nueva, no una mezcla.

use std::ffi::OsString;
use std::fs::{self, File, TryLockError};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use tempfile::NamedTempFile;

use crate::VaultError;
use crate::format::MAX_FILE_LEN;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SaveStep {
    Write,
    Sync,
    Verify,
    Backup,
    Swap,
}

type StepHook<'a> = &'a dyn Fn(SaveStep) -> Result<(), VaultError>;

pub(crate) fn backup_path(path: &Path) -> PathBuf {
    with_suffix(path, ".bak")
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path);
    name.push(suffix);
    PathBuf::from(name)
}

fn parent(path: &Path) -> &Path {
    match path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        _ => Path::new("."),
    }
}

pub(crate) fn read(path: &Path) -> Result<Vec<u8>, VaultError> {
    let file = File::open(path)?;
    let mut bytes = Vec::new();
    // Se lee un byte de más, como mucho: basta para saber que se pasa.
    file.take(MAX_FILE_LEN as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_FILE_LEN {
        return Err(VaultError::TooLarge);
    }
    Ok(bytes)
}

/// Crea el archivo entero o no crea nada. Nunca sobrescribe uno existente.
pub(crate) fn create_new(path: &Path, bytes: &[u8]) -> Result<(), VaultError> {
    if path.try_exists()? {
        return Err(VaultError::AlreadyExists);
    }
    let temp = write_temp(path, bytes, &|_| Ok(()))?;
    temp.persist_noclobber(path)
        .map_err(|e| match e.error.kind() {
            io::ErrorKind::AlreadyExists => VaultError::AlreadyExists,
            _ => VaultError::Io(e.error),
        })?;
    Ok(())
}

/// Sustituye el archivo y conserva la versión anterior como `.bak`.
/// `verify` recibe lo que quedó escrito en disco, no lo que se quiso escribir.
pub(crate) fn replace(
    path: &Path,
    bytes: &[u8],
    verify: &dyn Fn(&[u8]) -> Result<(), VaultError>,
) -> Result<(), VaultError> {
    replace_with_hook(path, bytes, verify, &|_| Ok(()))
}

fn replace_with_hook(
    path: &Path,
    bytes: &[u8],
    verify: &dyn Fn(&[u8]) -> Result<(), VaultError>,
    before: StepHook,
) -> Result<(), VaultError> {
    let temp = write_temp(path, bytes, before)?;

    before(SaveStep::Verify)?;
    verify(&read(temp.path())?)?;

    before(SaveStep::Backup)?;
    if path.try_exists()? {
        copy_to_backup(path)?;
    }

    before(SaveStep::Swap)?;
    swap(temp, path)
}

/// Para archivos auxiliares que se pueden rehacer: sin `.bak` ni comprobación.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), VaultError> {
    swap(write_temp(path, bytes, &|_| Ok(()))?, path)
}

/// Iguala `.bak` a la versión actual.
pub(crate) fn refresh_backup(path: &Path) -> Result<(), VaultError> {
    copy_to_backup(path)
}

/// Sustituye sin tocar `.bak` ni leer lo que había, que puede estar dañado.
pub(crate) fn overwrite(
    path: &Path,
    bytes: &[u8],
    verify: &dyn Fn(&[u8]) -> Result<(), VaultError>,
) -> Result<(), VaultError> {
    let temp = write_temp(path, bytes, &|_| Ok(()))?;
    verify(&read(temp.path())?)?;
    swap(temp, path)
}

fn copy_to_backup(path: &Path) -> Result<(), VaultError> {
    let backup = backup_path(path);
    write_atomic(&backup, &read(path)?)
}

/// El temporal va en la misma carpeta porque entre discos distintos no se
/// puede intercambiar de una sola vez. Si algo falla, se borra solo.
fn write_temp(path: &Path, bytes: &[u8], before: StepHook) -> Result<NamedTempFile, VaultError> {
    before(SaveStep::Write)?;
    let mut temp = NamedTempFile::new_in(parent(path))?;
    temp.write_all(bytes)?;

    // Sin esto, los datos podrían seguir solo en memoria al irse la luz.
    before(SaveStep::Sync)?;
    temp.as_file().sync_all()?;
    Ok(temp)
}

/// Un antivirus o un programa de copias puede tener el archivo abierto un
/// instante, así que se reintenta antes de darlo por fallido.
fn swap(mut temp: NamedTempFile, path: &Path) -> Result<(), VaultError> {
    const ATTEMPTS: u32 = 5;
    for attempt in 1.. {
        match temp.persist(path) {
            Ok(_) => return Ok(()),
            Err(e) if attempt < ATTEMPTS && e.error.kind() == io::ErrorKind::PermissionDenied => {
                temp = e.file;
                thread::sleep(Duration::from_millis(50 * u64::from(attempt)));
            }
            Err(e) => return Err(VaultError::Io(e.error)),
        }
    }
    unreachable!("el bucle siempre termina con un resultado")
}

/// Impide que dos copias de la aplicación se pisen los cambios.
/// El sistema lo libera aunque el programa termine de golpe.
#[derive(Debug)]
pub(crate) struct VaultLock {
    _file: File,
}

impl VaultLock {
    pub fn acquire(path: &Path) -> Result<Self, VaultError> {
        let file = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(with_suffix(path, ".lock"))?;
        match file.try_lock() {
            Ok(()) => Ok(Self { _file: file }),
            Err(TryLockError::WouldBlock) => Err(VaultError::InUse),
            Err(TryLockError::Error(e)) => Err(VaultError::Io(e)),
        }
    }
}

#[cfg(test)]
mod tests {
    use tempfile::{TempDir, tempdir};

    use super::*;

    fn existing() -> (TempDir, PathBuf) {
        let dir = tempdir().unwrap();
        let path = dir.path().join("prueba.vault");
        create_new(&path, b"original").unwrap();
        (dir, path)
    }

    fn file_count(dir: &TempDir) -> usize {
        fs::read_dir(dir.path()).unwrap().count()
    }

    #[test]
    fn create_never_overwrites() {
        let (dir, path) = existing();
        assert!(matches!(
            create_new(&path, b"otra"),
            Err(VaultError::AlreadyExists)
        ));
        assert_eq!(read(&path).unwrap(), b"original");
        assert_eq!(file_count(&dir), 1);
    }

    #[test]
    fn replace_keeps_the_previous_version() {
        let (_dir, path) = existing();
        replace(&path, b"segunda", &|_| Ok(())).unwrap();
        assert_eq!(read(&path).unwrap(), b"segunda");
        assert_eq!(read(&backup_path(&path)).unwrap(), b"original");

        refresh_backup(&path).unwrap();
        assert_eq!(read(&backup_path(&path)).unwrap(), b"segunda");
    }

    #[test]
    fn a_failure_at_any_step_leaves_the_original() {
        for step in [
            SaveStep::Write,
            SaveStep::Sync,
            SaveStep::Verify,
            SaveStep::Backup,
            SaveStep::Swap,
        ] {
            let (dir, path) = existing();
            let fail = |current| match current == step {
                true => Err(VaultError::Internal("fallo provocado")),
                false => Ok(()),
            };
            assert!(replace_with_hook(&path, b"nueva", &|_| Ok(()), &fail).is_err());
            assert_eq!(read(&path).unwrap(), b"original", "{step:?}");
            // Solo el original y, si dio tiempo, `.bak`: ningún temporal.
            let expected = if step == SaveStep::Swap { 2 } else { 1 };
            assert_eq!(file_count(&dir), expected, "{step:?}");
        }
    }

    #[test]
    fn a_failed_verification_leaves_the_original() {
        let (dir, path) = existing();
        let reject = |bytes: &[u8]| {
            assert_eq!(bytes, b"nueva");
            Err(VaultError::WrongPasswordOrDamaged)
        };
        assert!(replace(&path, b"nueva", &reject).is_err());
        assert_eq!(read(&path).unwrap(), b"original");
        assert_eq!(file_count(&dir), 1);
    }

    /// Otro programa tiene el archivo abierto y no deja sustituirlo.
    #[cfg(windows)]
    #[test]
    fn a_real_failure_while_swapping_leaves_the_original() {
        use std::os::windows::fs::OpenOptionsExt;
        const ONLY_SHARE_READING: u32 = 1;

        let (dir, path) = existing();
        let busy = fs::OpenOptions::new()
            .read(true)
            .share_mode(ONLY_SHARE_READING)
            .open(&path)
            .unwrap();
        assert!(replace(&path, b"nueva", &|_| Ok(())).is_err());
        drop(busy);
        assert_eq!(read(&path).unwrap(), b"original");
        assert_eq!(file_count(&dir), 2);
        replace(&path, b"nueva", &|_| Ok(())).unwrap();
    }

    #[test]
    fn only_one_lock_at_a_time() {
        let (_dir, path) = existing();
        let first = VaultLock::acquire(&path).unwrap();
        assert!(matches!(VaultLock::acquire(&path), Err(VaultError::InUse)));
        drop(first);
        VaultLock::acquire(&path).unwrap();
    }

    #[test]
    fn a_missing_folder_is_an_error_and_creates_nothing() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("no-existe").join("prueba.vault");
        assert!(matches!(create_new(&path, b"x"), Err(VaultError::Io(_))));
        assert_eq!(file_count(&dir), 0);
    }
}
