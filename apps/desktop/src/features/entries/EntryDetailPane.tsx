import { motion } from "motion/react";
import { useEffect, useState } from "react";
import { Button } from "../../components/Button";
import { ErrorMessage } from "../../components/Notice";
import * as api from "../../lib/api";
import { rise } from "../../lib/motion";
import { CopyButton } from "./CopyButton";
import { PasswordPanel } from "./PasswordPanel";
import "./EntryDetailPane.css";

type Props = {
  id: number;
  onCopy: (field: api.CopyField) => Promise<boolean>;
  onEdit: (entry: api.EntryDetail) => void;
  onDelete: (entry: api.EntryDetail) => void;
};

// Se monta de nuevo para cada entrada, así nada de la anterior sobrevive.
export function EntryDetailPane({ id, onCopy, onEdit, onDelete }: Props) {
  const [entry, setEntry] = useState<api.EntryDetail | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    api.getEntry(id).then(
      (value) => active && setEntry(value),
      (failure) => active && setError(api.toApiError(failure).message),
    );
    return () => {
      active = false;
    };
  }, [id]);

  if (error) return <ErrorMessage error={error} />;
  // Tarda milisegundos: un «Cargando…» solo parpadearía.
  if (!entry) return null;

  return (
    <motion.article className="detail" {...rise}>
      <header className="detail-header">
        <h1>{entry.name}</h1>
        <div className="detail-actions">
          <Button variant="ghost" icon="edit" onClick={() => onEdit(entry)}>
            Editar
          </Button>
          <Button variant="ghost" icon="trash" onClick={() => onDelete(entry)}>
            Borrar
          </Button>
        </div>
      </header>
      <PasswordPanel id={entry.id} onCopy={() => onCopy("password")} />
      <dl>
        {entry.username && (
          <div className="detail-row">
            <div>
              <dt>Usuario</dt>
              <dd>{entry.username}</dd>
            </div>
            <CopyButton label="Copiar usuario" onCopy={() => onCopy("username")} />
          </div>
        )}
        {entry.website && (
          <div className="detail-row">
            <div>
              <dt>Web</dt>
              <dd>{entry.website}</dd>
            </div>
          </div>
        )}
        {entry.notes && (
          <div className="detail-row">
            <div>
              <dt>Notas</dt>
              <dd className="detail-notes">{entry.notes}</dd>
            </div>
          </div>
        )}
      </dl>
    </motion.article>
  );
}
