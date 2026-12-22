import { useEffect, useState, type FormEvent } from "react";
import { Button } from "../../components/Button";
import { Dialog } from "../../components/Dialog";
import { ErrorMessage, Notice } from "../../components/Notice";
import { PasswordField } from "../../components/PasswordField";
import { useToast } from "../../components/Toast";
import * as api from "../../lib/api";
import { formatDate } from "../../lib/format";
import { useSecret, useTask } from "../../lib/hooks";
import "./RestoreDialog.css";

type Props = { hasVault: boolean; onClose: () => void; onRestored: () => void };

export function RestoreDialog({ hasVault, onClose, onRestored }: Props) {
  const [backups, setBackups] = useState<api.BackupInfo[] | null>(null);
  const [otherFile, setOtherFile] = useState<string | null>(null);
  const [source, setSource] = useState<string | null>(null);
  const [preview, setPreview] = useState<api.BackupPreview | null>(null);
  const [master, setMaster, clearMaster] = useSecret();
  const { busy, error, setError, run } = useTask();
  const toast = useToast();

  useEffect(() => {
    let active = true;
    api.listBackups().then(
      (list) => active && setBackups(list),
      (failure) => {
        if (!active) return;
        setBackups([]);
        setError(api.toApiError(failure).message);
      },
    );
    return () => {
      active = false;
    };
  }, [setError]);

  const close = () => {
    if (!busy) onClose();
  };

  function select(path: string) {
    setSource(path);
    setPreview(null);
    setError(null);
  }

  const chooseFile = () =>
    run(async () => {
      const path = await api.chooseBackupFile();
      if (!path) return;
      setOtherFile(path);
      select(path);
    });

  function submit(event: FormEvent) {
    event.preventDefault();
    if (!source || !master) return;
    void run(async () => {
      if (!preview) {
        setPreview(await api.previewBackup(source, master));
        return;
      }
      try {
        await api.restoreBackup(source, master);
      } catch (failure) {
        // Recuperar bloquea la bóveda y cierra este diálogo: el aviso va fuera de él.
        toast(`No se pudo recuperar la copia. ${api.toApiError(failure).message}`, "error");
        throw failure;
      }
      clearMaster();
      onRestored();
    });
  }

  const option = (path: string, label: string) => (
    <li key={path}>
      <label>
        <input type="radio" name="backup" checked={source === path} disabled={busy} onChange={() => select(path)} />
        <span>{label}</span>
      </label>
    </li>
  );

  return (
    <Dialog title="Recuperar desde una copia" onClose={close} wide>
      <form onSubmit={submit}>
        <fieldset className="backup-list">
          <legend>Elige la copia</legend>
          {backups === null && <p className="muted">Buscando copias…</p>}
          {backups?.length === 0 && !otherFile && (
            <p className="muted">No hay copias en la carpeta elegida. Puedes elegir un archivo.</p>
          )}
          <ul>
            {backups?.map((b) => option(b.path, formatDate(b.createdMs)))}
            {otherFile && !backups?.some((b) => b.path === otherFile) && option(otherFile, otherFile)}
          </ul>
          <Button disabled={busy} onClick={chooseFile}>
            Elegir otro archivo
          </Button>
        </fieldset>
        <PasswordField
          label="Contraseña maestra de esa copia"
          value={master}
          onChange={(value) => {
            setMaster(value);
            setPreview(null);
          }}
          readOnly={busy}
        />
        <div aria-live="polite">
          {preview && (
            <Notice tone="warning">
              <p>
                Copia {preview.createdMs === null ? "sin fecha conocida" : `del ${formatDate(preview.createdMs)}`}, con{" "}
                {preview.entries} {preview.entries === 1 ? "entrada" : "entradas"}.
              </p>
              <p>
                {hasVault
                  ? "Al recuperarla sustituirá a tu bóveda actual, que se conserva aparte. Después tendrás que abrirla con la contraseña de la copia."
                  : "Al recuperarla pasará a ser tu bóveda. Después tendrás que abrirla con esta contraseña."}
              </p>
            </Notice>
          )}
        </div>
        <ErrorMessage error={error} />
        <div className="actions">
          <Button data-autofocus disabled={busy} onClick={close}>
            Cancelar
          </Button>
          <Button type="submit" variant="primary" disabled={busy || !source || !master}>
            {busy ? "Un momento…" : preview ? "Recuperar esta copia" : "Ver contenido"}
          </Button>
        </div>
      </form>
    </Dialog>
  );
}
