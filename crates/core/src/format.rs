//! Bytes del archivo ↔ datos. El formato está descrito en `docs/design.md`.
//!
//! La cabecera va a la vista porque hace falta para abrir, pero el sello
//! también la cubre.

use zeroize::Zeroizing;

use crate::cipher::{self, NONCE_LEN, TAG_LEN};
use crate::kdf::{KdfParams, SALT_LEN};
use crate::random::random_bytes;
use crate::{SecretKey, VaultError};

const MAGIC: &[u8; 8] = b"VAULT001";
const VERSION: u16 = 1;
const HEADER_LEN: usize = 78;
pub(crate) const ID_LEN: usize = 16;
pub(crate) const MAX_FILE_LEN: usize = 16 * 1024 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Header {
    /// Al azar y para siempre. Distingue las copias de una bóveda de las de otra.
    pub id: [u8; ID_LEN],
    pub params: KdfParams,
    pub salt: [u8; SALT_LEN],
    pub nonce: [u8; NONCE_LEN],
}

impl Header {
    fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(HEADER_LEN);
        bytes.extend_from_slice(MAGIC);
        bytes.extend_from_slice(&VERSION.to_le_bytes());
        bytes.extend_from_slice(&self.params.memory_kib.to_le_bytes());
        bytes.extend_from_slice(&self.params.passes.to_le_bytes());
        bytes.extend_from_slice(&self.params.lanes.to_le_bytes());
        bytes.extend_from_slice(&self.id);
        bytes.extend_from_slice(&self.salt);
        bytes.extend_from_slice(&self.nonce);
        bytes
    }
}

/// Copia `N` bytes desde `start`. Nunca entra en pánico si faltan.
pub(crate) fn take<const N: usize>(bytes: &[u8], start: usize) -> Result<[u8; N], VaultError> {
    bytes
        .get(start..start + N)
        .and_then(|slice| slice.try_into().ok())
        .ok_or(VaultError::Truncated)
}

/// Lee la cabecera. Nada de lo que devuelve es de fiar hasta que `decode`
/// compruebe el sello; por eso los parámetros se validan aquí.
pub(crate) fn parse_header(bytes: &[u8]) -> Result<Header, VaultError> {
    if bytes.len() > MAX_FILE_LEN {
        return Err(VaultError::TooLarge);
    }
    let visible_magic = &bytes[..bytes.len().min(MAGIC.len())];
    if visible_magic.is_empty() || !MAGIC.starts_with(visible_magic) {
        return Err(VaultError::NotAVault);
    }
    if bytes.len() < HEADER_LEN + TAG_LEN {
        return Err(VaultError::Truncated);
    }
    let version = u16::from_le_bytes(take(bytes, 8)?);
    if version != VERSION {
        return Err(VaultError::UnsupportedVersion(version));
    }
    let params = KdfParams {
        memory_kib: u32::from_le_bytes(take(bytes, 10)?),
        passes: u32::from_le_bytes(take(bytes, 14)?),
        lanes: u32::from_le_bytes(take(bytes, 18)?),
    };
    params.validate()?;
    Ok(Header {
        params,
        id: take(bytes, 22)?,
        salt: take(bytes, 38)?,
        nonce: take(bytes, 54)?,
    })
}

/// Genera siempre un nonce nuevo, así que ningún guardado puede repetirlo.
pub(crate) fn encode(
    key: &SecretKey,
    params: &KdfParams,
    id: &[u8; ID_LEN],
    salt: &[u8; SALT_LEN],
    plaintext: &[u8],
) -> Result<Vec<u8>, VaultError> {
    // Se comprueba al guardar: un archivo demasiado grande no volvería a abrir.
    if plaintext.len() > MAX_FILE_LEN - HEADER_LEN - TAG_LEN {
        return Err(VaultError::TooLarge);
    }
    let header = Header {
        id: *id,
        params: *params,
        salt: *salt,
        nonce: random_bytes()?,
    };
    let mut file = header.to_bytes();
    let sealed = cipher::seal(key, &header.nonce, &file, plaintext)?;
    file.extend_from_slice(&sealed);
    Ok(file)
}

