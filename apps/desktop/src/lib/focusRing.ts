/**
 * Marca cuándo se está usando el teclado para moverse. El navegador también enseña el contorno
 * si la aplicación coloca el foco después de escribir, y ahí solo estorba.
 */
export function trackKeyboardFocus() {
  const root = document.documentElement;
  window.addEventListener(
    "keydown",
    ({ key }) => {
      if (key === "Tab" || key.startsWith("Arrow")) root.dataset.keyboard = "";
    },
    true,
  );
  window.addEventListener("pointerdown", () => delete root.dataset.keyboard, true);
}
