//! La bóveda: une la contraseña, el cifrado, el formato y el guardado.

use std::collections::HashSet;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::Serialize;
use zeroize::Zeroizing;

use crate::entry::VaultData;
use crate::format::ID_LEN;
use crate::kdf::{KdfParams, SALT_LEN, derive_key};
use crate::random::random_bytes;
use crate::storage::{self, VaultLock};
use crate::{
    Entry, EntryDraft, EntrySummary, PasswordIssue, SecretKey, SecretString, VaultError, backup,
    format, review,
};

pub const MIN_MASTER_LENGTH: usize = 12;

/// Una bóveda abierta. Al soltarla se borran la llave y las entradas de la
/// memoria y se libera el bloqueo del archivo.
#[derive(Debug)]
pub struct Vault {
    path: PathBuf,
    key: SecretKey,
    params: KdfParams,
    id: [u8; ID_LEN],
    salt: [u8; SALT_LEN],
    data: VaultData,
    _lock: VaultLock,
}

/// Resultado de cambiar la contraseña maestra.
#[derive(Debug, PartialEq, Eq)]
pub struct MasterChange {
    /// `.bak` no se pudo renovar: aún abre con la contraseña anterior.
    pub stale_backup: bool,
}

impl Vault {
    /// Crea una bóveda vacía. Nunca sobrescribe un archivo existente.
    pub fn create(path: &Path, master: &SecretString) -> Result<Self, VaultError> {
        check_length(master)?;
        let lock = VaultLock::acquire(path)?;
        // Antes de derivar la llave, para no hacer esperar por un error.
        if path.try_exists()? {
            return Err(VaultError::AlreadyExists);
        }
        let params = KdfParams::RECOMMENDED;
        let id = random_bytes()?;
        let salt = random_bytes()?;
        let key = derive_key(master, &salt, &params)?;
        let data = VaultData::default();
        let file = format::encode(&key, &params, &id, &salt, &to_json(&data)?)?;
        // Un `.bak` sin bóveda puede ser lo único que queda de la anterior, y
        // el primer guardado lo pisaría.
        backup::move_backup_aside(path)?;
        storage::create_new(path, &file)?;
        Ok(Self {
            path: path.to_owned(),
            key,
            params,
            id,
            salt,
            data,
            _lock: lock,
        })
    }

    pub fn open(path: &Path, master: &SecretString) -> Result<Self, VaultError> {
        Self::open_using(path, |header| {
            derive_key(master, &header.salt, &header.params)
        })
    }

    /// Abre con la llave ya derivada, recuperada mediante Windows Hello.
    pub fn open_with_key(path: &Path, key: &SecretKey) -> Result<Self, VaultError> {
        Self::open_using(path, |_| Ok(key.clone()))
    }

