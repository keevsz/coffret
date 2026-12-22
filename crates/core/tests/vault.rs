//! La bóveda usada desde fuera, como lo harán la ventana y la terminal.

// Clippy solo reconoce como pruebas las funciones con #[test], no sus ayudantes.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

use tempfile::{TempDir, tempdir};
use vault_core::{EntryDraft, SecretString, Vault, VaultError};

const MASTER: &str = "contraseña de prueba";

fn secret(text: &str) -> SecretString {
    SecretString::new(text.into())
}

fn draft(name: &str, username: &str, website: &str) -> EntryDraft {
    EntryDraft {
        name: name.into(),
        username: username.into(),
        website: website.into(),
        notes: "nota-inconfundible".into(),
        password: secret("clave-inconfundible"),
    }
}

fn new_vault() -> (TempDir, PathBuf, Vault) {
    let dir = tempdir().unwrap();
    let path = dir.path().join("prueba.vault");
    let vault = Vault::create(&path, &secret(MASTER)).unwrap();
    (dir, path, vault)
}

fn names(vault: &Vault, text: &str) -> Vec<String> {
    vault.search(text).into_iter().map(|e| e.name).collect()
}

fn backup_of(path: &Path) -> PathBuf {
    path.with_extension("vault.bak")
}

#[test]
fn everything_survives_closing_and_opening() {
    let (_dir, path, mut vault) = new_vault();
    let first = vault
        .add(&draft("Correo ñandú", "ana", "correo.test"))
        .unwrap();
    let second = vault
        .add(&draft("Banco ficticio", "ana", "banco.test"))
        .unwrap();
    vault
        .update(first, &draft("Correo nuevo", "eva", "correo.test"))
        .unwrap();
    vault.remove(second).unwrap();
    drop(vault);

    let mut vault = Vault::open(&path, &secret(MASTER)).unwrap();
    assert_eq!(names(&vault, ""), ["Correo nuevo"]);
    let entry = vault.get(first).unwrap();
    assert_eq!(entry.username, "eva");
    assert_eq!(entry.notes, "nota-inconfundible");
    assert_eq!(entry.password.expose(), "clave-inconfundible");
    assert!(matches!(vault.get(second), Err(VaultError::EntryNotFound)));
    // El número de una entrada borrada no se reutiliza.
    assert!(vault.add(&draft("Otra", "", "")).unwrap() > second);
}

#[test]
fn rejects_bad_master_passwords() {
    let (dir, path, vault) = new_vault();
    drop(vault);
    assert!(matches!(
        Vault::open(&path, &secret("contraseña de pruebA")),
        Err(VaultError::WrongPasswordOrDamaged)
    ));
    let other = dir.path().join("otra.vault");
    assert!(matches!(
        Vault::create(&other, &secret("ñññññññññññ")),
        Err(VaultError::PasswordTooShort)
    ));
    assert!(!other.exists());
}

#[test]
fn never_overwrites_nor_opens_twice() {
    let (_dir, path, vault) = new_vault();
    assert!(matches!(
        Vault::open(&path, &secret(MASTER)),
        Err(VaultError::InUse)
    ));
    drop(vault);
    assert!(matches!(
        Vault::create(&path, &secret(MASTER)),
        Err(VaultError::AlreadyExists)
    ));
    assert!(Vault::open(&path, &secret(MASTER)).is_ok());
}

#[test]
fn creating_a_vault_keeps_an_orphan_backup() {
    let (dir, path, mut vault) = new_vault();
    vault.add(&draft("Correo", "ana", "")).unwrap();
    vault.add(&draft("Banco", "ana", "")).unwrap();
    drop(vault);
    // La bóveda desaparece y solo queda `.bak`, con una entrada.
    fs::remove_file(&path).unwrap();

    let mut vault = Vault::create(&path, &secret("otra contraseña más")).unwrap();
    vault.add(&draft("Nueva", "", "")).unwrap();

    let kept = fs::read_dir(dir.path())
        .unwrap()
        .map(|file| file.unwrap().path())
        .find(|path| path.to_string_lossy().contains("before-restore-"))
        .unwrap();
    assert_eq!(
        names(&Vault::open(&kept, &secret(MASTER)).unwrap(), ""),
        ["Correo"]
    );
}

