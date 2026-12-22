//! El archivo `personal.hello`: leerlo, renovarlo y borrarlo.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use vault_core::{QuickUnlock, SecretKey, VaultError, write_atomic};

/// Un archivo dañado equivale a no tenerlo: se pedirá la contraseña maestra.
pub fn load(path: &Path) -> Option<QuickUnlock> {
    QuickUnlock::from_bytes(fs::read(path).ok()?).ok()
}

pub fn save(path: &Path, quick: &QuickUnlock) -> Result<(), VaultError> {
    write_atomic(path, quick.as_bytes())
}

pub fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Reinicia el plazo tras escribir la contraseña maestra. Si el archivo no
/// corresponde a esta bóveda o fue manipulado, lo borra.
pub fn renew(path: &Path, key: &SecretKey, now_ms: i64) {
    let Some(quick) = load(path) else { return };
    let renewed = quick
        .max_days()
        .and_then(|days| quick.renewed(key, now_ms, days));
    match renewed {
        Ok(renewed) => drop(save(path, &renewed)),
        Err(_) => drop(remove(path)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renewing_deletes_a_file_that_is_not_ours() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("personal.hello");
        let key = SecretKey::new([1; 32]);
        let quick = QuickUnlock::create(&[2; 32], b"firma", &key, 0, 14).unwrap();

        save(&path, &quick).unwrap();
        assert!(load(&path).unwrap().master_due(i64::MAX).unwrap());
        renew(&path, &key, 1_000);
        assert!(!load(&path).unwrap().master_due(1_000).unwrap());

        renew(&path, &SecretKey::new([9; 32]), 2_000);
        assert!(!path.exists());
        remove(&path).unwrap();
    }
}
