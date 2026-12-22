import { ErrorMessage } from "../../components/Notice";
import { Select } from "../../components/Select";
import * as api from "../../lib/api";
import { useTask } from "../../lib/hooks";
import { useTexts } from "../../lib/i18n";

/** Los mismos que admite Rust (`settings.rs`). */
const MINUTES = [1, 5, 15, 30, 60];

type Props = { preferences: api.Preferences; refresh: () => Promise<void> };

export function AutoLockSection({ preferences, refresh }: Props) {
  const t = useTexts().autolock;
  const { error, run } = useTask();
  return (
    <section aria-label={t.title}>
      <div className="settings-head">
        <div>
          <h2 id="autolock-title">{t.title}</h2>
          <p className="muted">{t.hint}</p>
        </div>
        <Select
          labelledBy="autolock-title"
          options={MINUTES.map((minutes) => ({ value: String(minutes), label: t.after(minutes) }))}
          value={String(preferences.autolock)}
          onChange={(value) =>
            void run(async () => {
              await api.setPreferences({ ...preferences, autolock: Number(value) });
              await refresh();
            })
          }
        />
      </div>
      <ErrorMessage error={error} />
    </section>
  );
}
