import { Desktop, MASTER, sleep, wait } from "./app.mjs";

export default async function (app, check) {
  await app.createVault();
  for (const name of ["Email", "Music", "Online shop"]) await app.addEntry({ name, username: "ana@example.com" });
  const { main, quick } = app;
  const desktop = new Desktop();
  const shown = () => app.isVisible("quick");
  const hidden = (ms) => wait(async () => !(await shown()), ms);
  const press = () => desktop.ask("shortcut");
  const shortcut = () => main.js(`[...document.querySelectorAll(".shortcut kbd")].map((k) => k.innerText).join("+")`);
  try {
    await main.click("Settings");
    await main.click("Turn on: Quick search");
    check(await wait(async () => (await shortcut()) === "Ctrl+Shift+Space"), "activarla pone un atajo");
    await main.js(`document.querySelector(".shortcut").click()`);
    await main.until("Press the keys");
    await main.key("l", 76, 2);
    check(await main.until("Use at least two of"), "una sola tecla auxiliar no basta");
    await main.key("F11", 122, 1 | 2 | 8);
    check(await wait(async () => (await shortcut()) === "Ctrl+Alt+Shift+F11"), "graba el atajo");
    await desktop.ask("take");
    await main.js(`document.querySelector(".shortcut").click()`);
    await main.key("F10", 121, 1 | 2 | 8);
    check(await main.until("Another program already uses"), "avisa si otro programa ya lo tiene");
    await desktop.ask("drop");
    await main.key("Escape", 27);

    await quick.mock("copy_field", { clearsInSeconds: 30 });
    await desktop.openOtherProgram();
    const before = await desktop.ask("front");
    await press();
    check(await wait(shown), "el atajo la abre");
    check(await quick.until("Online shop"), "abierta la bóveda, va directa a buscar");
    await sleep(250);
    await quick.type("ana@");
    await wait(async () => (await quick.count(".quick-item")) === 3);
    await quick.key("ArrowDown", 40);
    const chosen = await quick.js(`document.querySelector("[aria-selected=true]").innerText`);
    check(chosen.includes("Music"), "las flechas eligen");
    await quick.key("Enter", 13);
    check(await hidden(400), "Intro copia y se cierra al momento");
    check((await quick.calls("copy_field"))[0].field === "password", "copia la contraseña");
    await sleep(250);
    check((await desktop.ask("front")) === before, "y vuelve al programa de antes");
    check((await quick.text()).trim() === "", "oculta no guarda nada");

    await press();
    await quick.until("Online shop");
    await quick.key("Enter", 13, 2);
    check((await hidden(400)) && (await quick.calls("copy_field"))[1].field === "username", "Ctrl+Intro copia el usuario");
    await press();
    await quick.until("Online shop");
    await desktop.ask("steal-focus");
    check(await hidden(), "se quita al ir a otra ventana");

    await main.key("l", 76, 2);
    await main.until("Master password");
    await press();
    check(await quick.until("Master password"), "bloqueada, pide abrir");
    await quick.type(MASTER);
    await quick.key("Enter", 13);
    check(await quick.until("Online shop"), "y se abre desde ahí");
    await quick.key("Escape", 27);
    check(await hidden(), "Esc la cierra");
  } finally {
    desktop.close();
  }
}
