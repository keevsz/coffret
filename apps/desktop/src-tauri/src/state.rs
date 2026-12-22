//! Lo que la aplicación recuerda mientras está en marcha.

use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Manager};
use vault_core::{Vault, VaultError};

use crate::clipboard::ClipboardGuard;
use crate::error::{CommandError, CommandResult};
use crate::settings::{Preferences, Settings};
use crate::tray::TrayTexts;

pub struct AppState {
    dir: PathBuf,
    session: Mutex<Session>,
    settings: Mutex<Settings>,
    /// Los ajustes no se pudieron leer: las copias han dejado de hacerse.
    pub settings_damaged: bool,
    pub clipboard: ClipboardGuard,
    /// Windows está mostrando su diálogo, y por eso la ventana no tiene el foco.
    pub asking_hello: AtomicBool,
    /// El atajo guardado no se pudo activar al arrancar.
    pub shortcut_failed: AtomicBool,
    tray_texts: Mutex<TrayTexts>,
}

/// `vault` vacío significa bloqueada: no queda ninguna llave en memoria.
struct Session {
    vault: Option<Vault>,
    last_activity: Instant,
}

/// Un fallo en otro hilo no debe dejar la aplicación sin poder bloquearse.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `%USERPROFILE%\Vault`. En desarrollo se puede cambiar para no tocar la real.
pub fn data_dir(app: &AppHandle) -> Result<PathBuf, Box<dyn std::error::Error>> {
    #[cfg(debug_assertions)]
    if let Some(dir) = std::env::var_os("VAULT_DEV_DIR") {
        return Ok(dir.into());
    }
    Ok(app.path().home_dir()?.join("Vault"))
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|time| i64::try_from(time.as_millis()).ok())
        .unwrap_or(0)
}

impl AppState {
    pub fn load(dir: PathBuf) -> Result<Self, VaultError> {
        fs::create_dir_all(&dir)?;
        let (settings, settings_damaged) = Settings::load(&dir.join("settings.json"));
        Ok(Self {
            dir,
            session: Mutex::new(Session {
                vault: None,
                last_activity: Instant::now(),
            }),
            settings: Mutex::new(settings),
            settings_damaged,
            clipboard: ClipboardGuard::default(),
            asking_hello: AtomicBool::new(false),
            shortcut_failed: AtomicBool::new(false),
            tray_texts: Mutex::default(),
        })
    }

    pub fn vault_path(&self) -> PathBuf {
        self.dir.join("personal.vault")
    }

    pub fn previous_version_path(&self) -> PathBuf {
        self.dir.join("personal.vault.bak")
    }

    pub fn hello_path(&self) -> PathBuf {
        self.dir.join("personal.hello")
    }

    pub fn vault_exists(&self) -> io::Result<bool> {
        self.vault_path().try_exists()
    }

    pub fn is_open(&self) -> bool {
        lock(&self.session).vault.is_some()
    }

    /// Usa la bóveda abierta, o falla si está bloqueada.
    pub fn with_vault<T>(
        &self,
        action: impl FnOnce(&mut Vault) -> Result<T, VaultError>,
    ) -> CommandResult<T> {
        let mut session = lock(&self.session);
        let vault = session.vault.as_mut().ok_or_else(CommandError::locked)?;
        Ok(action(vault)?)
    }

    /// Abre la bóveda y la deja en la sesión. El turno se mantiene mientras se
    /// abre, para que dos intentos a la vez no choquen entre sí. Si ya estaba
    /// abierta, `check` decide: no basta con llegar segundo para darlo por bueno.
    pub fn open_vault(
        &self,
        open: impl FnOnce() -> Result<Vault, VaultError>,
        check: impl FnOnce(&Vault) -> Result<(), VaultError>,
    ) -> CommandResult<()> {
        let mut session = lock(&self.session);
        match &session.vault {
            Some(vault) => check(vault)?,
            None => session.vault = Some(open()?),
        }
        session.last_activity = Instant::now();
        Ok(())
    }

