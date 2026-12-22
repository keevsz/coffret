// Backend falso para trabajar en el navegador. Solo datos inventados, nada se guarda.
import type { AppState, Backend, EntryDraft, HelloDays } from "./api";
import type { Problem } from "./i18n";

type MockEntry = EntryDraft & { id: number; password: string };

const DAY_MS = 24 * 60 * 60 * 1000;

let master = "demo-demo-demo";
let nextId = 4;
let entries: MockEntry[] = [
  { id: 1, name: "Correo de ejemplo", username: "ana@ejemplo.test", password: "ficticia-Lago-482", website: "correo.ejemplo.test", notes: "Datos inventados." },
  { id: 2, name: "Tienda ficticia", username: "ana_compra", password: "ficticia-Nube-135", website: "tienda.ejemplo.test", notes: "" },
  { id: 3, name: "Wifi de casa", username: "", password: "ficticia-Pino-906", website: "", notes: "Red de invitados.\nSegunda línea." },
];

// Añade ?nuevo a la dirección para probar la primera vez.
const state: AppState = {
  exists: !new URLSearchParams(window.location.search).has("nuevo"),
  locked: true,
  orphanBackup: null,
  vaultPath: "C:\\Users\\demo\\Vault\\personal.vault",
  hello: { supported: true, enabled: false, masterDue: false, maxDays: 14 },
  backup: { folder: null, lastBackupMs: null, sharesDisk: false, settingsDamaged: false },
  preferences: { theme: "dark", language: "es", accent: null, background: false, shortcut: null, autolock: 5 },
  shortcutFailed: false,
  autostart: false,
};
let backups = [1, 3].map((days) => backupAt(Date.now() - days * DAY_MS));

let lockListener: ((payload: unknown) => void) | undefined;
let idleTimer: number | undefined;

function backupAt(createdMs: number) {
  const fileName = `vault-${new Date(createdMs).toISOString().replace(/[:.]/g, "-")}.vault`;
  return { fileName, path: `C:\\Users\\demo\\Copias\\${fileName}`, createdMs };
}

function fail(code: Problem): never {
  throw { code };
}

function lockNow(reason: "idle" | "manual") {
  window.clearTimeout(idleTimer);
  if (state.locked) return;
  state.locked = true;
  lockListener?.({ reason });
}

function touch() {
  window.clearTimeout(idleTimer);
  idleTimer = window.setTimeout(() => lockNow("idle"), state.preferences.autolock * 60_000);
}

function open() {
  state.locked = false;
  touch();
}

function requireOpen() {
  if (state.locked) fail("locked");
}

function checkMaster(value: unknown) {
  if (value !== master) fail("wrong_password");
}

function checkLength(value: string) {
  if ([...value].length < 12) fail("password_too_short");
}

function find(id: unknown): MockEntry {
  return entries.find((e) => e.id === id) ?? fail("entry_not_found");
}

function save() {
  if (state.backup.folder) {
    const backup = backupAt(Date.now());
    backups = [backup, ...backups].slice(0, 10);
    state.backup.lastBackupMs = backup.createdMs;
  }
  return { backupWarning: null };
}

const summary = ({ id, name, username, website }: MockEntry) => ({ id, name, username, website });

