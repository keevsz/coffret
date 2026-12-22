import { useState, type FormEvent } from "react";
import { Button } from "../../components/Button";
import { Choice } from "../../components/Choice";
import { ErrorMessage } from "../../components/Notice";
import { PasswordField } from "../../components/PasswordField";
import { useToast } from "../../components/Toast";
import * as api from "../../lib/api";
import { useSecret, useTask } from "../../lib/hooks";

const DAYS: api.HelloDays[] = [7, 14, 30];

type Props = { hello: api.AppState["hello"]; refresh: () => Promise<void> };

export function HelloSection({ hello, refresh }: Props) {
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
    if (hello.enabled) apply(() => api.setHelloDays(master, days), "Plazo cambiado.");
    else apply(() => api.enableHello(master, days), "Windows Hello activado.");
  }

  const disable = (
    <Button
      variant="danger"
      disabled={busy}
      onClick={() => apply(api.disableHello, "Windows Hello desactivado.")}
    >
      Desactivar
    </Button>
  );

  const description = !hello.supported
    ? "Este equipo no permite usar Windows Hello aquí. Comprueba que tienes un PIN, huella o cara configurados en Windows. Puedes seguir abriendo la aplicación con tu contraseña maestra."
    : hello.enabled
      ? `Activado. Te pediremos la contraseña maestra cada ${hello.maxDays} días.`
      : "Abre la aplicación con tu PIN, huella o cara. Se mostrará el diálogo de Windows, quizá dos veces.";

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
                {hello.enabled ? "Cambiar plazo" : "Activar"}
              </Button>
            )}
            {hello.enabled && disable}
          </div>
        )}
      </div>
      {editing && (
        <form onSubmit={submit}>
          <Choice
            legend="Pedir la contraseña maestra cada"
            options={DAYS}
            value={days}
            label={(value) => `${value} días`}
            disabled={busy}
            onChange={setDays}
          />
          <PasswordField label="Contraseña maestra" value={master} onChange={setMaster} autoFocus readOnly={busy} />
          <div className="actions actions-start">
            <Button type="submit" variant="primary" disabled={busy || !master || (hello.enabled && days === hello.maxDays)}>
              {busy ? "Comprobando…" : hello.enabled ? "Guardar plazo" : "Activar Windows Hello"}
            </Button>
            <Button variant="ghost" disabled={busy} onClick={close}>
              Cancelar
            </Button>
          </div>
        </form>
      )}
      <ErrorMessage error={error} />
    </section>
  );
}
