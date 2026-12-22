# Bóveda: diseño

Fecha: 2026-12-21 · Estado: **aprobado**

## 1. Para qué

Gestor de contraseñas local con dos fines: **entender cómo funciona uno por dentro** y **usarlo a nivel personal**.

**Uso:** el usuario decide qué guarda. La recomendación es usarla junto a Bitwarden, con cuentas de poca importancia, porque nadie externo habrá auditado este código.

**Condición de entrada: se recomiendan solo datos de prueba hasta que** (la aplicación avisa, no lo impide)
1. pasen todas las pruebas de la sección 9;
2. termine la fase «Rómpela» sin fallos graves abiertos;
3. se haya recuperado de verdad la bóveda desde una copia de seguridad;
4. la revisión de librerías no muestre fallos conocidos sin resolver.

**Objetivos**
- Entender cada pieza: qué hace, por qué está y qué ataque evita.
- Una ventana clara y fácil de usar.
- Un esqueleto de código legible, en el que se pueda añadir sin reescribir.

**Fuera de alcance:** autocompletado, sincronización, móvil y conexión con Contraseñas de iCloud.

**Sería un fracaso** que funcionara pero no pudieras explicar por qué es seguro, que guardara claves reales antes de cumplir la condición de entrada, o que perder el PC significara perder la bóveda.

**Reparto del trabajo:** el asistente escribe la estructura y el Rust más enredado. Tú escribes piezas pequeñas y clave (marcadas con ✍️) y luego intentas romperlas. Nivel de Rust de partida: muy bajo.

## 2. Enfoques considerados

| Enfoque | A favor | En contra |
|---|---|---|
| **1. Motor en Rust, luego ventana con Tauri (elegido)** | Se aprende una cosa cada vez; el motor se prueba solo | Se tarda más en ver la ventana |
| 2. Rust y Tauri desde el primer día | Resultados visibles enseguida | Tres temas nuevos a la vez |
| 3. TypeScript con Bun y React | Más fácil; parecido al launcher | JavaScript no permite borrar textos de memoria de forma fiable |

## 3. Modelo de amenazas

**Protege de:**
- Alguien que copia o roba el archivo: sin la contraseña maestra no puede leerlo, y probar contraseñas le sale caro.
- Alguien que modifica el archivo: se detecta al abrirlo.
- Un corte a mitad de guardado: queda la versión anterior o la nueva, no una mezcla.
- La pérdida o avería del PC, si la copia de seguridad está al día y recuerdas la contraseña maestra.
- Copias accidentales en el historial del portapapeles o en los logs.

**No protege de:**
- Malware ejecutándose con tu usuario: puede leer el teclado, la pantalla, la memoria o el portapapeles.
- Una contraseña maestra débil. Argon2id encarece cada intento, pero no salva a `123456`.
- Olvidar la contraseña maestra: no hay recuperación.
- Alguien que cambia el archivo por una **copia antigua válida**: se abrirá sin avisar.
- Quien tenga una copia antigua **y** la contraseña maestra de entonces: cambiarla no afecta a las copias ya hechas.
- Con Windows Hello activado: alguien que use tu sesión de Windows y sepa tu PIN. Además, un programa malicioso en tu sesión podría provocar la petición del PIN y aprovechar que la aceptes.
- Que se sepa que existe la bóveda, su tamaño aproximado y cuándo cambió.
- Restos de secretos que Windows escriba en disco al paginar memoria o hibernar.

## 4. Estructura

