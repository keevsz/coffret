import { useEffect, useState } from "react";
import { Button } from "../../components/Button";
import { ErrorMessage } from "../../components/Notice";
import * as api from "../../lib/api";
import { PasswordRow } from "./PasswordRow";
import "./EntryDetailPane.css";

type Props = {
  id: number;
  onCopy: (field: api.CopyField) => void;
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
  if (!entry) return <p className="placeholder">Cargando…</p>;

  return (
    <article className="detail">
      <header className="detail-header">
        <h2>{entry.name}</h2>
        <Button icon="edit" onClick={() => onEdit(entry)}>
          Editar
        </Button>
        <Button variant="danger" icon="trash" onClick={() => onDelete(entry)}>
          Borrar
        </Button>
      </header>
      <dl>
        <div className="detail-row">
          <dt>Usuario</dt>
          <dd>
            <span className="detail-value">{entry.username || <span className="muted">Sin usuario</span>}</span>
            {entry.username && (
              <Button icon="copy" aria-label="Copiar usuario" onClick={() => onCopy("username")}>
                Copiar
              </Button>
            )}
          </dd>
        </div>
        <PasswordRow id={entry.id} onCopy={() => onCopy("password")} />
        <div className="detail-row">
          <dt>Web</dt>
          <dd>
            <span className="detail-value">{entry.website || <span className="muted">Sin web</span>}</span>
          </dd>
        </div>
        <div className="detail-row">
          <dt>Notas</dt>
          <dd>
            <span className="detail-value detail-notes">
              {entry.notes || <span className="muted">Sin notas</span>}
            </span>
          </dd>
        </div>
      </dl>
    </article>
  );
}
