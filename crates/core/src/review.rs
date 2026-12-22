//! Qué contraseñas conviene cambiar: las repetidas y las fáciles de adivinar.
//!
//! Es una regla sencilla y nuestra, no una medida exacta: puede dejar pasar una
//! contraseña mala. A cambio, no usa internet ni deja copias sin borrar en la
//! memoria.

use std::collections::HashMap;

use serde::Serialize;
use zeroize::Zeroizing;

use crate::Entry;

const MIN_LENGTH: usize = 12;
/// Lo que queda al contar como una sola pieza cada palabra común o secuencia.
const MIN_PIECES: usize = 8;
/// Solo con cifras hay muchas menos combinaciones.
const MIN_DIGITS: usize = 16;
/// Nombres que se citan de las demás entradas con la misma contraseña.
const NAMED: usize = 3;

/// En minúsculas. Son las que se prueban primero, en español y en inglés.
const COMMON: &[&str] = &[
    "password",
    "passwort",
    "contraseña",
    "contrasena",
    "contra",
    "clave",
    "secreto",
    "secret",
    "qwerty",
    "uiop",
    "asdf",
    "ghjk",
    "zxcv",
    "1q2w3e",
    "admin",
    "root",
    "login",
    "user",
    "usuario",
    "test",
    "prueba",
    "welcome",
    "bienvenid",
    "letmein",
    "hello",
    "hola",
    "master",
    "iloveyou",
    "love",
    "amor",
    "teamo",
    "tequiero",
    "jesus",
    "dios",
    "princess",
    "princesa",
    "monkey",
    "dragon",
    "shadow",
    "sunshine",
    "superman",
    "batman",
    "pokemon",
    "football",
    "futbol",
    "baseball",
    "madrid",
    "barcelona",
    "españa",
    "mexico",
    "peru",
    "colombia",
    "argentina",
    "chile",
    "summer",
    "winter",
    "spring",
    "autumn",
    "verano",
    "invierno",
    "primavera",
    "otoño",
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
    "january",
    "february",
    "march",
    "april",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
    "lunes",
    "martes",
    "miercoles",
    "jueves",
    "viernes",
    "sabado",
    "domingo",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Weakness {
    Short,
    Predictable,
}

/// Una entrada cuya contraseña conviene cambiar. No lleva la contraseña.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PasswordIssue {
    pub id: u64,
    pub weakness: Option<Weakness>,
    /// Cuántas otras entradas usan la misma, y el nombre de las primeras.
    pub repeated: usize,
    pub repeated_in: Vec<String>,
}

pub(crate) fn issues(entries: &[Entry]) -> Vec<PasswordIssue> {
    let mut same: HashMap<&str, Vec<&Entry>> = HashMap::new();
    for entry in entries {
        same.entry(entry.password.expose()).or_default().push(entry);
    }
    let issue = |entry: &Entry| {
        let group = &same[entry.password.expose()];
        let others = group.iter().filter(|other| other.id != entry.id);
        PasswordIssue {
            id: entry.id,
            weakness: weakness(entry),
            repeated: group.len() - 1,
            repeated_in: others.take(NAMED).map(|other| other.name.clone()).collect(),
        }
    };
    (entries.iter().map(issue))
        .filter(|issue| issue.weakness.is_some() || issue.repeated > 0)
        .collect()
}

fn weakness(entry: &Entry) -> Option<Weakness> {
    let password = entry.password.expose();
    let length = password.chars().count();
    let only_digits = password.chars().all(|c| c.is_ascii_digit());
    if length < MIN_LENGTH {
        Some(Weakness::Short)
    } else if pieces(entry, length) < MIN_PIECES || (only_digits && length < MIN_DIGITS) {
        Some(Weakness::Predictable)
    } else {
        None
    }
}