#[test]
fn a_missing_vault_leaves_nothing_behind() {
    let dir = tempdir().unwrap();
    let result = Vault::open(&dir.path().join("no-existe.vault"), &secret(MASTER));
    assert!(matches!(result, Err(VaultError::Io(_))));
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn equal_passwords_give_unrelated_files() {
    let (_a, first, _va) = new_vault();
    let (_b, second, _vb) = new_vault();
    let salt = |path| fs::read(path).unwrap()[38..54].to_vec();
    assert_ne!(salt(first), salt(second));
}

#[test]
fn nothing_readable_reaches_the_disk() {
    let (dir, _path, mut vault) = new_vault();
    vault
        .add(&draft(
            "nombre-inconfundible",
            "usuario-inconfundible",
            "web-inconfundible",
        ))
        .unwrap();
    vault
        .add(&draft(
            "nombre-inconfundible",
            "usuario-inconfundible",
            "web-inconfundible",
        ))
        .unwrap();
    drop(vault);
    for file in fs::read_dir(dir.path()).unwrap() {
        let bytes = fs::read(file.unwrap().path()).unwrap();
        assert!(!bytes.windows(13).any(|w| w == b"inconfundible"));
    }
}

#[test]
fn search_covers_name_user_and_website_but_not_notes() {
    let (_dir, _path, mut vault) = new_vault();
    vault
        .add(&draft("Correo", "ana@demo.test", "mail.test"))
        .unwrap();
    vault.add(&draft("banco", "eva", "BANCO.test")).unwrap();

    assert_eq!(names(&vault, ""), ["banco", "Correo"]);
    assert_eq!(names(&vault, " CORREO "), ["Correo"]);
    assert_eq!(names(&vault, "@demo"), ["Correo"]);
    assert_eq!(names(&vault, "banco.TEST"), ["banco"]);
    assert!(names(&vault, "inconfundible").is_empty());
}

#[test]
fn a_failed_save_changes_nothing() {
    let (_dir, path, mut vault) = new_vault();
    vault.add(&draft("Correo", "ana", "")).unwrap();
    let before = fs::read(&path).unwrap();

    // Una carpeta donde debería ir `.bak` hace fallar el guardado de verdad.
    let backup = backup_of(&path);
    fs::remove_file(&backup).unwrap();
    fs::create_dir(&backup).unwrap();

    assert!(vault.add(&draft("Banco", "ana", "")).is_err());
    assert!(vault.remove(1).is_err());
    assert_eq!(names(&vault, ""), ["Correo"]);
    assert_eq!(fs::read(&path).unwrap(), before);

    // Y cuando se arregla, todo sigue funcionando.
    fs::remove_dir(&backup).unwrap();
    vault.add(&draft("Banco", "ana", "")).unwrap();
}

#[test]
fn an_oversized_entry_is_rejected_before_saving() {
    let (_dir, path, mut vault) = new_vault();
    let mut huge = draft("Grande", "", "");
    huge.notes = "x".repeat(17 * 1024 * 1024);
    assert!(matches!(vault.add(&huge), Err(VaultError::TooLarge)));
    drop(vault);
    assert!(
        Vault::open(&path, &secret(MASTER))
            .unwrap()
            .list()
            .is_empty()
    );
}

#[test]
fn the_old_master_password_stops_working_everywhere() {
    let (_dir, path, mut vault) = new_vault();
    vault.add(&draft("Correo", "ana", "")).unwrap();
    let new = "otra contraseña maestra";

    assert!(matches!(
        vault.change_master_password(&secret("no es la actual"), &secret(new)),
        Err(VaultError::WrongPasswordOrDamaged)
    ));
    assert!(matches!(
        vault.change_master_password(&secret(MASTER), &secret("corta")),
        Err(VaultError::PasswordTooShort)
    ));
    let change = vault
        .change_master_password(&secret(MASTER), &secret(new))
        .unwrap();
    assert!(!change.stale_backup);
    vault.add(&draft("Banco", "ana", "")).unwrap();
    drop(vault);

    for file in [path.clone(), backup_of(&path)] {
        assert!(Vault::open(&file, &secret(MASTER)).is_err());
        assert!(Vault::open(&file, &secret(new)).is_ok());
    }
}

#[test]
fn the_derived_key_opens_the_vault() {
    let (_dir, path, vault) = new_vault();
    let key = vault.key().clone();
    drop(vault);
    assert!(Vault::open_with_key(&path, &key).is_ok());
}

/// Si esta prueba falla, una actualización dejaría bóvedas sin abrir.
#[test]
fn opens_the_sample_of_every_past_version() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("v1.vault");
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/v1.fixture");
    fs::copy(sample, &path).unwrap();
    let vault = Vault::open(&path, &secret(MASTER)).unwrap();
    let id = vault.list()[0].id;
    assert_eq!(vault.get(id).unwrap().name, "Entrada ficticia");
    assert_eq!(
        vault.get(id).unwrap().password.expose(),
        "clave-inconfundible"
    );
}

/// Solo se ejecuta a mano, al crear un formato nuevo.
#[test]
#[ignore = "genera el archivo de ejemplo"]
fn generate_sample() {
    let (_dir, path, mut vault) = new_vault();
    vault
        .add(&draft("Entrada ficticia", "ana", "demo.test"))
        .unwrap();
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/v1.fixture");
    assert!(!sample.exists(), "los ejemplos publicados no se cambian");
    fs::copy(path, sample).unwrap();
}

#[test]
fn importing_twice_adds_nothing() {
    let (dir, path, mut vault) = new_vault();
    vault.add(&draft("Correo", "ana", "correo.test")).unwrap();
    let csv = dir.path().join("exportado.csv");
    fs::write(
        &csv,
        "name,url,username,password\n\
         Correo,correo.test,ana,clave-inconfundible\n\
         Correo,correo.test,ana,otra-ficticia\n\
         Foro,foro.test,eva,ficticia\n\
         Foro,foro.test,eva,ficticia\n",
    )
    .unwrap();
    let list = vault_core::read_password_list(&csv).unwrap();
    assert_eq!(vault.count_missing(&list.drafts), 2);
    assert_eq!(vault.add_missing(&list.drafts).unwrap(), 2);
    assert_eq!(vault.add_missing(&list.drafts).unwrap(), 0);
    let next = vault.add(&draft("Otra", "", "")).unwrap();
    assert_eq!(next, vault.list().len() as u64, "los números no se repiten");

    drop(vault);
    let vault = Vault::open(&path, &secret(MASTER)).unwrap();
    assert_eq!(names(&vault, ""), ["Correo", "Correo", "Foro", "Otra"]);
}
