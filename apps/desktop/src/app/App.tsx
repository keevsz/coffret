import { CSPProvider } from "@base-ui/react/csp-provider";
import { MotionConfig } from "motion/react";
import { useCallback, useEffect, useRef, useState } from "react";
import { Button } from "../components/Button";
import { ToastProvider, useToast } from "../components/Toast";
import { WindowBar } from "../components/WindowBar";
import { SetupScreen } from "../features/setup/SetupScreen";
import { UnlockScreen } from "../features/unlock/UnlockScreen";
import { VaultScreen } from "../features/entries/VaultScreen";
import { applyAccent } from "../lib/accent";
import * as api from "../lib/api";
import { LanguageProvider, useLanguage, type Problem } from "../lib/i18n";

export function App() {
  return (
    <CSPProvider disableStyleElements>
      <MotionConfig reducedMotion="user">
        <LanguageProvider>
          <ToastProvider>
            <Screens />
            <WindowBar />
          </ToastProvider>
        </LanguageProvider>
      </MotionConfig>
    </CSPProvider>
  );
}

function Screens() {
  const toast = useToast();
  const { t, setLanguage } = useLanguage();
  const [state, setState] = useState<api.AppState | null>(null);
  const [loadError, setLoadError] = useState<Problem | null>(null);
  // Numera las lecturas de estado: una respuesta antigua no puede reabrir la pantalla.
  const version = useRef(0);
  const warned = useRef(false);

  const refresh = useCallback(async () => {
    const mine = ++version.current;
    try {
      const next = await api.getState();
      if (mine !== version.current) return;
      setState(next);
      setLanguage(next.preferences.language);
      applyAccent(next.preferences.accent);
      if (next.backup.settingsDamaged && !warned.current) {
        warned.current = true;
        toast(t.app.settingsDamaged, "warning");
      }
      setLoadError(null);
    } catch (error) {
      if (mine === version.current) setLoadError(api.toApiError(error).code);
    }
  }, [setLanguage, t, toast]);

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
      if (reason === "idle") toast(t.app.lockedByIdle);
      void refresh();
    });
    void refresh();
    return unsubscribe;
  }, [forget, refresh, t, toast]);

  const lockNow = useCallback(async () => {
    forget();
    try {
      await api.lock();
    } catch (error) {
      toast(t.errors[api.toApiError(error).code], "error");
    }
    await refresh();
  }, [forget, refresh, t, toast]);

  if (!state) {
    return (
      <main className="auth" aria-live="polite">
        <div className="auth-card">
          {/* Leer el estado tarda milisegundos: un «Cargando…» solo parpadearía. */}
          {loadError && (
            <>
              <p>{t.errors[loadError]}</p>
              <Button onClick={() => void refresh()}>{t.common.retry}</Button>
            </>
          )}
        </div>
      </main>
    );
  }
  // Una copia recuperada siempre deja la bóveda bloqueada.
  const onRestored = () => {
    toast(t.app.restored);
    forget();
    void refresh();
  };
  if (!state.exists) return <SetupScreen orphanBackup={state.orphanBackup} refresh={refresh} onRestored={onRestored} />;
  if (state.locked) return <UnlockScreen state={state} afterLock={hasLocked.current} refresh={refresh} onRestored={onRestored} />;
  return <VaultScreen state={state} refresh={refresh} onLock={lockNow} onRestored={onRestored} />;
}
