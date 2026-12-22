//! Windows Hello: pedir el PIN, la huella o la cara para firmar un dato.
//!
//! La llave que firma la guarda Windows, en el chip TPM si lo hay. Aquí solo
//! llega la firma; qué se hace con ella está en `vault_core::QuickUnlock`.

use windows::Security::Credentials::{
    KeyCredential, KeyCredentialManager, KeyCredentialRetrievalResult, KeyCredentialStatus,
};
use windows::Security::Cryptography::CryptographicBuffer;
use windows::UI::WindowId;
use windows::core::{Array, HSTRING};
use zeroize::{Zeroize, Zeroizing};

use crate::error::{CommandError, CommandResult};

/// En desarrollo se usa otra, para que las pruebas no borren la de verdad.
const KEY_NAME: &str = if cfg!(debug_assertions) {
    "Vault (desarrollo)"
} else {
    "Vault"
};

pub type Signature = Zeroizing<Vec<u8>>;

/// La ventana sobre la que Windows debe mostrar su diálogo.
pub fn window_id(window: &tauri::WebviewWindow) -> CommandResult<WindowId> {
    let handle = window.hwnd().map_err(|_| not_working())?;
    Ok(WindowId {
        Value: handle.0 as u64,
    })
}

pub fn is_supported() -> bool {
    KeyCredentialManager::IsSupportedAsync()
        .and_then(|operation| operation.join())
        .unwrap_or(false)
}

/// Crea una llave nueva y firma con ella. Sustituye la anterior, si la había.
pub fn create_and_sign(window: WindowId, challenge: &[u8; 32]) -> CommandResult<Signature> {
    let created = hello_window::request_create(&HSTRING::from(KEY_NAME), window)
        .and_then(|operation| operation.join())
        .map_err(unavailable)?;
    sign_with(&credential(&created)?, window, challenge)
}

pub fn sign(window: WindowId, challenge: &[u8; 32]) -> CommandResult<Signature> {
    let opened = KeyCredentialManager::OpenAsync(&HSTRING::from(KEY_NAME))
        .and_then(|operation| operation.join())
        .map_err(unavailable)?;
    sign_with(&credential(&opened)?, window, challenge)
}

/// Sin llave, el archivo guardado ya no sirve para nada aunque alguien lo copie.
pub fn delete_key() {
    let _ = KeyCredentialManager::DeleteAsync(&HSTRING::from(KEY_NAME))
        .and_then(|operation| operation.join());
}

fn credential(result: &KeyCredentialRetrievalResult) -> CommandResult<KeyCredential> {
    check(result.Status().map_err(unavailable)?)?;
    result.Credential().map_err(unavailable)
}

fn sign_with(
    credential: &KeyCredential,
    window: WindowId,
    challenge: &[u8; 32],
) -> CommandResult<Signature> {
    let data = CryptographicBuffer::CreateFromByteArray(challenge).map_err(unavailable)?;
    let signed = hello_window::request_sign(credential, window, &data)
        .and_then(|operation| operation.join())
        .map_err(unavailable)?;
    check(signed.Status().map_err(unavailable)?)?;

    let mut bytes = Array::<u8>::new();
    CryptographicBuffer::CopyToByteArray(&signed.Result().map_err(unavailable)?, &mut bytes)
        .map_err(unavailable)?;
    let signature = Zeroizing::new(bytes.to_vec());
    bytes.zeroize();
    // Una firma vacía daría siempre la misma llave, conocida por cualquiera.
    if signature.is_empty() {
        return Err(not_working());
    }
    Ok(signature)
}

fn check(status: KeyCredentialStatus) -> CommandResult<()> {
    match status {
        KeyCredentialStatus::Success => Ok(()),
        KeyCredentialStatus::UserCanceled | KeyCredentialStatus::UserPrefersPassword => Err(
            CommandError::new("hello_cancelled", "Has cancelado Windows Hello"),
        ),
        _ => Err(not_working()),
    }
}

fn unavailable(_: windows::core::Error) -> CommandError {
    not_working()
}

pub fn not_working() -> CommandError {
    CommandError::new(
        "hello_unavailable",
        "Windows Hello no ha funcionado. Usa la contraseña maestra",
    )
}
