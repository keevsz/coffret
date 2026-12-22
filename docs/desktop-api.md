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
            settingsDamaged: boolean };
  preferences: Preferences;
};
type Preferences = { theme: "dark" | "light" | "system"; language: string; // código, como "es"
                     accent: string | null };                  // "#rrggbb"; null = neutro
type EntrySummary = { id: number; name: string; username: string; website: string };
type EntryDetail = EntrySummary & { notes: string };           // sin contraseña
type EntryDraft = { name: string; username: string; website: string; notes: string;
                    password: string | null };                 // null al editar = conservar
type SaveResult = { backupWarning: string | null };            // guardado bien, copia no: código del error
type BackupInfo = { path: string; fileName: string; createdMs: number };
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
| `change_master` | `current, newMaster` | `SaveResult & { stalePreviousVersion: boolean }`; desactiva Windows Hello |
| `enable_hello` | `master, maxDays` | abre el diálogo de Windows |
| `disable_hello` | | |
| `set_hello_days` | `master, maxDays` | |
| `choose_backup_folder` | `title` | `string \| null` (null = cancelado) |
| `clear_backup_folder` | | |
| `backup_now` | | `number`, fecha en ms |
| `list_backups` | | `BackupInfo[]`, la más reciente primero |
| `choose_backup_file` | `title` | `string \| null` |
| `preview_backup` | `source, master` | `BackupPreview` |
| `restore_backup` | `source, master` | la bóveda queda bloqueada |
| `delete_old_backups` | | hace una copia nueva y borra las demás de esta bóveda; `number` de borradas |
| `set_preferences` | `preferences` | también con la bóveda bloqueada |
| `report_activity` | | reinicia el bloqueo automático de 5 minutos |

Los comandos de copias que restauran (`list_backups`, `choose_backup_file`, `preview_backup`, `restore_backup`) funcionan también sin bóveda o con ella bloqueada.

## Eventos

`vault-locked` con `{ reason: "idle" | "manual" }`: la ventana debe olvidar todo lo que muestra.

## Códigos de error

`locked` y `hello_cancelled` no se muestran: uno cambia de pantalla y el otro es una decisión tuya. Los demás se muestran. Uno desconocido se muestra como `other`. La lista completa está en `src-tauri/src/error.rs` y en `lib/i18n/es.ts`.
