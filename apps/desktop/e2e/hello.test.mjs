import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { sleep } from "./app.mjs";

/** Un registro de Hello con forma correcta y contenido falso: no llega a pedir el PIN. */
function fakeHello(app) {
  const file = Buffer.alloc(166, 7);
  file.write("VAULTHLO", 0);
  file.writeUInt16LE(1, 8);
  file.writeBigInt64LE(BigInt(Date.now()), 114);
  file.writeUInt32LE(14, 122);
  writeFileSync(join(app.home, "personal.hello"), file);
}

export default async function (app, check) {
  await app.createVault();
  fakeHello(app);
  await app.restart();
  let { main } = app;
  check(await main.until("Windows Hello didn", 8000), "al arrancar lo pide sin pulsar nada");
  await sleep(300);
  check((await main.focused()) === "Master password", "si falla, deja escribir la contraseña");
  await app.unlock();
  await main.until("Add entry");

  await main.cdp("Emulation.setFocusEmulationEnabled", { enabled: true });
  await main.mock("unlock_with_hello", { code: "hello_cancelled" }, "error");
  const asked = async () => (await main.calls("unlock_with_hello")).length;
  const leaveAndReturn = async () => {
    await main.js(`window.dispatchEvent(new Event("blur")); window.dispatchEvent(new Event("focus"))`);
    await sleep(250);
  };
  fakeHello(app);
  await main.click("Lock");
  await main.until("Open with Windows Hello");
  await sleep(600);
  check((await asked()) === 0, "recién bloqueada no salta al instante");
  await leaveAndReturn();
  check((await asked()) === 1, "lo pide al volver a la ventana");
  await leaveAndReturn();
  check((await asked()) === 1, "si se cancela, no insiste");
  check(!(await main.text()).includes("cancelled"), "cancelar no es un error");
  await main.click("Use the master password");
  check((await main.focused()) === "Master password", "se puede usar la contraseña");
}
