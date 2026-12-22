//! Qué guarda la bóveda.

use std::fmt;

use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::{SecretString, VaultError};

/// Lo que se rellena al añadir o editar una entrada.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct EntryDraft {
    pub name: String,
    pub username: String,
    pub website: String,
    pub notes: String,
    // Se borra solo al soltarse.
    #[zeroize(skip)]
    pub password: SecretString,
}

impl EntryDraft {
    pub(crate) fn validate(&self) -> Result<(), VaultError> {
        if self.name.trim().is_empty() {
            return Err(VaultError::InvalidEntry("nombre"));
        }
        if self.password.expose().is_empty() {
            return Err(VaultError::InvalidEntry("contraseña"));
        }
        Ok(())
    }
}

#[derive(Clone, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: u64,
    pub name: String,
    pub username: String,
    pub website: String,
    pub notes: String,
    #[zeroize(skip)]
    pub password: SecretString,
}

impl Entry {
    pub(crate) fn new(id: u64, draft: &EntryDraft) -> Self {
        Self {
            id,
            name: draft.name.trim().to_owned(),
            username: draft.username.clone(),
            website: draft.website.clone(),
            notes: draft.notes.clone(),
            password: draft.password.clone(),
        }
    }

    /// `text` debe llegar ya en minúsculas.
    pub(crate) fn matches(&self, text: &str) -> bool {
        [&self.name, &self.username, &self.website]
            .iter()
            .any(|field| field.to_lowercase().contains(text))
    }
}

macro_rules! hidden_debug {
    ($($type:ty),+) => {$(
        impl fmt::Debug for $type {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(concat!(stringify!($type), "([OCULTO])"))
            }
        }
    )+};
}
hidden_debug!(Entry, EntryDraft, EntrySummary, VaultData);

/// Lo justo para la lista: sin contraseña ni notas.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct EntrySummary {
    pub id: u64,
    pub name: String,
    pub username: String,
    pub website: String,
}

impl From<&Entry> for EntrySummary {
    fn from(entry: &Entry) -> Self {
        Self {
            id: entry.id,
            name: entry.name.clone(),
            username: entry.username.clone(),
            website: entry.website.clone(),
        }
    }
}

/// Todo lo que va dentro de la caja.
///
/// `deny_unknown_fields` evita perder datos: si una versión futura añade
/// campos sin cambiar el número de formato, esta se niega a abrir en vez de
/// descartarlos al guardar.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct VaultData {
    pub next_id: u64,
    pub entries: Vec<Entry>,
}

impl Default for VaultData {
    fn default() -> Self {
        Self {
            next_id: 1,
            entries: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(name: &str, password: &str) -> EntryDraft {
        EntryDraft {
            name: name.into(),
            username: "ana".into(),
            website: "foro.test".into(),
            notes: "nota privada".into(),
            password: SecretString::new(password.into()),
        }
    }

    #[test]
    fn name_and_password_are_required() {
        assert!(draft("Foro", "clave").validate().is_ok());
        assert!(matches!(
            draft("  ", "clave").validate(),
            Err(VaultError::InvalidEntry("nombre"))
        ));
        assert!(matches!(
            draft("Foro", "").validate(),
            Err(VaultError::InvalidEntry("contraseña"))
        ));
    }

    #[test]
    fn debug_shows_nothing_from_the_entry() {
        let draft = draft("Foro", "clave");
        let entry = Entry::new(1, &draft);
        let printed = format!("{draft:?} {entry:?} {:?}", EntrySummary::from(&entry));
        for value in ["Foro", "ana", "foro.test", "nota privada", "clave"] {
            assert!(!printed.contains(value));
        }
    }
}
