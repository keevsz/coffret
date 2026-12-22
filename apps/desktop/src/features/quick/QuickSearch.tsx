import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { Icon } from "../../components/Icon";
import { ErrorMessage } from "../../components/Notice";
import { privateInput } from "../../components/TextField";
import * as api from "../../lib/api";
import { useTask } from "../../lib/hooks";
import { useTexts } from "../../lib/i18n";
import { useActivityReport } from "../entries/useActivityReport";
import { useEntries } from "../entries/useEntries";
import "../entries/EntryList.css";
import "./QuickSearch.css";

/** Escribir, Intro y pegar. El foco no sale nunca del buscador. */
export function QuickSearch({ onDone }: { onDone: () => void }) {
  const t = useTexts();
  const [query, setQuery] = useState("");
  const [active, setActive] = useState(0);
  const { result, error: searchError } = useEntries(query, 0);
  const { error, run } = useTask();
  const list = useRef<HTMLUListElement>(null);
  useActivityReport();

  const entries = result?.entries ?? [];
  const current = entries[active];
  // Con los resultados de la búsqueda anterior, Intro copiaría otra entrada.
  const upToDate = result?.query === query;

  useEffect(() => {
    list.current?.querySelector("[aria-selected=true]")?.scrollIntoView({ block: "nearest" });
  }, [active, result]);

  function copy(entry: api.EntrySummary | undefined, field: api.CopyField) {
    if (!entry || !upToDate || (field === "username" && !entry.username)) return;
    void run(async () => {
      await api.copyField(entry.id, field);
      // Sin esperas: desaparecer ya dice que se ha copiado. Si falla, se queda con el error.
      onDone();
    });
  }

  function handleKey(event: KeyboardEvent) {
    if (event.nativeEvent.isComposing) return;
    const last = entries.length - 1;
    if (event.key === "ArrowDown") setActive(active >= last ? 0 : active + 1);
    else if (event.key === "ArrowUp") setActive(active <= 0 ? Math.max(last, 0) : active - 1);
    else if (event.key === "Enter" && !event.repeat) copy(current, event.ctrlKey ? "username" : "password");
    else if (event.key !== "Tab") return;
    event.preventDefault();
  }

  return (
    // Pulsar cualquier otra parte no quita el cursor del buscador.
    <main className="quick" onMouseDown={(event) => event.target instanceof HTMLInputElement || event.preventDefault()}>
      <div className="quick-search">
        <Icon name="search" size={20} />
        <input
          autoFocus
          type="text"
          role="combobox"
          aria-expanded={entries.length > 0}
          aria-controls="quick-results"
          aria-activedescendant={current && `quick-${current.id}`}
          aria-label={t.quick.label}
          placeholder={t.quick.placeholder}
          {...privateInput}
          value={query}
          onChange={(event) => {
            setQuery(event.target.value);
            setActive(0);
          }}
          onKeyDown={handleKey}
        />
      </div>

      <ErrorMessage error={searchError} />
      {result && entries.length === 0 && (
        <p className="placeholder">{result.query ? t.entries.noResults : t.entries.none}</p>
      )}
      <ul id="quick-results" className="quick-results" role="listbox" aria-label={t.entries.results} ref={list}>
        {entries.map((entry, index) => (
          <li
            key={entry.id}
            id={`quick-${entry.id}`}
            role="option"
            aria-selected={index === active}
            className="quick-item"
            onMouseMove={() => setActive(index)}
            onClick={() => copy(entry, "password")}
          >
            <span className="monogram" aria-hidden="true">
              {[...entry.name.trim()][0]?.toLocaleUpperCase()}
            </span>
            <span className="entry-text">
              <strong>{entry.name}</strong>
              <span className="muted">{entry.username || entry.website || t.entries.noUsername}</span>
            </span>
          </li>
        ))}
      </ul>

      <footer className="quick-footer">
        {error ? (
          <p role="alert">
            <Icon name="warning" size={16} />
            {t.errors[error]}
          </p>
        ) : (
          <>
            <Hint keys={["Enter"]} label={t.entry.copyPassword} disabled={!current} onClick={() => copy(current, "password")} />
            <Hint
              keys={["Ctrl", "Enter"]}
              label={t.entry.copyUsername}
              disabled={!current?.username}
              onClick={() => copy(current, "username")}
            />
            <Hint keys={["Esc"]} label={t.window.close} onClick={onDone} />
          </>
        )}
      </footer>
    </main>
  );
}

type HintProps = { keys: string[]; label: string; disabled?: boolean; onClick: () => void };

/** Enseña la tecla y, de paso, sirve de botón. */
function Hint({ keys, label, disabled, onClick }: HintProps) {
  return (
    <button type="button" tabIndex={-1} disabled={disabled} onClick={onClick}>
      {keys.map((key) => (
        <kbd key={key}>{key}</kbd>
      ))}
      {label}
    </button>
  );
}
