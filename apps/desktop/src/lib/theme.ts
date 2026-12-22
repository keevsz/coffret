import { appWindow } from "./api";

/** Cada tema es un bloque `[data-theme]` de `styles/tokens.css`. */
const show = (theme: "dark" | "light") => {
  document.documentElement.dataset.theme = theme;
};

/**
 * La página copia el tema de su ventana, que es quien resuelve «Sistema» y quien
 * tiñe el cristal. WebView2 no lo hace solo cuando cambia con la aplicación abierta.
 */
export async function followWindowTheme() {
  if (!appWindow) {
    const light = window.matchMedia("(prefers-color-scheme: light)");
    const update = () => show(light.matches ? "light" : "dark");
    light.addEventListener("change", update);
    return update();
  }
  await appWindow.onThemeChanged(({ payload }) => show(payload));
  show((await appWindow.theme()) ?? "dark");
}
