//! Avisa cuando dejas el equipo: Win+L, cambio de usuario o suspensión.
//!
//! Windows solo se lo cuenta a una ventana, así que se crea una que nunca se ve,
//! en su propio hilo. Exige `unsafe`, y por eso vive aquí, separado del resto.
#![cfg(windows)]

use std::sync::OnceLock;
use std::thread;
use std::time::Duration;

use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::RegisterSuspendResumeNotification;
use windows::Win32::System::RemoteDesktop::{
    NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DEVICE_NOTIFY_WINDOW_HANDLE, DefWindowProcW, DispatchMessageW, GetMessageW,
    MSG, PBT_APMSUSPEND, RegisterClassW, WINDOW_EX_STYLE, WM_POWERBROADCAST, WM_WTSSESSION_CHANGE,
    WNDCLASSW, WS_OVERLAPPED, WTS_CONSOLE_DISCONNECT, WTS_REMOTE_DISCONNECT, WTS_SESSION_LOCK,
};
use windows::core::{PCWSTR, Result, w};

const CLASS: PCWSTR = w!("CoffretSessionEvents");
const ATTEMPTS: u32 = 20;
const RETRY_EVERY: Duration = Duration::from_millis(500);

type Handler = Box<dyn Fn() + Send + Sync>;
static ON_LEAVE: OnceLock<Handler> = OnceLock::new();

/// Llama a `handler` cada vez que se deja el equipo. Solo vale la primera vez.
///
/// Si Windows no permitiera escuchar, queda el bloqueo por inactividad.
pub fn on_leave(handler: impl Fn() + Send + Sync + 'static) {
    if ON_LEAVE.set(Box::new(handler)).is_ok() {
        thread::spawn(|| {
            if let Ok(window) = create_window() {
                listen(window);
                pump();
            }
        });
    }
}

fn create_window() -> Result<HWND> {
    // SAFETY: sin nombre devuelve el propio programa, que no se descarga.
    let module = unsafe { GetModuleHandleW(None) }?.into();
    let class = WNDCLASSW {
        lpfnWndProc: Some(on_message),
        hInstance: module,
        lpszClassName: CLASS,
        ..Default::default()
    };
    // SAFETY: `class` es válida durante la llamada y su texto es constante.
    unsafe { RegisterClassW(&class) };
    // SAFETY: la clase se acaba de registrar; si falló, esto devuelve un error.
    unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            CLASS,
            PCWSTR::null(),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(module),
            None,
        )
    }
}

/// Devuelve si se pudo pedir cada aviso: el de bloqueo y el de suspensión.
fn listen(window: HWND) -> (bool, bool) {
    // SAFETY: la ventana es nuestra y dura tanto como el programa.
    let suspend =
        unsafe { RegisterSuspendResumeNotification(HANDLE(window.0), DEVICE_NOTIFY_WINDOW_HANDLE) };
    // Al arrancar con Windows, ese servicio puede no estar listo todavía.
    let lock = (0..ATTEMPTS).any(|attempt| {
        if attempt > 0 {
            thread::sleep(RETRY_EVERY);
        }
        // SAFETY: igual que arriba.
        unsafe { WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION) }.is_ok()
    });
    (lock, suspend.is_ok())
}

fn pump() {
    let mut message = MSG::default();
    // SAFETY: `message` es un hueco válido. -1 es un error y también termina.
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
        // SAFETY: la acaba de rellenar Windows.
        unsafe { DispatchMessageW(&message) };
    }
}

fn is_leaving(message: u32, detail: usize) -> bool {
    let Ok(detail) = u32::try_from(detail) else {
        return false;
    };
    match message {
        WM_WTSSESSION_CHANGE => [
            WTS_SESSION_LOCK,
            WTS_CONSOLE_DISCONNECT,
            WTS_REMOTE_DISCONNECT,
        ]
        .contains(&detail),
        WM_POWERBROADCAST => detail == PBT_APMSUSPEND,
        _ => false,
    }
}

extern "system" fn on_message(
    window: HWND,
    message: u32,
    detail: WPARAM,
    extra: LPARAM,
) -> LRESULT {
    if is_leaving(message, detail.0)
        && let Some(handler) = ON_LEAVE.get()
    {
        handler();
    }
    // SAFETY: se pasan tal cual los datos que dio Windows.
    unsafe { DefWindowProcW(window, message, detail, extra) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_accepts_both_registrations() {
        assert_eq!(listen(create_window().unwrap()), (true, true));
    }

    #[test]
    fn only_leaving_counts() {
        assert!(is_leaving(WM_WTSSESSION_CHANGE, 7), "Win+L");
        assert!(is_leaving(WM_WTSSESSION_CHANGE, 2), "cambio de usuario");
        assert!(is_leaving(WM_POWERBROADCAST, 4), "suspender");
        assert!(!is_leaving(WM_WTSSESSION_CHANGE, 8), "volver");
        assert!(!is_leaving(WM_POWERBROADCAST, 7), "despertar");
        assert!(!is_leaving(WM_POWERBROADCAST, 10), "enchufar el cargador");
        assert!(!is_leaving(0, 7));
    }
}
