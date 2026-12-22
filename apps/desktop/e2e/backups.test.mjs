import { readdirSync, renameSync } from "node:fs";
import { join } from "node:path";
import { MASTER, sleep } from "./app.mjs";

const NEW_MASTER = "tren limon nube violeta";

export default async function (app, check) {
  await app.createVault();
  const { main } = app;
  await app.addEntry({ name: "Forum" });
  await app.addEntry({ name: "Email" });

  const change = await main.invoke("change_master", { current: MASTER, newMaster: NEW_MASTER });
  check(change.backupWarning === null && !change.stalePreviousVersion, "cambia la contraseña maestra");
  await main.invoke("delete_old_backups");
  check(readdirSync(app.backups).length === 1, "borra las copias que abrían con la anterior");
  await main.invoke("remove_entry", { id: 1 });
  await main.click("Lock");
  await main.until("Vault locked");

  const source = (await main.invoke("list_backups")).at(-1).path;
  check((await main.codeOf("preview_backup", { source, master: MASTER })) === "wrong_password", "la copia pide su contraseña");
  const preview = await main.invoke("preview_backup", { source, master: NEW_MASTER });
  check(preview.entries === 2, "enseña cuántas entradas tiene la copia");
  await main.invoke("restore_backup", { source, master: NEW_MASTER });
  check(readdirSync(app.home).some((file) => file.startsWith("before-restore-")), "guarda aparte la bóveda anterior");
  await main.js("location.reload()");
  await sleep(1000);
  await app.unlock(NEW_MASTER);
  check(await main.until("Forum"), "recupera la entrada borrada");

  await app.addEntry({ name: "Third" });
  await main.click("Lock");
  await main.until("Vault locked");
  renameSync(join(app.home, "personal.vault"), join(app.dir, "perdida"));
  await main.js("location.reload()");
  check(await main.until("missing"), "si falta la bóveda pero queda la versión anterior, avisa");
}
