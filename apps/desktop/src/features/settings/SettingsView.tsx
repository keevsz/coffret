import { motion } from "motion/react";
import { Button } from "../../components/Button";
import { Icon } from "../../components/Icon";
import type { AppState, SaveResult } from "../../lib/api";
import { useTexts } from "../../lib/i18n";
import { rise } from "../../lib/motion";
import { AppearanceSection } from "./AppearanceSection";
import { AutoLockSection } from "./AutoLockSection";
import { BackgroundSection } from "./BackgroundSection";
import { BackupSection } from "./BackupSection";
import { HelloSection } from "./HelloSection";
import { ImportSection } from "./ImportSection";
import { MasterSection } from "./MasterSection";
import "./SettingsView.css";

type Props = {
  state: AppState;
  refresh: () => Promise<void>;
  onBack: () => void;
  onRestored: () => void;
  onImported: (result: SaveResult) => void;
};

export function SettingsView({ state, refresh, onBack, onRestored, onImported }: Props) {
  const t = useTexts().settings;
  return (
    <motion.div className="settings" {...rise}>
        <header className="settings-header">
          <Button variant="ghost" aria-label={t.back} onClick={onBack} autoFocus>
            <Icon name="back" />
          </Button>
          <h1>{t.title}</h1>
        </header>
        <AppearanceSection preferences={state.preferences} refresh={refresh} />
        <BackgroundSection state={state} refresh={refresh} />
        <HelloSection hello={state.hello} refresh={refresh} />
        <AutoLockSection preferences={state.preferences} refresh={refresh} />
        <BackupSection backup={state.backup} refresh={refresh} onRestored={onRestored} />
        <ImportSection onImported={onImported} />
        <MasterSection hasBackupFolder={state.backup.folder !== null} refresh={refresh} />
        <p className="muted settings-path">{t.location(state.vaultPath)}</p>
    </motion.div>
  );
}