```
vault/
├─ Cargo.toml               agrupa los proyectos de Rust y fija versiones
├─ crates/
│  ├─ core/                 EL MOTOR: no sabe nada de ventanas
│  │  ├─ src/
│  │  │  ├─ lib.rs          la única puerta de entrada
│  │  │  ├─ error.rs        errores, sin datos secretos
│  │  │  ├─ secret.rs       textos y llaves que se borran solos
│  │  │  ├─ random.rs       números aleatorios del sistema
│  │  │  ├─ kdf.rs       ✍️ contraseña → llave (Argon2id)
│  │  │  ├─ cipher.rs    ✍️ cerrar y abrir la caja
│  │  │  ├─ format.rs       bytes del archivo ↔ datos
│  │  │  ├─ entry.rs        qué es una entrada
│  │  │  ├─ storage.rs      guardar sin corromper
│  │  │  ├─ backup.rs       copias de seguridad y recuperación
│  │  │  ├─ generator.rs    contraseñas aleatorias
│  │  │  └─ vault.rs     ✍️ une todo: crear, abrir, añadir, buscar
│  │  └─ tests/             ataques al archivo
│  ├─ hello-window/         liga el diálogo de Windows a la ventana
│  ├─ session-events/       avisa de Win+L y de la suspensión
│  └─ cli/                  banco de pruebas de terminal, mínimo
├─ apps/desktop/
│  ├─ src/                  React: features/, components/, lib/
│  └─ src-tauri/src/        comandos, portapapeles, bloqueo, Windows Hello
└─ docs/
```

Reglas que la mantienen legible:
- **Las dependencias van en un solo sentido:** ventana y terminal → motor. Nunca al revés.
- **Un archivo, una responsabilidad.** Solo `kdf.rs` conoce Argon2id; solo `cipher.rs` conoce XChaCha20-Poly1305.
- **No se crean carpetas «por si acaso».** Cada pieza aparece cuando se usa.
- Nombres de código, archivos, comandos y commits en inglés; interfaz, comentarios y contenido de los documentos en español.

**Librerías** (consultadas el 2026-12-21): `argon2` 0.6, `chacha20poly1305` 0.11, `zeroize` 1.9, `tempfile` 3.27, `arboard` 3.7, `rpassword` 7.5 y `tauri` 2. Para los datos, `serde` y `serde_json`.

## 5. Cifrado y formato del archivo

**Conceptos**
- **Salt:** número aleatorio, no secreto, propio de cada bóveda. Hace que dos bóvedas con la misma contraseña tengan llaves distintas e impide usar tablas precalculadas.
- **Nonce:** número que no debe repetirse con la misma llave. Si se repite, se pueden deducir relaciones entre los contenidos y falsificar datos. Se genera uno aleatorio **en cada guardado**; con 24 bytes, una repetición es prácticamente imposible.

| Posición | Bytes | Campo |
|---|---|---|
| 0 | 8 | Marca fija `VAULT001`, identifica el tipo de archivo |
| 8 | 2 | Versión del formato: 1 |
| 10 | 4 | Argon2id: memoria en KiB |
| 14 | 4 | Argon2id: pasadas |
| 18 | 4 | Argon2id: carriles |
| 22 | 16 | Identificador de la bóveda, al azar y fijo |
| 38 | 16 | Salt |
| 54 | 24 | Nonce |
| 78 | resto | Entradas en JSON, cifradas, más el sello de 16 bytes |

Los números se guardan en little-endian. Los primeros 78 bytes van a la vista porque hacen falta para abrir, pero **el sello también los cubre** (datos asociados): cambiar uno solo hace fallar la apertura.

**Parámetros de Argon2id:** 256 MiB, 3 pasadas, 4 carriles, llave de 32 bytes. Parte de la segunda opción recomendada por RFC 9106 (64 MiB, 3 pasadas, 4 carriles) y supera el mínimo de OWASP (19 MiB, 2 pasadas, 1 carril). Medido en tu PC: con 64 MiB tardaba solo 0,07 s, así que se subió la memoria hasta unos 0,3 s.

**Límites al leer.** Los parámetros se leen *antes* de poder comprobar el sello, así que no son de fiar. Se rechaza todo lo que salga de: memoria de 19 MiB a 1 GiB, 2 a 10 pasadas, 1 a 8 carriles y archivo de hasta 16 MiB. Evita que un archivo manipulado agote la memoria del PC.

