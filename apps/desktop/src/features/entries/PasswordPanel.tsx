import { useEffect } from "react";
import { Button } from "../../components/Button";
import { ErrorMessage } from "../../components/Notice";
import { SwapIcon } from "../../components/SwapIcon";
import * as api from "../../lib/api";
import { useSecret, useTask } from "../../lib/hooks";
import { CopyButton } from "./CopyButton";
import { SecretText } from "./SecretText";
import { useTexts } from "../../lib/i18n";

const VISIBLE_MS = 20_000;

export function PasswordPanel({ id, onCopy }: { id: number; onCopy: () => Promise<boolean> }) {
  const t = useTexts().entry;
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
    <section className="secret" aria-label={t.password}>
      <div className="secret-text">
        <p className="secret-label">{t.password}</p>
        {/* Al ocultarla desaparece en el acto, sin animación de salida. */}
        <p className="secret-value">
          {password ? (
            <SecretText value={password} />
          ) : (
            <>
              <span className="secret-dots" aria-hidden="true">
                ••••••••••••
              </span>
              <span className="visually-hidden">{t.hidden}</span>
            </>
          )}
        </p>
      </div>
      <div className="actions">
        <CopyButton primary label={t.copyPassword} onCopy={onCopy} />
        <Button
          aria-label={password ? t.hidePassword : t.showPassword}
          disabled={busy}
          onClick={toggle}
        >
          <SwapIcon name={password ? "eyeOff" : "eye"} />
          {password ? t.hide : t.show}
        </Button>
      </div>
      <ErrorMessage error={error} />
    </section>
  );
}
