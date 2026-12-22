import { useEffect, useState, type FormEvent } from "react";
import { Button } from "../../components/Button";
import { Dialog } from "../../components/Dialog";
import { ErrorMessage, Notice } from "../../components/Notice";
import { PasswordField } from "../../components/PasswordField";
import { useToast } from "../../components/Toast";
import * as api from "../../lib/api";
import { useSecret, useTask } from "../../lib/hooks";
import { useTexts } from "../../lib/i18n";
import "./RestoreDialog.css";

type Props = { hasVault: boolean; onClose: () => void; onRestored: () => void };

export function RestoreDialog({ hasVault, onClose, onRestored }: Props) {
  const t = useTexts();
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
        setError(api.toApiError(failure).code);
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
      const path = await api.chooseBackupFile(t.restore.dialogTitle);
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
        toast(t.restore.failed(t.errors[api.toApiError(failure).code]), "error");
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
    <Dialog title={t.common.restoreFromBackup} onClose={close} wide>
      <form onSubmit={submit}>
        <fieldset className="backup-list">
          <legend>{t.restore.choose}</legend>
          {backups === null && <p className="muted">{t.restore.searching}</p>}
          {backups?.length === 0 && !otherFile && (
            <p className="muted">{t.restore.none}</p>
          )}
          <ul>
            {backups?.map((b) => option(b.path, t.backup.date(b.createdMs)))}
            {otherFile && !backups?.some((b) => b.path === otherFile) && option(otherFile, otherFile)}
          </ul>
          <Button disabled={busy} onClick={chooseFile}>
            {t.restore.otherFile}
          </Button>
        </fieldset>
        <PasswordField
          label={t.restore.master}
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
              <p>{t.restore.found(preview.createdMs, preview.entries)}</p>
              <p>{hasVault ? t.restore.replaces : t.restore.becomes}</p>
            </Notice>
          )}
        </div>
        <ErrorMessage error={error} />
        <div className="actions">
          <Button data-autofocus disabled={busy} onClick={close}>
            {t.common.cancel}
          </Button>
          <Button type="submit" variant="primary" disabled={busy || !source || !master}>
            {busy ? t.common.moment : preview ? t.restore.confirm : t.restore.preview}
          </Button>
        </div>
      </form>
    </Dialog>
  );
}
