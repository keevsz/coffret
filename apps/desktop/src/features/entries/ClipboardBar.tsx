import { motion } from "motion/react";
import { useEffect, useState } from "react";
import { Icon } from "../../components/Icon";
import { leave, rise } from "../../lib/motion";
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
    <motion.footer className="clipboard-bar" {...rise} exit={{ opacity: 0, y: 8, transition: leave }}>
      <span className="clipboard-ring">
        {/* Se vacía a la vez que corre el tiempo de verdad; al copiar otra vez, empieza de nuevo. */}
        <svg width="34" height="34" viewBox="0 0 34 34" fill="none" aria-hidden="true" key={clipboard.endsAt}>
          <circle cx="17" cy="17" r="15" className="clipboard-track" />
          <motion.circle
            cx="17"
            cy="17"
            r="15"
            className="clipboard-left"
            initial={{ pathLength: 1 }}
            animate={{ pathLength: 0 }}
            transition={{ duration: clipboard.seconds, ease: "linear" }}
          />
        </svg>
        <Icon name="check" size={16} />
      </span>
      {/* Los lectores de pantalla lo oyen una vez, no cada segundo. */}
      <p className="visually-hidden" role="status">
        {what}. {t.clipboard.clears(clipboard.seconds)}
      </p>
      <div aria-hidden="true">
        <p className="clipboard-what">{what}</p>
        <p className="clipboard-when">
          {t.clipboard.clearsIn} <span>{left} s</span>
        </p>
      </div>
    </motion.footer>
  );
}
