//! La ventana solo puede mostrar la propia aplicación.
//!
//! Sin esto, soltar un enlace o un archivo encima la llevaría a otra página.

use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Url, Wry};

pub fn only_our_pages() -> TauriPlugin<Wry> {
    Builder::new("navigation")
        .on_navigation(|_, url| is_ours(url))
        .build()
}

fn is_ours(url: &Url) -> bool {
    let is_dev_server =
        cfg!(debug_assertions) && url.host_str() == Some("localhost") && url.port() == Some(1420);
    is_dev_server
        || url.scheme() == "tauri"
        || (matches!(url.scheme(), "http" | "https") && url.host_str() == Some("tauri.localhost"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_everything_else() {
        let ours = |url: &str| is_ours(&Url::parse(url).unwrap());
        assert!(ours("http://tauri.localhost/index.html"));
        for foreign in [
            "https://example.com/",
            "http://tauri.localhost.example.com/",
            "file:///C:/Users/nota.html",
            "data:text/html,hola",
        ] {
            assert!(!ours(foreign), "{foreign}");
        }
    }
}
