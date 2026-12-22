//! Leer contraseñas exportadas por un navegador u otro gestor, en CSV.
//!
//! El CSV no tiene un formato único: cada programa llama a las columnas de una
//! forma. Se reconocen por su nombre, así que el orden da igual.

use std::path::Path;

use zeroize::Zeroizing;

use crate::{EntryDraft, SecretString, VaultError, storage};

const NAME: &[&str] = &["name", "title"];
const USERNAME: &[&str] = &["username", "login_username", "login name"];
const WEBSITE: &[&str] = &["url", "login_uri", "website"];
const PASSWORD: &[&str] = &["password", "login_password"];
const NOTES: &[&str] = &["note", "notes", "extra"];

/// Lo que se ha entendido de un archivo exportado.
#[derive(Debug)]
pub struct PasswordList {
    pub drafts: Vec<EntryDraft>,
    /// Filas sin contraseña: notas, tarjetas, webs marcadas como «nunca».
    pub skipped: usize,
}

pub fn read_password_list(path: &Path) -> Result<PasswordList, VaultError> {
    parse(&Zeroizing::new(storage::read(path)?))
}

fn parse(bytes: &[u8]) -> Result<PasswordList, VaultError> {
    let text = std::str::from_utf8(bytes).map_err(|_| VaultError::NotAPasswordList)?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    // Excel, en español, cambia las comas por puntos y comas al guardar.
    let first_line = text.lines().next().unwrap_or_default();
    let separator = if first_line.contains(',') { ',' } else { ';' };

    let mut rows = rows(text, separator)?.into_iter();
    let header = rows.next().unwrap_or_default();
    let column = |names: &[&str]| {
        (header.iter()).position(|title| names.contains(&title.trim().to_lowercase().as_str()))
    };
    let password = column(PASSWORD).ok_or(VaultError::NotAPasswordList)?;
    let (name, username) = (column(NAME), column(USERNAME));
    let (website, notes) = (column(WEBSITE), column(NOTES));
    if name.is_none() && website.is_none() {
        return Err(VaultError::NotAPasswordList);
    }

    let mut list = PasswordList {
        drafts: Vec::new(),
        skipped: 0,
    };
    for row in rows {
        let field = |column: Option<usize>| {
            let text = column.and_then(|index| row.get(index));
            text.map_or_else(String::new, |text| text.to_string())
        };
        let (website, username) = (field(website), field(username));
        // Firefox no pone nombre: sirve el de la web.
        let name = [field(name).trim(), host(&website), username.trim()]
            .into_iter()
            .find(|text| !text.is_empty())
            .map(str::to_owned);
        let password = SecretString::new(field(Some(password)));
        match name {
            Some(name) if !password.expose().is_empty() => list.drafts.push(EntryDraft {
                name,
                username,
                website,
                notes: field(notes),
                password,
            }),
            _ => list.skipped += 1,
        }
    }
    Ok(list)
}

/// `https://www.ejemplo.com/entrar` → `ejemplo.com`
fn host(website: &str) -> &str {
    let rest = website.split_once("://").map_or(website, |(_, rest)| rest);
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = host.rsplit_once('@').map_or(host, |(_, host)| host);
    host.strip_prefix("www.").unwrap_or(host).trim()
}

type Row = Vec<Zeroizing<String>>;

/// Un campo entre comillas puede llevar comas, saltos de línea y comillas
/// dobladas (`""`). Las filas vacías se ignoran.
fn rows(text: &str, separator: char) -> Result<Vec<Row>, VaultError> {
    let mut rows = Vec::new();
    let mut row = Row::new();
    let mut rest = text;
    while !rest.is_empty() {
        let (field, after) = match rest.strip_prefix('"') {
            Some(quoted) => quoted_field(quoted)?,
            None => {
                let end = rest.find([separator, '\r', '\n']).unwrap_or(rest.len());
                (rest[..end].to_owned(), &rest[end..])
            }
        };
        row.push(Zeroizing::new(field));
        if let Some(next) = after.strip_prefix(separator) {
            rest = next;
            // La fila termina en separador: el último campo está vacío.
            if rest.is_empty() || rest.starts_with(['\r', '\n']) {
                row.push(Zeroizing::default());
            } else {
                continue;
            }
        } else {
            rest = after;
        }
        rest = match rest.strip_prefix("\r\n") {
            Some(next) => next,
            None if rest.is_empty() => rest,
            // Texto pegado a unas comillas ya cerradas: no es un CSV válido.
            None => rest
                .strip_prefix(['\r', '\n'])
                .ok_or(VaultError::NotAPasswordList)?,
        };
        let full = std::mem::take(&mut row);
        if full.iter().any(|field| !field.is_empty()) {
            rows.push(full);
        }
    }
    Ok(rows)
}

