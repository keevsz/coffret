import { useRef, useState } from "react";
import { Button } from "../../components/Button";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { Icon } from "../../components/Icon";
import { privateInput } from "../../components/TextField";
import { useToast } from "../../components/Toast";
import * as api from "../../lib/api";
import { SettingsView } from "../settings/SettingsView";
import { ClipboardBar } from "./ClipboardBar";
import { EntryDetailPane } from "./EntryDetailPane";
import { EntryForm } from "./EntryForm";
import { EntryList } from "./EntryList";
import { useActivityReport } from "./useActivityReport";
import { useClipboard } from "./useClipboard";
import { useEntries } from "./useEntries";
import { useShortcuts } from "./useShortcuts";
import "./VaultScreen.css";

type Props = {
  state: api.AppState;
  refresh: () => Promise<void>;
  onLock: () => Promise<void>;
  onRestored: () => void;
};

/** Pantalla con la bóveda abierta. Al bloquear se desmonta entera y no queda nada a la vista. */
export function VaultScreen({ state, refresh, onLock, onRestored }: Props) {
  const toast = useToast();
  const [query, setQuery] = useState("");
  const [revision, setRevision] = useState(0);
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [form, setForm] = useState<{ entry: api.EntryDetail | null } | null>(null);
  const [deleting, setDeleting] = useState<api.EntryDetail | null>(null);
  const [settings, setSettings] = useState(false);
  const search = useRef<HTMLInputElement>(null);
  const { result, error } = useEntries(query, revision);
  const { clipboard, copy, expire } = useClipboard();

  const add = () => setForm({ entry: null });
  useActivityReport();
  useShortcuts({
    onSearch: () => search.current?.focus(),
    onAdd: add,
    onLock: () => void onLock(),
    onEscape: () => setSettings(false),
  });

  function saved(result: api.SaveResult & { id: number }) {
    setForm(null);
    setSettings(false);
    setQuery("");
    setSelectedId(result.id);
    setRevision((value) => value + 1);
    if (result.backupWarning) toast(result.backupWarning, "warning");
  }

  async function remove(id: number) {
    const { backupWarning } = await api.removeEntry(id);
    setDeleting(null);
    setSelectedId(null);
    setRevision((value) => value + 1);
    toast(backupWarning ?? "Entrada borrada.", backupWarning ? "warning" : "info");
  }

  return (
    <div className="vault">
      <header className="vault-header">
        <span className="brand-mark">
          <Icon name="vault" size={22} />
        </span>
        <span className="vault-title">Contraseñas</span>
        <div className="search">
          <Icon name="search" />
          <input
            ref={search}
            type="search"
            aria-label="Buscar por nombre, usuario o web (Ctrl+F)"
            placeholder="Buscar"
            data-focus-fallback
            {...privateInput}
            value={query}
            onChange={(event) => {
              setQuery(event.target.value);
              setSettings(false);
            }}
            onKeyDown={(event) => {
              if (event.key !== "ArrowDown") return;
              event.preventDefault();
              document.querySelector<HTMLElement>('.entry-item[tabindex="0"]')?.focus();
            }}
          />
        </div>
        <Button variant="primary" icon="plus" onClick={add} aria-keyshortcuts="Control+N">
          Añadir
        </Button>
        <Button variant="ghost" icon="settings" aria-pressed={settings} onClick={() => setSettings(!settings)}>
          Ajustes
        </Button>
        <Button icon="lock" onClick={() => void onLock()} aria-keyshortcuts="Control+L">
          Bloquear
        </Button>
      </header>

      {settings ? (
        <SettingsView state={state} refresh={refresh} onBack={() => setSettings(false)} onRestored={onRestored} />
      ) : (
        <main className="vault-body">
          <EntryList
            entries={result?.entries ?? null}
            query={result?.query ?? ""}
            error={error}
            selectedId={selectedId}
            onSelect={setSelectedId}
            onAdd={add}
          />
          <section className="vault-detail" aria-label="Detalle de la entrada">
            {selectedId === null ? (
              <p className="placeholder">Elige una entrada de la lista para ver sus datos.</p>
            ) : (
              <EntryDetailPane
                key={`${selectedId}-${revision}`}
                id={selectedId}
                onCopy={(field) => copy(selectedId, field)}
                onEdit={(entry) => setForm({ entry })}
                onDelete={setDeleting}
              />
            )}
          </section>
        </main>
      )}

      {clipboard && <ClipboardBar key={clipboard.endsAt} clipboard={clipboard} onExpire={expire} />}
      {form && <EntryForm entry={form.entry} onSaved={saved} onClose={() => setForm(null)} />}
      {deleting && (
        <ConfirmDialog
          title={`¿Borrar «${deleting.name}»?`}
          message="Se quitará de tu bóveda y no podrás deshacerlo desde aquí."
          confirmLabel="Borrar entrada"
          onCancel={() => setDeleting(null)}
          onConfirm={() => remove(deleting.id)}
        />
      )}
    </div>
  );
}
