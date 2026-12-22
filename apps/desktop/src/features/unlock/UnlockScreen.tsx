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
import { useTexts } from "../../lib/i18n";

type Props = {
  state: api.AppState;
  afterLock: boolean;
  refresh: () => Promise<void>;
  onRestored: () => void;
};

export function UnlockScreen({ state, afterLock, refresh, onRestored }: Props) {
  const t = useTexts();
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
    <AuthLayout title={t.unlock.title} opening={busy}>
      {enabled && masterDue && (
        <Notice>{t.unlock.masterDue}</Notice>
      )}
      {useHello ? (
        <Button variant="primary" autoFocus disabled={busy} onClick={askHello}>
          {busy ? t.unlock.waitingHello : t.unlock.openWithHello}
        </Button>
      ) : (
        <form onSubmit={submit}>
          <PasswordField label={t.common.masterPassword} value={master} onChange={setMaster} autoFocus readOnly={busy} />
          <Button type="submit" variant="primary" disabled={busy || !master}>
            {busy ? t.unlock.opening : t.unlock.open}
          </Button>
        </form>
      )}
      <ErrorMessage error={error} />
      <p className="visually-hidden" aria-live="polite">
        {busy ? t.unlock.opening : ""}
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
          {preferMaster ? t.unlock.useHello : t.unlock.useMaster}
        </Button>
      )}
      <Button variant="link" disabled={busy} onClick={() => setRestoring(true)}>
        {t.common.restoreFromBackup}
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
