//! La parte de Windows Hello que no depende de Windows.
//!
//! Windows Hello firma un dato aleatorio (`challenge`) con una llave que esta
//! aplicación nunca ve. De esa firma sale la llave que cifra la de la bóveda.
//! Sin el PIN, la huella o la cara no hay firma, y sin firma no hay llave.
//!
//! | Posición | Bytes | Campo |
//! |---|---|---|
//! | 0 | 8 | Marca `VAULTHLO` |
//! | 8 | 2 | Versión |
//! | 10 | 32 | Dato que se firma |
//! | 42 | 24 | Nonce de la llave |
//! | 66 | 48 | Llave de la bóveda, cifrada con la firma |
//! | 114 | 8 | Última vez que se escribió la contraseña maestra |
//! | 122 | 4 | Plazo en días |
//! | 126 | 24 | Nonce del sello final |
//! | 150 | 16 | Sello de todo lo anterior, con la llave de la bóveda |
//!
//! El sello final usa la llave de la bóveda para poder renovar la fecha al
//! escribir la contraseña maestra, sin volver a pedir el PIN.

use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::cipher::{self, NONCE_LEN};
use crate::format::take;
use crate::random::random_bytes;
use crate::{SecretKey, VaultError};

const MAGIC: &[u8; 8] = b"VAULTHLO";
const VERSION: u16 = 1;
const WRAP_HEADER_LEN: usize = 66;
const POLICY_START: usize = 114;
const SEAL_NONCE_START: usize = 126;
const TOTAL_LEN: usize = 166;
const DAY_MS: i64 = 24 * 60 * 60 * 1000;

