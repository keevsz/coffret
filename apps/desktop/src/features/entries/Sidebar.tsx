import { useRef, type ReactNode, type RefObject } from "react";
import { Dial } from "../../components/Dial";
import { Icon } from "../../components/Icon";
import { privateInput } from "../../components/TextField";
import { useTexts, type Texts } from "../../lib/i18n";
import "./Sidebar.css";

type Props = {
  search: RefObject<HTMLInputElement | null>;
  query: string;
  onQuery: (query: string) => void;
  settingsOpen: boolean;
  onSettings: () => void;
  onLock: () => void;
  onAdd: () => void;
  children: ReactNode; // la lista
};

function greeting(t: Texts["sidebar"]) {
  const hour = new Date().getHours();
  if (hour >= 6 && hour < 12) return t.morning;
  return hour >= 12 && hour < 20 ? t.afternoon : t.night;
}

export function Sidebar({ search, query, onQuery, settingsOpen, onSettings, onLock, onAdd, children }: Props) {
  const t = useTexts().sidebar;
  const list = useRef<HTMLDivElement>(null);
  return (
    <aside className="sidebar glass">
      <header className="sidebar-header">
        <Dial />
        <div>
          <p className="muted">{greeting(t)}</p>
          <p className="sidebar-title">Passwords</p>
        </div>
      </header>

      <div className="search">
        <Icon name="search" />
        <input
          ref={search}
          type="search"
          aria-label={t.searchLabel}
          placeholder={t.search}
          data-focus-fallback
          {...privateInput}
          value={query}
          onChange={(event) => onQuery(event.target.value)}
          onKeyDown={(event) => {
            if (event.key !== "ArrowDown") return;
            event.preventDefault();
            list.current?.querySelector<HTMLElement>('.entry-item[tabindex="0"]')?.focus();
          }}
        />
        {query && (
          <button
            type="button"
            className="search-clear"
            aria-label={t.clearSearch}
            title={t.clearSearch}
            onClick={() => {
              onQuery("");
              search.current?.focus();
            }}
          >
            <Icon name="close" size={16} />
          </button>
        )}
      </div>

      <div className="sidebar-list" ref={list}>
        {children}
      </div>

      <div className="dock">
        <button type="button" aria-pressed={settingsOpen} onClick={onSettings}>
          <Icon name="settings" />
          {t.settings}
        </button>
        <button type="button" onClick={onLock} aria-keyshortcuts="Control+L" title="Ctrl+L">
          <Icon name="lock" />
          {t.lock}
        </button>
      </div>

      <button type="button" className="add" aria-label={t.add} aria-keyshortcuts="Control+N" onClick={onAdd}>
        <span className="add-plus">
          <Icon name="plus" />
        </span>
        {t.add}
        <kbd className="muted">Ctrl+N</kbd>
      </button>
    </aside>
  );
}
