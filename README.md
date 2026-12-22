# Contraseñas

Gestor de contraseñas local para Windows, hecho para aprender cómo funciona uno por dentro.
Sin nube, sin cuentas y sin conexión a internet.

> Nadie externo ha auditado este código. Empieza con datos de prueba y completa
> [estas comprobaciones](#antes-de-guardar-claves-reales) antes de guardar claves reales.

## Usarlo

```powershell
cd apps/desktop
bun install
bun run tauri build --no-bundle
```

El programa queda en `target/release/Contraseñas.exe`. No tiene marca: `vault` («bóveda») solo es el nombre interno del código y de la carpeta de datos. Tus datos, en `%USERPROFILE%\Vault`:

| Archivo | Qué es |
|---|---|
| `personal.vault` | La bóveda, cifrada |
| `personal.vault.bak` | La versión anterior, también cifrada |
| `personal.hello` | El acceso con Windows Hello; solo sirve en este PC |
| `settings.json` | La carpeta de copias |
| `before-restore-*.vault` | La bóveda que había antes de recuperar una copia |

Si `personal.vault` se daña, elige «Recuperar desde una copia» y abre `personal.vault.bak`.

## Antes de guardar claves reales

- [ ] Crear una bóveda con datos ficticios y usarla unos días.
- [ ] Activar Windows Hello, cerrar la aplicación y volver a entrar.
- [ ] Elegir una carpeta de copias y comprobar en iCloud que la copia ha llegado.
- [ ] Recuperar esa copia de verdad.
- [ ] Guardar la contraseña maestra en papel, en un sitio seguro.

## Estructura

| Carpeta | Qué contiene |
|---|---|
| `crates/core` | El motor, con toda la seguridad |
| `crates/cli` | Banco de pruebas de terminal |
| `apps/desktop/src` | La ventana, en React |
| `apps/desktop/src-tauri` | Lo que une la ventana con el motor y con Windows |
| `docs` | [Diseño](docs/design.md), [cómo funciona](docs/learned.md) y [contrato de la ventana](docs/desktop-api.md) |

## Desarrollo

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Para abrir la aplicación en modo desarrollo sin tocar tu bóveda:

```powershell
$env:VAULT_DEV_DIR = "$env:TEMP\vault-dev"; cd apps/desktop; bun run tauri dev
```

Antes de actualizar librerías, busca fallos conocidos con `bun audit` y `cargo audit`
(se instala con `cargo install cargo-audit`).
