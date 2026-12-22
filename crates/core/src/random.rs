//! Números aleatorios del sistema operativo.

use crate::VaultError;

/// Si el sistema no puede dar azar, devuelve un error. Seguir con un valor
/// fijo o previsible rompería el cifrado sin que nadie lo notara.
pub(crate) fn random_bytes<const N: usize>() -> Result<[u8; N], VaultError> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes)
        .map_err(|_| VaultError::Internal("el sistema no pudo generar números aleatorios"))?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_calls_give_different_values() {
        assert_ne!(random_bytes::<24>().unwrap(), random_bytes::<24>().unwrap());
    }
}
