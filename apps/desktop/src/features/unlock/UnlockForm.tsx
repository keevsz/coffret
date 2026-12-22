import { Button } from "../../components/Button";
import { ErrorMessage, Notice } from "../../components/Notice";
import { PasswordField } from "../../components/PasswordField";
import { useTexts } from "../../lib/i18n";
import type { Unlock } from "./useUnlock";

export function UnlockForm({ unlock }: { unlock: Unlock }) {
  const t = useTexts();
  const { master, setMaster, busy, error, askHello, canUseHello, masterDue, useHello, submit, switchMethod } = unlock;
  return (
    <>
      {masterDue && <Notice>{t.unlock.masterDue}</Notice>}
      {useHello ? (
        <Button variant="primary" autoFocus disabled={busy} onClick={askHello}>
          {busy ? t.unlock.waitingHello : t.unlock.openWithHello}
        </Button>
      ) : (
        <form onSubmit={submit}>
          <PasswordField label={t.common.masterPassword} value={master} onChange={setMaster} autoFocus readOnly={busy} />
          <Button type="submit" variant="primary" disabled={busy || !master}>
            {busy ? t.unlock.opening : t.unlock.open}
          </Button>
        </form>
      )}
      <ErrorMessage error={error} />
      <p className="visually-hidden" aria-live="polite">
        {busy ? t.unlock.opening : ""}
      </p>
      {canUseHello && (
        <Button variant="link" disabled={busy} onClick={switchMethod}>
          {useHello ? t.unlock.useMaster : t.unlock.useHello}
        </Button>
      )}
    </>
  );
}
