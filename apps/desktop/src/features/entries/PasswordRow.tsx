import { useEffect } from "react";
import { Button } from "../../components/Button";
import { ErrorMessage } from "../../components/Notice";
import * as api from "../../lib/api";
import { useSecret, useTask } from "../../lib/hooks";

const VISIBLE_MS = 20_000;

export function PasswordRow({ id, onCopy }: { id: number; onCopy: () => void }) {
  const [password, setPassword, hide] = useSecret();
  const { busy, error, run } = useTask();

  useEffect(() => {
    if (!password) return;
    const timer = window.setTimeout(hide, VISIBLE_MS);
    return () => window.clearTimeout(timer);
  }, [password, hide]);

  const toggle = () => {
    if (password) return hide();
    void run(async () => setPassword(await api.revealPassword(id)));
  };

  return (
    <div className="detail-row">
      <dt>Contraseña</dt>
      <dd>
        <span className="detail-value detail-password">
          {password || (
            <>
              <span aria-hidden="true">••••••••••••</span>
              <span className="visually-hidden">Oculta</span>
            </>
          )}
        </span>
        <Button
          icon={password ? "eyeOff" : "eye"}
          aria-label={password ? "Ocultar contraseña" : "Mostrar contraseña"}
          disabled={busy}
          onClick={toggle}
        >
          {password ? "Ocultar" : "Mostrar"}
        </Button>
        <Button icon="copy" aria-label="Copiar contraseña" onClick={onCopy}>
          Copiar
        </Button>
      </dd>
      <ErrorMessage error={error} />
    </div>
  );
}
