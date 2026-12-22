import { AnimatePresence } from "motion/react";
import { useState } from "react";
import { Button } from "../../components/Button";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { ErrorMessage, Notice } from "../../components/Notice";
import * as api from "../../lib/api";
import { useTask } from "../../lib/hooks";

type Props = {
  warning: string | null;
  stalePreviousVersion: boolean;
  hasBackupFolder: boolean;
  onDone: () => void;
};

export function MasterChanged({ warning, stalePreviousVersion, hasBackupFolder, onDone }: Props) {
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
        <Notice>
          Contraseña maestra cambiada. Windows Hello se ha desactivado; si quieres usarlo, actívalo de
          nuevo.
        </Notice>
      </div>
      {stalePreviousVersion && (
        <Notice tone="warning">
          No se pudo borrar personal.vault.bak, que aún se abre con la contraseña anterior. Bórralo a
          mano desde la carpeta «Vault» de tu usuario.
        </Notice>
      )}
      {pendingCopy && (
        <>
          <Notice tone="warning">{pendingCopy}</Notice>
          {hasBackupFolder && (
            <div className="actions actions-start">
              <Button disabled={busy} onClick={retry}>
                Volver a hacer la copia
              </Button>
            </div>
          )}
        </>
      )}
      {hasBackupFolder && !pendingCopy && deleted === null && (
        <>
          <p>
            Las copias antiguas siguen abriéndose con la contraseña anterior. Puedes borrarlas y
            conservar solo la última. iCloud puede guardar lo borrado un tiempo.
          </p>
          <div className="actions actions-start">
            <Button variant="danger" onClick={() => setConfirming(true)}>
              Borrar copias antiguas
            </Button>
          </div>
        </>
      )}
      <p role="status">{deleted === null ? "" : `Copias antiguas borradas: ${deleted}.`}</p>
      <ErrorMessage error={error} />
      <div className="actions actions-start">
        <Button onClick={onDone}>Hecho</Button>
      </div>
      <AnimatePresence propagate>
        {confirming && (
          <ConfirmDialog
            title="¿Borrar las copias antiguas?"
            message="Se borrarán todas las copias de la carpeta menos la última. No se puede deshacer desde aquí."
            confirmLabel="Borrar copias"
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
