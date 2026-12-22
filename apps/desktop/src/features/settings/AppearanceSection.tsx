import { useCallback } from "react";
import { Choice } from "../../components/Choice";
import { ColorChoice } from "../../components/ColorChoice";
import { ErrorMessage } from "../../components/Notice";
import { ACCENTS, applyAccent } from "../../lib/accent";
import * as api from "../../lib/api";
import { useTask } from "../../lib/hooks";
import { LANGUAGES, useTexts } from "../../lib/i18n";
import "../../components/Select.css";

const THEMES: api.Theme[] = ["dark", "light", "system"];
const COLORS = Object.keys(ACCENTS) as (keyof typeof ACCENTS)[];

type Props = { preferences: api.Preferences; refresh: () => Promise<void> };

export function AppearanceSection({ preferences, refresh }: Props) {
  const t = useTexts().appearance;
  const { error, run } = useTask();

  const change = useCallback(
    (changed: Partial<api.Preferences>) =>
      void run(
        async () => {
          await api.setPreferences({ ...preferences, ...changed });
          await refresh();
        },
        // Si no se pudo guardar, se deshace la vista previa del color.
        () => applyAccent(preferences.accent),
      ),
    [preferences, refresh, run],
  );
  const changeAccent = useCallback((accent: string | null) => change({ accent }), [change]);

  return (
    <section aria-label={t.title}>
      <div className="settings-head">
        <div>
          <h2>{t.theme}</h2>
          <p className="muted">{t.themeHint}</p>
        </div>
        <Choice
          legend={t.theme}
          hideLegend
          options={THEMES}
          value={preferences.theme}
          label={(theme) => t.themes[theme]}
          onChange={(theme) => change({ theme })}
        />
      </div>
      <div className="settings-head">
        <div>
          <h2>{t.accent}</h2>
          <p className="muted">{t.accentHint}</p>
        </div>
        <ColorChoice
          legend={t.accent}
          options={COLORS.map((name) => ({ color: ACCENTS[name], label: t.accents[name] }))}
          value={preferences.accent}
          customLabel={t.customAccent}
          onPreview={applyAccent}
          onChange={changeAccent}
        />
      </div>
      <div className="settings-head">
        <div>
          <h2 id="language-title">{t.language}</h2>
          <p className="muted">{t.languageHint}</p>
        </div>
        <select
          className="select"
          aria-labelledby="language-title"
          value={preferences.language}
          onChange={(event) => change({ language: event.target.value })}
        >
          {Object.entries(LANGUAGES).map(([code, { name }]) => (
            <option key={code} value={code} lang={code}>
              {name}
            </option>
          ))}
        </select>
      </div>
      <ErrorMessage error={error} />
    </section>
  );
}
