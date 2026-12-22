import { Button } from "../../components/Button";
import type { AppState } from "../../lib/api";
import { BackupSection } from "./BackupSection";
import { HelloSection } from "./HelloSection";
import { MasterSection } from "./MasterSection";
import "./SettingsView.css";

type Props = {
  state: AppState;
  refresh: () => Promise<void>;
  onBack: () => void;
  onRestored: () => void;
};

export function SettingsView({ state, refresh, onBack, onRestored }: Props) {
  return (
    <main className="settings">
      <div className="settings-content">
        <header className="settings-header">
          <Button variant="ghost" icon="back" onClick={onBack} autoFocus>
            Volver
          </Button>
          <h1>Ajustes</h1>
        </header>
        <HelloSection hello={state.hello} refresh={refresh} />
        <BackupSection backup={state.backup} refresh={refresh} onRestored={onRestored} />
        <MasterSection hasBackupFolder={state.backup.folder !== null} refresh={refresh} />
        <p className="muted settings-path">Tu bóveda está en {state.vaultPath}</p>
      </div>
    </main>
  );
}
