import { AnimatePresence } from "motion/react";
import { useState, type FormEvent } from "react";
import { AuthLayout } from "../../components/AuthLayout";
import { Button } from "../../components/Button";
import { ErrorMessage, Notice } from "../../components/Notice";
import { PasswordField } from "../../components/PasswordField";
import * as api from "../../lib/api";
import { useSecret, useTask } from "../../lib/hooks";
import { RestoreDialog } from "../restore/RestoreDialog";

type Props = { state: api.AppState; refresh: () => Promise<void>; onRestored: () => void };

export function UnlockScreen({ state, refresh, onRestored }: Props) {
  const [master, setMaster, clearMaster] = useSecret();
  const [restoring, setRestoring] = useState(false);
  const [opening, setOpening] = useState<"master" | "hello" | null>(null);
  const { busy, error, run } = useTask();
  const { enabled, masterDue } = state.hello;
  const useHello = enabled && !masterDue;

  function open(method: "master" | "hello") {
    void run(
      async () => {
        setOpening(method);
        if (method === "hello") await api.unlockWithHello();
        else await api.unlock(master);
        clearMaster();
        await refresh();
      },
      // Un fallo de Windows Hello puede hacer que ahora toque la contraseña maestra.
      () => void refresh(),
    );
  }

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
      {useHello && (
        <>
          <Button variant="primary" autoFocus disabled={busy} onClick={() => open("hello")}>
            {busy && opening === "hello" ? "Abriendo…" : "Abrir con Windows Hello"}
          </Button>
          <p className="muted">O usa tu contraseña maestra:</p>
        </>
      )}
      <form onSubmit={submit}>
        <PasswordField
          label="Contraseña maestra"
          value={master}
          onChange={setMaster}
          autoFocus={!useHello}
          readOnly={busy}
        />
        <Button type="submit" variant={useHello ? "secondary" : "primary"} disabled={busy || !master}>
          {busy && opening === "master" ? "Abriendo…" : "Abrir"}
        </Button>
      </form>
      <ErrorMessage error={error} />
      <p className="visually-hidden" aria-live="polite">
        {busy ? "Abriendo…" : ""}
      </p>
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
