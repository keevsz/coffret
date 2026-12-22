//! El atajo de la búsqueda rápida. Funciona desde cualquier programa.

use tauri::AppHandle;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Modifiers, Shortcut};

use crate::error::{CommandError, CommandResult};

/// Exige dos teclas como Ctrl y Alt: un atajo como Ctrl+C dejaría de funcionar
/// en todos los demás programas. Windows (`Super`) cuenta como una más, porque
/// casi todas sus combinaciones con una sola letra ya son del sistema.
pub fn parse(text: &str) -> CommandResult<Shortcut> {
    let shortcut: Shortcut = text
        .parse()
        .map_err(|_| CommandError::new("shortcut_invalid"))?;
    let held = [
        Modifiers::CONTROL,
        Modifiers::ALT,
        Modifiers::SHIFT,
        Modifiers::SUPER,
    ]
    .into_iter()
    .filter(|key| shortcut.mods.contains(*key))
    .count();
    if held < 2 {
        return Err(CommandError::new("shortcut_invalid"));
    }
    Ok(shortcut)
}

/// Cambia un atajo por otro. Si el nuevo falla, el anterior sigue funcionando.
pub fn replace(app: &AppHandle, old: Option<&str>, new: Option<&str>) -> CommandResult<()> {
    let shortcuts = app.global_shortcut();
    let old = old.and_then(|text| parse(text).ok());
    let new = new.map(parse).transpose()?;
    if let Some(new) = new
        && !shortcuts.is_registered(new)
    {
        // Lo más probable: ya lo usa otro programa.
        shortcuts
            .register(new)
            .map_err(|_| CommandError::new("shortcut_taken"))?;
    }
    if let Some(old) = old
        && Some(old) != new
        && shortcuts.is_registered(old)
    {
        let _ = shortcuts.unregister(old);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_two_modifier_keys() {
        for good in [
            "Ctrl+Shift+Space",
            "Ctrl+Alt+KeyC",
            "Alt+Shift+Digit1",
            "Ctrl+Alt+F5",
            "Ctrl+Super+KeyK",
            "Shift+Super+Space",
        ] {
            assert!(parse(good).is_ok(), "{good}");
        }
        for bad in [
            "",
            "KeyC",
            "Ctrl+KeyC",
            "Shift+KeyA",
            "Alt+F4",
            "Super+KeyC",
            "Ctrl+Shift",
            "Ctrl+Alt+Nada",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
