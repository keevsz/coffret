import { Desktop, wait } from "./app.mjs";

// Bloquear Windows de verdad cortaría las pruebas: se envía el mismo aviso que manda él.
export default async function (app, check) {
  await app.createVault();
  await app.addEntry({ name: "Forum" });
  const desktop = new Desktop();
  const send = (event) => desktop.ask(`${event} ${app.process.pid}`);
  const locked = async () => (await app.main.invoke("get_state")).locked;
  try {
    check((await send("win-back")) === "True", "la aplicación escucha a Windows");
    check(!(await wait(locked, 600)), "volver no bloquea");
    await send("win-l");
    check(await wait(locked, 2000), "Win+L bloquea la bóveda");
    check(await app.main.until("Vault locked"), "la ventana cambia sola");
    check(!(await app.main.text()).includes("Forum"), "y olvida lo que enseñaba");
    await app.unlock();
    await app.main.until("Forum");
    await send("suspend");
    check(await wait(locked, 2000), "suspender también");
  } finally {
    desktop.close();
  }
}