/// Dato nuevo para que lo firme Windows Hello.
pub fn new_challenge() -> Result<[u8; 32], VaultError> {
    random_bytes()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuickUnlock {
    bytes: Vec<u8>,
}

impl QuickUnlock {
    pub fn create(
        challenge: &[u8; 32],
        signature: &[u8],
        vault_key: &SecretKey,
        now_ms: i64,
        max_days: u32,
    ) -> Result<Self, VaultError> {
        let nonce: [u8; NONCE_LEN] = random_bytes()?;
        let mut bytes = Vec::with_capacity(TOTAL_LEN);
        bytes.extend_from_slice(MAGIC);
        bytes.extend_from_slice(&VERSION.to_le_bytes());
        bytes.extend_from_slice(challenge);
        bytes.extend_from_slice(&nonce);
        let wrapped = cipher::seal(
            &key_from_signature(signature),
            &nonce,
            &bytes,
            vault_key.expose(),
        )?;
        bytes.extend_from_slice(&wrapped);
        with_policy(&bytes, vault_key, now_ms, max_days)
    }

    /// Solo comprueba la forma. El contenido se comprueba en `unlock`.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, VaultError> {
        let valid = bytes.len() == TOTAL_LEN
            && bytes.starts_with(MAGIC)
            && take::<2>(&bytes, 8)? == VERSION.to_le_bytes();
        if valid {
            Ok(Self { bytes })
        } else {
            Err(VaultError::WrongPasswordOrDamaged)
        }
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn challenge(&self) -> Result<[u8; 32], VaultError> {
        take(&self.bytes, 10)
    }

    pub fn max_days(&self) -> Result<u32, VaultError> {
        take(&self.bytes, 122).map(u32::from_le_bytes)
    }

    /// Toca escribir la contraseña maestra: venció el plazo o el reloj marca
    /// una fecha anterior a la última vez. Es una regla para no olvidarla, no
    /// una barrera criptográfica.
    pub fn master_due(&self, now_ms: i64) -> Result<bool, VaultError> {
        let last_ms = take(&self.bytes, POLICY_START).map(i64::from_le_bytes)?;
        let limit = i64::from(self.max_days()?).saturating_mul(DAY_MS);
        Ok(now_ms < last_ms || now_ms.saturating_sub(last_ms) >= limit)
    }

    /// Recupera la llave de la bóveda a partir de la firma.
    pub fn unlock(&self, signature: &[u8]) -> Result<SecretKey, VaultError> {
        let bytes = &self.bytes;
        let key = cipher::open(
            &key_from_signature(signature),
            &take(bytes, 42)?,
            &bytes[..WRAP_HEADER_LEN],
            &bytes[WRAP_HEADER_LEN..POLICY_START],
        )?;
        let vault_key = SecretKey::new(take(&key, 0)?);
        self.check_seal(&vault_key)?;
        Ok(vault_key)
    }

    /// Sin esto, alguien podría alargar el plazo editando el archivo.
    fn check_seal(&self, vault_key: &SecretKey) -> Result<(), VaultError> {
        let bytes = &self.bytes;
        cipher::open(
            vault_key,
            &take(bytes, SEAL_NONCE_START)?,
            &bytes[..SEAL_NONCE_START],
            &bytes[SEAL_NONCE_START + NONCE_LEN..],
        )
        .map(|_| ())
    }

    /// Mismo acceso con otra fecha o plazo. Solo tras escribir la contraseña
    /// maestra. Rechaza un archivo manipulado en vez de darlo por bueno.
    pub fn renewed(
        &self,
        vault_key: &SecretKey,
        now_ms: i64,
        max_days: u32,
    ) -> Result<Self, VaultError> {
        self.check_seal(vault_key)?;
        with_policy(&self.bytes[..POLICY_START], vault_key, now_ms, max_days)
    }
}

/// Añade fecha, plazo y sello final a la parte que protege la llave.
fn with_policy(
    wrapped: &[u8],
    vault_key: &SecretKey,
    now_ms: i64,
    max_days: u32,
) -> Result<QuickUnlock, VaultError> {
    let mut bytes = wrapped.to_vec();
    bytes.extend_from_slice(&now_ms.to_le_bytes());
    bytes.extend_from_slice(&max_days.to_le_bytes());
    let nonce: [u8; NONCE_LEN] = random_bytes()?;
    let seal = cipher::seal(vault_key, &nonce, &bytes, &[])?;
    bytes.extend_from_slice(&nonce);
    bytes.extend_from_slice(&seal);
    Ok(QuickUnlock { bytes })
}

/// La firma mide más que una llave; el resumen la deja en 32 bytes. El texto
/// inicial evita que sirva para otra cosa que use la misma firma.
fn key_from_signature(signature: &[u8]) -> SecretKey {
    let mut hasher = Sha256::new();
    hasher.update(b"vault quick unlock v1");
    hasher.update(signature);
    let digest = Zeroizing::new(<[u8; 32]>::from(hasher.finalize()));
    SecretKey::new(*digest)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_800_000_000_000;
    const SIGNATURE: &[u8] = &[7; 256];

    fn vault_key() -> SecretKey {
        SecretKey::new([4; 32])
    }

    fn sample() -> QuickUnlock {
        QuickUnlock::create(&[1; 32], SIGNATURE, &vault_key(), NOW, 14).unwrap()
    }

    #[test]
    fn the_signature_recovers_the_vault_key() {
        let stored = QuickUnlock::from_bytes(sample().as_bytes().to_vec()).unwrap();
        assert_eq!(stored.challenge().unwrap(), [1; 32]);
        assert_eq!(
            stored.unlock(SIGNATURE).unwrap().expose(),
            vault_key().expose()
        );
        assert!(stored.unlock(&[8; 256]).is_err());
        let plain = vault_key();
        assert!(!stored.bytes.windows(32).any(|w| w == plain.expose()));
    }

    #[test]
    fn changing_any_byte_prevents_unlocking() {
        let good = sample();
        for i in 0..TOTAL_LEN {
            let mut bytes = good.bytes.clone();
            bytes[i] ^= 1;
            let result = QuickUnlock::from_bytes(bytes).and_then(|q| q.unlock(SIGNATURE));
            assert!(result.is_err(), "byte {i}");
        }
        for len in 0..TOTAL_LEN {
            assert!(QuickUnlock::from_bytes(good.bytes[..len].to_vec()).is_err());
        }
    }

    #[test]
    fn asks_for_the_master_password_when_due() {
        let quick = sample();
        assert!(!quick.master_due(NOW).unwrap());
        assert!(!quick.master_due(NOW + 14 * DAY_MS - 1).unwrap());
        assert!(quick.master_due(NOW + 14 * DAY_MS).unwrap());
        assert!(quick.master_due(NOW - 1).unwrap(), "reloj atrasado");
    }

    #[test]
    fn renewing_needs_no_new_signature() {
        let later = NOW + 20 * DAY_MS;
        let quick = sample().renewed(&vault_key(), later, 30).unwrap();
        assert!(!quick.master_due(later + 29 * DAY_MS).unwrap());
        assert_eq!(quick.max_days().unwrap(), 30);
        assert!(quick.unlock(SIGNATURE).is_ok());
    }

    #[test]
    fn renewing_does_not_legitimize_a_tampered_file() {
        let mut quick = sample();
        quick.bytes[122] = 255;
        assert!(quick.renewed(&vault_key(), NOW, 14).is_err());
    }
}
