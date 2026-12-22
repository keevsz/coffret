// Arranca la aplicación de verdad, con una bóveda vacía en una carpeta temporal,
// y la maneja por el puerto de depuración de WebView2. Todos los datos son inventados.
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

// Fija a propósito: solo la versión de desarrollo hace caso a VAULT_DEV_DIR.
// Con la normal, las pruebas tocarían la bóveda de verdad.
const EXE = join(import.meta.dirname, "../../../target/debug/Coffret.exe");
const PORT = 9333;
export const MASTER = "caballo grapa pila correcto";

export const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** Repite `check` hasta que se cumpla. Devuelve si lo hizo a tiempo. */
export async function wait(check, ms = 5000) {
  const end = Date.now() + ms;
  while (Date.now() < end) {
    if (await check()) return true;
    await sleep(60);
  }
  return false;
}

/** Una de las dos ventanas: la principal o la búsqueda rápida. */
class Page {
  #socket;
  #waiting = new Map();
  #next = 0;

  static async connect(url, problems) {
    const page = new Page();
    page.#socket = new WebSocket(url);
    await new Promise((resolve) => (page.#socket.onopen = resolve));
    page.#socket.onmessage = ({ data }) => {
      const { id, method, params, result } = JSON.parse(data);
      if (id) {
        page.#waiting.get(id)?.(result);
        page.#waiting.delete(id);
      } else if (method === "Log.entryAdded" && params.entry.level === "error") {
        problems.push(params.entry.text);
      } else if (method === "Runtime.exceptionThrown") {
        problems.push(params.exceptionDetails.exception?.description ?? params.exceptionDetails.text);
      }
    };
    for (const domain of ["Log", "Runtime", "Page"]) await page.cdp(`${domain}.enable`);
    return page;
  }

  close = () => this.#socket.close();

  cdp(method, params = {}) {
    return new Promise((resolve) => {
      const id = ++this.#next;
      this.#waiting.set(id, resolve);
      this.#socket.send(JSON.stringify({ id, method, params }));
    });
  }

  async js(expression) {
    const answer = await this.cdp("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (answer.exceptionDetails) throw new Error(answer.exceptionDetails.exception?.description ?? `falló: ${expression}`);
    return answer.result.value;
  }

  text = () => this.js("document.body.innerText");
  count = (selector) => this.js(`document.querySelectorAll(${JSON.stringify(selector)}).length`);
  until = (text, ms) => wait(async () => (await this.text()).includes(text), ms);

  invoke = (command, args = {}) =>
    this.js(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`);
  /** El código de error del comando, o "ok". */
  codeOf = (command, args = {}) =>
    this.js(
      `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})
        .then(() => "ok", (error) => error.code ?? "denied")`,
    );
  async setPreferences(changes) {
    const { preferences } = await this.invoke("get_state");
    await this.invoke("set_preferences", { preferences: { ...preferences, ...changes } });
  }

  /**
   * Sustituye la respuesta de un comando, para no abrir ventanas de Windows ni
   * tocar el portapapeles. `window.calls[comando]` guarda con qué se le llamó.
   */
  mock = (command, body, kind = "ok") =>
    this.js(`(() => {
      const command = ${JSON.stringify(command)};
      const real = window.fetch;
      (window.calls ??= {})[command] = [];
      window.fetch = (url, options) => {
        if (new URL(url).pathname.slice(1) !== command) return real(url, options);
        const sent = options.body;
        window.calls[command].push(JSON.parse(typeof sent === "string" ? sent : new TextDecoder().decode(sent)));
        return Promise.resolve(new Response(${JSON.stringify(JSON.stringify(body))}, {
          status: 200,
          headers: { "Content-Type": "application/json", "Tauri-Response": "${kind}" },
        }));
      };
    })()`);
  calls = (command) => this.js(`window.calls[${JSON.stringify(command)}]`);

  /** Pulsa un botón por su texto o su etiqueta, en el diálogo de encima si lo hay. */
  async click(label) {
    const found = await wait(() =>
      this.js(`(() => {
        const button = [...${TOP}.querySelectorAll("button")].find((b) => !b.disabled &&
          (b.getAttribute("aria-label") === ${JSON.stringify(label)} || b.innerText.trim() === ${JSON.stringify(label)}));
        button?.focus();
        button?.click();
        return !!button;
      })()`),
    );
    if (!found) throw new Error(`no hay botón «${label}» en:\n${await this.text()}`);
    await sleep(120);
  }

  async fill(label, value) {
    const found = await wait(() =>
      this.js(`(() => {
        const label = [...${TOP}.querySelectorAll("label")].find((l) => l.innerText.trim().startsWith(${JSON.stringify(label)}));
        const input = label && (label.control ?? label.querySelector("input, textarea"));
        input?.focus();
        input?.select?.();
        return !!input;
      })()`),
    );
    if (!found) throw new Error(`no hay campo «${label}» en:\n${await this.text()}`);
    await this.type(value);
  }

  type = (text) => this.cdp("Input.insertText", { text });
  submit = () => this.js(`${TOP}.querySelector("form").requestSubmit()`);

  /** `modifiers`: 1 Alt, 2 Ctrl, 8 Mayús, sumados. */
  async key(key, windowsVirtualKeyCode, modifiers = 0) {
    const common = { key, code: key.length === 1 ? `Key${key.toUpperCase()}` : key, windowsVirtualKeyCode, modifiers };
    const enter = key === "Enter";
    await this.cdp("Input.dispatchKeyEvent", { ...common, type: enter ? "keyDown" : "rawKeyDown", text: enter ? "\r" : undefined });
    await this.cdp("Input.dispatchKeyEvent", { ...common, type: "keyUp" });
    await sleep(120);
  }

  async clickAt(selector) {
    const [x, y] = await this.js(`(() => {
      const element = document.querySelector(${JSON.stringify(selector)});
      element.scrollIntoView({ block: "center" });
      const box = element.getBoundingClientRect();
      return [box.x + box.width / 2, box.y + box.height / 2];
    })()`);
    for (const type of ["mouseMoved", "mousePressed", "mouseReleased"]) {
      await this.cdp("Input.dispatchMouseEvent", { type, x, y, button: type === "mouseMoved" ? "none" : "left", clickCount: 1 });
    }
    await sleep(400);
  }

  focused = () =>
    this.js(`(document.activeElement.labels?.[0]?.innerText || document.activeElement.innerText || "").trim()`);
  resize = (width, height) =>
    this.cdp("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
  async screenshot(path) {
    writeFileSync(path, Buffer.from((await this.cdp("Page.captureScreenshot")).data, "base64"));
  }
}

const TOP = `([...document.querySelectorAll("[role=dialog]")].at(-1) ?? document)`;

/** La aplicación en marcha, con sus carpetas de prueba. */
export class App {
  dir = mkdtempSync(join(tmpdir(), "coffret-e2e-"));
  home = join(this.dir, "home");
  backups = join(this.dir, "backups");
  /** Aquí quedan las capturas. */
  shots = join(import.meta.dirname, "../../../target/e2e");
  problems = [];

  constructor(settings = {}) {
    mkdirSync(this.home);
    mkdirSync(this.backups);
    this.willPick("");
    const content = { backup_folder: this.backups, language: "en", ...settings };
    writeFileSync(join(this.home, "settings.json"), JSON.stringify(content));
  }

  launch(args = []) {
    return spawn(EXE, args, {
      stdio: "ignore",
      env: {
        ...process.env,
        VAULT_DEV_DIR: this.home,
        VAULT_DEV_PICK: join(this.dir, "pick"),
        WEBVIEW2_USER_DATA_FOLDER: join(this.dir, "webview"),
        WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORT}`,
      },
    });
  }

  async start(...args) {
    this.running = true;
    this.process = this.launch(args);
    this.process.on("exit", () => (this.running = false));
    const ready = await wait(async () => {
      const list = await fetch(`http://127.0.0.1:${PORT}/json`).then((r) => r.json()).catch(() => []);
      const pages = list.filter((page) => page.type === "page" && !page.url.startsWith("about"));
      if (pages.length < 2) return false;
      for (const { webSocketDebuggerUrl } of pages) {
        const page = await Page.connect(webSocketDebuggerUrl, this.problems);
        const label = await page.js("window.__TAURI_INTERNALS__?.metadata?.currentWindow?.label");
        this[label] = page;
      }
      return Boolean(this.main && this.quick);
    }, 15000);
    if (!ready) throw new Error("la aplicación no arrancó");
    return this;
  }

  async stop() {
    this.main?.close();
    this.quick?.close();
    this.main = this.quick = undefined;
    this.process?.kill();
    await wait(() => !this.running);
    await sleep(700);
  }

  async restart(...args) {
    await this.stop();
    return this.start(...args);
  }

  /** Lo que contestará el diálogo de Windows. Vacío es cancelar. */
  willPick = (path) => writeFileSync(join(this.dir, "pick"), path);

  async createVault() {
    await this.main.until("Create your master password");
    await this.main.fill("Master password", MASTER);
    await this.main.fill("Repeat", MASTER);
    await this.main.submit();
    await this.main.until("Lock");
  }

  async unlock(master = MASTER) {
    await this.main.until("Master password");
    await this.main.fill("Master password", master);
    await this.main.submit();
  }

  async addEntry({ name, username = "", website = "", password = "ficticia-1", notes = "" }) {
    await this.main.click("Add entry");
    const fields = { Name: name, Username: username, Website: website, Password: password, Notes: notes };
    for (const [label, value] of Object.entries(fields)) if (value) await this.main.fill(label, value);
    await this.main.submit();
    await this.main.until(name);
    await sleep(400);
  }

  pick = async (name) => {
    await this.main.js(`[...document.querySelectorAll(".entry-item")].find((e) => e.innerText.includes(${JSON.stringify(name)})).click()`);
    await sleep(300);
  };

  // Solo la búsqueda rápida tiene permiso para preguntarlo.
  isVisible = async (label) => (await this.quick.invoke("plugin:window|is_visible", { label })) === true;

  async clean() {
    await this.stop();
    // WebView2 tarda en soltar sus archivos después de cerrarse la aplicación.
    const removed = await wait(() => {
      try {
        rmSync(this.dir, { recursive: true, force: true });
        return true;
      } catch {
        return false;
      }
    }, 15000);
    if (!removed) console.log(`  aviso: queda por borrar ${this.dir}`);
  }
}

