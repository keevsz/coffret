//! Copiar sin dejar rastro en el historial de Windows, y borrar a los 30 s.

use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use arboard::{Clipboard, SetExtWindows};
use vault_core::SecretString;
use zeroize::Zeroizing;

pub const CLEAR_AFTER: Duration = Duration::from_secs(30);

/// Recuerda lo último que copiamos para borrar solo eso y no algo tuyo.
#[derive(Clone, Default)]
pub struct ClipboardGuard {
    copied: Arc<Mutex<Copied>>,
}

#[derive(Default)]
struct Copied {
    text: Option<SecretString>,
    turn: u64,
}

impl ClipboardGuard {
    pub fn copy(&self, text: SecretString) -> Result<(), arboard::Error> {
        let mut copied = self.lock();
        // Se apunta antes de copiar: si algo falla a medias, también se borra.
        copied.text = Some(text.clone());
        copied.turn += 1;
        let turn = copied.turn;
        let result = Clipboard::new().and_then(|mut clipboard| {
            clipboard
                .set()
                .exclude_from_monitoring()
                .text(text.expose())
        });
        drop(copied);

        let guard = self.clone();
        let wait = if result.is_ok() {
            CLEAR_AFTER
        } else {
            Duration::ZERO
        };
        thread::spawn(move || {
            thread::sleep(wait);
            // Otro programa puede tener ocupado el portapapeles: se insiste
            // durante un minuto en vez de dejar ahí la contraseña.
            for _ in 0..120 {
                if guard.try_clear(Some(turn)) {
                    return;
                }
                thread::sleep(Duration::from_millis(500));
            }
        });
        result
    }

    /// Al cerrar la aplicación, sin hacerla esperar demasiado.
    pub fn clear_now(&self) {
        for _ in 0..10 {
            if self.try_clear(None) {
                return;
            }
            thread::sleep(Duration::from_millis(100));
        }
    }

    /// Devuelve si ya no queda nada que borrar. Solo olvida el texto cuando lo
    /// ha conseguido. Si se copió otra cosa después, se encarga su propio turno.
    fn try_clear(&self, turn: Option<u64>) -> bool {
        let mut copied = self.lock();
        if turn.is_some_and(|turn| turn != copied.turn) {
            return true;
        }
        let done = match &copied.text {
            Some(text) => clear_if_equal(text).is_ok(),
            None => true,
        };
        if done {
            copied.text = None;
        }
        done
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Copied> {
        self.copied.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn clear_if_equal(text: &SecretString) -> Result<(), arboard::Error> {
    let mut clipboard = Clipboard::new()?;
    match clipboard.get_text().map(Zeroizing::new) {
        Ok(current) if *current == text.expose() => clipboard.clear(),
        // Hay otro texto, o una imagen: no es nuestro.
        Ok(_) | Err(arboard::Error::ContentNotAvailable) => Ok(()),
        Err(error) => Err(error),
    }
}
