import { Copy, Minus, Square, X } from "lucide-react";
import { useEffect, useState } from "react";
import { appWindow } from "../lib/api";
import { useTexts } from "../lib/i18n";
import "./WindowBar.css";

/** Sustituye a la barra de Windows. Queda por encima de los diálogos, como la original. */
export function WindowBar() {
  const t = useTexts();
  const [maximized, setMaximized] = useState(false);

  useEffect(() => {
    if (!appWindow) return;
    const update = () => void appWindow?.isMaximized().then(setMaximized);
    update();
    const unlisten = appWindow.onResized(update);
    return () => void unlisten.then((stop) => stop());
  }, []);

  return (
    <div className="window-bar" data-tauri-drag-region>
      {/* Sin robar el foco al campo en el que se está escribiendo. */}
      <div className="window-buttons" onMouseDown={(event) => event.preventDefault()}>
        <button type="button" tabIndex={-1} aria-label={t.window.minimize} onClick={() => void appWindow?.minimize()}>
          <Minus size={16} strokeWidth={1.75} aria-hidden="true" />
        </button>
        <button
          type="button"
          tabIndex={-1}
          aria-label={maximized ? t.window.restore : t.window.maximize}
          onClick={() => void appWindow?.toggleMaximize()}
        >
          {maximized ? (
            <Copy className="window-restore" size={13} strokeWidth={1.9} aria-hidden="true" />
          ) : (
            <Square size={12} strokeWidth={2} aria-hidden="true" />
          )}
        </button>
        <button type="button" tabIndex={-1} className="window-close" aria-label={t.window.close} onClick={() => void appWindow?.close()}>
          <X size={16} strokeWidth={1.75} aria-hidden="true" />
        </button>
      </div>
    </div>
  );
}
