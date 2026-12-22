import { useRef, type ReactNode, type RefObject } from "react";
import { Dial } from "../../components/Dial";
import { Icon } from "../../components/Icon";
import { privateInput } from "../../components/TextField";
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

function greeting() {
  const hour = new Date().getHours();
  if (hour >= 6 && hour < 12) return "Buenos días";
  return hour >= 12 && hour < 20 ? "Buenas tardes" : "Buenas noches";
}

export function Sidebar({ search, query, onQuery, settingsOpen, onSettings, onLock, onAdd, children }: Props) {
  const list = useRef<HTMLDivElement>(null);
  return (
    <aside className="sidebar glass">
      <header className="sidebar-header">
        <Dial />
        <div>
          <p className="muted">{greeting()}</p>
          <p className="sidebar-title">Contraseñas</p>
        </div>
      </header>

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
          onChange={(event) => onQuery(event.target.value)}
          onKeyDown={(event) => {
            if (event.key !== "ArrowDown") return;
            event.preventDefault();
            list.current?.querySelector<HTMLElement>('.entry-item[tabindex="0"]')?.focus();
          }}
        />
      </div>

      <div className="sidebar-list" ref={list}>
        {children}
      </div>

      <div className="dock">
        <button type="button" aria-pressed={settingsOpen} onClick={onSettings}>
          <Icon name="settings" />
          Ajustes
        </button>
        <button type="button" onClick={onLock} aria-keyshortcuts="Control+L" title="Ctrl+L">
          <Icon name="lock" />
          Bloquear
        </button>
      </div>

      <button type="button" className="add-card" aria-label="Añadir entrada" aria-keyshortcuts="Control+N" onClick={onAdd}>
        <span className="add-plus">
          <Icon name="plus" size={22} />
        </span>
        <span>
          <strong>Añadir entrada</strong>
          <span className="muted">
            o pulsa <span className="add-keys">Ctrl + N</span>
          </span>
        </span>
      </button>
    </aside>
  );
}
