// Único punto de contacto con Rust. El contrato está en docs/desktop-api.md.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { Problem } from "./i18n";
import { es } from "./i18n/es";

export type HelloDays = 7 | 14 | 30;
export type Theme = "dark" | "light" | "system";
export type Preferences = {
  theme: Theme;
  language: string;
  accent: string | null;
  /** Al cerrar, seguir junto al reloj. */
  background: boolean;
  /** Atajo de la búsqueda rápida; `null` si no se usa. */
  shortcut: string | null;
  /** Minutos sin usarla hasta que se bloquea. */
  autolock: number;
};

export type AppState = {
  exists: boolean;
  locked: boolean;
  orphanBackup: string | null;
  vaultPath: string;
  hello: { supported: boolean; enabled: boolean; masterDue: boolean; maxDays: HelloDays };
  backup: { folder: string | null; lastBackupMs: number | null; sharesDisk: boolean; settingsDamaged: boolean };
  preferences: Preferences;
  /** El atajo guardado no se pudo activar: lo usa otro programa. */
  shortcutFailed: boolean;
  /** Arranca con Windows. Lo dice Windows, no nuestros ajustes. */
  autostart: boolean;
};
export type EntrySummary = { id: number; name: string; username: string; website: string };
export type EntryDetail = EntrySummary & { notes: string };
export type EntryDraft = {
  name: string;
  username: string;
  website: string;
  notes: string;
  password: string | null;
};
export type SaveResult = { backupWarning: Problem | null };
export type ChangeResult = SaveResult & { stalePreviousVersion: boolean; staleAsides: number };
export type BackupInfo = { path: string; fileName: string; createdMs: number };
export type BackupPreview = { entries: number; createdMs: number | null };
/** Una contraseña que conviene cambiar. `repeatedIn` nombra como mucho tres de las `repeated`. */
export type PasswordIssue = {
  id: number;
  weakness: "short" | "predictable" | null;
  repeated: number;
  repeatedIn: string[];
};
/** Cuántas entradas trae el archivo: nuevas, ya guardadas y sin contraseña. */
export type ImportPreview = { new: number; repeated: number; skipped: number };
export type CopyField = "password" | "username";
export type LockReason = "idle" | "manual" | "away";
export type TrayTexts = { open: string; quick: string; lock: string; quit: string };

/** Rust solo envía códigos; los textos están en `lib/i18n`. */
export type ApiError = { code: Problem };

export type Backend = {
  invoke: (command: string, args?: Record<string, unknown>) => Promise<unknown>;
  listen: (event: string, handler: (payload: unknown) => void) => Promise<() => void>;
};

async function loadBackend(): Promise<Backend> {
  // En producción esta rama es siempre falsa y el backend falso no se empaqueta.
  if (import.meta.env.DEV && !("__TAURI_INTERNALS__" in window)) {
    return (await import("./mock")).mockBackend;
  }
  return {
    invoke: (command, args) => invoke(command, args),
    listen: (event, handler) => listen(event, (e) => handler(e.payload)),
  };
}

let backend: Promise<Backend> | undefined;
const getBackend = () => (backend ??= loadBackend());

type LockHandler = (reason: LockReason | null) => void;
const lockHandlers = new Set<LockHandler>();
let listening = false;

const notifyLocked: LockHandler = (reason) => lockHandlers.forEach((handler) => handler(reason));

/** Avisa tanto del evento `vault-locked` como de cualquier error `locked`. */
export function onLocked(handler: LockHandler): () => void {
  lockHandlers.add(handler);
  if (!listening) {
    listening = true;
    void getBackend().then((b) =>
      b.listen("vault-locked", (payload) =>
        notifyLocked((payload as { reason: LockReason }).reason),
      ),
    );
  }
  return () => {
    lockHandlers.delete(handler);
  };
}

/** La bóveda se ha abierto, quizá desde la otra ventana. */
export const onUnlocked = (handler: () => void) => subscribe("vault-unlocked", handler);

/** La búsqueda rápida se muestra u oculta. Avisa también de cómo está al empezar. */
export function onQuickVisible(handler: (visible: boolean) => void): () => void {
  let active = true;
  // Si el atajo se pulsó antes de cargar la página, el aviso ya pasó.
  const stop = subscribe("quick-visible", (visible) => handler(visible as boolean), () => {
    void (appWindow ? appWindow.isVisible() : Promise.resolve(true)).then((visible) => {
      if (active && visible) handler(true);
    });
  });
  return () => {
    active = false;
    stop();
  };
}

