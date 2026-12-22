//! Cerrar y abrir la caja, con XChaCha20-Poly1305.
//!
//! El nonce no puede repetirse con la misma llave. Por eso este módulo no sale
//! del motor: quien lo llama debe generar uno aleatorio cada vez.

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use zeroize::Zeroizing;

use crate::{SecretKey, VaultError};

pub(crate) const NONCE_LEN: usize = 24;
pub(crate) const TAG_LEN: usize = 16;

fn cipher(key: &SecretKey) -> XChaCha20Poly1305 {
    XChaCha20Poly1305::new(key.expose().into())
}

/// Cifra `plaintext` y añade un sello que también cubre `header`, que va a la
/// vista. Cambiar un solo byte de cualquiera de los dos impedirá abrirlo.
pub(crate) fn seal(
    key: &SecretKey,
    nonce: &[u8; NONCE_LEN],
    header: &[u8],
    plaintext: &[u8],
) -> Result<Vec<u8>, VaultError> {
    let payload = Payload {
        msg: plaintext,
        aad: header,
    };
    cipher(key)
        .encrypt(&XNonce::from(*nonce), payload)
        .map_err(|_| VaultError::Internal("no se pudo cifrar"))
}

/// Comprueba el sello y, solo si es correcto, devuelve el contenido.
pub(crate) fn open(
    key: &SecretKey,
    nonce: &[u8; NONCE_LEN],
    header: &[u8],
    sealed: &[u8],
) -> Result<Zeroizing<Vec<u8>>, VaultError> {
    let payload = Payload {
        msg: sealed,
        aad: header,
    };
    cipher(key)
        .decrypt(&XNonce::from(*nonce), payload)
        .map(Zeroizing::new)
        .map_err(|_| VaultError::WrongPasswordOrDamaged)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unhex(hex: &str) -> Vec<u8> {
        let digits: Vec<u8> = hex.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
        digits
            .chunks(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect()
    }

    /// Vector A.3.1 de draft-irtf-cfrg-xchacha-03.
    #[test]
    fn matches_the_published_vector() {
        let key = SecretKey::new(std::array::from_fn(|i| 0x80 + i as u8));
        let nonce = std::array::from_fn(|i| 0x40 + i as u8);
        let header = unhex("50515253c0c1c2c3c4c5c6c7");
        let plaintext = b"Ladies and Gentlemen of the class of '99: If I could offer you \
                          only one tip for the future, sunscreen would be it.";
        let expected = unhex(
            "bd6d179d3e83d43b9576579493c0e939572a1700252bfaccbed2902c21396cbb
             731c7f1b0b4aa6440bf3a82f4eda7e39ae64c6708c54c216cb96b72e1213b452
             2f8c9ba40db5d945b11b69b982c1bb9e3f3fac2bc369488f76b2383565d3fff9
             21f9664c97637da9768812f615c68b13b52e
             c0875924c1c7987947deafd8780acf49",
        );
        let sealed = seal(&key, &nonce, &header, plaintext).unwrap();
        assert_eq!(sealed, expected);
        assert_eq!(*open(&key, &nonce, &header, &sealed).unwrap(), plaintext);
    }

    #[test]
    fn any_change_prevents_opening() {
        let (key, nonce) = (SecretKey::new([1; 32]), [2; 24]);
        let sealed = seal(&key, &nonce, b"cabecera", b"contenido").unwrap();
        let mut damaged = sealed.clone();
        damaged[0] ^= 1;

        for result in [
            open(&SecretKey::new([9; 32]), &nonce, b"cabecera", &sealed),
            open(&key, &[9; 24], b"cabecera", &sealed),
            open(&key, &nonce, b"Cabecera", &sealed),
            open(&key, &nonce, b"cabecera", &damaged),
            open(&key, &nonce, b"cabecera", &[]),
        ] {
            assert!(matches!(result, Err(VaultError::WrongPasswordOrDamaged)));
        }
    }

    /// Por qué el nonce no se repite: el XOR de dos cajas cerradas con el
    /// mismo es el XOR de sus contenidos. Conociendo uno, se lee el otro.
    #[test]
    fn reusing_a_nonce_leaks_the_content() {
        let (key, nonce) = (SecretKey::new([1; 32]), [2; 24]);
        let known = b"texto que conozco";
        let first = seal(&key, &nonce, b"", known).unwrap();
        let second = seal(&key, &nonce, b"", b"clave muy secreta").unwrap();

        let recovered: Vec<u8> = (0..known.len())
            .map(|i| first[i] ^ second[i] ^ known[i])
            .collect();
        assert_eq!(recovered, b"clave muy secreta");
    }
}
