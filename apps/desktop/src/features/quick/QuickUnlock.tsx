import { AuthLayout } from "../../components/AuthLayout";
import type { AppState } from "../../lib/api";
import { useTexts } from "../../lib/i18n";
import { UnlockForm } from "../unlock/UnlockForm";
import { useUnlock } from "../unlock/useUnlock";

type Props = { state: AppState; afterLock: boolean; refresh: () => Promise<void> };

export function QuickUnlock({ state, afterLock, refresh }: Props) {
  const t = useTexts();
  const unlock = useUnlock({ state, afterLock, refresh });
  return (
    <AuthLayout title={t.unlock.title} opening={unlock.busy}>
      <UnlockForm unlock={unlock} />
    </AuthLayout>
  );
}
