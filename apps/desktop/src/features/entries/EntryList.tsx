import { motion } from "motion/react";
import type { KeyboardEvent } from "react";
import { Button } from "../../components/Button";
import { ErrorMessage } from "../../components/Notice";
import type { EntrySummary } from "../../lib/api";
import { slide } from "../../lib/motion";
import { useTexts, type Problem } from "../../lib/i18n";
import "./EntryList.css";

type Props = {
  entries: EntrySummary[] | null;
  query: string;
  error: Problem | null;
  selectedId: number | null;
  onSelect: (id: number) => void;
  /** Cuántas contraseñas conviene cambiar, y si se ven solo esas. */
  issueCount: number;
  reviewing: boolean;
  onReview: () => void;
};

export function EntryList({ entries, query, error, selectedId, onSelect, issueCount, reviewing, onReview }: Props) {
  const { entries: t, review } = useTexts();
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
    <nav className="entry-list" aria-label={t.title}>
      <ErrorMessage error={error} />
      <p className="visually-hidden" role="status">
        {entries && query ? t.resultCount(entries.length) : ""}
      </p>
      {!!entries?.length && (
        <div className="entry-count">
          <p>
            {reviewing ? review.title : query ? t.results : t.title}: <strong>{entries.length}</strong>
          </p>
          {issueCount > 0 && !query && (
            <Button variant="link" onClick={onReview}>
              {reviewing ? review.showAll : review.open(issueCount)}
            </Button>
          )}
        </div>
      )}
      {entries?.length === 0 && (
        <p className="placeholder">
          {query ? t.noResults : t.none}
        </p>
      )}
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
              <span className="monogram" aria-hidden="true">
                {[...entry.name.trim()][0]?.toLocaleUpperCase()}
              </span>
              <span className="entry-text">
                <strong>{entry.name}</strong>
                <span className="muted">{entry.username || entry.website || t.noUsername}</span>
              </span>
            </button>
          </li>
        ))}
      </ul>
    </nav>
  );
}