function subscribe(event: string, handler: (payload: unknown) => void, onReady?: () => void): () => void {
  let active = true;
  const listening = getBackend().then((b) => b.listen(event, (payload) => active && handler(payload)));
  void listening.then(() => active && onReady?.());
  return () => {
    active = false;
    void listening.then((stop) => stop());
  };
}

export function toApiError(error: unknown): ApiError {
  const code = typeof error === "object" && error !== null && "code" in error ? error.code : null;
  return { code: typeof code === "string" && code in es.errors ? (code as Problem) : "other" };
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return (await (await getBackend()).invoke(command, args)) as T;
  } catch (raw) {
    const error = toApiError(raw);
    if (error.code === "locked") notifyLocked(null);
    throw error;
  }
}

export const getState = () => call<AppState>("get_state");
export const createVault = (master: string) => call<SaveResult>("create_vault", { master });
export const unlock = (master: string) => call<void>("unlock", { master });
export const unlockWithHello = () => call<void>("unlock_with_hello");
export const lock = () => call<void>("lock");

export const listEntries = (query: string) => call<EntrySummary[]>("list_entries", { query });
export const passwordIssues = () => call<PasswordIssue[]>("password_issues");
export const getEntry = (id: number) => call<EntryDetail>("get_entry", { id });
export const revealPassword = (id: number) => call<string>("reveal_password", { id });
export const addEntry = (draft: EntryDraft) =>
  call<SaveResult & { id: number }>("add_entry", { draft });
export const updateEntry = (id: number, draft: EntryDraft) =>
  call<SaveResult>("update_entry", { id, draft });
export const removeEntry = (id: number) => call<SaveResult>("remove_entry", { id });
export const generatePassword = (length: number) => call<string>("generate_password", { length });
export const copyField = (id: number, field: CopyField) =>
  call<{ clearsInSeconds: number }>("copy_field", { id, field });

export const changeMaster = (current: string, newMaster: string) =>
  call<ChangeResult>("change_master", { current, newMaster });
export const deleteStaleAsides = () => call<number>("delete_stale_asides");
export const enableHello = (master: string, maxDays: HelloDays) =>
  call<void>("enable_hello", { master, maxDays });
export const disableHello = () => call<void>("disable_hello");
export const setHelloDays = (master: string, maxDays: HelloDays) =>
  call<void>("set_hello_days", { master, maxDays });

export const chooseBackupFolder = (title: string) =>
  call<string | null>("choose_backup_folder", { title });
export const clearBackupFolder = () => call<void>("clear_backup_folder");
export const backupNow = () => call<number>("backup_now");
export const listBackups = () => call<BackupInfo[]>("list_backups");
export const chooseBackupFile = (title: string) => call<string | null>("choose_backup_file", { title });
export const previewBackup = (source: string, master: string) =>
  call<BackupPreview>("preview_backup", { source, master });
export const restoreBackup = (source: string, master: string) =>
  call<void>("restore_backup", { source, master });
export const deleteOldBackups = () => call<number>("delete_old_backups");

export const chooseImportFile = (title: string) => call<string | null>("choose_import_file", { title });
export const previewImport = (source: string) => call<ImportPreview>("preview_import", { source });
export const importEntries = (source: string) =>
  call<SaveResult & { added: number }>("import_entries", { source });
export const openWebsite = (id: number) => call<void>("open_website", { id });

export const setPreferences = (preferences: Preferences) => call<void>("set_preferences", { preferences });
export const setAutostart = (enabled: boolean) => call<void>("set_autostart", { enabled });
export const setTrayTexts = (texts: TrayTexts) => call<void>("set_tray_texts", { texts });
export const closeQuickSearch = () => call<void>("close_quick_search");
export const reportActivity = () => call<void>("report_activity");

/** La ventana en sí. Fuera de Tauri (al diseñar en el navegador) no hay ninguna. */
export const appWindow = "__TAURI_INTERNALS__" in window ? getCurrentWindow() : null;

/** Las dos ventanas cargan la misma página. Al diseñar en el navegador: `?rapida`. */
export const isQuickWindow = appWindow
  ? appWindow.label === "quick"
  : new URLSearchParams(window.location.search).has("rapida");
