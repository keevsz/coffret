import { useTask } from "../lib/hooks";
import { Button } from "./Button";
import { Dialog } from "./Dialog";
import { ErrorMessage } from "./Notice";
import { useTexts } from "../lib/i18n";

type Props = {
  title: string;
  message: string;
  confirmLabel: string;
  cancelLabel?: string;
  onConfirm: () => void | Promise<void>;
  onCancel: () => void;
};

export function ConfirmDialog({ title, message, confirmLabel, cancelLabel, onConfirm, onCancel }: Props) {
  const t = useTexts();
  const { busy, error, run } = useTask();
  const cancel = () => {
    if (!busy) onCancel();
  };
  return (
    <Dialog title={title} onClose={cancel}>
      <p>{message}</p>
      <ErrorMessage error={error} />
      <div className="actions">
        <Button data-autofocus onClick={cancel} disabled={busy}>
          {cancelLabel ?? t.common.cancel}
        </Button>
        <Button variant="danger" disabled={busy} onClick={() => run(async () => onConfirm())}>
          {confirmLabel}
        </Button>
      </div>
    </Dialog>
  );
}
