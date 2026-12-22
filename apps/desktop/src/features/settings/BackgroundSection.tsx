import { Button } from "../../components/Button";
import { ErrorMessage } from "../../components/Notice";
import { Switch } from "../../components/Switch";
import * as api from "../../lib/api";
import { useTask } from "../../lib/hooks";
import { useTexts } from "../../lib/i18n";
import { DEFAULT_SHORTCUT } from "../../lib/shortcut";
import { ShortcutField } from "./ShortcutField";

type Props = { state: api.AppState; refresh: () => Promise<void> };

/** Seguir junto al reloj al cerrar, arrancar con Windows y el atajo de la búsqueda rápida. */
export function BackgroundSection({ state, refresh }: Props) {
  const t = useTexts().background;
  const { error, setError, run } = useTask();
  const { preferences, shortcutFailed, autostart } = state;
  const { background, shortcut } = preferences;

  const change = (changed: Partial<api.Preferences>) =>
    void run(async () => {
      await api.setPreferences({ ...preferences, ...changed });
      await refresh();
    });

  return (
    <section aria-label={t.title}>
      <div className="settings-head">
        <div>
          <h2 id="background-title">{t.keep}</h2>
          <p className="muted">{t.keepHint}</p>
        </div>
        <Switch labelledBy="background-title" checked={background} onChange={(value) => change({ background: value })} />
      </div>
      <div className="settings-head">
        <div>
          <h2 id="autostart-title">{t.autostart}</h2>
          <p className="muted">{background ? t.autostartHidden : t.autostartVisible}</p>
        </div>
        <Switch
          labelledBy="autostart-title"
          checked={autostart}
          onChange={(value) =>
            void run(async () => {
              await api.setAutostart(value);
              await refresh();
            })
          }
        />
      </div>
      <div className="settings-head">
        <div>
          <h2>{t.quick}</h2>
          <p className="muted">{t.quickHint}</p>
        </div>
        {shortcut ? (
          <div className="shortcut-row">
            <ShortcutField value={shortcut} onChange={(value) => change({ shortcut: value })} onProblem={setError} />
            <Button variant="ghost" onClick={() => change({ shortcut: null })}>
              {t.remove}
            </Button>
          </div>
        ) : (
          <Button aria-label={`${t.enable}: ${t.quick}`} onClick={() => change({ shortcut: DEFAULT_SHORTCUT })}>{t.enable}</Button>
        )}
      </div>
      <ErrorMessage error={error ?? (shortcut && shortcutFailed ? "shortcut_taken" : null)} />
    </section>
  );
}
