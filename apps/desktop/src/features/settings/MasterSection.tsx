import { useState, type FormEvent } from "react";
import { Button } from "../../components/Button";
import { ErrorMessage } from "../../components/Notice";
import { PasswordField } from "../../components/PasswordField";
import * as api from "../../lib/api";
import { useSecret, useTask } from "../../lib/hooks";
import { newMasterProblem } from "../../lib/password";
import { MasterChanged } from "./MasterChanged";

type Props = { hasBackupFolder: boolean; refresh: () => Promise<void> };

export function MasterSection({ hasBackupFolder, refresh }: Props) {
  const [current, setCurrent, clearCurrent] = useSecret();
  const [next, setNext, clearNext] = useSecret();
  const [repeat, setRepeat, clearRepeat] = useSecret();
  const [changed, setChanged] = useState<api.ChangeResult | null>(null);
  const { busy, error, setError, run } = useTask();
  // null: aún no se ha abierto. Al cerrarlo, el foco vuelve al botón.
  const [editing, setEditing] = useState<boolean | null>(null);

  function close() {
    clearCurrent();
    clearNext();
    clearRepeat();
    setError(null);
    setEditing(false);
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    const problem = newMasterProblem(next, repeat);
    if (problem) return setError(problem);
    void run(async () => {
      const result = await api.changeMaster(current, next);
      close();
      setChanged(result);
      await refresh();
    });
  }

  return (
    <section aria-labelledby="master-title">
      <div className="settings-head">
        <div>
          <h2 id="master-title">Contraseña maestra</h2>
          <p className="muted">Es la llave de todo. Si la olvidas, no se puede recuperar.</p>
        </div>
        {!editing && !changed && (
          <Button autoFocus={editing === false} onClick={() => setEditing(true)}>
            Cambiar
          </Button>
        )}
      </div>
      {changed ? (
        <MasterChanged
          warning={changed.backupWarning}
          stalePreviousVersion={changed.stalePreviousVersion}
          hasBackupFolder={hasBackupFolder}
          onDone={() => setChanged(null)}
        />
      ) : editing ? (
        <form onSubmit={submit}>
          <PasswordField label="Contraseña actual" value={current} onChange={setCurrent} autoFocus readOnly={busy} />
          <PasswordField
            label="Contraseña nueva"
            value={next}
            onChange={setNext}
            autoComplete="new-password"
            readOnly={busy}
            hint="Al menos 12 caracteres. Mejor una frase de cinco o más palabras al azar."
          />
          <PasswordField
            label="Repite la contraseña nueva"
            value={repeat}
            onChange={setRepeat}
            autoComplete="new-password"
            readOnly={busy}
          />
          <ErrorMessage error={error} />
          <div className="actions actions-start">
            <Button type="submit" variant="primary" disabled={busy || !current || !next || !repeat}>
              {busy ? "Cambiando…" : "Cambiar contraseña"}
            </Button>
            <Button variant="ghost" disabled={busy} onClick={close}>
              Cancelar
            </Button>
          </div>
        </form>
      ) : null}
    </section>
  );
}
