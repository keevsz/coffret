import { motion } from "motion/react";
import { useEffect, useState } from "react";
import { Icon } from "../../components/Icon";
import { rise } from "../../lib/motion";
import type { Clipboard } from "./useClipboard";
import { useTexts } from "../../lib/i18n";
import "./ClipboardBar.css";

export function ClipboardBar({ clipboard, onExpire }: { clipboard: Clipboard; onExpire: () => void }) {
  const t = useTexts();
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

  const what = t.clipboard[clipboard.field];
  return (
    <motion.footer className="clipboard-bar" {...rise}>
      <Icon name="check" />
      {/* Los lectores de pantalla lo oyen una vez, no cada segundo. */}
      <p className="visually-hidden" role="status">
        {what}. {t.clipboard.clears(clipboard.seconds)}
      </p>
      <p aria-hidden="true">
        {what}. {t.clipboard.clearsIn} <strong>{left} s</strong>
      </p>
      {/* Se vacía a la vez que corre el tiempo de verdad. */}
      <motion.span
        className="clipboard-left"
        aria-hidden="true"
        initial={{ scaleX: 1 }}
        animate={{ scaleX: 0 }}
        transition={{ duration: clipboard.seconds, ease: "linear" }}
      />
    </motion.footer>
  );
}
