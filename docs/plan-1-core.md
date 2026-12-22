# Plan 1: el motor de la bóveda

> **Para el asistente:** ejecutar con superpowers:executing-plans, tarea a tarea y en la conversación. Las tareas ✍️ se detienen para que el usuario escriba el código.

**Objetivo:** un motor en Rust que crea, abre y guarda una bóveda cifrada, probado desde una terminal mínima.

**Arquitectura:** `vault-core` contiene toda la seguridad y no sabe nada de ventanas. `vault-cli` solo sirve para probarlo a mano. La ventana llegará en el plan 2 y usará el mismo motor.

**Tecnología:** Rust 1.90, `argon2` 0.6, `chacha20poly1305` 0.11, `zeroize` 1.9, `tempfile` 3.27, `getrandom`, `unicode-normalization`, `serde`, `serde_json`, `thiserror`, `rpassword` 7.5 (solo terminal).

**Diseño:** [design.md](design.md)

> **Terminado.** El usuario pidió que el asistente lo escribiera todo, también las tareas ✍️ y lo previsto para los planes 2 y 3. Los ejercicios para aprender están en [learned.md](learned.md). El formato final añade un identificador de bóveda; manda [design.md](design.md).

**Planes previstos** (hechos de una vez):
- Plan 2: ventana, portapapeles, bloqueo automático y Windows Hello (fases 5 y 6).
- Plan 3: copias, «Rómpela» y puerta de entrada (fases 7 a 9).

## Cómo funciona una tarea ✍️

1. Explico la idea y el Rust que necesitas, con un ejemplo distinto al ejercicio.
2. Dejo preparados la función vacía y sus pruebas, que fallan.
3. Tú escribes el cuerpo. Si te atascas, doy pistas de menos a más; la solución completa, solo si la pides.
4. Revisamos el resultado y provocamos a propósito el error que la pieza evita.

## Reglas para todas las tareas

- Nombres de código, archivos, comandos y commits en inglés; mensajes, comentarios y contenido de los documentos en español.
- Ningún secreto en errores, logs ni `Debug`: siempre `[OCULTO]`.
- Solo `kdf.rs` usa `argon2`; solo `cipher.rs` usa `chacha20poly1305`.
- Argon2id: 262144 KiB (medido; se partía de 65536), 3 pasadas, 4 carriles, llave de 32 bytes. Límites al leer: 19456 a 1048576 KiB, 2 a 10 pasadas, 1 a 8 carriles.
- Salt de 16 bytes, nonce de 24, cabecera de 78, archivo de hasta 16 MiB.
- Sin `unwrap()` ni `expect()` fuera de las pruebas.
- Solo datos inventados en pruebas y ejemplos.
- Cada tarea termina con `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` y `cargo test --workspace` sin fallos, y un commit.

## Casos que se suelen olvidar

- Contraseña maestra con `ñ` o tildes codificadas de otra forma → debe abrir (tarea 3).
- Bóveda que superaría 16 MiB al guardar → se rechaza antes de escribir; si no, no podría volver a abrirse (tarea 5).
- Carpeta inexistente o sin permiso → error claro y nada a medias (tarea 6).
- Guardado fallido al añadir → la entrada tampoco queda en memoria (tarea 8).
- Búsqueda vacía → devuelve todas las entradas; `CORREO` encuentra `correo` (tarea 8).

---

### Tarea 1: esqueleto

**Archivos:** crear `.gitignore`, `Cargo.toml`, `crates/core/{Cargo.toml,src/lib.rs,src/error.rs}`, `crates/cli/{Cargo.toml,src/main.rs}`, `README.md`.

**Produce:** `VaultError`, con las variantes `NotAVault`, `UnsupportedVersion(u16)`, `Truncated`, `UnsafeParams`, `TooLarge`, `WrongPasswordOrDamaged`, `PasswordTooShort`, `AlreadyExists`, `InUse`, `EntryNotFound`, `InvalidEntry(&'static str)`, `Internal(&'static str)` e `Io(std::io::Error)`.

