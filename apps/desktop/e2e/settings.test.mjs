import { readFileSync } from "node:fs";
import { join } from "node:path";
import { sleep } from "./app.mjs";

// Lo peor que puede haber detrás del cristal con cada tema.
const BEHIND = { Light: "#848484", Dark: "#909090" };
const ACCENTS = ["", "#ffff00", "#0000ff", "#ff0000", "#00ff00", "#000000", "#ffffff", "#5b8def", "#4caf6d", "#d9689f"];
// Color del texto, y debajo de él las capas de fondo.
const PAIRS = [
  ["--text", "--window"],
  ["--muted", "--window"],
  ["--muted", "--window", "--glass"],
  ["--text", "--window", "--glass", "--raised-hover"],
  ["--on-accent", "--accent"],
  ["--accent", "--window", "--sunken"],
  ["--muted", "--solid", "--sunken"],
  ["--danger", "--window", "--sunken"],
];

function contrast(a, b) {
  const light = ([r, g, b]) => {
    const [x, y, z] = [r, g, b].map((v) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
    return 0.2126 * x + 0.7152 * y + 0.0722 * z;
  };
  const [high, low] = [light(a), light(b)].sort((x, y) => y - x);
  return (high + 0.05) / (low + 0.05);
}

export default async function (app, check) {
  await app.createVault();
  const { main } = app;
  await app.addEntry({ name: "Mail", username: "a@b.example", website: "mail.example" });
  const saved = () => JSON.parse(readFileSync(join(app.home, "settings.json"), "utf8"));
  const choose = async (label) => {
    await main.js(`[...document.querySelectorAll(".settings label")]
      .find((l) => l.innerText.trim() === "${label}" || l.title === "${label}").querySelector("input").click()`);
    await sleep(400);
  };
  const theme = () => main.js("document.documentElement.dataset.theme");

  await main.click("Settings");
  check((await theme()) === "dark", "empieza en oscuro");
  await choose("Light");
  check((await theme()) === "light" && saved().theme === "light", "cambia a claro y lo guarda");
  check(saved().backup_folder === app.backups, "sin perder la carpeta de copias");

  await main.js(`window.mix = (layers, base) => {
    const canvas = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
    const probe = document.body.appendChild(document.createElement("i"));
    for (const color of [base, ...layers.map((name) => "var(" + name + ")")]) {
      probe.style.color = color;
      canvas.fillStyle = getComputedStyle(probe).color;
      canvas.fillRect(0, 0, 1, 1);
    }
    probe.remove();
    return [...canvas.getImageData(0, 0, 1, 1).data].slice(0, 3);
  }`);
  let worst = Infinity;
  for (const [name, base] of Object.entries(BEHIND)) {
    await choose(name);
    for (const accent of ACCENTS) {
      await main.js(`document.documentElement.style.setProperty("--picked", "${accent}");
        document.documentElement.toggleAttribute("data-accent", ${accent !== ""})`);
      for (const [text, ...layers] of PAIRS) {
        const mix = (list) => main.js(`mix(${JSON.stringify(list)}, "${base}")`);
        worst = Math.min(worst, contrast(await mix([...layers, text]), await mix(layers)));
      }
    }
  }
  check(worst >= 4.5, `todo se lee con cualquier color (mínimo ${worst.toFixed(2)})`);

  await main.clickAt(".select");
  await main.key("ArrowDown", 40);
  check((await main.count(".select-item")) === 2, "se abre la lista de idiomas");
  await main.key("Escape", 27);
  for (const bad of [{ language: "../x" }, { accent: "red" }, { autolock: 9999 }, { shortcut: "A" }]) {
    const { preferences } = await main.invoke("get_state");
    const code = await main.codeOf("set_preferences", { preferences: { ...preferences, ...bad } });
    check(code !== "ok", `rechaza ${JSON.stringify(bad)}`);
  }

  await main.resize(760, 520);
  await sleep(300);
  const fits = `[document.documentElement, document.querySelector(".vault-detail")].every((e) => e.scrollWidth <= e.clientWidth)`;
  check(await main.js(fits), "los Ajustes caben en la ventana más pequeña");
  await app.pick("Mail");
  check(await main.js(fits), "y una entrada también");
  await main.cdp("Emulation.clearDeviceMetricsOverride");

  await main.setPreferences({ language: "es", accent: "#ff7a1a" });
  await app.restart();
  check(await app.main.until("Bóveda bloqueada"), "tras reiniciar sigue en el idioma elegido");
  check(await app.main.js(`document.documentElement.hasAttribute("data-accent")`), "y con su color");
}
