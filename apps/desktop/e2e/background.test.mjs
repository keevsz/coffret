import { Desktop, MASTER, sleep, wait } from "./app.mjs";

export default async function (app, check) {
  await app.createVault();
  await app.addEntry({ name: "Forum" });
  await app.main.setPreferences({ background: true, shortcut: "Ctrl+Alt+Shift+F11", autolock: 1 });
  const desktop = new Desktop();
  try {
    await app.main.click("Close");
    check((await wait(async () => !(await app.isVisible("main")))) && app.running, "cerrar la esconde y sigue en marcha");
    app.launch();
    check(await wait(() => app.isVisible("main")), "abrirla otra vez la trae de vuelta");

    await app.main.invoke("set_autostart", { enabled: true });
    await app.restart("--background");
    await sleep(1000);
    check(!(await app.isVisible("main")), "con Windows arranca oculta");
    check((await app.main.invoke("get_state")).autostart, "y sigue apuntada");
    await desktop.ask("shortcut");
    check(await app.quick.until("Master password"), "el atajo ya funciona");
    await app.quick.type(MASTER);
    await app.quick.key("Enter", 13);
    await app.quick.until("Forum");
    await app.quick.key("Escape", 27);

    const locked = async () => (await app.main.invoke("get_state")).locked;
    await sleep(50_000);
    check(!(await locked()), "a los 50 segundos sigue abierta");
    check(await wait(locked, 20_000), "al minuto se bloquea sola, aunque esté oculta");
    check(await wait(async () => !(await app.main.text()).includes("Forum"), 1000), "y olvida lo que enseñaba");

    await app.main.invoke("set_autostart", { enabled: false });
    check(!(await app.main.invoke("get_state")).autostart, "se quita del arranque");
    await app.main.setPreferences({ background: false });
    await app.restart("--background");
    check(await wait(() => app.isVisible("main")), "sin segundo plano nunca arranca oculta");
  } finally {
    await app.main?.invoke("set_autostart", { enabled: false }).catch(() => {});
    desktop.close();
  }
}