- [x] Crear un repositorio propio con `git init` en `vault/`, porque es un proyecto aparte. Ignorar `target/`, `node_modules/`, `dist/`, `*.vault`, `*.bak` y `*.hello`. Los ejemplos de prueba usarán la extensión `.fixture`. `Cargo.lock` sí se guarda.
- [x] Definir el proyecto conjunto: versiones en `[workspace.dependencies]`, `unsafe_code = "forbid"`, y `opt-level = 3` para las dependencias en desarrollo (sin optimizar, Argon2id tarda mucho más).
- [x] Prueba `wrong_password_message_is_ambiguous`: `VaultError::WrongPasswordOrDamaged.to_string() == "Contraseña incorrecta o archivo dañado"`. Verla fallar, implementar los mensajes y verla pasar.
- [x] Commit: `chore: scaffold project`.

### Tarea 2: secretos y azar

**Archivos:** crear `crates/core/src/{secret.rs,random.rs}`.

**Produce:**
- `SecretString::new(String)`, `.expose() -> &str`; se borra al soltarse; serializable.
- `SecretKey::new([u8; 32])`, `.expose() -> &[u8; 32]`; se borra al soltarse.
- `random_bytes<const N: usize>() -> Result<[u8; N], VaultError>`, con el generador del sistema.

- [x] Pruebas, primero en rojo: `format!("{:?}", SecretString::new("hola".into())) == "[OCULTO]"`, lo mismo para `SecretKey`, y dos llamadas a `random_bytes::<24>()` dan valores distintos.
- [x] Implementar con `Zeroizing`; `Debug` escrito a mano y sin `Display`. Si el generador falla, devolver error, nunca un valor fijo.
- [x] Commit: `feat: add secret types and system randomness`.

### Tarea 3 ✍️: de contraseña a llave

**Archivos:** crear `crates/core/src/kdf.rs`.

**Produce:**
- `KdfParams { memory_kib: u32, passes: u32, lanes: u32 }`, `KdfParams::RECOMMENDED`, `.validate() -> Result<(), VaultError>`.
- `derive_key(password: &SecretString, salt: &[u8; 16], params: &KdfParams) -> Result<SecretKey, VaultError>`.
- Privada: `derive_raw(password: &[u8], salt: &[u8], params: &KdfParams) -> Result<SecretKey, VaultError>`.

- [x] El asistente escribe los tipos, la validación, la normalización NFC y las pruebas:
  - vector de la implementación de referencia: `password`, `somesalt`, 65536 KiB, 2 pasadas, 1 carril → `09316115d5cf24ed5a15a31a3ba326e5cf32edc24702987c02b6566f61913cf7`;
  - misma entrada → misma llave; otro salt → otra llave;
  - `"ma\u{00f1}ana"` y `"man\u{0303}ana"` → misma llave;
  - 19455 y 1048577 KiB, 1 y 11 pasadas, 0 y 9 carriles → `UnsafeParams`.
- [x] ✍️ **Tú escribes `derive_raw`:** configurar `Argon2` con `Algorithm::Argon2id` y `Version::V0x13`, y llenar 32 bytes con `hash_password_into`.
- [x] Medir en modo `release` cuánto tarda en este PC y anotarlo en `docs/learned.md`. Si tarda bastante menos de medio segundo, proponer más memoria antes de seguir.
- [x] **Rómpelo:** usar un salt fijo y ver cómo dos bóvedas con la misma contraseña comparten llave.
- [x] Commit: `feat: derive key with Argon2id`.

### Tarea 4 ✍️: cerrar y abrir la caja

**Archivos:** crear `crates/core/src/cipher.rs`.

**Produce:**
- `seal(key: &SecretKey, nonce: &[u8; 24], header: &[u8], plaintext: &[u8]) -> Result<Vec<u8>, VaultError>`
- `open(key: &SecretKey, nonce: &[u8; 24], header: &[u8], sealed: &[u8]) -> Result<Zeroizing<Vec<u8>>, VaultError>`

