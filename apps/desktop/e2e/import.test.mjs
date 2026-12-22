import { readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { sleep, wait } from "./app.mjs";

export default async function (app, check) {
  await app.createVault();
  const { main } = app;
  await app.addEntry({ name: "Forum", username: "eva", website: "https://forum.example/", password: "ficticia-1" });
  const saved = readdirSync(app.backups).length;

  const source = join(app.dir, "exported.csv");
  writeFileSync(
    source,
    `name,url,username,password,note
Forum,https://forum.example/,eva,ficticia-1,
Bank,https://bank.example/,ana,"con,coma y ""comillas""",Una nota
,https://www.shop.example/entrar,ana,ficticia-3,
Sin clave,https://nada.example/,ana,,
`,
  );
  check((await main.codeOf("preview_import", { source })) === "not_found", "no lee un archivo que no se ha elegido");
  app.willPick(source);
  await main.click("Settings");
  await main.click("Choose file");
  check(await main.until("2 entries will be added"), "cuenta las nuevas");
  const summary = await main.text();
  check(summary.includes("not repeated: 1") && summary.includes("left out: 1"), "y las repetidas y sin contraseña");
  check(!summary.includes("comillas"), "sin enseñar contraseñas");
  check((await main.count(".entry-item")) === 1, "antes de confirmar no añade nada");
  await main.screenshot(join(app.shots, "import-1.png"));

  await main.click("Import");
  check(await main.until("2 entries added"), "las añade");
  check((await main.text()).includes("Delete the file now"), "recuerda borrar el archivo");
  check(readdirSync(app.backups).length === saved + 1, "con una sola copia de seguridad");
  await main.screenshot(join(app.shots, "import-2.png"));
  await main.click("Done");
  check(await wait(async () => (await main.count(".entry-item")) === 3), "aparecen en la lista");
  await app.pick("Bank");
  await main.click("Show password");
  check(await main.until('con,coma y "comillas"'), "con su contraseña exacta");
  await app.pick("shop.example");
  check(await main.until("https://www.shop.example/entrar"), "sin nombre, usa el de la web");

  await main.click("Settings");
  await main.click("Choose file");
  check(await main.until("nothing new to add"), "repetirla no duplica nada");
  await main.click("Done");
  await sleep(300);
  writeFileSync(source, "fecha,importe\n1,2\n");
  await main.click("Choose file");
  check(await main.until("doesn't look like a CSV list"), "otro archivo se rechaza");
}