**Errores al abrir.** «Contraseña incorrecta o archivo dañado» es un único mensaje: el cifrado no permite distinguirlos. Sí se distinguen antes «no es una bóveda», «versión no compatible» y «archivo incompleto» si no llega al tamaño mínimo.

**Tildes y eñes.** Una misma letra puede codificarse de dos formas. La contraseña maestra se normaliza (Unicode NFC) antes de derivar la llave, para que `ñ` sea siempre la misma. Los espacios se respetan.

**Cambio de contraseña maestra.** Pide la actual, genera un salt nuevo, deriva otra llave y vuelve a cifrar todo. Después también se renueva `.bak`, para que no quede en el PC una copia que abra con la contraseña anterior.

**Compatibilidad.** Toda versión futura deberá abrir los formatos anteriores. Se guarda una bóveda de ejemplo de cada versión, con datos ficticios, y las pruebas la abren siempre. Un formato más nuevo que la aplicación se rechaza sin tocar el archivo.

**Generador.** Usa el generador aleatorio del sistema, sin favorecer ningún carácter. Por defecto, 20 caracteres.

## 6. Secretos

**Memoria**
- La contraseña maestra se descarta tras derivar la llave. La llave y las entradas viven en Rust mientras la bóveda está abierta y se sobrescriben al bloquear.
- Los tipos secretos no se pueden imprimir: al intentarlo muestran `[OCULTO]`.
- La lista que recibe la ventana **no incluye contraseñas**. «Copiar» ocurre entero en Rust; una contraseña solo llega a la ventana si pulsas 👁 o la editas.
- **Límite conocido:** lo que escribes en la ventana pasa por JavaScript, que no permite borrarlo con garantías. Vaciar los campos reduce la exposición, no la elimina. Tampoco se garantiza que las librerías no dejen copias temporales.

**Portapapeles**
- Se copia con la marca de Windows que excluye el dato del historial y de la sincronización (`arboard`, `exclude_from_monitoring`).
- Se borra a los 30 segundos y al cerrar, **solo si sigue siendo lo que copiamos**, para no borrar algo tuyo.
- Límite: durante ese tiempo otros programas pueden leerlo, y si la aplicación muere de golpe no se borra.

**Logs:** no se registran contraseñas, llaves, entradas, búsquedas ni contenido del archivo. Los errores dicen qué falló, no con qué datos.

**Bloqueo:** manual y automático tras un rato sin actividad: 5 minutos, o entre 1 y 60 si se cambia en Ajustes. No existe «nunca», y un valor raro en `settings.json` cuenta como 5.

### Windows Hello (PIN, huella o cara)

Es un atajo opcional, desactivado por defecto. La contraseña maestra sigue siendo la única llave que sirve en otro PC, para las copias o si se restablece el PIN.

- **Activar:** exige la contraseña maestra. Windows Hello firma un dato aleatorio con una llave que la aplicación nunca ve; de esa firma se deriva la llave que cifra la llave de la bóveda. El resultado va en `personal.hello`, junto a la bóveda.
- **No basta con preguntar «¿es el usuario?».** Esa respuesta no cifra nada y un programa manipulado podría ignorarla.
- El mismo dato produce siempre la misma firma, porque Windows Hello usa RSA con PKCS#1. Si algún día dejara de ser así, el atajo fallaría y pediría la contraseña maestra; no pondría en riesgo los datos.
- `personal.hello` **nunca se copia** a la carpeta de copias.
- **El diálogo es de Windows** y no se puede dibujar dentro de la aplicación: así ninguna aplicación ve el PIN. Sí queda ligado a la ventana y centrado sobre ella. Las dos llamadas que lo permiten necesitan `unsafe`; están solas en `crates/hello-window`. Solo ese crate y `crates/session-events` pueden usarlo.
- **Se pide solo** al arrancar la aplicación y al volver a su ventana después de un bloqueo. Nunca justo al bloquear ni con la ventana en segundo plano, y una sola vez: si se cancela, queda el botón. A cambio, el diálogo de Windows aparece sin haber pulsado nada; solo hay que aceptarlo si se acaba de abrir la aplicación o de volver a ella.
- **La contraseña maestra se pide** cada 14 días (7, 14 o 30 en Ajustes), si el reloj del PC ha retrocedido, si Windows Hello falla, y para cambiar la contraseña maestra, recuperar una copia o cambiar estos ajustes.
- Ese plazo ayuda a no olvidarla y es una regla de la aplicación, no una barrera criptográfica: quien pueda manipular el programa podría saltársela.
- Al cambiar la contraseña maestra o recuperar una copia, `personal.hello` se borra y hay que activarlo de nuevo.

