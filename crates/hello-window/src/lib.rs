//! Pide Windows Hello con el diálogo ligado a una ventana: sale centrado sobre
//! ella y no suelto por la pantalla.
//!
//! Windows ofrece estas dos funciones, pero la biblioteca `windows` todavía no.
//! Llamarlas a mano exige `unsafe`, y por eso viven aquí, separadas del resto.
//! Si algún día las incluye, este módulo sobra.
#![cfg(windows)]
// Los nombres son los de Windows.
#![allow(non_snake_case)]

use std::ffi::c_void;

use windows::Security::Credentials::{
    KeyCredential, KeyCredentialCreationOption, KeyCredentialManager, KeyCredentialOperationResult,
    KeyCredentialRetrievalResult,
};
use windows::Storage::Streams::IBuffer;
use windows::UI::WindowId;
use windows::core::{
    HRESULT, HSTRING, IUnknown, IUnknown_Vtbl, Interface, Result, factory, interface,
};
use windows_future::IAsyncOperation;

// Los identificadores y las firmas salen de `Windows.Security.winmd`. Las tres
// primeras funciones las tiene toda interfaz de WinRT: no se llaman, pero ocupan
// su sitio, porque Windows busca cada función por su posición.
#[interface("050deb3b-b19c-4635-9df6-5650d66c62b1")]
unsafe trait IKeyCredentialWithWindow: IUnknown {
    fn GetIids(&self) -> HRESULT;
    fn GetRuntimeClassName(&self) -> HRESULT;
    fn GetTrustLevel(&self) -> HRESULT;
    fn RequestSignForWindowAsync(
        &self,
        window: WindowId,
        data: *mut c_void,
        operation: *mut *mut c_void,
    ) -> HRESULT;
}

#[interface("30b1b9c9-61ef-43e8-88ac-cc433b38d1a6")]
unsafe trait IKeyCredentialManagerCreateWithWindowStatics: IUnknown {
    fn GetIids(&self) -> HRESULT;
    fn GetRuntimeClassName(&self) -> HRESULT;
    fn GetTrustLevel(&self) -> HRESULT;
    fn RequestCreateForWindowAsync(
        &self,
        window: WindowId,
        name: *mut c_void,
        option: KeyCredentialCreationOption,
        operation: *mut *mut c_void,
    ) -> HRESULT;
}

/// Firma `data`. En un Windows que no sepa ligar el diálogo, lo muestra suelto.
pub fn request_sign(
    credential: &KeyCredential,
    window: WindowId,
    data: &IBuffer,
) -> Result<IAsyncOperation<KeyCredentialOperationResult>> {
    let Ok(with_window) = credential.cast::<IKeyCredentialWithWindow>() else {
        return credential.RequestSignAsync(data);
    };
    let mut operation = std::ptr::null_mut();
    // SAFETY: `data` vive durante la llamada y `operation` es un hueco válido.
    unsafe { with_window.RequestSignForWindowAsync(window, data.as_raw(), &mut operation) }.ok()?;
    // SAFETY: si no hubo error, Windows entrega una operación de este tipo.
    unsafe { take(operation) }
}

/// Crea una llave nueva y sustituye la anterior, si la había.
pub fn request_create(
    name: &HSTRING,
    window: WindowId,
) -> Result<IAsyncOperation<KeyCredentialRetrievalResult>> {
    let option = KeyCredentialCreationOption::ReplaceExisting;
    let Ok(with_window) =
        factory::<KeyCredentialManager, IKeyCredentialManagerCreateWithWindowStatics>()
    else {
        return KeyCredentialManager::RequestCreateAsync(name, option);
    };
    // SAFETY: un HSTRING es un único puntero (`repr(transparent)`), y aquí solo se copia.
    let name: *mut c_void = unsafe { std::mem::transmute_copy(name) };
    let mut operation = std::ptr::null_mut();
    // SAFETY: el texto vive durante la llamada y `operation` es un hueco válido.
    unsafe { with_window.RequestCreateForWindowAsync(window, name, option, &mut operation) }
        .ok()?;
    // SAFETY: si no hubo error, Windows entrega una operación de este tipo.
    unsafe { take(operation) }
}

/// # Safety
/// `raw` debe ser nulo o una referencia propia a un objeto de tipo `T`.
unsafe fn take<T: Interface>(raw: *mut c_void) -> Result<T> {
    if raw.is_null() {
        return Err(windows::core::Error::empty());
    }
    // SAFETY: lo garantiza quien llama, y se acaba de descartar el nulo.
    Ok(unsafe { T::from_raw(raw) })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un identificador mal copiado no fallaría al compilar: solo dejaría el
    /// diálogo suelto. En un Windows antiguo esta prueba no aplica.
    #[test]
    fn this_windows_can_attach_the_dialog() {
        assert!(
            factory::<KeyCredentialManager, IKeyCredentialManagerCreateWithWindowStatics>().is_ok()
        );
    }
}
