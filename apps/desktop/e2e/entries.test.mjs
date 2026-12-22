import { readdirSync } from "node:fs";
import { MASTER, sleep, wait } from "./app.mjs";

export default async function (app, check) {
  await app.createVault();
  const { main } = app;
  await app.addEntry({ name: "Forum", username: "ana@example.com", website: "forum.example", password: "ficticia-UNO" });
  await app.addEntry({ name: "Email", username: "ana", website: "Casa", password: "ficticia-DOS" });
  check(readdirSync(app.backups).length === 3, "una copia de seguridad por cada guardado");

  await app.pick("Forum");
  check(await main.until("forum.example"), "se ve la entrada");
  check(!(await main.text()).includes("ficticia"), "la contraseña empieza oculta");
  await main.click("Show password");
  check(await main.until("ficticia-UNO"), "se muestra al pedirlo");
  await main.click("Hide password");
  check(!(await main.text()).includes("ficticia"), "y se vuelve a ocultar");

  await main.click("Edit");
  await main.fill("Username", "eva@example.com");
  await main.submit();
  check(await main.until("eva@example.com"), "se edita");
  await main.click("Show password");
  check(await main.until("ficticia-UNO"), "editar conserva la contraseña");

  await main.mock("open_website", null);
  await main.click("Open the website in your browser");
  check((await main.calls("open_website"))[0]?.id === 1, "pide abrir la web de esa entrada");
  check((await main.codeOf("open_website", { id: 1 })) === "ok", "la respuesta simulada no abre nada de verdad");
  // Recargar quita la respuesta simulada.
  await main.js("location.reload()");
  await sleep(1000);
  await main.until("Email");
  await app.pick("Email");
  await main.click("Open the website in your browser");
  check(await main.until("isn't an address"), "si no es una dirección, lo dice");

  await main.js(`document.querySelector(".search input").focus()`);
  await main.type("FORUM");
  check(await wait(async () => (await main.count(".entry-item")) === 1), "busca sin mirar mayúsculas");
  await main.click("Clear search");
  check(await wait(async () => (await main.count(".entry-item")) === 2), "la X limpia la búsqueda");

  await main.click("Delete");
  check(await wait(async () => (await main.focused()) === "Cancel"), "al borrar, el foco está en Cancelar");
  await main.click("Cancel");
  await main.click("Add entry");
  await main.fill("Name", "x");
  await main.click("Cancel");
  check(await main.until("Discard"), "pregunta antes de descartar lo escrito");
  await main.click("Discard");

  await main.click("Lock");
  check(await main.until("Vault locked"), "se bloquea");
  check(!(await main.text()).includes("Forum"), "bloqueada no queda nada a la vista");
  const commands = {
    list_entries: { query: "" },
    reveal_password: { id: 1 },
    password_issues: {},
    copy_field: { id: 1, field: "password" },
    open_website: { id: 1 },
    preview_import: { source: "x.csv" },
    import_entries: { source: "x.csv" },
    disable_hello: {},
    backup_now: {},
  };
  for (const [command, args] of Object.entries(commands)) {
    check((await main.codeOf(command, args)) === "locked", `bloqueada, ${command} no responde`);
  }
  check((await main.codeOf("plugin:dialog|open", { options: {} })) === "denied", "la ventana no abre diálogos por su cuenta");
  check((await main.codeOf("plugin:opener|open_url", { url: "https://example.com" })) === "denied", "ni direcciones");

  await app.unlock("no es la correcta");
  check(await main.until("Wrong password or damaged file"), "rechaza la contraseña incorrecta");
  await app.unlock(MASTER);
  check(await main.until("Forum"), "abre con la correcta");
}