/// «Contraseña2024» son cinco piezas: la palabra y cuatro cifras.
fn pieces(entry: &Entry, length: usize) -> usize {
    // El tamaño se reserva de una vez: al crecer dejaría trozos por la memoria.
    let mut plain = Zeroizing::new(Vec::with_capacity(length));
    plain.extend(entry.password.expose().chars().map(lower));
    let mut disguised = Zeroizing::new(Vec::with_capacity(length));
    disguised.extend(plain.iter().copied().map(undisguise));

    // Los datos de la propia entrada también se prueban primero.
    let own: Vec<Vec<char>> = [&entry.name, &entry.username, &entry.website]
        .into_iter()
        .flat_map(|field| {
            // Entero, sin lo que sigue a la arroba, y cada palabra suelta.
            let whole = [field.as_str(), field.split('@').next().unwrap_or_default()];
            let words = field.split(|c: char| !c.is_alphanumeric());
            whole.into_iter().chain(words)
        })
        .map(|word| word.chars().map(lower).collect::<Vec<_>>())
        .filter(|word| word.len() >= 3)
        .collect();
    let word_at = |text: &[char]| {
        let common = COMMON.iter().filter_map(|word| {
            let length = word.chars().count();
            (text.len() >= length && word.chars().eq(text[..length].iter().copied()))
                .then_some(length)
        });
        let own = own
            .iter()
            .filter(|word| text.starts_with(word))
            .map(Vec::len);
        common.chain(own).max().unwrap_or(0)
    };

    let (mut at, mut count) = (0, 0);
    while at < plain.len() {
        let word = word_at(&plain[at..]).max(word_at(&disguised[at..]));
        at += word.max(run(&plain[at..])).max(1);
        count += 1;
    }
    count
}

/// Cuánto dura una secuencia como `aaa`, `1234` o `cba`. Menos de tres no cuenta.
fn run(text: &[char]) -> usize {
    let step = |pair: &[char]| i64::from(u32::from(pair[1])) - i64::from(u32::from(pair[0]));
    let mut steps = text.windows(2).map(step);
    let Some(first) = steps.next().filter(|step| step.abs() <= 1) else {
        return 0;
    };
    let length = 2 + steps.take_while(|step| *step == first).count();
    if length >= 3 { length } else { 0 }
}

fn lower(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

/// `P4$$w0rd` engaña poco: es de lo primero que se prueba.
fn undisguise(c: char) -> char {
    match c {
        '0' => 'o',
        '1' | '!' => 'i',
        '3' => 'e',
        '4' | '@' => 'a',
        '5' | '$' => 's',
        '7' => 't',
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EntryDraft, SecretString, generate_password};

    fn entry(id: u64, name: &str, password: &str) -> Entry {
        let draft = EntryDraft {
            name: name.into(),
            username: "ana.demo@correo.test".into(),
            website: "https://foro.test/".into(),
            notes: String::new(),
            password: SecretString::new(password.into()),
        };
        Entry::new(id, &draft)
    }

    #[test]
    fn finds_weak_passwords() {
        let check = |password| weakness(&entry(1, "Tienda azul", password));
        for short in ["a", "x7$Kq9!mZ2p"] {
            assert_eq!(check(short), Some(Weakness::Short), "{short}");
        }
        for predictable in [
            "Contraseña2024",
            "P4$$w0rd2024!",
            "aaaaaaaaaaaaaaaa",
            "abcdefghijklmnop",
            "123456789012",
            "qwertyuiop12",
            "Barcelona.1999",
            "ana.demo.2024",
            "tienda-azul-1",
            "foro.test.77!",
            "849305718264",
        ] {
            assert_eq!(
                check(predictable),
                Some(Weakness::Predictable),
                "{predictable}"
            );
        }
        for good in [
            "x7$Kq9!mZ2pL",
            "luna-47-Roble-nube-93",
            "caballo grapa pila correcto",
            "8493057182641735",
        ] {
            assert_eq!(check(good), None, "{good}");
        }
    }

    #[test]
    fn never_complains_about_its_own_generator() {
        for _ in 0..500 {
            let password = generate_password(12).unwrap();
            assert_eq!(weakness(&entry(1, "Tienda", password.expose())), None);
        }
    }

    #[test]
    fn finds_repeated_passwords() {
        let same = "luna-47-Roble-nube-93";
        let mut entries: Vec<_> = (1..=5)
            .map(|id| entry(id, &format!("E{id}"), same))
            .collect();
        entries.push(entry(6, "Otra", "luna-47-Roble-nube-94"));
        let found = issues(&entries);
        assert_eq!(found.len(), 5, "la que solo se parece no cuenta");
        assert_eq!((found[1].id, found[1].repeated), (2, 4));
        assert_eq!(found[1].repeated_in, ["E1", "E3", "E4"]);
        assert_eq!(found[1].weakness, None);
        assert!(issues(&[]).is_empty());
    }
}
