import { useEffect } from "react";
import * as api from "../../lib/api";

const EVERY_MS = 10_000;
const EVENTS = ["keydown", "pointerdown", "pointermove", "wheel"] as const;

/** Retrasa el bloqueo automático mientras se usa la ventana. */
export function useActivityReport() {
  useEffect(() => {
    let last = 0;
    const report = () => {
      if (Date.now() - last < EVERY_MS) return;
      last = Date.now();
      api.reportActivity().catch(() => {});
    };
    // En captura, para que también cuente lo que se hace dentro de los diálogos.
    const options = { capture: true, passive: true };
    EVENTS.forEach((name) => window.addEventListener(name, report, options));
    return () => EVENTS.forEach((name) => window.removeEventListener(name, report, options));
  }, []);
}