**Ventana:** sin contenido remoto, con una política de contenido (CSP) estricta y solo los permisos de Tauri necesarios.

## 7. Guardar sin corromper

Archivo por defecto: `%USERPROFILE%\Vault\personal.vault`. Se evita Documentos porque OneDrive puede estar sincronizándolo.

1. Cifrar todo en memoria con un nonce nuevo.
2. Escribirlo en un archivo temporal **de la misma carpeta**.
3. Forzar su escritura física en disco.
4. Releerlo y comprobar que se puede abrir.
5. Copiar la versión actual a `.bak`.
6. Sustituir el archivo original por el temporal en una sola operación.

Si algo falla antes del paso 6, el original sigue intacto. La sustitución es atómica en Windows por lo general, aunque no está garantizada en todos los casos; por eso existe `.bak`, que también está cifrado. Se recupera desde la ventana, eligiéndolo como si fuera una copia. Al crear o recuperar una bóveda, un `.bak` existente se aparta con otro nombre en vez de sobrescribirlo.

- Si el guardado falla, el cambio no se da por hecho y la ventana lo dice.
- Crear una bóveda nunca sobrescribe un archivo existente.
- Un archivo de bloqueo impide que dos copias de la aplicación se pisen los cambios.

### Copia de seguridad en iCloud Drive

La bóveda principal sigue en el disco local. A una carpeta que tú eliges, por ejemplo dentro de iCloud Drive, solo van **copias ya cifradas** y en un único sentido: PC → carpeta. No es sincronización.

- Para el programa es una carpeta normal: no usa tu cuenta de Apple ni se conecta a internet. La subida la hace iCloud para Windows.
- **Carpeta propuesta:** el diálogo se abre en `Coffret` dentro de iCloud Drive; si no hay, en OneDrive, pero solo con una cuenta iniciada; si no, en Documentos. Se puede elegir cualquier otra. Si queda en el mismo disco que la bóveda, Ajustes lo avisa.
- Tras cada guardado correcto se crea una copia con fecha y hora. Se conservan las 10 últimas **de cada bóveda** y, además, la última de cada uno de los 30 días más recientes con copias: así, muchos cambios seguidos no borran la de ayer. El nombre lleva parte de su identificador, así que nunca se borran archivos ajenos ni copias de otra bóveda que use la misma carpeta.
- Si la copia falla, el guardado local sigue siendo válido y la ventana avisa. Siempre se ve la fecha de la última copia.
- El programa confirma que la copia está bien escrita **en la carpeta**, no que haya llegado a iCloud. Eso se comprueba en iCloud.
- **Recuperar:** eliges una copia, escribes su contraseña maestra, ves la fecha y cuántas entradas tiene, y confirmas. La bóveda actual se conserva antes de sustituirla.
- Al cambiar la contraseña maestra se ofrece borrar las copias anteriores, después de crear una nueva, y también las bóvedas apartadas al recuperar (`before-restore-*.vault`) que se abren con una contraseña anterior. Siempre se confirma, porque pueden tener entradas que ya no están en otro sitio. iCloud puede conservar un tiempo lo borrado.
- Conviene copiar de vez en cuando la bóveda a un USB que quede desconectado: un borrado en iCloud Drive se propaga a todos los dispositivos.