Ambas son `pub(crate)`: desde fuera del motor nadie podrá elegir un nonce.

- [x] El asistente escribe las pruebas: vector A.3.1 de `draft-irtf-cfrg-xchacha-03`; cerrar y abrir devuelve lo mismo; cambiar la llave, el nonce, la cabecera o un byte del contenido da `WrongPasswordOrDamaged`.
- [x] ✍️ **Tú escribes `seal` y `open`** con `XChaCha20Poly1305` y `Payload { msg, aad }`, donde `aad` es la cabecera.
- [x] **Rómpelo:** cerrar dos textos con el mismo nonce y combinar los resultados con XOR para ver qué se filtra.
- [x] Commit: `feat: seal and open with XChaCha20-Poly1305`.

### Tarea 5: formato del archivo

**Archivos:** crear `crates/core/src/format.rs`, `crates/core/tests/tampering.rs`.

**Produce:**
- `Header { params: KdfParams, salt: [u8; 16], nonce: [u8; 24] }`
- `parse_header(bytes: &[u8]) -> Result<Header, VaultError>`
- `encode(key: &SecretKey, params: &KdfParams, salt: &[u8; 16], plaintext: &[u8]) -> Result<Vec<u8>, VaultError>`, que genera **siempre** un nonce nuevo.
- `decode(key: &SecretKey, bytes: &[u8]) -> Result<Zeroizing<Vec<u8>>, VaultError>`

- [x] Pruebas, primero en rojo:
  - la cabecera ocupa 78 bytes, con cada campo en la posición del diseño;
  - alterar cada byte del archivo, uno a uno, hace fallar `decode`;
  - cortar el archivo en cada longitud posible da error y nunca `panic`;
  - otra marca → `NotAVault`; versión 2 → `UnsupportedVersion(2)`; menos de 78 bytes con marca válida → `Truncated`;
  - memoria de `u32::MAX` → `UnsafeParams` sin llegar a Argon2id;
  - más de 16 MiB → `TooLarge`, al leer y al guardar;
  - 1000 llamadas a `encode` → 1000 nonces distintos.
- [x] Implementar. Orden al leer: tamaño máximo, marca, tamaño mínimo, versión, parámetros.
- [x] Commit: `feat: define vault format v1`.

### Tarea 6: guardar sin corromper

**Archivos:** crear `crates/core/src/storage.rs`.

**Produce:**
- `read(path: &Path) -> Result<Vec<u8>, VaultError>`, que comprueba el tamaño antes de leer.
- `create_new(path: &Path, bytes: &[u8]) -> Result<(), VaultError>`
- `replace(path: &Path, bytes: &[u8], verify: &dyn Fn(&[u8]) -> Result<(), VaultError>) -> Result<(), VaultError>`
- `refresh_backup(path: &Path) -> Result<(), VaultError>`: iguala `.bak` a la versión actual.
- `VaultLock::acquire(path: &Path) -> Result<VaultLock, VaultError>`, con `File::try_lock` sobre un archivo `.lock`.

- [x] Pruebas, primero en rojo:
  - `create_new` sobre un archivo existente → `AlreadyExists`, sin modificarlo;
  - tras `replace`, el archivo tiene lo nuevo y `.bak` lo anterior;
  - un fallo provocado en cada paso (escribir, sincronizar, verificar, copiar `.bak`, sustituir) deja el original intacto y sin temporales;
  - segundo bloqueo → `InUse`; al soltar el primero, funciona;
  - carpeta inexistente → `Io`, sin crear nada.
- [x] Implementar los seis pasos del diseño con `NamedTempFile::new_in`, `sync_all` y `persist`; `create_new` usa `persist_noclobber`. Los fallos se provocan con una función interna que recibe el paso actual. `.bak` también se escribe mediante un temporal.
- [x] Commit: `feat: add crash-safe storage`.

### Tarea 7: entradas y generador

**Archivos:** crear `crates/core/src/{entry.rs,generator.rs}`.

