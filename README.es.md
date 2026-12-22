<div align="center">

<img src="apps/desktop/src-tauri/icons/icon.svg" width="88" alt="">

# Coffret

Un gestor de contraseñas pequeño y local para Windows.<br>
Sin nube, sin cuentas y sin peticiones a internet.

[English](README.md) · **Español**

<img src="docs/images/dark.png" width="820" alt="Coffret con la lista de entradas y los datos de una de ellas">

</div>

> [!WARNING]
> Es un proyecto para aprender y nadie lo ha auditado. Pruébalo primero con datos inventados y completa
> [estas comprobaciones](#antes-de-guardar-contraseñas-reales) antes de confiarle nada real.

## Qué hace

- **Guarda todo en un solo archivo cifrado** en tu equipo.
- **Se abre con Windows Hello** (PIN, huella o cara). Aun así, pide la contraseña maestra cada 7, 14 o 30 días, para que no se te olvide.
- **Busca desde cualquier programa:** pulsa el atajo que elijas, escribe, dale a Intro y pega. Al cerrarla puede seguir en marcha junto al reloj, y también arrancar con Windows.
- **Se bloquea sola** al bloquear o suspender Windows y si no la usas, entre 1 minuto y 1 hora (5 minutos si no lo cambias), y oculta todo lo que había en pantalla.
- **Borra el portapapeles** 30 segundos después de copiar una contraseña y la deja fuera del historial de Windows.
- **Hace copias cifradas** después de cada cambio, en la carpeta que elijas. Propone iCloud Drive u OneDrive si los usas, y conserva las 10 últimas y una por día durante 30 días.
- **Importa tus contraseñas** desde un CSV exportado de Chrome, Edge, Firefox, Bitwarden, 1Password o Apple.
- **Avisa de las contraseñas débiles o repetidas,** sin enviarlas a ningún sitio.
- **Genera contraseñas** de 12 a 64 caracteres.
- **Tiene el aspecto que quieras:** oscuro o claro, de cualquier color, en español o en inglés.

<p align="center">
  <img src="docs/images/light.png" width="32%" alt="Tema claro en azul">
  <img src="docs/images/green.png" width="32%" alt="Tema oscuro en verde">
  <img src="docs/images/locked.png" width="32%" alt="Pantalla de bloqueo en violeta">
</p>

<p align="center">
  <img src="docs/images/quick.png" width="480" alt="Búsqueda rápida con tres resultados y sus atajos de teclado">
</p>

## Descargarlo

Baja `Coffret-setup.exe` de la [última versión](https://github.com/keevsz/coffret/releases/latest) y ábrelo. Instala Coffret para tu usuario, sin permisos de administrador, y la añade al menú Inicio. Para actualizar, abre el instalador nuevo. Desinstalar nunca toca tu bóveda. Necesitas Windows 11.

Si prefieres no instalar nada, `Coffret.exe` es la misma aplicación en un solo archivo.

Windows avisará de que el editor es desconocido, porque no está firmado con un certificado de pago. Lo compila GitHub a partir de este código, y cada versión incluye su SHA-256 para comprobar la descarga. También puedes compilarlo tú.

## Seguridad

| | |
|---|---|
| **De contraseña maestra a llave** | Argon2id con 256 MiB de memoria, 3 pasadas y 4 carriles |
| **Cifrado** | XChaCha20-Poly1305, con un nonce aleatorio nuevo en cada guardado |
| **Manipulación** | Si cambia un solo byte del archivo, cabecera incluida, no se abre |
| **Guardado** | Un corte de luz deja la versión anterior o la nueva, nunca una mezcla |
| **Memoria** | Las llaves y las entradas viven en Rust y se borran al bloquear |

La criptografía es de las librerías [RustCrypto](https://github.com/RustCrypto); nada está hecho a mano.

**De qué no puede protegerte:**

- De un malware en tu usuario de Windows, que puede leer el teclado, la pantalla o la memoria.
- De una contraseña maestra débil.
- De olvidar la contraseña maestra. No hay forma de recuperarla.
- De que alguien cambie el archivo por una copia antigua válida: se abre sin avisar.

El modelo de amenazas completo y el formato del archivo están en el [documento de diseño](docs/design.md).

## Compilarlo

Necesitas Windows 11, [Rust](https://rustup.rs) 1.90 o posterior con las herramientas de C++ de Visual Studio, y [Bun](https://bun.sh).

```powershell
cd apps/desktop
bun install
bun run tauri build --no-bundle
```

La aplicación queda en `target/release/Coffret.exe`. Sin `--no-bundle` también crea el instalador, en `target/release/bundle/nsis`.

## Tus archivos

Todo está en `%USERPROFILE%\Vault`. `vault` («bóveda») es el nombre interno del proyecto.

| Archivo | Qué es |
|---|---|
| `personal.vault` | La bóveda, cifrada |
| `personal.vault.bak` | La versión anterior, también cifrada |
| `personal.hello` | El acceso con Windows Hello; solo sirve en este PC |
| `settings.json` | Carpeta de copias, aspecto, idioma y atajo |
| `before-restore-*.vault` | La bóveda que había antes de recuperar una copia |

Si `personal.vault` se daña, elige **Recuperar desde una copia** y abre `personal.vault.bak`.

### Antes de guardar contraseñas reales

- [ ] Crear una bóveda con datos inventados y usarla unos días.
- [ ] Activar Windows Hello, cerrar la aplicación y volver a entrar.
- [ ] Elegir una carpeta de copias y comprobar que aparece una copia. Si usas iCloud, mira también que se haya subido.
- [ ] Recuperar esa copia de verdad.
- [ ] Guardar la contraseña maestra en papel, en un sitio seguro.

## Cómo está organizado

El motor no sabe nada de ventanas, así que se puede leer y probar por separado.

| Carpeta | Qué contiene |
|---|---|
| `crates/core` | El motor: cifrado, formato del archivo, guardado y copias |
| `crates/hello-window` | Liga el diálogo de Windows Hello a la ventana |
| `crates/cli` | Banco de pruebas de terminal |
| `apps/desktop/src` | La interfaz, en React y TypeScript |
| `apps/desktop/src-tauri` | Lo que une la interfaz con el motor y con Windows, con Tauri |
| `docs` | [Diseño](docs/design.md), [cómo funciona](docs/learned.md) y [contrato de la ventana](docs/desktop-api.md) |

## Desarrollo

Para abrir la aplicación sin tocar tu bóveda:

```powershell
$env:VAULT_DEV_DIR = "$env:TEMP\vault-dev"
cd apps/desktop
bun run tauri dev
```

Pruebas y comprobaciones:

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

La interfaz tiene sus propias pruebas. Abren la aplicación de verdad con una bóveda vacía y temporal. Tardan unos tres minutos y pulsan teclas reales, así que no toques el equipo mientras tanto:

```powershell
cd apps/desktop
bun run test:build
bun run test:app
```

**Publicar una versión:** escribe `docs/releases/v0.2.0.md`, cambia la versión en `Cargo.toml` y `package.json`, y sube la etiqueta `v0.2.0`. GitHub la compila, prueba el instalador y la publica. Para ensayar sin publicar, sube antes una rama `release/0.2.0`.

Antes de actualizar librerías, busca fallos conocidos con `bun audit` y [`cargo audit`](https://crates.io/crates/cargo-audit).

**Añadir un idioma:** copia `apps/desktop/src/lib/i18n/en.ts`, tradúcelo y apúntalo en `languages.ts`. El proyecto no compila si falta algún texto.

## Licencia

[MIT](LICENSE)