**Por qué es aceptable subirla:** quien acceda a tu iCloud solo obtiene el archivo cifrado. Pero podrá probar contraseñas sin límite en su equipo, así que la contraseña maestra debe ser larga, única y distinta de la de Apple.

## 8. Ventana

- **Primera vez:** crear la contraseña maestra, repetirla y ver dos avisos: si la olvidas no hay recuperación, y solo datos de prueba hasta cumplir la condición de entrada. Mínimo 12 caracteres; se recomienda una frase de cinco o más palabras al azar.
- **Bloqueada:** un campo y un botón. Mientras deriva la llave se ve que está trabajando y la ventana no se congela.
- **Abierta:** buscador, lista y detalle con copiar, mostrar, editar y borrar (con confirmación). Al copiar se ve la cuenta atrás.
- **Ajustes:** Windows Hello y su plazo, carpeta de copias, recuperar una copia y cambiar la contraseña maestra.
- Una entrada tiene nombre, usuario, contraseña, web y notas. El nombre y la contraseña son obligatorios. Se busca en nombre, usuario y web, sin distinguir mayúsculas.
- Se puede usar entera con el teclado. Los errores explican qué hacer después.

**Aspecto:** una ventana de cristal sin la barra de Windows. El sistema desenfoca lo que hay detrás (acrílico) y la aplicación solo lo tiñe. A la izquierda, un panel con buscador, lista, ajustes, bloqueo y añadir. A la derecha, la entrada o los ajustes. El símbolo es la rueda de una caja fuerte, que gira al abrir. La paleta es Grafito, en oscuro y en claro: neutros y un solo acento; el ámbar y el rojo quedan para avisos y errores. Los colores y medidas están en `styles/tokens.css`; el tinte está medido para que el texto se lea incluso sobre un fondo blanco (contraste de al menos 4,5).

**Preferencias:** tema (oscuro, claro o el de Windows), color de acento e idioma. Se guardan en `settings.json`, porque no son secretas.

- **Añadir un idioma:** copiar `lib/i18n/en.ts`, traducirlo y apuntarlo en `lib/i18n/languages.ts`. TypeScript no compila si falta algún texto. Rust solo envía códigos de error, así que no hay que tocarlo.
- **Añadir un color preparado:** `lib/accent.ts` y su nombre en cada idioma. Del color elegido se usan el tono y la viveza; la claridad se fija en `tokens.css` para que siempre se lea. Tiñe toda la ventana, no solo los botones.
- **Añadir un tema:** otro bloque `[data-theme]` en `tokens.css`, mostrarlo desde `lib/theme.ts` y sumarlo a `Theme` en `settings.rs`, que decide si el cristal de Windows es claro u oscuro.

**Barra propia:** `WindowBar` dibuja minimizar, maximizar y cerrar, y permite arrastrar. Por eso la ventana tiene seis permisos más, todos sobre sí misma y ninguno sobre archivos o datos.

**Librerías:** Base UI (diálogos y deslizador accesibles, sin estilo), Motion (animaciones), Lucide (iconos) y Geist (letra, incluida en la aplicación: no se descarga nada). Se descartaron shadcn/ui y HeroUI porque obligan a usar Tailwind.

**Animaciones:** todas usan los tiempos de `lib/motion.ts` y se desactivan si Windows tiene reducido el movimiento. Dos reglas de seguridad:
- Lo secreto puede aparecer con animación, pero al ocultarlo o bloquear **desaparece en el acto**.
- No se usan `popLayout` ni `AnimateView` de Motion, porque insertan estilos que la CSP bloquea. La CSP no se rebaja por el diseño.

### Importar y abrir la web

