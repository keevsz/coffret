//! Errores tal como los recibe la ventana.

use std::io::ErrorKind;

use serde::Serialize;
use vault_core::VaultError;

/// Solo un código: el texto, en el idioma elegido, lo pone la ventana.
#[derive(Debug, Serialize)]
pub struct CommandError {
    code: &'static str,
}

pub type CommandResult<T> = Result<T, CommandError>;

impl CommandError {
    pub fn new(code: &'static str) -> Self {
        Self { code }
    }

    pub fn locked() -> Self {
        Self::new("locked")
    }

    pub fn code(&self) -> &'static str {
        self.code
    }
}

impl From<VaultError> for CommandError {
    fn from(error: VaultError) -> Self {
        Self::new(match &error {
            VaultError::WrongPasswordOrDamaged => "wrong_password",
            VaultError::PasswordTooShort => "password_too_short",
            VaultError::InvalidEntry(_) => "invalid_entry",
            VaultError::EntryNotFound => "entry_not_found",
            VaultError::InUse => "in_use",
            VaultError::NotAVault => "not_a_vault",
            VaultError::UnsupportedVersion(_) => "unsupported_version",
            VaultError::Truncated | VaultError::UnsafeParams => "damaged_file",
            VaultError::TooLarge => "too_large",
            VaultError::AlreadyExists => "already_exists",
            VaultError::Io(io) => match io.kind() {
                ErrorKind::NotFound => "not_found",
                ErrorKind::PermissionDenied => "permission_denied",
                ErrorKind::StorageFull => "disk_full",
                _ => "io",
            },
            VaultError::NotAPasswordList => "not_a_password_list",
            VaultError::Internal(_) => "other",
        })
    }
}
