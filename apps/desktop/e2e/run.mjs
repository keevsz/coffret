// Uso: bun run test:app [nombre…]. Una tras otra: comparten el teclado y el puerto.
import { mkdirSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { App } from "./app.mjs";

const wanted = process.argv.slice(2);
const names = readdirSync(import.meta.dirname)
  .filter((file) => file.endsWith(".test.mjs"))
  .map((file) => file.replace(".test.mjs", ""))
  .filter((name) => wanted.length === 0 || wanted.includes(name));

let failures = 0;
for (const name of names) {
  console.log(`\n${name}`);
  const { default: test, settings } = await import(`./${name}.test.mjs`);
  const app = new App(settings);
  mkdirSync(app.shots, { recursive: true });
  const check = (passed, what) => {
    console.log(`  ${passed ? "bien " : "FALLO"} ${what}`);
    if (!passed) failures++;
  };
  try {
    await app.start();
    await test(app, check);
    check(app.problems.length === 0, `sin errores en la consola ${app.problems.slice(0, 3).join(" | ")}`);
  } catch (error) {
    check(false, error.message);
    await app.main?.screenshot(join(app.shots, `${name}.png`)).catch(() => {});
  } finally {
    await app.clean();
  }
}
if (names.length === 0) failures++;
console.log(failures ? `\n${failures} fallos. Capturas en target/e2e` : "\nTodo bien");
process.exit(failures ? 1 : 0);
