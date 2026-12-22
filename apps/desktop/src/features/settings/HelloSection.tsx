import { useState, type FormEvent } from "react";
import { Button } from "../../components/Button";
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
  const { busy, error, run } = useTask();

  function apply(action: () => Promise<void>, message: string) {
    void run(async () => {
      await action();
      clearMaster();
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

  return (
    <section aria-labelledby="hello-title">
      <h2 id="hello-title">Windows Hello</h2>
      {!hello.supported ? (
        <>
          <p className="muted">
            Este equipo no permite usar Windows Hello aquí. Comprueba que tienes un PIN, huella o cara
            configurados en Windows. Puedes seguir abriendo la aplicación con tu contraseña maestra.
          </p>
          {hello.enabled && <div className="actions actions-start">{disable}</div>}
        </>
      ) : (
        <>
          <p className="muted">
            {hello.enabled
              ? `Activado. Te pediremos la contraseña maestra cada ${hello.maxDays} días.`
              : "Abre la aplicación con tu PIN, huella o cara. Se mostrará el diálogo de Windows, quizá dos veces."}
          </p>
          <form onSubmit={submit}>
            <fieldset className="days" disabled={busy}>
              <legend>Pedir la contraseña maestra cada</legend>
              {DAYS.map((value) => (
                <label key={value}>
                  <input type="radio" name="days" checked={days === value} onChange={() => setDays(value)} />
                  {value} días
                </label>
              ))}
            </fieldset>
            <PasswordField label="Contraseña maestra" value={master} onChange={setMaster} readOnly={busy} />
            <ErrorMessage error={error} />
            <div className="actions actions-start">
              <Button
                type="submit"
                variant="primary"
                disabled={busy || !master || (hello.enabled && days === hello.maxDays)}
              >
                {busy ? "Comprobando…" : hello.enabled ? "Cambiar plazo" : "Activar Windows Hello"}
              </Button>
              {hello.enabled && disable}
            </div>
          </form>
        </>
      )}
      {!hello.supported && <ErrorMessage error={error} />}
    </section>
  );
}
