import { AnimatePresence } from "motion/react";
import { useState } from "react";
import { Button } from "../../components/Button";
import { ErrorMessage, Notice } from "../../components/Notice";
import { useToast } from "../../components/Toast";
import * as api from "../../lib/api";
import { formatDate } from "../../lib/format";
import { useTask } from "../../lib/hooks";
import { RestoreDialog } from "../restore/RestoreDialog";

type Props = {
  backup: api.AppState["backup"];
  refresh: () => Promise<void>;
  onRestored: () => void;
};

export function BackupSection({ backup, refresh, onRestored }: Props) {
  const toast = useToast();
  const [restoring, setRestoring] = useState(false);
  const { busy, error, run } = useTask();

  const choose = () =>
    run(async () => {
      if ((await api.chooseBackupFolder()) !== null) await refresh();
    });
  const copyNow = () =>
    run(async () => {
      await api.backupNow();
      await refresh();
      toast("Copia guardada en la carpeta. Si usas iCloud, comprueba allí que se haya subido.");
    });
  const stop = () =>
    run(async () => {
      await api.clearBackupFolder();
      await refresh();
    });

  return (
    <section aria-labelledby="backup-title">
      <h2 id="backup-title">Copias de seguridad</h2>
      {backup.folder ? (
        <>
          <p className="settings-path">Carpeta: {backup.folder}</p>
          <p className="muted">
            Última copia: {backup.lastBackupMs === null ? "todavía no hay ninguna" : formatDate(backup.lastBackupMs)}
          </p>
        </>
      ) : (
        <p className="muted">
          Sin carpeta de copias. Elige una y se guardará una copia cifrada después de cada cambio.
        </p>
      )}
      <Notice tone="warning">
        Si subes las copias a la nube, usa una contraseña maestra larga y que no uses en ningún otro
        sitio: quien consiga el archivo podrá probar contraseñas sin límite.
      </Notice>
      <ErrorMessage error={error} />
      <div className="actions actions-start">
        <Button disabled={busy} onClick={choose}>
          {backup.folder ? "Cambiar carpeta" : "Elegir carpeta"}
        </Button>
        {backup.folder && (
          <>
            <Button variant="primary" disabled={busy} onClick={copyNow}>
              Copiar ahora
            </Button>
            <Button variant="ghost" disabled={busy} onClick={stop}>
              Dejar de usar
            </Button>
          </>
        )}
        <Button disabled={busy} onClick={() => setRestoring(true)}>
          Recuperar una copia
        </Button>
      </div>
      <AnimatePresence propagate>
        {restoring && <RestoreDialog hasVault onClose={() => setRestoring(false)} onRestored={onRestored} />}
      </AnimatePresence>
    </section>
  );
}
