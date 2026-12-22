import { AnimatePresence } from "motion/react";
import { useRef, useState } from "react";
import { Button } from "../../components/Button";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { useToast } from "../../components/Toast";
import * as api from "../../lib/api";
import { SettingsView } from "../settings/SettingsView";
import { ClipboardBar } from "./ClipboardBar";
import { EntryDetailPane } from "./EntryDetailPane";
import { EntryForm } from "./EntryForm";
import { EntryList } from "./EntryList";
import { Sidebar } from "./Sidebar";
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

  const isEmpty = result?.query === "" && result.entries.length === 0;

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
      <Sidebar
        search={search}
        query={query}
        onQuery={(value) => {
          setQuery(value);
          setSettings(false);
        }}
        settingsOpen={settings}
        onSettings={() => setSettings(!settings)}
        onLock={() => void onLock()}
        onAdd={add}
      >
        <EntryList
          entries={result?.entries ?? null}
          query={result?.query ?? ""}
          error={error}
          selectedId={settings ? null : selectedId}
          onSelect={(id) => {
            setSelectedId(id);
            setSettings(false);
          }}
        />
      </Sidebar>

      <main className="vault-pane">
        <div className="vault-detail" key={settings ? "ajustes" : "entrada"}>
          {settings ? (
            <SettingsView state={state} refresh={refresh} onBack={() => setSettings(false)} onRestored={onRestored} />
          ) : selectedId === null ? (
            <div className="placeholder vault-empty">
              {isEmpty ? (
                <>
                  <p>Guarda aquí tu primera contraseña.</p>
                  <Button variant="primary" icon="plus" onClick={add}>
                    Añadir la primera
                  </Button>
                </>
              ) : (
                <p>Elige una entrada para ver sus datos.</p>
              )}
            </div>
          ) : (
            <EntryDetailPane
              key={`${selectedId}-${revision}`}
              id={selectedId}
              onCopy={(field) => copy(selectedId, field)}
              onEdit={(entry) => setForm({ entry })}
              onDelete={setDeleting}
            />
          )}
        </div>
        {clipboard && <ClipboardBar key={clipboard.endsAt} clipboard={clipboard} onExpire={expire} />}
      </main>

      <AnimatePresence>
        {form && <EntryForm key="form" entry={form.entry} onSaved={saved} onClose={() => setForm(null)} />}
        {deleting && (
          <ConfirmDialog
            key="delete"
            title={`¿Borrar «${deleting.name}»?`}
            message="Se quitará de tu bóveda y no podrás deshacerlo desde aquí."
            confirmLabel="Borrar entrada"
            onCancel={() => setDeleting(null)}
            onConfirm={() => remove(deleting.id)}
          />
        )}
      </AnimatePresence>
    </div>
  );
}
