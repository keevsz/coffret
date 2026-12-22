import type { Problem } from "./i18n";

export const MIN_MASTER_LENGTH = 12;

// Cuenta caracteres Unicode: un emoji vale uno, igual que en Rust.
export const countChars = (value: string) => [...value].length;

/** Devuelve el problema de una contraseña maestra nueva, o null si sirve. */
export function newMasterProblem(master: string, repeat: string): Problem | null {
  if (countChars(master) < MIN_MASTER_LENGTH) return "password_too_short";
  return master === repeat ? null : "passwords_differ";
}
