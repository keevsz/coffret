import { motion } from "motion/react";
import { Button } from "../../components/Button";
import { Icon } from "../../components/Icon";
import type { AppState } from "../../lib/api";
import { rise } from "../../lib/motion";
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
    <motion.div className="settings" {...rise}>
        <header className="settings-header">
          <Button variant="ghost" aria-label="Volver" onClick={onBack} autoFocus>
            <Icon name="back" />
          </Button>
          <h1>Ajustes</h1>
        </header>
        <HelloSection hello={state.hello} refresh={refresh} />
        <BackupSection backup={state.backup} refresh={refresh} onRestored={onRestored} />
        <MasterSection hasBackupFolder={state.backup.folder !== null} refresh={refresh} />
        <p className="muted settings-path">Tu bóveda está en {state.vaultPath}</p>
    </motion.div>
  );
}
