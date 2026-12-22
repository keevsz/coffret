import { useState, type FormEvent } from "react";
import { Button } from "../../components/Button";
import { ErrorMessage } from "../../components/Notice";
import { PasswordField } from "../../components/PasswordField";
import * as api from "../../lib/api";
import { useSecret, useTask } from "../../lib/hooks";
import { newMasterProblem } from "../../lib/password";
import { MasterChanged } from "./MasterChanged";
import { useTexts } from "../../lib/i18n";

type Props = { hasBackupFolder: boolean; refresh: () => Promise<void> };

export function MasterSection({ hasBackupFolder, refresh }: Props) {
  const t = useTexts();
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
          <h2 id="master-title">{t.common.masterPassword}</h2>
          <p className="muted">{t.master.hint}</p>
        </div>
        {!editing && !changed && (
          <Button autoFocus={editing === false} onClick={() => setEditing(true)}>
            {t.master.change}
          </Button>
        )}
      </div>
      {changed ? (
        <MasterChanged
          warning={changed.backupWarning}
          stalePreviousVersion={changed.stalePreviousVersion}
          staleAsides={changed.staleAsides}
          hasBackupFolder={hasBackupFolder}
          onDone={() => setChanged(null)}
        />
      ) : editing ? (
        <form onSubmit={submit}>
          <PasswordField label={t.master.current} value={current} onChange={setCurrent} autoFocus readOnly={busy} />
          <PasswordField
            label={t.master.next}
            value={next}
            onChange={setNext}
            autoComplete="new-password"
            readOnly={busy}
            hint={t.master.nextHint}
          />
          <PasswordField
            label={t.master.repeat}
            value={repeat}
            onChange={setRepeat}
            autoComplete="new-password"
            readOnly={busy}
          />
          <ErrorMessage error={error} />
          <div className="actions actions-start">
            <Button type="submit" variant="primary" disabled={busy || !current || !next || !repeat}>
              {busy ? t.master.changing : t.master.submit}
            </Button>
            <Button variant="ghost" disabled={busy} onClick={close}>
              {t.common.cancel}
            </Button>
          </div>
        </form>
      ) : null}
    </section>
  );
}
