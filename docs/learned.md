# Cómo funciona la aplicación por dentro

Una guía para entender el proyecto sin saber criptografía ni Rust. Cada apartado indica qué archivo abrir.

## El recorrido completo

```
contraseña maestra ──Argon2id──► llave ──XChaCha20-Poly1305──► archivo cifrado
        + salt                    + nonce nuevo en cada guardado
```

Al abrir se hace el camino inverso. Si el sello no coincide, no se abre nada.

## Las seis ideas

### 1. Una contraseña no es una llave
Las personas elegimos contraseñas adivinables. **Argon2id** las convierte en una llave gastando 256 MiB de memoria y unos 0,3 segundos. A ti te cuesta una vez; a quien pruebe un millón de contraseñas, un millón de veces.

→ `crates/core/src/kdf.rs`

### 2. El salt evita que se repita el trabajo
Es un número al azar, distinto en cada bóveda, y no es secreto. Sin él, dos bóvedas con la misma contraseña tendrían la misma llave, y alguien podría preparar de antemano una tabla de llaves para atacar a todo el mundo a la vez.

→ prueba `password_and_salt_both_change_the_key`

### 3. El nonce no se puede repetir
Es otro número al azar, nuevo en **cada guardado**. Si dos cajas usan la misma llave y el mismo nonce, combinarlas revela su contenido. La prueba `reusing_a_nonce_leaks_the_content` lo demuestra: conociendo un texto, recupera el otro **sin la llave**.

Por eso `format.rs` genera el nonce y nadie de fuera puede elegirlo.

→ `crates/core/src/cipher.rs`

### 4. Cifrar no basta: hace falta un sello
Cifrar impide leer, pero no cambiar. **Poly1305** añade un sello de 16 bytes que solo se puede calcular con la llave. También cubre la cabecera, que va a la vista. La prueba `changing_any_byte_prevents_opening` cambia cada byte del archivo, uno a uno, y ninguno pasa.

→ `crates/core/src/format.rs`

### 5. Guardar también es seguridad
Escribir encima del archivo es peligroso: un corte de luz a mitad lo dejaría roto. Se prepara un archivo aparte, se comprueba que abre y solo entonces se intercambia. `a_failure_at_any_step_leaves_the_original` provoca un fallo en cada paso.

→ `crates/core/src/storage.rs`

### 6. Preguntar «¿eres tú?» no es proteger
Si Windows Hello solo respondiera «sí», bastaría con modificar el programa para saltarse la pregunta. Aquí Windows **firma** un dato con una llave que la aplicación nunca ve, y de esa firma sale la llave que protege la de la bóveda. Sin PIN no hay firma, y sin firma no hay nada que abrir.

→ `crates/core/src/quick_unlock.rs`

## Leer el Rust del proyecto

| Verás | Significa |
|---|---|
| `Result<T, VaultError>` | Devuelve un `T` o un error; no se puede ignorar sin querer |
| `?` | Si hubo error, sal de la función y devuélvelo |
| `&dato` | Lo presto para leer; sigue siendo tuyo |
| `&mut dato` | Lo presto para modificar |
| `Option<T>` | Puede haber un `T` o nada (`None`) |
| `#[test]` | Una prueba; se ejecuta con `cargo test` |
| `Zeroizing<T>` | Un dato que se sobrescribe con ceros al dejar de usarse |

La idea clave de Rust aquí es la **propiedad**: cada dato tiene un solo dueño y se destruye cuando el dueño desaparece. Por eso bloquear es simplemente soltar la bóveda: la llave y las entradas se borran solas.

Orden recomendado para leer: `error.rs` → `secret.rs` → `kdf.rs` → `cipher.rs` → `format.rs` → `storage.rs` → `vault.rs`.

## Rómpela tú

Hazlo con una bóveda de prueba (`cargo run --release -p vault-cli -- create prueba.vault`).

1. **Cambia un byte** de `prueba.vault` con un editor hexadecimal. ¿Qué mensaje sale? ¿Por qué no puede decir cuál de los dos problemas es?
2. **Usa un salt fijo:** en `Vault::create`, cambia `let salt = random_bytes()?` por `let salt = [0; 16]`. ¿Qué prueba falla?
3. **Usa un nonce fijo:** en `format::encode`, cambia `random_bytes()?` por `[0; 24]`. ¿Qué prueba falla?
4. **Quita la cabecera del sello:** en `cipher.rs`, usa `aad: &[]` en `seal` y en `open`. ¿Qué pruebas lo detectan?
5. **Imprime un secreto** con `println!("{:?}", ...)`. ¿Qué aparece?

Para deshacer los cambios de los ejercicios 2 a 5, si no tienes otros sin guardar: `git restore crates`.

## Lo que la aplicación no puede hacer

- Protegerte de un malware en tu sesión de Windows.
- Recuperar una contraseña maestra olvidada.
- Avisarte de que alguien cambió el archivo por una copia antigua válida.
- Garantizar que no quede ningún resto en memoria: lo que escribes en la ventana pasa por JavaScript.
