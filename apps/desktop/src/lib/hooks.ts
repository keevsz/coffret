import { useCallback, useEffect, useRef, useState } from "react";
import { toApiError, type ApiError } from "./api";
import type { Problem } from "./i18n";

/** Estado para una contraseña: se vacía al desmontar. */
export function useSecret() {
  const [value, setValue] = useState("");
  useEffect(() => () => setValue(""), []);
  const clear = useCallback(() => setValue(""), []);
  return [value, setValue, clear] as const;
}

/** Ejecuta una acción a la vez (evita el doble envío) y recoge su error. */
export function useTask() {
  const running = useRef(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<Problem | null>(null);

  const run = useCallback(
    async (action: () => Promise<void>, onError?: (error: ApiError) => void) => {
      if (running.current) return;
      running.current = true;
      setBusy(true);
      setError(null);
      try {
        await action();
      } catch (raw) {
        const failure = toApiError(raw);
        // Cancelar Windows Hello es una decisión; el bloqueo ya cambia de pantalla.
        if (failure.code !== "hello_cancelled" && failure.code !== "locked") {
          setError(failure.code);
        }
        onError?.(failure);
      } finally {
        running.current = false;
        setBusy(false);
      }
    },
    [],
  );

  return { busy, error, setError, run };
}
