import { useState, type FormEvent } from "react";
import { AuthLayout } from "../../components/AuthLayout";
import { Button } from "../../components/Button";
import { ErrorMessage, Notice } from "../../components/Notice";
import { PasswordField } from "../../components/PasswordField";
import { useToast } from "../../components/Toast";
import * as api from "../../lib/api";
import { useSecret, useTask } from "../../lib/hooks";
import { countChars, MIN_MASTER_LENGTH, newMasterProblem } from "../../lib/password";
import { RestoreDialog } from "../restore/RestoreDialog";

type Props = { refresh: () => Promise<void>; onRestored: () => void };

export function SetupScreen({ refresh, onRestored }: Props) {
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
      if (backupWarning) toast(backupWarning, "warning");
      await refresh();
    });
  }

  return (
    <AuthLayout title="Crea tu contraseña maestra">
      <p className="muted">
        Un buen truco: una frase de cinco o más palabras al azar, fácil de recordar para ti.
      </p>
      <Notice tone="warning">Si la olvidas, no hay ninguna forma de recuperar tus contraseñas.</Notice>
      <Notice>Usa solo datos de prueba hasta completar las comprobaciones del diseño.</Notice>
      <form onSubmit={submit}>
        <PasswordField
          label="Contraseña maestra"
          value={master}
          onChange={setMaster}
          autoComplete="new-password"
          autoFocus
          disabled={busy}
          hint={`${countChars(master)} de ${MIN_MASTER_LENGTH} caracteres como mínimo`}
        />
        <PasswordField
          label="Repite la contraseña maestra"
          value={repeat}
          onChange={setRepeat}
          autoComplete="new-password"
          disabled={busy}
        />
        <ErrorMessage error={error} />
        <Button type="submit" variant="primary" disabled={busy || !master || !repeat}>
          {busy ? "Creando…" : "Crear bóveda"}
        </Button>
      </form>
      <Button variant="link" disabled={busy} onClick={() => setRestoring(true)}>
        Recuperar desde una copia
      </Button>
      {restoring && (
        <RestoreDialog
          hasVault={false}
          onClose={() => setRestoring(false)}
          onRestored={onRestored}
        />
      )}
    </AuthLayout>
  );
}
