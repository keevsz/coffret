//! De contraseña maestra a llave, con Argon2id.
//!
//! Es lento y gasta memoria a propósito: abrir la bóveda cuesta una vez, pero
//! probar millones de contraseñas cuesta millones de veces.

use argon2::{Algorithm, Argon2, Params, Version};
use unicode_normalization::UnicodeNormalization;
use zeroize::Zeroizing;

use crate::{SecretKey, SecretString, VaultError};

pub(crate) const SALT_LEN: usize = 16;
const KEY_LEN: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct KdfParams {
    pub memory_kib: u32,
    pub passes: u32,
    pub lanes: u32,
}

impl KdfParams {
    /// Parte de la segunda opción de RFC 9106 (64 MiB, 3 pasadas, 4 carriles)
    /// con cuatro veces más memoria. En el equipo de referencia, 0,3 segundos.
    pub const RECOMMENDED: Self = Self {
        memory_kib: 256 * 1024,
        passes: 3,
        lanes: 4,
    };

    /// Estos valores se leen del archivo antes de poder comprobar el sello.
    /// Sin límites, un archivo manipulado podría agotar la memoria del equipo.
    pub fn validate(&self) -> Result<(), VaultError> {
        let safe = (19 * 1024..=1024 * 1024).contains(&self.memory_kib)
            && (2..=10).contains(&self.passes)
            && (1..=8).contains(&self.lanes);
        if safe {
            Ok(())
        } else {
            Err(VaultError::UnsafeParams)
        }
    }
}

pub(crate) fn derive_key(
    password: &SecretString,
    salt: &[u8; SALT_LEN],
    params: &KdfParams,
) -> Result<SecretKey, VaultError> {
    params.validate()?;
    let normalized = normalize(password.expose());
    derive_raw(normalized.as_bytes(), salt, params)
}

/// `ñ` puede ser un carácter o dos (`n` + `~`). Se ven iguales pero son bytes
/// distintos, así que sin esto la misma contraseña podría no abrir.
fn normalize(password: &str) -> Zeroizing<String> {
    // Con capacidad de sobra, el texto no se mueve al crecer y no deja copias
    // sin borrar por la memoria. NFC nunca triplica el tamaño en UTF-8.
    let mut normalized = Zeroizing::new(String::with_capacity(password.len() * 3));
    normalized.extend(password.nfc());
    normalized
}

fn derive_raw(password: &[u8], salt: &[u8], params: &KdfParams) -> Result<SecretKey, VaultError> {
    let internal = |_| VaultError::Internal("no se pudo derivar la llave");
    let config = Params::new(
        params.memory_kib,
        params.passes,
        params.lanes,
        Some(KEY_LEN),
    )
    .map_err(internal)?;

    let mut key = Zeroizing::new([0; KEY_LEN]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, config)
        .hash_password_into(password, salt, key.as_mut_slice())
        .map_err(internal)?;
    Ok(SecretKey::new(*key))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAST: KdfParams = KdfParams {
        memory_kib: 19 * 1024,
        passes: 2,
        lanes: 1,
    };

    fn key(password: &str, salt: u8) -> [u8; 32] {
        let password = SecretString::new(password.into());
        *derive_key(&password, &[salt; 16], &FAST).unwrap().expose()
    }

    /// Vector de la implementación de referencia (phc-winner-argon2, test.c).
    #[test]
    fn matches_the_reference_implementation() {
        let params = KdfParams {
            memory_kib: 65536,
            passes: 2,
            lanes: 1,
        };
        let key = derive_raw(b"password", b"somesalt", &params).unwrap();
        let hex: String = key.expose().iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(
            hex,
            "09316115d5cf24ed5a15a31a3ba326e5cf32edc24702987c02b6566f61913cf7"
        );
    }

    #[test]
    fn password_and_salt_both_change_the_key() {
        assert_eq!(key("una clave", 1), key("una clave", 1));
        assert_ne!(key("una clave", 1), key("una clave", 2));
        assert_ne!(key("una clave", 1), key("otra clave", 1));
        assert_ne!(key("una clave", 1), key("una clave ", 1));
    }

    #[test]
    fn both_encodings_of_enye_give_the_same_key() {
        assert_eq!(key("ma\u{00f1}ana", 1), key("man\u{0303}ana", 1));
    }

    #[test]
    fn rejects_params_outside_the_limits() {
        assert!(KdfParams::RECOMMENDED.validate().is_ok());
        for (memory_kib, passes, lanes) in [
            (19 * 1024 - 1, 3, 4),
            (1024 * 1024 + 1, 3, 4),
            (u32::MAX, 3, 4),
            (65536, 1, 4),
            (65536, 11, 4),
            (65536, 3, 0),
            (65536, 3, 9),
        ] {
            let params = KdfParams {
                memory_kib,
                passes,
                lanes,
            };
            assert!(matches!(params.validate(), Err(VaultError::UnsafeParams)));
        }
    }
}
