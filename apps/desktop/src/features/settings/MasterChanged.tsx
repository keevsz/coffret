import { AnimatePresence } from "motion/react";
import { useState } from "react";
import { Button } from "../../components/Button";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { ErrorMessage, Notice } from "../../components/Notice";
import * as api from "../../lib/api";
import { useTask } from "../../lib/hooks";
import { useTexts, type Problem } from "../../lib/i18n";

type Props = {
  warning: Problem | null;
  stalePreviousVersion: boolean;
  hasBackupFolder: boolean;
  onDone: () => void;
};

export function MasterChanged({ warning, stalePreviousVersion, hasBackupFolder, onDone }: Props) {
  const t = useTexts();
  // Sin una copia nueva correcta, borrar las antiguas dejaría solo copias con la clave anterior.
  const [pendingCopy, setPendingCopy] = useState(warning);
  const [confirming, setConfirming] = useState(false);
  const [deleted, setDeleted] = useState<number | null>(null);
  const { busy, error, run } = useTask();

  const retry = () =>
    run(async () => {
      await api.backupNow();
      setPendingCopy(null);
    });

  return (
    <>
      <div role="status">
        <Notice>{t.master.changed}</Notice>
      </div>
      {stalePreviousVersion && (
        <Notice tone="warning">{t.master.stale}</Notice>
      )}
      {pendingCopy && (
        <>
          <Notice tone="warning">{t.app.backupFailed(t.errors[pendingCopy])}</Notice>
          {hasBackupFolder && (
            <div className="actions actions-start">
              <Button disabled={busy} onClick={retry}>
                {t.master.copyAgain}
              </Button>
            </div>
          )}
        </>
      )}
      {hasBackupFolder && !pendingCopy && deleted === null && (
        <>
          <p>{t.master.oldCopies}</p>
          <div className="actions actions-start">
            <Button variant="danger" onClick={() => setConfirming(true)}>
              {t.master.deleteOld}
            </Button>
          </div>
        </>
      )}
      <p role="status">{deleted === null ? "" : t.master.deletedOld(deleted)}</p>
      <ErrorMessage error={error} />
      <div className="actions actions-start">
        <Button onClick={onDone}>{t.master.done}</Button>
      </div>
      <AnimatePresence propagate>
        {confirming && (
          <ConfirmDialog
            title={t.master.deleteTitle}
            message={t.master.deleteMessage}
            confirmLabel={t.master.deleteConfirm}
            onCancel={() => setConfirming(false)}
            onConfirm={async () => {
              setDeleted(await api.deleteOldBackups());
              setConfirming(false);
            }}
          />
        )}
      </AnimatePresence>
    </>
  );
}