- **Importar:** `import.rs` reconoce las columnas por su nombre, así que sirve el CSV de varios programas. Primero se ve cuántas entradas hay y luego se confirma. Entran todas o ninguna, y repetir la importación no duplica nada.
- **El CSV no va cifrado.** La aplicación recuerda borrarlo, pero no lo borra: es un archivo del usuario. Rust lo lee entero y la ventana solo recibe números.
- **Abrir la web:** solo `http` y `https`. Windows abriría cualquier otra cosa, incluidos programas, y una entrada importada puede traer lo que sea. La ventana pide abrir la entrada por su número, no una dirección.

### Contraseñas por revisar

`review.rs` señala las repetidas y las fáciles de adivinar: menos de 12 caracteres, o que se quedan en poco al contar como una sola pieza cada palabra común, dato de la entrada o secuencia. La ventana recibe qué entradas son y por qué, nunca las contraseñas.

- **Es una regla sencilla,** no una medida exacta: no detecta todas las malas ni consulta filtraciones, porque eso exige internet.
- **No se usa `zxcvbn`,** más preciso, porque deja en la memoria copias de las contraseñas que no se pueden borrar al bloquear.
- **Aconseja, no obliga:** una débil se puede guardar igual. Hay casos sin remedio, como un PIN de 4 cifras.

### Instalador

Lo crea Tauri con NSIS, solo para el usuario actual, así que no pide permisos de administrador. Desinstalar quita el programa, sus accesos y el arranque con Windows. La bóveda está en `Vault`, fuera de las carpetas que toca. `.github/test-installer.ps1` lo comprueba antes de publicar cada versión.

### Segundo plano y búsqueda rápida

Las tres opciones vienen desactivadas y se activan en Ajustes.

- **Segundo plano:** cerrar oculta la ventana y deja un icono junto al reloj. La bóveda se bloquea igual: estar oculta no la mantiene abierta.
- **Al dejar el equipo** se bloquea en el acto, sea cual sea el plazo: Win+L, cambio de usuario o suspensión. Si Windows no dejara escuchar esos avisos, queda el bloqueo por inactividad.
- **El plazo es estricto:** una vez vencido, la bóveda no se puede usar ni alargar moviendo el ratón, aunque la revisión, cada 5 segundos, aún no la haya cerrado.
- **Arrancar con Windows:** se apunta en el registro del usuario (`Run`), no en nuestros ajustes, porque también se puede quitar desde el Administrador de tareas. Con el segundo plano activado arranca oculta y bloqueada. Si se mueve el programa de carpeta, hay que activarlo de nuevo.
- **Búsqueda rápida:** una segunda ventana (`quick`) que se abre con un atajo desde cualquier programa. Si está bloqueada pide Windows Hello o la contraseña maestra; si no, va directa a buscar. Copiar la cierra y devuelve el foco al programa anterior, listo para pegar.
- **No ve contraseñas:** solo pide copiar una, y Rust la lleva al portapapeles. Al ocultarse vacía la búsqueda y los resultados.
- **Se quita al perder el foco,** salvo mientras Windows Hello está preguntando.
- **El atajo exige dos teclas de Ctrl, Alt, Mayús y Windows,** porque Windows se lo quita a los demás programas: uno como Ctrl+C dejaría de copiar en todos.

**Límite:** con la bóveda abierta, cualquiera que use tu sesión de Windows puede buscar y copiar sin que se le pida nada. Es lo mismo que con la ventana principal abierta. Para evitarlo, bloquea antes de levantarte.

## 9. Pruebas

