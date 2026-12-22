import { useEffect, useRef, useState } from "react";
import type { Problem } from "../../lib/i18n";
import { useTexts } from "../../lib/i18n";
import { readShortcut, shortcutKeys } from "../../lib/shortcut";

type Props = { value: string; onChange: (shortcut: string) => void; onProblem: (problem: Problem | null) => void };

/** Enseña el atajo. Al pulsarlo, espera a que se escriba otro. */
export function ShortcutField({ value, onChange, onProblem }: Props) {
  const t = useTexts().background;
  const [recording, setRecording] = useState(false);
  const latest = useRef({ onChange, onProblem });
  useEffect(() => {
    latest.current = { onChange, onProblem };
  });

  useEffect(() => {
    if (!recording) return;
    function handle(event: KeyboardEvent) {
      // Tab sigue sirviendo para salir de aquí.
      if (event.key === "Tab") return setRecording(false);
      event.preventDefault();
      event.stopPropagation();
      if (event.key === "Escape") return setRecording(false);
      const shortcut = readShortcut(event);
      if (!shortcut) return;
      if (shortcut === "invalid") return latest.current.onProblem("shortcut_invalid");
      setRecording(false);
      latest.current.onProblem(null);
      latest.current.onChange(shortcut);
    }
    window.addEventListener("keydown", handle, true);
    return () => window.removeEventListener("keydown", handle, true);
  }, [recording]);

  const keys = shortcutKeys(value, t.space);
  return (
    <button
      type="button"
      className="shortcut"
      data-recording={recording || undefined}
      aria-label={recording ? t.recording : `${t.change}: ${keys.join(" + ")}`}
      title={t.change}
      onClick={() => setRecording(!recording)}
      onBlur={() => setRecording(false)}
    >
      {recording ? <span role="status">{t.recording}</span> : keys.map((key) => <kbd key={key}>{key}</kbd>)}
    </button>
  );
}
