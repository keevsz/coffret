import { useCallback, useEffect, useRef } from "react";

type Options = {
  enabled: boolean;
  /** Se acaba de bloquear: pedirlo ya reabriría lo que se quiso cerrar. */
  afterLock: boolean;
  /** Hay algo a medias, como escribir la contraseña o elegir una copia. */
  paused: boolean;
  onOpen: () => void;
};

/**
 * Pide Windows Hello sin pulsar nada: al arrancar, o al volver a la ventana después de un
 * bloqueo. Solo una vez, porque cerrar el diálogo de Windows también devuelve el foco.
 * Devuelve la función para pedirlo a mano, que gasta esa vez.
 */
export function useAutoHello({ enabled, afterLock, paused, onOpen }: Options) {
  const asked = useRef(false);
  const away = useRef(!afterLock || !document.hasFocus());
  const latest = useRef({ paused, onOpen });
  useEffect(() => {
    latest.current = { paused, onOpen };
  });

  const askNow = useCallback(() => {
    asked.current = true;
    latest.current.onOpen();
  }, []);

  useEffect(() => {
    if (!enabled) return;
    const ask = () => {
      if (asked.current || !away.current || latest.current.paused || !document.hasFocus()) return;
      askNow();
    };
    const leave = () => {
      away.current = true;
    };
    ask();
    window.addEventListener("focus", ask);
    window.addEventListener("blur", leave);
    return () => {
      window.removeEventListener("focus", ask);
      window.removeEventListener("blur", leave);
    };
  }, [enabled, askNow]);

  return askNow;
}
