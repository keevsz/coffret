import { AnimatePresence } from "motion/react";
import { useState } from "react";
import { Button } from "../../components/Button";
import { ErrorMessage, Notice } from "../../components/Notice";
import { useToast } from "../../components/Toast";
import * as api from "../../lib/api";
import { useTask } from "../../lib/hooks";
import { RestoreDialog } from "../restore/RestoreDialog";
import { useTexts } from "../../lib/i18n";

type Props = {
  backup: api.AppState["backup"];
  refresh: () => Promise<void>;
  onRestored: () => void;
};

export function BackupSection({ backup, refresh, onRestored }: Props) {
  const t = useTexts();
  const toast = useToast();
  const [restoring, setRestoring] = useState(false);
  const { busy, error, run } = useTask();

  const choose = () =>
    run(async () => {
      if ((await api.chooseBackupFolder(t.backup.dialogTitle)) === null) return;
      // La carpeta nueva empieza con una copia, sin esperar al próximo cambio.
      try {
        await api.backupNow();
      } finally {
        await refresh();
      }
    });
  const copyNow = () =>
    run(async () => {
      await api.backupNow();
      await refresh();
      toast(t.backup.copied);
    });
  const stop = () =>
    run(async () => {
      await api.clearBackupFolder();
      await refresh();
    });

  return (
    <section aria-labelledby="backup-title">
      <div className="settings-head">
        <div>
          <h2 id="backup-title">{t.backup.title}</h2>
          <p className="muted">
            {!backup.folder
              ? t.backup.noFolder
              : backup.lastBackupMs === null
                ? t.backup.none
                : t.backup.last(backup.lastBackupMs)}
          </p>
          {backup.folder && <p className="muted settings-path">{backup.folder}</p>}
        </div>
        <Button disabled={busy} onClick={choose}>
          {backup.folder ? t.backup.changeFolder : t.backup.chooseFolder}
        </Button>
      </div>
      <Notice tone="warning">
        {backup.sharesDisk && <p>{t.backup.sameDisk}</p>}
        <p>{t.backup.cloudWarning}</p>
      </Notice>
      <ErrorMessage error={error} />
      <div className="actions actions-start">
        {backup.folder && (
          <Button variant="primary" disabled={busy} onClick={copyNow}>
            {t.backup.copyNow}
          </Button>
        )}
        <Button disabled={busy} onClick={() => setRestoring(true)}>
          {t.backup.restore}
        </Button>
        {backup.folder && (
          <Button variant="ghost" disabled={busy} onClick={stop}>
            {t.backup.stop}
          </Button>
        )}
      </div>
      <AnimatePresence propagate>
        {restoring && <RestoreDialog hasVault onClose={() => setRestoring(false)} onRestored={onRestored} />}
      </AnimatePresence>
    </section>
  );
}
