import { AnimatePresence } from "motion/react";
import { useState, type FormEvent } from "react";
import { AuthLayout } from "../../components/AuthLayout";
import { Button } from "../../components/Button";
import { ErrorMessage, Notice } from "../../components/Notice";
import { PasswordField } from "../../components/PasswordField";
import { useToast } from "../../components/Toast";
import * as api from "../../lib/api";
import { useSecret, useTask } from "../../lib/hooks";
import { countChars, newMasterProblem } from "../../lib/password";
import { RestoreDialog } from "../restore/RestoreDialog";
import { useTexts } from "../../lib/i18n";

type Props = { orphanBackup: string | null; refresh: () => Promise<void>; onRestored: () => void };

export function SetupScreen({ orphanBackup, refresh, onRestored }: Props) {
  const t = useTexts();
  const toast = useToast();
  const [master, setMaster, clearMaster] = useSecret();
  const [repeat, setRepeat, clearRepeat] = useSecret();
  const [restoring, setRestoring] = useState(false);
  const { busy, error, setError, run } = useTask();

  function submit(event: FormEvent) {
    event.preventDefault();
    const problem = newMasterProblem(master, repeat);
    if (problem) return setError(problem);
    void run(async () => {
      const { backupWarning } = await api.createVault(master);
      clearMaster();
      clearRepeat();
      if (backupWarning) toast(t.app.backupFailed(t.errors[backupWarning]), "warning");
      await refresh();
    });
  }

  return (
    <AuthLayout title={t.setup.title} opening={busy}>
      {orphanBackup && (
        <Notice tone="warning">{t.setup.orphan(orphanBackup)}</Notice>
      )}
      <p className="muted">{t.setup.tip}</p>
      <Notice tone="warning">
        <p>{t.setup.noRecovery}</p>
        <p>{t.setup.testFirst}</p>
      </Notice>
      <form onSubmit={submit}>
        <PasswordField
          label={t.common.masterPassword}
          value={master}
          onChange={setMaster}
          autoComplete="new-password"
          // Con el aviso de recuperación, el foco lo dejaría fuera de la vista.
          autoFocus={!orphanBackup}
          disabled={busy}
          hint={t.setup.count(countChars(master))}
        />
        <PasswordField
          label={t.setup.repeat}
          value={repeat}
          onChange={setRepeat}
          autoComplete="new-password"
          disabled={busy}
        />
        <ErrorMessage error={error} />
        <Button type="submit" variant="primary" disabled={busy || !master || !repeat}>
          {busy ? t.setup.creating : t.setup.create}
        </Button>
      </form>
      <Button variant="link" disabled={busy} onClick={() => setRestoring(true)}>
        {t.common.restoreFromBackup}
      </Button>
      <AnimatePresence propagate>
        {restoring && (
          <RestoreDialog
            hasVault={false}
            onClose={() => setRestoring(false)}
            onRestored={onRestored}
          />
        )}
      </AnimatePresence>
    </AuthLayout>
  );
}
