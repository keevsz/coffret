import { motion } from "motion/react";
import type { KeyboardEvent } from "react";
import { Button } from "../../components/Button";
import { ErrorMessage } from "../../components/Notice";
import type { EntrySummary } from "../../lib/api";
import { slide } from "../../lib/motion";
import "./EntryList.css";

const COLORS = 6;
const colorOf = (name: string) =>
  [...name].reduce((sum, char) => (sum * 31 + (char.codePointAt(0) ?? 0)) % 997, 7) % COLORS;

type Props = {
  entries: EntrySummary[] | null;
  query: string;
  error: string | null;
  selectedId: number | null;
  onSelect: (id: number) => void;
  onAdd: () => void;
};

export function EntryList({ entries, query, error, selectedId, onSelect, onAdd }: Props) {
  // Solo un elemento entra con Tab; dentro se navega con las flechas.
  const tabbableId = entries?.some((e) => e.id === selectedId) ? selectedId : entries?.[0]?.id;

  function move(event: KeyboardEvent<HTMLUListElement>) {
    const items = [...event.currentTarget.querySelectorAll("button")];
    const current = items.indexOf(event.target as HTMLButtonElement);
    const targets: Record<string, number> = {
      ArrowDown: Math.min(current + 1, items.length - 1),
      ArrowUp: Math.max(current - 1, 0),
      Home: 0,
      End: items.length - 1,
    };
    const next = targets[event.key];
    const entry = next === undefined ? undefined : entries?.[next];
    if (next === undefined || !entry) return;
    event.preventDefault();
    items[next]?.focus();
    onSelect(entry.id);
  }

  return (
    <nav className="entry-list" aria-label="Entradas">
      <ErrorMessage error={error} />
      <p className="visually-hidden" role="status">
        {entries && query ? `${entries.length} resultados` : ""}
      </p>
      {!!entries?.length && (
        <p className="entry-count">
          {query ? "Resultados" : "Entradas"}: <strong>{entries.length}</strong>
        </p>
      )}
      {entries?.length === 0 &&
        (query ? (
          <p className="placeholder">Sin resultados. Prueba con otro nombre, usuario o web.</p>
        ) : (
          <div className="placeholder">
            <p>Todavía no hay entradas.</p>
            <Button onClick={onAdd}>
              Añadir la primera
            </Button>
          </div>
        ))}
      <ul onKeyDown={move}>
        {entries?.map((entry) => (
          <li key={entry.id}>
            {entry.id === selectedId && (
              <motion.span className="entry-selection" layoutId="entry-selection" transition={slide} />
            )}
            <button
              type="button"
              className="entry-item"
              tabIndex={entry.id === tabbableId ? 0 : -1}
              aria-current={entry.id === selectedId || undefined}
              onClick={() => onSelect(entry.id)}
            >
              <span className={`monogram monogram-${colorOf(entry.name)}`} aria-hidden="true">
                {[...entry.name.trim()][0]?.toLocaleUpperCase("es")}
              </span>
              <span className="entry-text">
                <strong>{entry.name}</strong>
                <span className="muted">{entry.username || entry.website || "Sin usuario"}</span>
              </span>
            </button>
          </li>
        ))}
      </ul>
    </nav>
  );
}