pub(crate) fn decode(key: &SecretKey, bytes: &[u8]) -> Result<Zeroizing<Vec<u8>>, VaultError> {
    let header = parse_header(bytes)?;
    let (visible, sealed) = bytes.split_at(HEADER_LEN);
    cipher::open(key, &header.nonce, visible, sealed)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    const PARAMS: KdfParams = KdfParams::RECOMMENDED;

    fn key() -> SecretKey {
        SecretKey::new([5; 32])
    }

    fn sample() -> Vec<u8> {
        encode(&key(), &PARAMS, &[8; 16], &[3; 16], b"datos de prueba").unwrap()
    }

    #[test]
    fn fields_are_where_the_design_says() {
        let file = sample();
        assert_eq!(&file[0..8], b"VAULT001");
        assert_eq!(file[8..10], [1, 0]);
        assert_eq!(file[10..14], 262_144u32.to_le_bytes());
        assert_eq!(file[14..18], 3u32.to_le_bytes());
        assert_eq!(file[18..22], 4u32.to_le_bytes());
        assert_eq!(file[22..38], [8; 16]);
        assert_eq!(file[38..54], [3; 16]);
        assert_eq!(file.len(), 78 + b"datos de prueba".len() + 16);
        assert_eq!(*decode(&key(), &file).unwrap(), b"datos de prueba");
    }

    #[test]
    fn changing_any_byte_prevents_opening() {
        let file = sample();
        for i in 0..file.len() {
            for flip in [0x01, 0x80, 0xff] {
                let mut damaged = file.clone();
                damaged[i] ^= flip;
                assert!(decode(&key(), &damaged).is_err(), "byte {i}");
            }
        }
    }

    #[test]
    fn cutting_or_extending_the_file_prevents_opening() {
        let file = sample();
        for len in 0..file.len() {
            assert!(decode(&key(), &file[..len]).is_err(), "longitud {len}");
        }
        let mut longer = file;
        longer.push(0);
        assert!(decode(&key(), &longer).is_err());
    }

    #[test]
    fn explains_what_can_be_known_without_the_key() {
        let file = sample();
        assert!(matches!(parse_header(b""), Err(VaultError::NotAVault)));
        assert!(matches!(
            parse_header(b"otra cosa"),
            Err(VaultError::NotAVault)
        ));
        assert!(matches!(
            parse_header(&file[..93]),
            Err(VaultError::Truncated)
        ));

        let mut newer = file.clone();
        newer[8] = 2;
        assert!(matches!(
            parse_header(&newer),
            Err(VaultError::UnsupportedVersion(2))
        ));

        let mut greedy = file;
        greedy[10..14].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(matches!(
            parse_header(&greedy),
            Err(VaultError::UnsafeParams)
        ));
    }

    #[test]
    fn rejects_files_over_the_limit() {
        let huge = vec![0; MAX_FILE_LEN + 1];
        assert!(matches!(parse_header(&huge), Err(VaultError::TooLarge)));
        assert!(matches!(
            encode(&key(), &PARAMS, &[8; 16], &[3; 16], &huge),
            Err(VaultError::TooLarge)
        ));
        let largest = vec![0; MAX_FILE_LEN - 94];
        let file = encode(&key(), &PARAMS, &[8; 16], &[3; 16], &largest).unwrap();
        assert_eq!(decode(&key(), &file).unwrap().len(), largest.len());
    }

    #[test]
    fn a_thousand_saves_use_a_thousand_nonces() {
        let nonces: HashSet<_> = (0..1000)
            .map(|_| parse_header(&sample()).unwrap().nonce)
            .collect();
        assert_eq!(nonces.len(), 1000);
    }
}
