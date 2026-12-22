import { AnimatePresence } from "motion/react";
import { useState, type FormEvent } from "react";
import { Button } from "../../components/Button";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { Dialog } from "../../components/Dialog";
import { ErrorMessage } from "../../components/Notice";
import { PasswordField } from "../../components/PasswordField";
import { TextArea, TextField } from "../../components/TextField";
import * as api from "../../lib/api";
import { useSecret, useTask } from "../../lib/hooks";
import { PasswordGenerator } from "./PasswordGenerator";
import { useTexts } from "../../lib/i18n";

type Props = {
  entry: api.EntryDetail | null; // null = entrada nueva
  onSaved: (result: api.SaveResult & { id: number }) => void;
  onClose: () => void;
};

export function EntryForm({ entry, onSaved, onClose }: Props) {
  const t = useTexts();
  const initial = {
    name: entry?.name ?? "",
    username: entry?.username ?? "",
    website: entry?.website ?? "",
    notes: entry?.notes ?? "",
  };
  const [fields, setFields] = useState(initial);
  const [password, setPassword, clearPassword] = useSecret();
  const [discarding, setDiscarding] = useState(false);
  const { busy, error, setError, run } = useTask();

  const dirty =
    password !== "" ||
    (Object.keys(initial) as (keyof typeof initial)[]).some((key) => fields[key] !== initial[key]);

  const set = (key: keyof typeof initial) => (event: { target: { value: string } }) =>
    setFields((current) => ({ ...current, [key]: event.target.value }));

  function close() {
    if (busy) return;
    if (dirty) setDiscarding(true);
    else onClose();
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    if (!fields.name.trim()) return setError("name_required");
    if (!entry && !password) return setError("password_required");
    void run(async () => {
      const draft = { ...fields, password: password || null };
      const result = entry
        ? { ...(await api.updateEntry(entry.id, draft)), id: entry.id }
        : await api.addEntry(draft);
      clearPassword();
      onSaved(result);
    });
  }

  return (
    <Dialog title={entry ? t.form.edit : t.form.add} onClose={close} wide>
      <form onSubmit={submit} noValidate>
        <div className="columns">
          <TextField label={t.entry.name} required value={fields.name} onChange={set("name")} data-autofocus readOnly={busy} />
          <TextField label={t.entry.username} value={fields.username} onChange={set("username")} readOnly={busy} />
        </div>
        <PasswordField
          label={t.entry.password}
          required={!entry}
          value={password}
          onChange={setPassword}
          autoComplete="new-password"
          readOnly={busy}
          placeholder={entry ? t.form.keepPassword : undefined}
        />
        <PasswordGenerator disabled={busy} onGenerated={setPassword} />
        <TextField label={t.entry.website} value={fields.website} onChange={set("website")} readOnly={busy} />
        <TextArea label={t.entry.notes} rows={2} value={fields.notes} onChange={set("notes")} readOnly={busy} />
        <ErrorMessage error={error} />
        <div className="actions">
          <Button onClick={close} disabled={busy}>
            {t.common.cancel}
          </Button>
          <Button type="submit" variant="primary" disabled={busy}>
            {busy ? t.form.saving : t.form.save}
          </Button>
        </div>
      </form>
      <AnimatePresence propagate>
        {discarding && (
          <ConfirmDialog
            title={t.form.discardTitle}
            message={t.form.discardMessage}
            confirmLabel={t.form.discard}
            cancelLabel={t.form.keepEditing}
            onCancel={() => setDiscarding(false)}
            onConfirm={onClose}
          />
        )}
      </AnimatePresence>
    </Dialog>
  );
}
