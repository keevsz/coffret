/** Colores preparados. Los nombres están en `lib/i18n`; `null` es el neutro de siempre. */
export const ACCENTS = {
  gray: null,
  blue: "#5b8def",
  teal: "#2fa7a7",
  green: "#4caf6d",
  violet: "#9277e8",
  pink: "#d9689f",
} as const;

/** `styles/tokens.css` calcula a partir de él el color de cada tema. */
export function applyAccent(color: string | null) {
  const root = document.documentElement;
  if (color) root.style.setProperty("--picked", color);
  else root.style.removeProperty("--picked");
  root.toggleAttribute("data-accent", color !== null);
}
