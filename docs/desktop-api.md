# Contrato entre la ventana y Rust

La ventana solo conoce estos comandos. Los argumentos van en camelCase.
Todo error llega como `{ code: string }`. El texto lo pone la ventana en el idioma elegido (`errors` en `lib/i18n/es.ts`).

## Tipos

```ts
type AppState = {
  exists: boolean;        // hay una bóveda creada
  locked: boolean;
  orphanBackup: string | null; // falta la bóveda, pero queda su .bak
  vaultPath: string;
  hello: { supported: boolean; enabled: boolean; masterDue: boolean; maxDays: 7 | 14 | 30 };
  backup: { folder: string | null; lastBackupMs: number | null; // solo las de esta bóveda
            sharesDisk: boolean;                                 // mismo disco que la bóveda, y no en una nube
            settingsDamaged: boolean };
  preferences: Preferences;
  autostart: boolean;           // arranca con Windows, según Windows
  shortcutFailed: boolean;      // otro programa tiene ya el atajo guardado
};
type Preferences = { theme: "dark" | "light" | "system"; language: string; // código, como "es"
                     accent: string | null;                    // "#rrggbb"; null = neutro
                     background: boolean;                      // seguir junto al reloj al cerrar
                     shortcut: string | null;                 // "Ctrl+Shift+Space"; null = sin búsqueda rápida
                     autolock: 1 | 5 | 15 | 30 | 60 };         // minutos sin usarla hasta bloquearse
type EntrySummary = { id: number; name: string; username: string; website: string };
type EntryDetail = EntrySummary & { notes: string };           // sin contraseña
type EntryDraft = { name: string; username: string; website: string; notes: string;
                    password: string | null };                 // null al editar = conservar
type SaveResult = { backupWarning: string | null };            // guardado bien, copia no: código del error
type BackupInfo = { path: string; fileName: string; createdMs: number };
type PasswordIssue = { id: number; weakness: "short" | "predictable" | null;
                       repeated: number; repeatedIn: string[] }; // cuántas otras la usan y hasta 3 nombres
type ImportPreview = { new: number; repeated: number; skipped: number }; // skipped: sin contraseña
type BackupPreview = { entries: number; createdMs: number | null };
```

## Comandos

| Comando | Argumentos | Devuelve |
|---|---|---|
| `get_state` | | `AppState` |
| `create_vault` | `master` | `SaveResult`; queda abierta |
| `unlock` | `master` | |
| `unlock_with_hello` | | |
| `lock` | | |
| `list_entries` | `query` | `EntrySummary[]`; vacío = todas |
| `get_entry` | `id` | `EntryDetail` |
| `reveal_password` | `id` | `string` |
| `add_entry` | `draft` | `SaveResult & { id: number }` |
| `update_entry` | `id, draft` | `SaveResult` |
| `remove_entry` | `id` | `SaveResult` |
| `generate_password` | `length` (12 a 128) | `string` |
| `copy_field` | `id, field: "password" \| "username"` | `{ clearsInSeconds: number }` |
| `password_issues` | | `PasswordIssue[]`, solo las que conviene cambiar |
| `open_website` | `id` | la abre en el navegador; `website_invalid` |
| `choose_import_file` | `title` | `string \| null` |
| `preview_import` | `source` | `ImportPreview`; `not_a_password_list` |
| `import_entries` | `source` | `SaveResult & { added: number }` |
| `change_master` | `current, newMaster` | `SaveResult & { stalePreviousVersion: boolean; staleAsides: number }`; desactiva Windows Hello. `staleAsides`: bóvedas apartadas que se abren con una contraseña anterior |
| `delete_stale_asides` | | las borra; `number` de borradas |
| `enable_hello` | `master, maxDays` | abre el diálogo de Windows |
| `disable_hello` | | |
| `set_hello_days` | `master, maxDays` | |
| `choose_backup_folder` | `title` | `string \| null` (null = cancelado); se abre en la carpeta propuesta |
| `clear_backup_folder` | | |
| `backup_now` | | `number`, fecha en ms |
| `list_backups` | | `BackupInfo[]`, la más reciente primero |
| `choose_backup_file` | `title` | `string \| null` |
| `preview_backup` | `source, master` | `BackupPreview` |
| `restore_backup` | `source, master` | la bóveda queda bloqueada |
| `delete_old_backups` | | hace una copia nueva y borra las demás de esta bóveda; `number` de borradas |
| `set_preferences` | `preferences` | también con la bóveda bloqueada; activa o quita el atajo y el icono junto al reloj. `shortcut_taken`, `shortcut_invalid` |
| `set_autostart` | `enabled` | `autostart_failed` |
| `set_tray_texts` | `texts: { open, quick, lock, quit }` | los textos del menú junto al reloj, en el idioma elegido |
| `close_quick_search` | | oculta la búsqueda rápida |
| `report_activity` | | reinicia la cuenta del bloqueo automático |

Los comandos de copias que restauran (`list_backups`, `choose_backup_file`, `preview_backup`, `restore_backup`) funcionan también sin bóveda o con ella bloqueada.

`source` solo sirve para señalar: Rust acepta las copias de tu carpeta y el último archivo elegido en el diálogo, y cualquier otra ruta da `not_found`.

## Eventos

`vault-locked` con `{ reason: "idle" | "manual" | "away" }`: la ventana debe olvidar todo lo que muestra.

`vault-unlocked`: se ha abierto, quizá desde la otra ventana.

`quick-visible` con `true` o `false`, solo para la búsqueda rápida: al ocultarse se vacía.

## Códigos de error

`locked` y `hello_cancelled` no se muestran: uno cambia de pantalla y el otro es una decisión tuya. Los demás se muestran. Uno desconocido se muestra como `other`. La lista completa está en `src-tauri/src/error.rs` y en `lib/i18n/es.ts`.
