export const MIN_MASTER_LENGTH = 12;

// Cuenta caracteres Unicode: un emoji vale uno, igual que en Rust.
export const countChars = (value: string) => [...value].length;

/** Devuelve el problema de una contraseña maestra nueva, o null si sirve. */
export function newMasterProblem(master: string, repeat: string): string | null {
  if (countChars(master) < MIN_MASTER_LENGTH) {
    return `La contraseña maestra necesita al menos ${MIN_MASTER_LENGTH} caracteres.`;
  }
  if (master !== repeat) return "Las dos contraseñas no coinciden. Vuelve a escribirlas.";
  return null;
}
