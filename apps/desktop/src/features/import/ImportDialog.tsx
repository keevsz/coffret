import { useState } from "react";
import { Button } from "../../components/Button";
import { Dialog } from "../../components/Dialog";
import { ErrorMessage, Notice } from "../../components/Notice";
import * as api from "../../lib/api";
import { useTask } from "../../lib/hooks";
import { useTexts } from "../../lib/i18n";
import "./ImportDialog.css";

type Props = {
  source: string;
  preview: api.ImportPreview;
  onImported: (result: api.SaveResult) => void;
  onClose: () => void;
};

/** Primero dice qué va a pasar; al terminar, recuerda borrar el archivo, que no va cifrado. */
export function ImportDialog({ source, preview, onImported, onClose }: Props) {
  const t = useTexts();
  const { busy, error, run } = useTask();
  const [added, setAdded] = useState<number | null>(null);
  const close = () => {
    if (!busy) onClose();
  };

  const confirm = () =>
    run(async () => {
      const result = await api.importEntries(source);
      setAdded(result.added);
      onImported(result);
    });

  return (
    <Dialog title={t.import.title} onClose={close}>
      <div className="import-summary" aria-live="polite">
        {added === null ? (
          <>
            <p>{t.import.found(preview.new)}</p>
            {preview.repeated > 0 && <p className="muted">{t.import.repeated(preview.repeated)}</p>}
            {preview.skipped > 0 && <p className="muted">{t.import.skipped(preview.skipped)}</p>}
            {preview.new > 0 && <p className="muted">{t.import.leftOut}</p>}
          </>
        ) : (
          <>
            <p>{t.import.added(added)}</p>
            <Notice tone="warning">
              <p>{t.import.deleteFile}</p>
              <p className="import-path">{source}</p>
            </Notice>
          </>
        )}
      </div>
      <ErrorMessage error={error} />
      <div className="actions">
        {added === null && preview.new > 0 ? (
          <>
            <Button data-autofocus disabled={busy} onClick={close}>
              {t.common.cancel}
            </Button>
            <Button variant="primary" disabled={busy} onClick={confirm}>
              {busy ? t.common.moment : t.import.confirm}
            </Button>
          </>
        ) : (
          <Button variant="primary" onClick={close}>
            {t.master.done}
          </Button>
        )}
      </div>
    </Dialog>
  );
}