const commands: Record<string, (args: any) => unknown> = {
  get_state: () => structuredClone(state),
  create_vault: ({ master: value }) => {
    checkLength(value);
    master = value;
    entries = [];
    state.exists = true;
    open();
    return save();
  },
  unlock: ({ master: value }) => {
    checkMaster(value);
    state.hello.masterDue = false;
    open();
  },
  unlock_with_hello: () => {
    if (!state.hello.enabled) fail("hello_unavailable");
    open();
  },
  lock: () => lockNow("manual"),
  list_entries: ({ query }) => {
    requireOpen();
    const needle = String(query).toLocaleLowerCase("es");
    return entries
      .filter((e) => [e.name, e.username, e.website].some((v) => v.toLocaleLowerCase("es").includes(needle)))
      .sort((a, b) => a.name.localeCompare(b.name, "es"))
      .map(summary);
  },
  // Versión corta de `review.rs`: solo el largo y las repetidas.
  password_issues: () => {
    requireOpen();
    return entries
      .map((e) => {
        const others = entries.filter((o) => o.id !== e.id && o.password === e.password).map((o) => o.name);
        const weakness = e.password.length < 12 ? "short" : null;
        return { id: e.id, weakness, repeated: others.length, repeatedIn: others.slice(0, 3) };
      })
      .filter((issue) => issue.weakness || issue.repeated > 0);
  },
  get_entry: ({ id }) => {
    requireOpen();
    const entry = find(id);
    return { ...summary(entry), notes: entry.notes };
  },
  reveal_password: ({ id }) => (requireOpen(), find(id).password),
  add_entry: ({ draft }) => {
    requireOpen();
    if (!draft.name.trim() || !draft.password) fail("invalid_entry");
    const id = nextId++;
    entries.push({ ...draft, id });
    return { id, ...save() };
  },
  update_entry: ({ id, draft }) => {
    requireOpen();
    const entry = find(id);
    Object.assign(entry, draft, { password: draft.password ?? entry.password });
    return save();
  },
  remove_entry: ({ id }) => {
    requireOpen();
    entries = entries.filter((e) => e !== find(id));
    return save();
  },
  generate_password: ({ length }) => {
    const alphabet = "abcdefghjkmnpqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789-_!?#%";
    const random = crypto.getRandomValues(new Uint32Array(length));
    return Array.from(random, (n) => alphabet[n % alphabet.length]).join("");
  },
  copy_field: ({ id }) => (requireOpen(), find(id), { clearsInSeconds: 30 }),
  change_master: ({ current, newMaster }) => {
    requireOpen();
    checkMaster(current);
    checkLength(newMaster);
    master = newMaster;
    state.hello.enabled = false;
    return { ...save(), stalePreviousVersion: false, staleAsides: 1 };
  },
  delete_stale_asides: () => (requireOpen(), 1),
  enable_hello: ({ master: value, maxDays }) => {
    requireOpen();
    checkMaster(value);
    state.hello = { supported: true, enabled: true, masterDue: false, maxDays: maxDays as HelloDays };
  },
  disable_hello: () => {
    requireOpen();
    state.hello.enabled = false;
  },
  set_hello_days: ({ master: value, maxDays }) => {
    requireOpen();
    checkMaster(value);
    state.hello.maxDays = maxDays;
  },
  choose_backup_folder: () => {
    requireOpen();
    state.backup.folder = "C:\\Users\\demo\\Documents\\Coffret";
    state.backup.sharesDisk = true;
    return state.backup.folder;
  },
  clear_backup_folder: () => {
    requireOpen();
    state.backup = { folder: null, lastBackupMs: null, sharesDisk: false, settingsDamaged: false };
  },
  backup_now: () => {
    requireOpen();
    if (!state.backup.folder) fail("no_backup_folder");
    save();
    return state.backup.lastBackupMs;
  },
  list_backups: () => structuredClone(backups),
  choose_backup_file: () => "D:\\usb\\copia-de-ejemplo.vault",
  preview_backup: ({ source, master: value }) => {
    checkMaster(value);
    return { entries: entries.length, createdMs: backups.find((b) => b.path === source)?.createdMs ?? null };
  },
  restore_backup: ({ master: value }) => {
    checkMaster(value);
    state.exists = true;
    state.hello.enabled = false;
    lockNow("manual");
  },
  delete_old_backups: () => {
    requireOpen();
    const removed = Math.max(backups.length - 1, 0);
    backups = backups.slice(0, 1);
    return removed;
  },
  open_website: ({ id }) => {
    requireOpen();
    if (!find(id).website.includes(".")) fail("website_invalid");
  },
  choose_import_file: () => "D:\\Descargas\\contraseñas-de-ejemplo.csv",
  preview_import: () => (requireOpen(), { new: 2, repeated: 1, skipped: 1 }),
  import_entries: () => {
    requireOpen();
    for (const name of ["Importada uno", "Importada dos"])
      entries.push({ id: nextId++, name, username: "ana", password: "ficticia-Mar-771", website: "", notes: "" });
    return { added: 2, ...save() };
  },
  // El tema lo cambia la ventana de Windows, que aquí no hay.
  set_preferences: ({ preferences }) => {
    state.preferences = preferences;
  },
  set_autostart: ({ enabled }) => {
    state.autostart = enabled;
  },
  set_tray_texts: () => {},
  close_quick_search: () => {},
  report_activity: () => {
    if (!state.locked) touch();
  },
};

export const mockBackend: Backend = {
  async invoke(command, args) {
    const slow = ["create_vault", "unlock", "change_master", "preview_backup", "restore_backup"];
    await new Promise((resolve) => setTimeout(resolve, slow.includes(command) ? 900 : 60));
    const run = commands[command];
    return run ? run(args ?? {}) : fail("other");
  },
  async listen(event, handler) {
    if (event === "vault-locked") lockListener = handler;
    return () => {};
  },
};
