//! Banco de pruebas de terminal: sirve para probar el motor sin la ventana.
//!
//! Las contraseñas nunca se aceptan como argumento, porque quedarían en el
//! historial de la terminal. Tampoco hay comando para mostrarlas.

use std::env;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use vault_core::{EntryDraft, EntrySummary, SecretString, Vault, VaultError, generate_password};

const HELP: &str = "\
Uso: vault <comando> <archivo> [texto]

  create <archivo>          Crea una bóveda nueva
  list   <archivo>          Muestra las entradas, sin contraseñas
  search <archivo> <texto>  Busca en nombre, usuario y web
  add    <archivo>          Añade una entrada";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["create", file] => create(Path::new(file)),
        ["list", file] => search(Path::new(file), ""),
        ["search", file, text] => search(Path::new(file), text),
        ["add", file] => add(Path::new(file)),
        _ => {
            eprintln!("{HELP}");
            return ExitCode::FAILURE;
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn create(path: &Path) -> Result<(), VaultError> {
    println!("Si olvidas la contraseña maestra, no hay forma de recuperarla.");
    let master = ask_secret("Contraseña maestra (mínimo 12 caracteres): ")?;
    if ask_secret("Repítela: ")?.expose() != master.expose() {
        println!("No coinciden. No se ha creado nada.");
        return Ok(());
    }
    Vault::create(path, &master)?;
    println!("Bóveda creada.");
    Ok(())
}

fn search(path: &Path, text: &str) -> Result<(), VaultError> {
    let found = open(path)?.search(text);
    if found.is_empty() {
        println!("No hay entradas.");
    }
    for EntrySummary {
        id,
        name,
        username,
        website,
    } in &found
    {
        println!("{id:>4}  {name}  {username}  {website}");
    }
    Ok(())
}

fn add(path: &Path) -> Result<(), VaultError> {
    let mut vault = open(path)?;
    let mut draft = EntryDraft {
        name: ask("Nombre: ")?,
        username: ask("Usuario: ")?,
        website: ask("Web: ")?,
        notes: ask("Notas: ")?,
        password: ask_secret("Contraseña (vacía para generar una): ")?,
    };
    if draft.password.expose().is_empty() {
        draft.password = generate_password(vault_core::DEFAULT_LENGTH)?;
    }
    vault.add(&draft)?;
    println!("Entrada guardada.");
    Ok(())
}

fn open(path: &Path) -> Result<Vault, VaultError> {
    Vault::open(path, &ask_secret("Contraseña maestra: ")?)
}

fn ask(question: &str) -> Result<String, VaultError> {
    print!("{question}");
    io::stdout().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    Ok(answer.trim().to_owned())
}

fn ask_secret(question: &str) -> Result<SecretString, VaultError> {
    Ok(SecretString::new(rpassword::prompt_password(question)?))
}
