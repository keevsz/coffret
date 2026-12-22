//! Arrancar con Windows. Se apunta donde Windows lo busca, y no en nuestros
//! ajustes: también se puede quitar desde el Administrador de tareas.

use windows_registry::CURRENT_USER;

use crate::error::{CommandError, CommandResult};

/// Con él, y con el segundo plano activado, se arranca sin enseñar la ventana.
pub const HIDDEN: &str = "--background";

/// En desarrollo se usa otro, para no cambiar el de verdad.
const NAME: &str = if cfg!(debug_assertions) {
    "Coffret (desarrollo)"
} else {
    "Coffret"
};
const WINDOWS: &str = r"Software\Microsoft\Windows\CurrentVersion";

pub fn is_enabled() -> bool {
    command().is_ok_and(|command| is_enabled_in(WINDOWS, &command))
}

pub fn set(enabled: bool) -> CommandResult<()> {
    let changed = match enabled {
        true => enable_in(WINDOWS, &command()?),
        false => disable_in(WINDOWS),
    };
    changed.map_err(|_| failed())
}

/// Entre comillas: la carpeta puede llevar espacios.
fn command() -> CommandResult<String> {
    let exe = std::env::current_exe().map_err(|_| failed())?;
    Ok(format!("\"{}\" {HIDDEN}", exe.display()))
}

fn failed() -> CommandError {
    CommandError::new("autostart_failed")
}

fn run(root: &str) -> String {
    format!(r"{root}\Run")
}

/// Aquí apunta el Administrador de tareas lo que se ha deshabilitado.
fn approved(root: &str) -> String {
    format!(r"{root}\Explorer\StartupApproved\Run")
}

/// Si apunta a otra ruta, porque se movió el programa, no cuenta.
fn is_enabled_in(root: &str, command: &str) -> bool {
    let written = CURRENT_USER
        .open(run(root))
        .and_then(|key| key.get_string(NAME))
        .is_ok_and(|text| text == command);
    // El primer byte es impar cuando está deshabilitado.
    let disabled = CURRENT_USER
        .open(approved(root))
        .and_then(|key| key.get_value(NAME))
        .is_ok_and(|value| value.first().is_some_and(|byte| byte % 2 == 1));
    written && !disabled
}

fn enable_in(root: &str, command: &str) -> windows_registry::Result<()> {
    CURRENT_USER.create(run(root))?.set_string(NAME, command)?;
    forget(&approved(root))
}

fn disable_in(root: &str) -> windows_registry::Result<()> {
    forget(&run(root))?;
    forget(&approved(root))
}

fn forget(path: &str) -> windows_registry::Result<()> {
    let key = CURRENT_USER.create(path)?;
    if key.get_type(NAME).is_ok() {
        key.remove_value(NAME)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use windows_registry::Type;

    use super::*;

    #[test]
    fn follows_what_windows_says() {
        let root = format!(r"Software\Coffret-pruebas-{}", std::process::id());
        let command = r#""C:\Mis programas\Coffret.exe" --background"#;
        assert!(!is_enabled_in(&root, command));
        disable_in(&root).unwrap();

        enable_in(&root, command).unwrap();
        assert!(is_enabled_in(&root, command));
        assert!(!is_enabled_in(&root, "otra ruta"));

        // Deshabilitado desde el Administrador de tareas, y activado otra vez.
        let task_manager = CURRENT_USER.create(approved(&root)).unwrap();
        let off = [3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        task_manager.set_bytes(NAME, Type::Bytes, &off).unwrap();
        assert!(!is_enabled_in(&root, command));
        enable_in(&root, command).unwrap();
        assert!(is_enabled_in(&root, command));

        disable_in(&root).unwrap();
        assert!(!is_enabled_in(&root, command));
        CURRENT_USER.remove_tree(&root).unwrap();
    }
}
