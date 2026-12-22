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
import { usePasswordIssues } from "./usePasswordIssues";
import { useShortcuts } from "./useShortcuts";
import { useTexts } from "../../lib/i18n";
import "./VaultScreen.css";

type Props = {
  state: api.AppState;
  refresh: () => Promise<void>;
  onLock: () => Promise<void>;
  onRestored: () => void;
};

/** Pantalla con la bóveda abierta. Al bloquear se desmonta entera y no queda nada a la vista. */
export function VaultScreen({ state, refresh, onLock, onRestored }: Props) {
  const t = useTexts();
  const toast = useToast();
  const [query, setQuery] = useState("");
  const [revision, setRevision] = useState(0);
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [form, setForm] = useState<{ entry: api.EntryDetail | null } | null>(null);
  const [deleting, setDeleting] = useState<api.EntryDetail | null>(null);
  const [settings, setSettings] = useState(false);
  const [onlyIssues, setOnlyIssues] = useState(false);
  const search = useRef<HTMLInputElement>(null);
  const { result, error } = useEntries(query, revision);
  const issues = usePasswordIssues(revision);
  // Al arreglar la última vuelve la lista entera.
  const reviewing = onlyIssues && issues.size > 0;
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
    if (result.backupWarning) toast(t.app.backupFailed(t.errors[result.backupWarning]), "warning");
  }

  function imported({ backupWarning }: api.SaveResult) {
    setRevision((value) => value + 1);
    if (backupWarning) toast(t.app.backupFailed(t.errors[backupWarning]), "warning");
  }

  async function remove(id: number) {
    const { backupWarning } = await api.removeEntry(id);
    setDeleting(null);
    setSelectedId(null);
    setRevision((value) => value + 1);
    if (backupWarning) toast(t.app.backupFailed(t.errors[backupWarning]), "warning");
    else toast(t.entries.deleted);
  }

  return (
    <div className="vault">
      <Sidebar
        search={search}
        query={query}
        onQuery={(value) => {
          setQuery(value);
          setOnlyIssues(false);
          setSettings(false);
        }}
        settingsOpen={settings}
        onSettings={() => setSettings(!settings)}
        onLock={() => void onLock()}
        onAdd={add}
      >
        <EntryList
          entries={result?.entries.filter((entry) => !reviewing || issues.has(entry.id)) ?? null}
          issueCount={issues.size}
          reviewing={reviewing}
          onReview={() => {
            setQuery("");
            setOnlyIssues(!reviewing);
          }}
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
            <SettingsView state={state} refresh={refresh} onBack={() => setSettings(false)} onRestored={onRestored} onImported={imported} />
          ) : selectedId === null ? (
            <div className="placeholder vault-empty">
              {isEmpty ? (
                <>
                  <p>{t.entries.saveFirst}</p>
                  <Button variant="primary" icon="plus" onClick={add}>
                    {t.entries.addFirst}
                  </Button>
                </>
              ) : (
                <p>{t.entries.choose}</p>
              )}
            </div>
          ) : (
            <EntryDetailPane
              key={`${selectedId}-${revision}`}
              id={selectedId}
              issue={issues.get(selectedId)}
              onCopy={(field) => copy(selectedId, field)}
              onEdit={(entry) => setForm({ entry })}
              onDelete={setDeleting}
            />
          )}
        </div>
        <AnimatePresence>
          {clipboard && <ClipboardBar key="clipboard" clipboard={clipboard} onExpire={expire} />}
        </AnimatePresence>
      </main>

      <AnimatePresence>
        {form && <EntryForm key="form" entry={form.entry} onSaved={saved} onClose={() => setForm(null)} />}
        {deleting && (
          <ConfirmDialog
            key="delete"
            title={t.entries.deleteTitle(deleting.name)}
            message={t.entries.deleteMessage}
            confirmLabel={t.entries.deleteConfirm}
            onCancel={() => setDeleting(null)}
            onConfirm={() => remove(deleting.id)}
          />
        )}
      </AnimatePresence>
    </div>
  );
}