**Produce:**
- `EntryDraft { name, username, website, notes: String, password: SecretString }`, `.validate()`.
- `Entry { id: u64, ... }` con los mismos campos.
- `EntrySummary { id, name, username, website }`, **sin contraseña ni notas**.
- `VaultData { next_id: u64, entries: Vec<Entry> }`
- `generate_password(length: usize) -> Result<SecretString, VaultError>`; `DEFAULT_LENGTH = 20`, entre 12 y 128.

- [x] Pruebas, primero en rojo: nombre vacío o solo espacios → `InvalidEntry("nombre")`; contraseña vacía → `InvalidEntry("contraseña")`; el `Debug` de `Entry` no contiene la contraseña ni las notas; el generador respeta la longitud y el alfabeto; 11 y 129 → `InvalidEntry("longitud")`.
- [x] Implementar. El generador descarta los bytes que harían unos caracteres más probables que otros, en vez de usar el resto de la división.
- [x] Commit: `feat: add entries and password generator`.

### Tarea 8 ✍️: la bóveda

**Archivos:** crear `crates/core/src/vault.rs`, `crates/core/tests/vault.rs`, `crates/core/tests/fixtures/v1.fixture`.

**Produce:**
- `Vault::create(path: &Path, master: &SecretString) -> Result<Vault, VaultError>`; mínimo 12 caracteres.
- `Vault::open(path: &Path, master: &SecretString) -> Result<Vault, VaultError>`
- `.list() -> Vec<EntrySummary>`, `.search(text: &str) -> Vec<EntrySummary>`, `.get(id: u64) -> Result<&Entry, VaultError>`
- `.add(EntryDraft) -> Result<u64, VaultError>`, `.update(id, EntryDraft)`, `.remove(id)`
- `.change_master_password(current: &SecretString, new: &SecretString) -> Result<(), VaultError>`

Al soltar `Vault` se borran la llave y las entradas y se libera el bloqueo.

- [x] El asistente escribe las pruebas:
  - crear, añadir, cerrar y abrir devuelve los mismos datos;
  - contraseña incorrecta → `WrongPasswordOrDamaged`; 11 caracteres → `PasswordTooShort`;
  - dos bóvedas con igual contraseña tienen salt distinto;
  - el nombre, el usuario y la contraseña guardados no aparecen en los bytes del archivo;
  - `CORREO` encuentra `correo`, busca en nombre, usuario y web, no en notas; vacío devuelve todo;
  - si falla el guardado, `.list()` no cambia;
  - al cambiar la contraseña maestra: abre con la nueva, y ni la bóveda ni `.bak` abren con la anterior;
  - `v1.fixture`, con datos ficticios, se abre.
- [x] El asistente implementa crear, abrir, guardar y cambiar la contraseña maestra. Cada cambio se hace sobre una copia, se guarda y solo entonces sustituye a los datos en memoria.
- [x] ✍️ **Tú escribes `search`, `add` y `remove`.**
- [x] Commit: `feat: add vault operations`.

### Tarea 9: banco de pruebas de terminal

**Archivos:** modificar `crates/cli/src/main.rs`, `README.md`.

**Uso:** `vault <create|list|search|add> <archivo> [texto]`.

- [x] Implementar sin librería de argumentos. Las contraseñas se piden con `rpassword` y **nunca** se aceptan como argumento, porque quedarían en el historial de la terminal. No hay orden para mostrarlas.
- [x] Comprobar a mano: crear una bóveda de prueba, añadir, listar, buscar, fallar la contraseña, y cambiar un byte del archivo para ver cómo se rechaza.
- [x] Documentar en el README los comandos y el aviso de usar solo datos de prueba.
- [x] Commit: `feat: add terminal test bench`.

## Terminado cuando

- Pasan todas las pruebas y revisiones automáticas.
- Has creado, abierto y atacado una bóveda de prueba desde la terminal.
- Puedes explicar con tus palabras qué hacen el salt, el nonce y el sello. Lo anotamos en `docs/learned.md`.