    fn open_using(
        path: &Path,
        get_key: impl FnOnce(&format::Header) -> Result<SecretKey, VaultError>,
    ) -> Result<Self, VaultError> {
        // Si no existe, fallar sin dejar un archivo de bloqueo suelto.
        if !path.try_exists()? {
            return Err(VaultError::Io(io::ErrorKind::NotFound.into()));
        }
        let lock = VaultLock::acquire(path)?;
        let bytes = storage::read(path)?;
        let header = format::parse_header(&bytes)?;
        let key = get_key(&header)?;
        let data = from_json(&format::decode(&key, &bytes)?)?;
        Ok(Self {
            path: path.to_owned(),
            key,
            params: header.params,
            id: header.id,
            salt: header.salt,
            data,
            _lock: lock,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Para protegerla con Windows Hello. No debe guardarse sin cifrar.
    pub fn key(&self) -> &SecretKey {
        &self.key
    }

    pub fn list(&self) -> Vec<EntrySummary> {
        self.search("")
    }

    /// Busca en nombre, usuario y web. Un texto vacío devuelve todo.
    /// Las notas quedan fuera para no revelar de dónde sale un resultado.
    pub fn search(&self, text: &str) -> Vec<EntrySummary> {
        let text = text.trim().to_lowercase();
        let mut found: Vec<EntrySummary> = self
            .data
            .entries
            .iter()
            .filter(|entry| entry.matches(&text))
            .map(EntrySummary::from)
            .collect();
        found.sort_by_cached_key(|entry| (entry.name.to_lowercase(), entry.id));
        found
    }

    /// Las contraseñas que conviene cambiar, por repetidas o por débiles.
    pub fn password_issues(&self) -> Vec<PasswordIssue> {
        review::issues(&self.data.entries)
    }

    pub fn get(&self, id: u64) -> Result<&Entry, VaultError> {
        self.position(id).map(|index| &self.data.entries[index])
    }

    pub fn add(&mut self, draft: &EntryDraft) -> Result<u64, VaultError> {
        draft.validate()?;
        let id = self.data.next_id;
        self.change(|data| {
            data.entries.push(Entry::new(id, draft));
            data.next_id += 1;
        })?;
        Ok(id)
    }

    /// Las que aún no están. Repetir una importación no duplica nada, y el
    /// propio archivo puede traer la misma dos veces.
    fn missing<'a>(&'a self, drafts: &'a [EntryDraft]) -> Vec<&'a EntryDraft> {
        let mut seen: HashSet<_> = (self.data.entries.iter())
            .map(|e| {
                (
                    e.name.as_str(),
                    &e.username,
                    &e.website,
                    e.password.expose(),
                )
            })
            .collect();
        (drafts.iter())
            .filter(|d| seen.insert((d.name.trim(), &d.username, &d.website, d.password.expose())))
            .collect()
    }

    pub fn count_missing(&self, drafts: &[EntryDraft]) -> usize {
        self.missing(drafts).len()
    }

    /// Añade las que faltan, todas de una vez: o entran todas o ninguna.
    /// Devuelve cuántas ha añadido.
    pub fn add_missing(&mut self, drafts: &[EntryDraft]) -> Result<usize, VaultError> {
        drafts.iter().try_for_each(EntryDraft::validate)?;
        let first = self.data.next_id;
        let new: Vec<Entry> = (first..)
            .zip(self.missing(drafts))
            .map(|(id, draft)| Entry::new(id, draft))
            .collect();
        let count = new.len();
        if count > 0 {
            self.change(|data| {
                data.next_id += count as u64;
                data.entries.extend(new);
            })?;
        }
        Ok(count)
    }

    pub fn update(&mut self, id: u64, draft: &EntryDraft) -> Result<(), VaultError> {
        draft.validate()?;
        let index = self.position(id)?;
        self.change(|data| data.entries[index] = Entry::new(id, draft))
    }

    pub fn remove(&mut self, id: u64) -> Result<(), VaultError> {
        let index = self.position(id)?;
        self.change(|data| {
            data.entries.remove(index);
        })
    }

    /// Comprueba la contraseña maestra contra el archivo, no contra la memoria.
    pub fn verify_master(&self, master: &SecretString) -> Result<(), VaultError> {
        let key = derive_key(master, &self.salt, &self.params)?;
        format::decode(&key, &storage::read(&self.path)?).map(|_| ())
    }

    pub fn change_master_password(
        &mut self,
        current: &SecretString,
        new: &SecretString,
    ) -> Result<MasterChange, VaultError> {
        self.verify_master(current)?;
        check_length(new)?;
        let salt = random_bytes()?;
        let params = KdfParams::RECOMMENDED;
        let key = derive_key(new, &salt, &params)?;
        save(&self.path, &key, &params, &self.id, &salt, &self.data)?;
        self.key = key;
        self.salt = salt;
        self.params = params;

        // `.bak` guarda la versión anterior, que abre con la contraseña vieja.
        // Mejor quedarse sin ella que dejarla ahí.
        let backup = storage::backup_path(&self.path);
        let stale_backup =
            storage::refresh_backup(&self.path).is_err() && std::fs::remove_file(backup).is_err();
        Ok(MasterChange { stale_backup })
    }

    fn position(&self, id: u64) -> Result<usize, VaultError> {
        self.data
            .entries
            .iter()
            .position(|entry| entry.id == id)
            .ok_or(VaultError::EntryNotFound)
    }

    /// Trabaja sobre una copia: si el guardado falla, la memoria sigue igual
    /// que el disco y no se muestra algo que no se guardó.
    fn change(&mut self, edit: impl FnOnce(&mut VaultData)) -> Result<(), VaultError> {
        let mut data = self.data.clone();
        edit(&mut data);
        save(
            &self.path,
            &self.key,
            &self.params,
            &self.id,
            &self.salt,
            &data,
        )?;
        self.data = data;
        Ok(())
    }
}

/// Descifra una copia sin bloquearla ni modificarla. Devuelve sus entradas.
pub(crate) fn count_entries(bytes: &[u8], master: &SecretString) -> Result<usize, VaultError> {
    let header = format::parse_header(bytes)?;
    let key = derive_key(master, &header.salt, &header.params)?;
    Ok(from_json(&format::decode(&key, bytes)?)?.entries.len())
}

fn check_length(master: &SecretString) -> Result<(), VaultError> {
    if master.expose().chars().count() < MIN_MASTER_LENGTH {
        return Err(VaultError::PasswordTooShort);
    }
    Ok(())
}

fn save(
    path: &Path,
    key: &SecretKey,
    params: &KdfParams,
    id: &[u8; ID_LEN],
    salt: &[u8; SALT_LEN],
    data: &VaultData,
) -> Result<(), VaultError> {
    let json = to_json(data)?;
    let file = format::encode(key, params, id, salt, &json)?;
    storage::replace(path, &file, &|written| {
        if *format::decode(key, written)? == *json {
            Ok(())
        } else {
            Err(VaultError::Internal("lo guardado no coincide"))
        }
    })
}

/// Mide primero y escribe después. Si el búfer creciera sobre la marcha,
/// dejaría trozos de las contraseñas por la memoria sin borrar.
fn to_json(data: &VaultData) -> Result<Zeroizing<Vec<u8>>, VaultError> {
    struct Counter(usize);
    impl Write for Counter {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0 += bytes.len();
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    fn write(data: &impl Serialize, target: impl Write) -> Result<(), VaultError> {
        serde_json::to_writer(target, data)
            .map_err(|_| VaultError::Internal("no se pudieron preparar los datos"))
    }

    let mut size = Counter(0);
    write(data, &mut size)?;
    let mut json = Zeroizing::new(Vec::with_capacity(size.0));
    write(data, &mut *json)?;
    Ok(json)
}

/// El detalle de serde se descarta: podría citar parte del contenido.
fn from_json(json: &[u8]) -> Result<VaultData, VaultError> {
    serde_json::from_slice(json)
        .map_err(|_| VaultError::Internal("el contenido de la bóveda no se entiende"))
}
