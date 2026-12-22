//! Abrir la web de una entrada en el navegador del usuario.

use tauri::Url;

use crate::error::{CommandError, CommandResult};

pub fn open(website: &str) -> CommandResult<()> {
    let url = address(website).ok_or_else(|| CommandError::new("website_invalid"))?;
    tauri_plugin_opener::open_url(url.as_str(), None::<&str>)
        .map_err(|_| CommandError::new("other"))
}

/// Solo direcciones web. Windows abriría cualquier otra cosa, también programas,
/// y una entrada importada puede traer lo que sea.
fn address(website: &str) -> Option<Url> {
    let website = website.trim();
    let has_scheme = website.contains("://");
    let url = match has_scheme {
        true => Url::parse(website),
        false => Url::parse(&format!("https://{website}")),
    }
    .ok()?;
    let host = url.host_str()?;
    // «Casa» no es una web, aunque `https://casa/` sea una dirección válida.
    let is_web = matches!(url.scheme(), "http" | "https") && (has_scheme || host.contains('.'));
    is_web.then_some(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_opens_websites() {
        let shown = |text| address(text).map(String::from);
        for (text, url) in [
            ("correo.test", "https://correo.test/"),
            (" http://correo.test/a?b=1 ", "http://correo.test/a?b=1"),
            ("correo.test:8443/entrar", "https://correo.test:8443/entrar"),
            ("http://localhost:3000", "http://localhost:3000/"),
        ] {
            assert_eq!(shown(text).as_deref(), Some(url));
        }
        for bad in [
            "",
            "Casa",
            "la de casa",
            "file:///C:/Windows/System32/calc.exe",
            r"C:\Windows\System32\calc.exe",
            r"\\equipo\carpeta",
            "javascript:alert(1)",
            "ms-settings:privacy",
            "ms-settings://privacy",
            "android://abc@com.ejemplo.app/",
        ] {
            assert_eq!(shown(bad), None, "{bad}");
        }
    }
}
