import { useEffect, useState } from "react";
import { Icon } from "../../components/Icon";
import type { Clipboard } from "./useClipboard";

export function ClipboardBar({ clipboard, onExpire }: { clipboard: Clipboard; onExpire: () => void }) {
  const remaining = () => Math.max(0, Math.ceil((clipboard.endsAt - Date.now()) / 1000));
  const [left, setLeft] = useState(remaining);

  useEffect(() => {
    const timer = window.setInterval(() => {
      const next = remaining();
      setLeft(next);
      if (next === 0) onExpire();
    }, 250);
    return () => window.clearInterval(timer);
  }, [clipboard.endsAt, onExpire]);

  const what = clipboard.field === "password" ? "Contraseña copiada" : "Usuario copiado";
  return (
    <footer className="clipboard-bar">
      <Icon name="copy" />
      {/* Los lectores de pantalla lo oyen una vez, no cada segundo. */}
      <p className="visually-hidden" role="status">
        {what}. El portapapeles se borrará en {clipboard.seconds} segundos.
      </p>
      <p aria-hidden="true">
        {what}. El portapapeles se borra en <strong>{left} s</strong>
      </p>
      <progress max={clipboard.seconds} value={left} aria-hidden="true" />
    </footer>
  );
}
