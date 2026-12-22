//! Errores del motor. Dicen qué falló, nunca con qué datos.

use thiserror::Error;

/// Todo lo que puede salir mal al usar la bóveda.
#[derive(Debug, Error)]
pub enum VaultError {
    #[error("Este archivo no es una bóveda")]
    NotAVault,

    #[error("La bóveda usa el formato {0}, que esta versión no puede abrir")]
    UnsupportedVersion(u16),

    #[error("El archivo está incompleto")]
    Truncated,

    /// Los parámetros se leen antes de poder comprobar el sello, así que un
    /// archivo manipulado podría pedir toda la memoria del equipo.
    #[error("El archivo pide unos parámetros de seguridad no permitidos")]
    UnsafeParams,

    #[error("La bóveda supera el tamaño máximo permitido")]
    TooLarge,

    /// Un solo mensaje para ambos casos: el cifrado no permite distinguirlos.
    #[error("Contraseña incorrecta o archivo dañado")]
    WrongPasswordOrDamaged,

    #[error("La contraseña maestra es demasiado corta")]
    PasswordTooShort,

    #[error("Ya existe un archivo en esa ubicación")]
    AlreadyExists,

    #[error("La bóveda ya está abierta en otra ventana")]
    InUse,

    #[error("No se encontró la entrada")]
    EntryNotFound,

    /// Lleva el nombre del campo, nunca su contenido.
    #[error("Campo no válido: {0}")]
    InvalidEntry(&'static str),

    #[error("El archivo no es una lista de contraseñas en CSV")]
    NotAPasswordList,

    #[error("Error interno: {0}")]
    Internal(&'static str),

    #[error("No se pudo leer o escribir el archivo: {0}")]
    Io(#[from] std::io::Error),
}

#[cfg(test)]
mod tests {
    use super::VaultError;

    #[test]
    fn wrong_password_message_is_ambiguous() {
        assert_eq!(
            VaultError::WrongPasswordOrDamaged.to_string(),
            "Contraseña incorrecta o archivo dañado"
        );
    }
}