    /// Devuelve si estaba abierta. Al soltarla se borra de la memoria.
    pub fn close_vault(&self) -> bool {
        lock(&self.session).vault.take().is_some()
    }

    pub fn touch(&self) {
        lock(&self.session).last_activity = Instant::now();
    }

    /// Comprueba y bloquea de una vez, para que no se cuele actividad en medio.
    pub fn close_if_idle(&self, limit: std::time::Duration) -> bool {
        let mut session = lock(&self.session);
        session.last_activity.elapsed() >= limit && session.vault.take().is_some()
    }

    pub fn backup_folder(&self) -> Option<PathBuf> {
        lock(&self.settings).backup_folder.clone()
    }

    pub fn set_backup_folder(&self, folder: Option<PathBuf>) -> CommandResult<()> {
        let mut settings = lock(&self.settings);
        let changed = Settings {
            backup_folder: folder,
            ..settings.clone()
        };
        changed.save(&self.settings_path())?;
        *settings = changed;
        Ok(())
    }

    pub fn preferences(&self) -> Preferences {
        lock(&self.settings).preferences.clone()
    }

    pub fn set_preferences(&self, preferences: Preferences) -> CommandResult<()> {
        let mut settings = lock(&self.settings);
        let changed = Settings {
            preferences,
            ..settings.clone()
        };
        // Guardar sobre un archivo dañado taparía el aviso de que ya no hay
        // copias. Hasta que se elija carpeta, el cambio dura esta sesión.
        if !self.settings_damaged || changed.backup_folder.is_some() {
            changed.save(&self.settings_path())?;
        }
        *settings = changed;
        Ok(())
    }

    pub fn tray_texts(&self) -> TrayTexts {
        lock(&self.tray_texts).clone()
    }

    pub fn set_tray_texts(&self, texts: TrayTexts) {
        *lock(&self.tray_texts) = texts;
    }

    fn settings_path(&self) -> PathBuf {
        self.dir.join("settings.json")
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use vault_core::SecretString;

    use super::*;
    use crate::settings::Theme;

    #[test]
    fn preferences_keep_the_folder_and_the_damage_warning() {
        let dir = tempfile::tempdir().unwrap();
        let load = || AppState::load(dir.path().to_path_buf()).unwrap();

        let state = load();
        state.set_backup_folder(Some("C:/copias".into())).unwrap();
        let light = Preferences {
            theme: Theme::Light,
            ..Preferences::default()
        };
        state.set_preferences(light.clone()).unwrap();
        let state = load();
        assert_eq!(state.backup_folder(), Some("C:/copias".into()));
        assert_eq!(state.preferences(), light);

        fs::write(dir.path().join("settings.json"), "{ roto").unwrap();
        load().set_preferences(light).unwrap();
        assert!(load().settings_damaged, "el aviso no debe perderse");
    }

    #[test]
    fn locks_only_when_idle() {
        let dir = tempfile::tempdir().unwrap();
        let state = AppState::load(dir.path().join("nueva")).unwrap();
        let master = SecretString::new("contraseña de prueba".into());
        assert!(state.with_vault(|vault| Ok(vault.list())).is_err());

        state
            .open_vault(|| Vault::create(&state.vault_path(), &master), |_| Ok(()))
            .unwrap();
        let wrong = SecretString::new("no es la contraseña".into());
        let again = state.open_vault(
            || Vault::open(&state.vault_path(), &wrong),
            |vault| vault.verify_master(&wrong),
        );
        assert!(again.is_err(), "abierta no significa que valga cualquiera");
        assert!(!state.close_if_idle(Duration::from_secs(60)));
        assert!(state.is_open());
        assert!(state.close_if_idle(Duration::ZERO));
        assert!(!state.is_open());
        assert!(!state.close_if_idle(Duration::ZERO), "ya estaba bloqueada");
    }
}
