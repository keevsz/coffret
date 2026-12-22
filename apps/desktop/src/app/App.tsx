import { CSPProvider } from "@base-ui/react/csp-provider";
import { MotionConfig } from "motion/react";
import { useCallback, useEffect, useRef, useState } from "react";
import { Button } from "../components/Button";
import { ToastProvider, useToast } from "../components/Toast";
import { WindowBar } from "../components/WindowBar";
import { SetupScreen } from "../features/setup/SetupScreen";
import { UnlockScreen } from "../features/unlock/UnlockScreen";
import { VaultScreen } from "../features/entries/VaultScreen";
import * as api from "../lib/api";

export function App() {
  return (
    <CSPProvider disableStyleElements>
      <MotionConfig reducedMotion="user">
        <ToastProvider>
          <Screens />
          <WindowBar />
        </ToastProvider>
      </MotionConfig>
    </CSPProvider>
  );
}

function Screens() {
  const toast = useToast();
  const [state, setState] = useState<api.AppState | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  // Numera las lecturas de estado: una respuesta antigua no puede reabrir la pantalla.
  const version = useRef(0);
  const warned = useRef(false);

  const refresh = useCallback(async () => {
    const mine = ++version.current;
    try {
      const next = await api.getState();
      if (mine !== version.current) return;
      setState(next);
      if (next.backup.settingsDamaged && !warned.current) {
        warned.current = true;
        toast("No se pudieron leer los ajustes. Vuelve a elegir la carpeta de copias.", "warning");
      }
      setLoadError(null);
    } catch (error) {
      if (mine === version.current) setLoadError(api.toApiError(error).message);
    }
  }, [toast]);

  // Cambiar de pantalla desmonta la bóveda, y con ella todo lo que mostraba.
  const hasLocked = useRef(false);
  const forget = useCallback(() => {
    hasLocked.current = true;
    version.current++;
    setState((current) => current && { ...current, locked: true });
  }, []);

  useEffect(() => {
    const unsubscribe = api.onLocked((reason) => {
      forget();
      if (reason === "idle") toast("Contraseñas se ha bloqueado por inactividad.");
      void refresh();
    });
    void refresh();
    return unsubscribe;
  }, [forget, refresh, toast]);

  const lockNow = useCallback(async () => {
    forget();
    try {
      await api.lock();
    } catch (error) {
      toast(api.toApiError(error).message, "error");
    }
    await refresh();
  }, [forget, refresh, toast]);

  if (!state) {
    return (
      <main className="auth" aria-live="polite">
        <div className="auth-card">
          <p>{loadError ?? "Cargando…"}</p>
          {loadError && <Button onClick={() => void refresh()}>Reintentar</Button>}
        </div>
      </main>
    );
  }
  // Una copia recuperada siempre deja la bóveda bloqueada.
  const onRestored = () => {
    toast("Copia recuperada. Escribe la contraseña maestra de esa copia para abrirla.");
    forget();
    void refresh();
  };
  if (!state.exists) return <SetupScreen orphanBackup={state.orphanBackup} refresh={refresh} onRestored={onRestored} />;
  if (state.locked) return <UnlockScreen state={state} afterLock={hasLocked.current} refresh={refresh} onRestored={onRestored} />;
  return <VaultScreen state={state} refresh={refresh} onLock={lockNow} onRestored={onRestored} />;
}
