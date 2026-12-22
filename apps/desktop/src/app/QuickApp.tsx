import { useCallback, useEffect, useRef, useState } from "react";
import { QuickSearch } from "../features/quick/QuickSearch";
import { QuickUnlock } from "../features/quick/QuickUnlock";
import { applyAccent } from "../lib/accent";
import * as api from "../lib/api";
import { useLanguage } from "../lib/i18n";
import { Providers } from "./Providers";

/** La ventana que abre el atajo: desbloquear si hace falta, buscar y copiar. */
export function QuickApp() {
  return (
    <Providers>
      <QuickScreens />
    </Providers>
  );
}

function QuickScreens() {
  const { setLanguage } = useLanguage();
  // Oculta no guarda nada: al cerrarse se vacía y al abrirse vuelve a preguntar.
  const [state, setState] = useState<api.AppState | null>(null);
  const [locked, setLocked] = useState(0);
  const visible = useRef(false);
  const version = useRef(0);

  const refresh = useCallback(async () => {
    const mine = ++version.current;
    const next = await api.getState().catch(() => null);
    if (mine !== version.current || !visible.current || !next) return;
    setLanguage(next.preferences.language);
    applyAccent(next.preferences.accent);
    setState(next);
  }, [setLanguage]);

  useEffect(() => {
    const show = (isVisible: boolean) => {
      visible.current = isVisible;
      version.current++;
      setState(null);
      setLocked(0);
      if (isVisible) void refresh();
    };
    const stops = [
      api.onQuickVisible(show),
      api.onUnlocked(() => void refresh()),
      api.onLocked(() => {
        setLocked((count) => count + 1);
        setState((current) => current && { ...current, locked: true });
        void refresh();
      }),
    ];
    return () => stops.forEach((stop) => stop());
  }, [refresh]);

  useEffect(() => {
    const close = (event: KeyboardEvent) => {
      if (event.key === "Escape") void api.closeQuickSearch();
    };
    window.addEventListener("keydown", close);
    return () => window.removeEventListener("keydown", close);
  }, []);

  if (!state) return null;
  if (state.locked) return <QuickUnlock key={locked} state={state} afterLock={locked > 0} refresh={refresh} />;
  return <QuickSearch onDone={() => void api.closeQuickSearch()} />;
}
