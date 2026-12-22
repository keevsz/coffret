const isField = (target: EventTarget | null) =>
  target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement;

/** Quita lo que solo tiene sentido en un navegador: recargar perdería un formulario a medias. */
export function disableBrowserDefaults() {
  window.addEventListener("keydown", (event) => {
    const isReload = event.key === "F5" || (event.ctrlKey && event.key.toLowerCase() === "r");
    if (isReload) event.preventDefault();
  });
  // El menú del botón derecho incluye «Recargar»; en los campos se deja, para poder pegar.
  window.addEventListener("contextmenu", (event) => {
    if (!isField(event.target)) event.preventDefault();
  });
  for (const type of ["dragover", "drop"]) {
    window.addEventListener(type, (event) => {
      if (!isField(event.target)) event.preventDefault();
    });
  }
}
