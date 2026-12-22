# Vault

Gestor de contraseñas local, hecho para aprender cómo funciona uno por dentro.

> **En construcción.** Usa solo datos de prueba hasta cumplir la condición de
> entrada descrita en [docs/design.md](docs/design.md).

## Estructura

- `crates/core`: el motor, con toda la seguridad.
- `crates/cli`: banco de pruebas de terminal.
- `docs`: diseño y plan de trabajo.

## Comprobaciones

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Probar desde la terminal

```powershell
cargo run --release -p vault-cli -- create prueba.vault
cargo run --release -p vault-cli -- add prueba.vault
cargo run --release -p vault-cli -- search prueba.vault correo
```
