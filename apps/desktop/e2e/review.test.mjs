import { join } from "node:path";
import { sleep, wait } from "./app.mjs";

export default async function (app, check) {
  await app.createVault();
  const { main } = app;
  const strong = "luna-47-Roble-nube-93";
  await app.addEntry({ name: "Bank", password: "x7$Kq9!mZ2pL" });
  check(!(await main.text()).includes("to review"), "con contraseñas buenas no dice nada");
  await app.addEntry({ name: "Forum", password: strong });
  await app.addEntry({ name: "Music", password: strong });
  await app.addEntry({ name: "Shop", password: "Password2024!" });
  await app.addEntry({ name: "Wi-Fi", password: "corta" });
  check(await main.until("4 to review"), "cuenta las que conviene cambiar");
  check((await main.count(".entry-item")) === 5, "sin quitar las demás de la lista");

  await main.click("4 to review");
  check(await wait(async () => (await main.count(".entry-item")) === 4), "al pulsar, solo se ven esas");
  check(!(await main.js(`document.querySelector(".entry-list").innerText`)).includes("Bank"), "la buena no está");
  await app.pick("Forum");
  check(await main.until("It's the same as in “Music”"), "dice con cuál se repite");
  check(!(await main.text()).includes(strong), "sin enseñar la contraseña");
  await sleep(400);
  await main.screenshot(join(app.shots, "review-1.png"));
  await app.pick("Shop");
  check(await main.until("easy to guess"), "avisa de las fáciles de adivinar");
  await app.pick("Wi-Fi");
  check(await main.until("It's short"), "y de las cortas");
  await main.resize(760, 520);
  await sleep(300);
  await main.screenshot(join(app.shots, "review-2.png"));
  const fits = `[document.querySelector(".vault-detail"), document.querySelector(".entry-count")].every((e) => e.scrollWidth <= e.clientWidth)`;
  check(await main.js(fits), "cabe en la ventana más pequeña");
  await main.cdp("Emulation.clearDeviceMetricsOverride");

  await app.pick("Music");
  await main.click("Edit");
  await main.fill("Password", "otra-Nube-58-lago-verde");
  await main.submit();
  check(await main.until("To review: 2"), "al cambiar una, las dos quedan bien");
  check(!(await main.text()).includes("same as in"), "y el aviso desaparece");
  for (const name of ["Shop", "Wi-Fi"]) {
    await app.pick(name);
    await main.click("Edit");
    await main.fill("Password", `nueva-Roca-${name.length}-monte-alto`);
    await main.submit();
    await sleep(500);
  }
  check(await wait(async () => (await main.count(".entry-item")) === 5), "al arreglar la última vuelve la lista entera");
  check(!(await main.text()).includes("eview"), "y no queda ningún aviso");
}
