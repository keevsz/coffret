import { useState, type FormEvent } from "react";
import { Button } from "../../components/Button";
import { Choice } from "../../components/Choice";
import { ErrorMessage } from "../../components/Notice";
import { PasswordField } from "../../components/PasswordField";
import { useToast } from "../../components/Toast";
import * as api from "../../lib/api";
import { useSecret, useTask } from "../../lib/hooks";
import { useTexts } from "../../lib/i18n";

const DAYS: api.HelloDays[] = [7, 14, 30];

type Props = { hello: api.AppState["hello"]; refresh: () => Promise<void> };

export function HelloSection({ hello, refresh }: Props) {
  const t = useTexts();
  const toast = useToast();
  const [master, setMaster, clearMaster] = useSecret();
  const [days, setDays] = useState<api.HelloDays>(hello.maxDays);
  const { busy, error, setError, run } = useTask();
  // null: aún no se ha abierto. Al cerrarlo, el foco vuelve al botón.
  const [editing, setEditing] = useState<boolean | null>(null);

  function close() {
    clearMaster();
    setDays(hello.maxDays);
    setError(null);
    setEditing(false);
  }

  function apply(action: () => Promise<void>, message: string) {
    void run(async () => {
      await action();
      clearMaster();
      setEditing(false);
      await refresh();
      toast(message);
    });
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    if (!master) return;
    if (hello.enabled) apply(() => api.setHelloDays(master, days), t.hello.daysChanged);
    else apply(() => api.enableHello(master, days), t.hello.enabledNow);
  }

  const disable = (
    <Button
      variant="danger"
      disabled={busy}
      onClick={() => apply(api.disableHello, t.hello.disabledNow)}
    >
      {t.hello.disable}
    </Button>
  );

  const description = !hello.supported
    ? t.hello.unsupported
    : hello.enabled
      ? t.hello.enabled(hello.maxDays)
      : t.hello.disabled;

  return (
    <section aria-labelledby="hello-title">
      <div className="settings-head">
        <div>
          <h2 id="hello-title">Windows Hello</h2>
          <p className="muted">{description}</p>
        </div>
        {!editing && (
          <div className="actions">
            {hello.supported && (
              <Button autoFocus={editing === false} disabled={busy} onClick={() => setEditing(true)}>
                {hello.enabled ? t.hello.changeDays : t.hello.enable}
              </Button>
            )}
            {hello.enabled && disable}
          </div>
        )}
      </div>
      {editing && (
        <form onSubmit={submit}>
          <Choice
            legend={t.hello.askEvery}
            options={DAYS}
            value={days}
            label={t.hello.days}
            disabled={busy}
            onChange={setDays}
          />
          <PasswordField label={t.common.masterPassword} value={master} onChange={setMaster} autoFocus readOnly={busy} />
          <div className="actions actions-start">
            <Button type="submit" variant="primary" disabled={busy || !master || (hello.enabled && days === hello.maxDays)}>
              {busy ? t.hello.checking : hello.enabled ? t.hello.saveDays : t.hello.enableHello}
            </Button>
            <Button variant="ghost" disabled={busy} onClick={close}>
              {t.common.cancel}
            </Button>
          </div>
        </form>
      )}
      <ErrorMessage error={error} />
    </section>
  );
}