/// `text` empieza tras la primera comilla. Devuelve el campo y lo que sigue.
fn quoted_field(text: &str) -> Result<(String, &str), VaultError> {
    let mut end = 0;
    loop {
        // Sin cerrar, el resto del archivo se tomaría por una sola contraseña.
        end += text[end..].find('"').ok_or(VaultError::NotAPasswordList)?;
        if !text[end + 1..].starts_with('"') {
            break;
        }
        end += 2;
    }
    let mut field = String::with_capacity(end);
    for (index, part) in text[..end].split("\"\"").enumerate() {
        if index > 0 {
            field.push('"');
        }
        field.push_str(part);
    }
    Ok((field, &text[end + 1..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Vec<[String; 5]> {
        let list = parse(text.as_bytes()).unwrap();
        let fields = |d: &EntryDraft| {
            let password = d.password.expose();
            [&d.name, &d.username, &d.website, password, &d.notes].map(str::to_owned)
        };
        list.drafts.iter().map(fields).collect()
    }

    #[test]
    fn understands_each_program() {
        let expected = [[
            "Correo",
            "ana",
            "https://correo.test/",
            "ficticia-1",
            "nota",
        ]];
        for text in [
            // Chrome y Edge
            "name,url,username,password,note\nCorreo,https://correo.test/,ana,ficticia-1,nota\n",
            // Bitwarden
            "folder,favorite,type,name,notes,fields,reprompt,login_uri,login_username,login_password,login_totp\r\n,,login,Correo,nota,,0,https://correo.test/,ana,ficticia-1,\r\n",
            // 1Password y contraseñas de Apple, con comillas y sin salto final
            "\u{feff}\"Title\",\"URL\",\"Username\",\"Password\",\"Notes\"\n\"Correo\",\"https://correo.test/\",\"ana\",\"ficticia-1\",\"nota\"",
            // Guardado con Excel en español
            "name;url;username;password;note\nCorreo;https://correo.test/;ana;ficticia-1;nota\n",
        ] {
            assert_eq!(read(text), expected, "{text}");
        }
        // Firefox no tiene nombre ni notas.
        let firefox = "\"url\",\"username\",\"password\",\"guid\"\n\"https://www.foro.test/a?b\",\"eva\",\"ficticia-2\",\"{1}\"\n";
        assert_eq!(
            read(firefox),
            [[
                "foro.test",
                "eva",
                "https://www.foro.test/a?b",
                "ficticia-2",
                ""
            ]]
        );
    }

    #[test]
    fn keeps_odd_passwords_exactly() {
        let text = "name,password,note\nA,\" a,\"\"b\"\"; \",\"dos\nlíneas\"\nB,x'y\"z,\n\nC,ñ€😀,";
        let found: Vec<_> = read(text)
            .into_iter()
            .map(|e| (e[3].clone(), e[4].clone()))
            .collect();
        let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
        assert_eq!(
            found,
            [
                pair(" a,\"b\"; ", "dos\nlíneas"),
                pair("x'y\"z", ""),
                pair("ñ€😀", "")
            ]
        );
    }

    #[test]
    fn skips_what_has_no_password() {
        let list =
            parse(b"name,url,password\nNota,,\n,,ficticia\nBien,,ficticia\nCorta\n").unwrap();
        assert_eq!((list.drafts.len(), list.skipped), (1, 3));
        assert_eq!(parse(b"name,password\n").unwrap().drafts.len(), 0);
    }

    #[test]
    fn rejects_other_files() {
        for bad in [
            &b""[..],
            b"hola",
            b"fecha,importe\n1,2\n",
            b"password\nsola\n",
            b"\xff\xfe\x00",
            b"name,password\nA,\"sin cerrar\nB,x\n",
            b"name,password\nA,\"x\"y\n",
        ] {
            assert!(matches!(parse(bad), Err(VaultError::NotAPasswordList)));
        }
    }

    #[test]
    fn debug_hides_the_contents() {
        let list = parse(b"name,password\nCorreo,ficticia\n").unwrap();
        let shown = format!("{list:?}");
        assert!(
            !shown.contains("ficticia") && !shown.contains("Correo"),
            "{shown}"
        );
    }
}
