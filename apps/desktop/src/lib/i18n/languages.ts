import { en } from "./en";
import { es } from "./es";

/** El español marca qué textos existen; a los demás idiomas TypeScript no les deja faltar ninguno. */
export type Texts = typeof es;
export type Problem = keyof Texts["errors"];

type Entry = { name: string; texts: Texts };

/**
 * Para añadir un idioma: copia `en.ts`, tradúcelo y apúntalo aquí con su código.
 * El nombre va en el propio idioma, para encontrarlo aunque no se entienda el actual.
 */
export const LANGUAGES: Record<string, Entry> = {
  es: { name: "Español", texts: es },
  en: { name: "English", texts: en },
};

export const FALLBACK: Entry = { name: "Español", texts: es };
