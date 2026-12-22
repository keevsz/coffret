//! Errores tal como los recibe la ventana.

use std::io::ErrorKind;

use serde::Serialize;
use vault_core::VaultError;

/// `code` decide qué hace la ventana y `message` es lo que se muestra.
#[derive(Debug, Serialize)]
pub struct CommandError {
    code: &'static str,
    message: String,
}

pub type CommandResult<T> = Result<T, CommandError>;

impl CommandError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn locked() -> Self {
        Self::new("locked", "La bóveda está bloqueada")
    }

    pub fn into_message(self) -> String {
        self.message
    }
}

impl From<VaultError> for CommandError {
    fn from(error: VaultError) -> Self {
        let code = match &error {
            VaultError::WrongPasswordOrDamaged => "wrong_password",
            VaultError::PasswordTooShort => "password_too_short",
            VaultError::InvalidEntry(_) => "invalid_entry",
            VaultError::InUse => "in_use",
            _ => "other",
        };
        let message = match &error {
            VaultError::Io(io) if io.kind() == ErrorKind::NotFound => {
                "No se encontró el archivo o la carpeta".to_owned()
            }
            VaultError::Io(io) if io.kind() == ErrorKind::PermissionDenied => {
                "Windows no permite leer o escribir en esa ubicación".to_owned()
            }
            _ => error.to_string(),
        };
        Self { code, message }
    }
}
