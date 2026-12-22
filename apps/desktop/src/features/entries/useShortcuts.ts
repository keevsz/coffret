import { useEffect, useRef } from "react";

type Shortcuts = {
  onSearch: () => void;
  onAdd: () => void;
  onLock: () => void;
  onEscape: () => void;
};

export function useShortcuts(shortcuts: Shortcuts) {
  const latest = useRef(shortcuts);
  useEffect(() => {
    latest.current = shortcuts;
  });

  useEffect(() => {
    function handle(event: KeyboardEvent) {
      // En Ajustes se está eligiendo un atajo: las teclas son para él.
      if (document.querySelector("[data-recording]")) return;
      const dialogOpen = document.querySelector("[role=dialog][data-open]") !== null;
      const menuOpen = document.querySelector(".select-popup[data-open]") !== null;
      if (event.key === "Escape" && !dialogOpen && !menuOpen) return latest.current.onEscape();
      // AltGr llega como Ctrl+Alt y no debe disparar atajos.
      if (!event.ctrlKey || event.altKey || event.shiftKey) return;
      const key = event.key.toLowerCase();
      if (key !== "f" && key !== "n" && key !== "l") return;
      event.preventDefault();
      if (event.repeat) return;
      // Bloquear funciona siempre; lo demás no interrumpe un diálogo.
      if (key === "l") latest.current.onLock();
      else if (dialogOpen) return;
      else if (key === "f") latest.current.onSearch();
      else latest.current.onAdd();
    }
    window.addEventListener("keydown", handle, true);
    return () => window.removeEventListener("keydown", handle, true);
  }, []);
}
