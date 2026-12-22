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
        Clipboard::new()?
            .set()
            .exclude_from_monitoring()
            .text(text.expose())?;
        copied.text = Some(text);
        copied.turn += 1;
        let turn = copied.turn;
        drop(copied);

        let guard = self.clone();
        thread::spawn(move || {
            thread::sleep(CLEAR_AFTER);
            guard.clear_if(|current| current == turn);
        });
        Ok(())
    }

    pub fn clear_now(&self) {
        self.clear_if(|_| true);
    }

    /// Si se copió otra cosa después, su propio temporizador se encarga.
    fn clear_if(&self, is_current: impl Fn(u64) -> bool) {
        let mut copied = self.lock();
        if !is_current(copied.turn) {
            return;
        }
        let Some(text) = copied.text.take() else {
            return;
        };
        // Otro programa puede tener el portapapeles ocupado un instante.
        for _ in 0..5 {
            match clear_if_equal(&text) {
                Ok(()) => return,
                Err(_) => thread::sleep(Duration::from_millis(100)),
            }
        }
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
