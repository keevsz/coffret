//! Contraseñas aleatorias.

use crate::random::random_bytes;
use crate::{SecretString, VaultError};

pub const DEFAULT_LENGTH: usize = 20;
const ALPHABET: &[u8] =
    b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!#$%&*+-=?@_";

/// Un byte vale de 0 a 255, que no es múltiplo de 74. Repartir con el resto
/// de la división haría más probables los primeros caracteres, así que se
/// descartan los bytes sobrantes.
const FAIR_LIMIT: usize = 256 - 256 % ALPHABET.len();

pub fn generate_password(length: usize) -> Result<SecretString, VaultError> {
    if !(12..=128).contains(&length) {
        return Err(VaultError::InvalidEntry("longitud"));
    }
    // La capacidad exacta evita que el texto se mueva y deje copias.
    let mut password = String::with_capacity(length);
    while password.len() < length {
        let [byte] = random_bytes::<1>()?;
        let value = usize::from(byte);
        if value < FAIR_LIMIT {
            password.push(char::from(ALPHABET[value % ALPHABET.len()]));
        }
    }
    Ok(SecretString::new(password))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respects_length_and_alphabet() {
        for length in [12, DEFAULT_LENGTH, 128] {
            let password = generate_password(length).unwrap();
            assert_eq!(password.expose().len(), length);
            assert!(password.expose().bytes().all(|b| ALPHABET.contains(&b)));
        }
        for length in [0, 11, 129] {
            assert!(matches!(
                generate_password(length),
                Err(VaultError::InvalidEntry("longitud"))
            ));
        }
    }

    #[test]
    fn every_character_is_about_equally_likely() {
        let mut counts = [0_u32; 256];
        for _ in 0..600 {
            for byte in generate_password(128).unwrap().expose().bytes() {
                counts[usize::from(byte)] += 1;
            }
        }
        // Media esperada: 76800 / 74 ≈ 1038. Con el reparto por resto, los
        // primeros caracteres subirían un 33 %.
        for &character in ALPHABET {
            let count = counts[usize::from(character)];
            assert!((820..1260).contains(&count), "{count}");
        }
    }
}
