import { motion } from "motion/react";
import { useEffect, useState } from "react";
import { Button } from "../../components/Button";
import { ErrorMessage } from "../../components/Notice";
import { useToast } from "../../components/Toast";
import * as api from "../../lib/api";
import { rise } from "../../lib/motion";
import { CopyButton } from "./CopyButton";
import { PasswordAdvice } from "./PasswordAdvice";
import { PasswordPanel } from "./PasswordPanel";
import { useTexts, type Problem } from "../../lib/i18n";
import "./EntryDetailPane.css";

type Props = {
  id: number;
  issue: api.PasswordIssue | undefined;
  onCopy: (field: api.CopyField) => Promise<boolean>;
  onEdit: (entry: api.EntryDetail) => void;
  onDelete: (entry: api.EntryDetail) => void;
};

// Se monta de nuevo para cada entrada, así nada de la anterior sobrevive.
export function EntryDetailPane({ id, issue, onCopy, onEdit, onDelete }: Props) {
  const texts = useTexts();
  const t = texts.entry;
  const toast = useToast();
  const [entry, setEntry] = useState<api.EntryDetail | null>(null);
  const [error, setError] = useState<Problem | null>(null);

  useEffect(() => {
    let active = true;
    api.getEntry(id).then(
      (value) => active && setEntry(value),
      (failure) => active && setError(api.toApiError(failure).code),
    );
    return () => {
      active = false;
    };
  }, [id]);

  async function openWebsite() {
    try {
      await api.openWebsite(id);
    } catch (failure) {
      const { code } = api.toApiError(failure);
      if (code !== "locked") toast(texts.errors[code], "error");
    }
  }

  if (error) return <ErrorMessage error={error} />;
  // Tarda milisegundos: un «Cargando…» solo parpadearía.
  if (!entry) return null;

  return (
    <motion.article className="detail" {...rise}>
      <header className="detail-header">
        <h1>{entry.name}</h1>
        <div className="detail-actions">
          <Button variant="ghost" icon="edit" onClick={() => onEdit(entry)}>
            {t.edit}
          </Button>
          <Button variant="ghost" icon="trash" onClick={() => onDelete(entry)}>
            {t.delete}
          </Button>
        </div>
      </header>
      <PasswordPanel id={entry.id} onCopy={() => onCopy("password")} />
      {issue && <PasswordAdvice issue={issue} />}
      <dl>
        {entry.username && (
          <div className="detail-row">
            <div>
              <dt>{t.username}</dt>
              <dd>{entry.username}</dd>
            </div>
            <CopyButton label={t.copyUsername} onCopy={() => onCopy("username")} />
          </div>
        )}
        {entry.website && (
          <div className="detail-row">
            <div>
              <dt>{t.website}</dt>
              <dd>{entry.website}</dd>
            </div>
            <Button icon="open" aria-label={t.openWebsite} onClick={() => void openWebsite()}>
              {t.open}
            </Button>
          </div>
        )}
        {entry.notes && (
          <div className="detail-row">
            <div>
              <dt>{t.notes}</dt>
              <dd className="detail-notes">{entry.notes}</dd>
            </div>
          </div>
        )}
      </dl>
    </motion.article>
  );
}