/** Teclas de verdad y otros programas, para lo que pasa fuera de nuestras ventanas. */
export class Desktop {
  #lines = [];
  #programs = [];

  constructor() {
    this.helper = this.#powershell("desktop.ps1");
    let pending = "";
    this.helper.stdout.on("data", (data) => {
      const parts = (pending + data).split(/\r?\n/);
      pending = parts.pop();
      this.#lines.push(...parts);
    });
  }

  #powershell(file, ...args) {
    const path = join(import.meta.dirname, file);
    const options = ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", path, ...args];
    return spawn("powershell.exe", options, { stdio: ["pipe", "pipe", "inherit"] });
  }

  async ask(command) {
    const before = this.#lines.length;
    this.helper.stdin.write(`${command}\n`);
    await wait(() => this.#lines.length > before, 10000);
    return this.#lines[before];
  }

  /** Abre una ventana ajena y espera a que tenga el foco. */
  async openOtherProgram() {
    this.#programs.push(this.#powershell("other-program.ps1"));
    if (!(await wait(async () => (await this.ask("front")).includes("otro programa"), 8000)))
      throw new Error("la otra ventana no consiguió el foco: no toques el equipo durante las pruebas");
  }

  close() {
    this.helper.stdin.end();
    for (const program of this.#programs) program.kill();
  }
}
