import { AnimatePresence } from "motion/react";
import { useState } from "react";
import { AuthLayout } from "../../components/AuthLayout";
import { Button } from "../../components/Button";
import type { AppState } from "../../lib/api";
import { useTexts } from "../../lib/i18n";
import { RestoreDialog } from "../restore/RestoreDialog";
import { UnlockForm } from "./UnlockForm";
import { useUnlock } from "./useUnlock";

type Props = {
  state: AppState;
  afterLock: boolean;
  refresh: () => Promise<void>;
  onRestored: () => void;
};

export function UnlockScreen({ state, afterLock, refresh, onRestored }: Props) {
  const t = useTexts();
  const [restoring, setRestoring] = useState(false);
  const unlock = useUnlock({ state, afterLock, paused: restoring, refresh });

  return (
    <AuthLayout title={t.unlock.title} opening={unlock.busy}>
      <UnlockForm unlock={unlock} />
      <Button variant="link" disabled={unlock.busy} onClick={() => setRestoring(true)}>
        {t.common.restoreFromBackup}
      </Button>
      <AnimatePresence propagate>
        {restoring && (
          <RestoreDialog
            hasVault
            onClose={() => setRestoring(false)}
            onRestored={() => {
              setRestoring(false);
              unlock.clearMaster();
              onRestored();
            }}
          />
        )}
      </AnimatePresence>
    </AuthLayout>
  );
}