| Prueba | Debe ocurrir |
|---|---|
| Crear, guardar, cerrar y abrir | Vuelven los mismos datos |
| Contraseña incorrecta | No abre |
| Cambiar cualquier byte, incluida la cabecera | No abre |
| Cortar el archivo en cualquier punto | Error limpio, sin cierre inesperado |
| Parámetros absurdos en la cabecera | Rechazo antes de reservar memoria |
| Guardar 1000 veces lo mismo | 1000 nonces distintos |
| Dos bóvedas con igual contraseña | Salt y llave distintos |
| Fallo provocado en cada paso del guardado | El original sigue abriendo |
| Cambiar la contraseña maestra | Abre con la nueva; ni la bóveda ni `.bak` abren con la anterior |
| Recuperar desde una copia | Vuelven los mismos datos |
| Carpeta de copias no disponible | Se guarda en local y avisa |
| Más de 10 copias | Se borran solo las nuestras más antiguas |
| Abrir la bóveda de ejemplo de cada versión | Se abre |
| Windows Hello: plazo vencido, reloj atrasado o PIN restablecido | Pide la contraseña maestra |
| Windows Hello: `personal.hello` manipulado | No abre; pide la contraseña maestra |
| Contraseña maestra con `ñ` codificada de dos formas | Abre con ambas |
| Imprimir un tipo secreto | Aparece `[OCULTO]` |
| Buscar en el archivo un texto guardado | No aparece |
| Argon2id y XChaCha20-Poly1305 con vectores publicados | Coinciden con el resultado oficial |

| Revisar 500 contraseñas del generador | Ninguna sale como débil |
| Importar dos veces el mismo archivo | No se duplica nada |
| Abrir una web que no es `http` ni `https` | No se abre |

Las de la interfaz están en `apps/desktop/e2e`: manejan la aplicación de verdad con una bóveda temporal. No abren el diálogo de Windows Hello, el selector de archivos ni el navegador, y no tocan el portapapeles; eso se comprueba a mano.

La prueba de nonces detecta errores como un nonce fijo; no demuestra matemáticamente que nunca se repita. De eso se encargan su tamaño y el generador aleatorio del sistema.

## 10. Fases

Cada fase termina con algo que funciona, sus pruebas y una explicación.

1. **Esqueleto:** proyecto, errores, secretos y comprobaciones automáticas de formato y estilo.
2. **Criptografía ✍️:** contraseña → llave, cerrar y abrir.
3. **Archivo:** formato, compatibilidad y guardado seguro.
4. **Bóveda ✍️:** entradas, búsqueda, generador, cambio de contraseña maestra y banco de pruebas de terminal.
5. **Ventana:** bocetos, pantallas y conexión con el motor.
6. **Protecciones de uso:** portapapeles, bloqueo automático y Windows Hello.
7. **Copias:** carpeta de iCloud Drive y recuperación.
8. **Rómpela ✍️:** atacas tu propia bóveda y anotas qué aguanta y qué no.
9. **Puerta de entrada:** revisión de librerías (`cargo audit` y `bun audit`), recuperación real y repaso de la condición de entrada. La revisión se repite antes de cada actualización.

## 11. Decisiones del asistente, revisables

Carpeta `vault` junto a tus otros proyectos; editar y borrar entradas, que no estaban en la propuesta inicial; 30 segundos de portapapeles; bloqueo a los 5 minutos; mínimo de 12 caracteres; copia `.bak`; contraseñas fuera de la lista; una copia de seguridad por guardado y 10 conservadas; 20 caracteres en el generador; contraseña maestra cada 14 días con Windows Hello.

## Fuentes

- [OWASP: Password Storage](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html)
- [RFC 9106: Argon2](https://www.rfc-editor.org/rfc/rfc9106.html)
- [Crate argon2](https://docs.rs/argon2/0.6.0/argon2/) · [Crate chacha20poly1305](https://docs.rs/chacha20poly1305/0.11.0/chacha20poly1305/) · [Crate tempfile](https://docs.rs/tempfile/3.27.0/tempfile/struct.NamedTempFile.html)
- [Formatos del portapapeles de Windows](https://learn.microsoft.com/windows/win32/dataxchg/clipboard-formats)
- [Windows Hello para desarrolladores](https://learn.microsoft.com/windows/apps/develop/security/windows-hello) · [Cómo lo usa KeePassXC](https://github.com/keepassxreboot/keepassxc/blob/develop/src/quickunlock/WindowsHello.cpp)
- [CSP en Tauri](https://v2.tauri.app/security/csp/)
