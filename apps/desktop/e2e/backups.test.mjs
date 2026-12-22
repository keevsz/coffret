import { readdirSync, renameSync } from "node:fs";
import { join } from "node:path";
import { MASTER, sleep, wait } from "./app.mjs";

const NEW_MASTER = "tren limon nube violeta";

export default async function (app, check) {
  await app.createVault();
  const { main } = app;
  await app.addEntry({ name: "Forum" });
  await app.addEntry({ name: "Email" });

  await main.click("Settings");
  check(await main.until("on the same disk as your vault"), "avisa si las copias están en el mismo disco");
  await main.js(`document.querySelector("#backup-title").scrollIntoView()`);
  await main.screenshot(join(app.shots, "backups.png"));

  const count = () => readdirSync(app.backups).length;
  const before = count();
  await main.click("Change folder");
  await sleep(300);
  check(count() === before, "cancelar no hace nada");
  app.willPick(app.backups);
  await main.click("Change folder");
  check(await wait(() => count() === before + 1), "al elegir carpeta hace ya una copia");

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

  // La bóveda apartada se abre con la contraseña de ahora; al cambiarla, se ofrece borrarla.
  const asides = () => readdirSync(app.home).filter((file) => file.startsWith("before-restore-"));
  const outside = join(app.home, asides()[0]);
  const read = { source: outside, master: NEW_MASTER };
  check((await main.codeOf("preview_backup", read)) === "not_found", "no abre un archivo que no se ha elegido");
  app.willPick(outside);
  await main.invoke("choose_backup_file", { title: "" });
  check((await main.codeOf("preview_backup", read)) === "ok", "elegido, sí");
  await main.click("Settings");
  await main.click("Change");
  await main.fill("Current password", NEW_MASTER);
  await main.fill("New password", MASTER);
  await main.fill("Repeat the new password", MASTER);
  await main.submit();
  check(await main.until("with a previous password", 15000), "avisa de las bóvedas apartadas");
  await main.js(`document.querySelector("#master-title").scrollIntoView()`);
  await main.screenshot(join(app.shots, "asides.png"));
  await main.click("Delete set-aside vaults");
  check(asides().length > 0, "no las borra sin confirmar");
  await main.click("Delete set-aside");
  check(await main.until("Set-aside vaults deleted"), "confirma que las ha borrado");
  check(asides().length === 0, "y ya no están");

  await app.addEntry({ name: "Third" });
  await main.click("Lock");
  await main.until("Vault locked");
  renameSync(join(app.home, "personal.vault"), join(app.dir, "perdida"));
  await main.js("location.reload()");
  check(await main.until("missing"), "si falta la bóveda pero queda la versión anterior, avisa");
}
