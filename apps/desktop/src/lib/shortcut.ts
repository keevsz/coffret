// Los atajos se guardan como los entiende Rust: "Ctrl+Shift+Space", "Ctrl+Alt+KeyC".

export const DEFAULT_SHORTCUT = "Ctrl+Shift+Space";

/** Solo teclas que están en el mismo sitio y se llaman igual en cualquier teclado. */
const KEY = /^(Key[A-Z]|Digit[0-9]|F([1-9]|1[0-2])|Space)$/;

/** `null` mientras solo se mantienen teclas como Ctrl; `"invalid"` si no sirve. */
export function readShortcut(event: KeyboardEvent): string | "invalid" | null {
  if (["Control", "Alt", "AltGraph", "Shift", "Meta"].includes(event.key)) return null;
  const held = [event.ctrlKey && "Ctrl", event.altKey && "Alt", event.shiftKey && "Shift", event.metaKey && "Super"].filter(Boolean);
  if (held.length < 2 || !KEY.test(event.code)) return "invalid";
  return [...held, event.code].join("+");
}

/** Las teclas una a una, para enseñarlas. */
export const shortcutKeys = (shortcut: string, space: string) =>
  shortcut.split("+").map((key) => (key === "Space" ? space : key === "Super" ? "Win" : key.replace(/^(Key|Digit)/, "")));
