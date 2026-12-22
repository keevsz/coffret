import { AnimatePresence } from "motion/react";
import { useState, type FormEvent } from "react";
import { AuthLayout } from "../../components/AuthLayout";
import { Button } from "../../components/Button";
import { ErrorMessage, Notice } from "../../components/Notice";
import { PasswordField } from "../../components/PasswordField";
import * as api from "../../lib/api";
import { useSecret, useTask } from "../../lib/hooks";
import { RestoreDialog } from "../restore/RestoreDialog";
import { useAutoHello } from "./useAutoHello";

type Props = {
  state: api.AppState;
  afterLock: boolean;
  refresh: () => Promise<void>;
  onRestored: () => void;
};

export function UnlockScreen({ state, afterLock, refresh, onRestored }: Props) {
  const [master, setMaster, clearMaster] = useSecret();
  const [restoring, setRestoring] = useState(false);
  const { busy, error, run } = useTask();
  const { enabled, masterDue } = state.hello;
  const canUseHello = enabled && !masterDue;
  const [preferMaster, setPreferMaster] = useState(false);
  const useHello = canUseHello && !preferMaster;

  function open(method: "master" | "hello") {
    void run(
      async () => {
        if (method === "hello") await api.unlockWithHello();
        else await api.unlock(master);
        clearMaster();
        await refresh();
      },
      // Un fallo de Windows Hello puede hacer que ahora toque la contraseña maestra.
      (failure) => {
        if (method === "hello" && failure.code !== "hello_cancelled") setPreferMaster(true);
        void refresh();
      },
    );
  }

  const askHello = useAutoHello({
    enabled: canUseHello,
    afterLock,
    paused: preferMaster || restoring,
    onOpen: () => open("hello"),
  });

  function submit(event: FormEvent) {
    event.preventDefault();
    if (master) open("master");
  }

  return (
    <AuthLayout title="Bóveda bloqueada" opening={busy}>
      {enabled && masterDue && (
        <Notice>
          Hoy toca escribir la contraseña maestra, para que no se te olvide. Después podrás volver a
          usar Windows Hello.
        </Notice>
      )}
      {useHello ? (
        <Button variant="primary" autoFocus disabled={busy} onClick={askHello}>
          {busy ? "Esperando a Windows Hello…" : "Abrir con Windows Hello"}
        </Button>
      ) : (
        <form onSubmit={submit}>
          <PasswordField label="Contraseña maestra" value={master} onChange={setMaster} autoFocus readOnly={busy} />
          <Button type="submit" variant="primary" disabled={busy || !master}>
            {busy ? "Abriendo…" : "Abrir"}
          </Button>
        </form>
      )}
      <ErrorMessage error={error} />
      <p className="visually-hidden" aria-live="polite">
        {busy ? "Abriendo…" : ""}
      </p>
      {canUseHello && (
        <Button
          variant="link"
          disabled={busy}
          onClick={() => {
            clearMaster();
            setPreferMaster(!preferMaster);
          }}
        >
          {preferMaster ? "Usar Windows Hello" : "Usar la contraseña maestra"}
        </Button>
      )}
      <Button variant="link" disabled={busy} onClick={() => setRestoring(true)}>
        Recuperar desde una copia
      </Button>
      <AnimatePresence propagate>
        {restoring && (
          <RestoreDialog
            hasVault
            onClose={() => setRestoring(false)}
            onRestored={() => {
              setRestoring(false);
              clearMaster();
              onRestored();
            }}
          />
        )}
      </AnimatePresence>
    </AuthLayout>
  );
}
