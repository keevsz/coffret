import { AnimatePresence, motion } from "motion/react";
import { createContext, useCallback, useContext, useRef, useState, type ReactNode } from "react";
import { enter, leave, slide } from "../lib/motion";
import { Button } from "./Button";
import { Icon } from "./Icon";
import { useTexts } from "../lib/i18n";
import "./Toast.css";

type Tone = "info" | "warning" | "error";
type Toast = { id: number; text: string; tone: Tone };
type Show = (text: string, tone?: Tone) => void;

const ToastContext = createContext<Show>(() => {});

export const useToast = () => useContext(ToastContext);

// Los avisos sobreviven al bloqueo: nunca deben incluir datos de una entrada.
export function ToastProvider({ children }: { children: ReactNode }) {
  const [toasts, setToasts] = useState<Toast[]>([]);
  const nextId = useRef(0);
  const t = useTexts();

  const remove = useCallback((id: number) => setToasts((all) => all.filter((t) => t.id !== id)), []);

  const show = useCallback<Show>(
    (text, tone = "info") => {
      const id = nextId.current++;
      setToasts((all) => [...all.slice(-2), { id, text, tone }]);
      if (tone === "info") window.setTimeout(() => remove(id), 6000);
    },
    [remove],
  );

  return (
    <ToastContext.Provider value={show}>
      {children}
      <div className="toasts" aria-live="polite">
        <AnimatePresence>
        {toasts.map((toast) => (
          <motion.div
            key={toast.id}
            layout="position"
            className={`toast toast-${toast.tone}`}
            initial={{ opacity: 0, y: 16, scale: 0.97 }}
            animate={{ opacity: 1, y: 0, scale: 1, transition: enter }}
            exit={{ opacity: 0, scale: 0.97, transition: leave }}
            transition={slide}
          >
            <Icon name={toast.tone === "info" ? "info" : "warning"} />
            <span>{toast.text}</span>
            <Button variant="ghost" aria-label={t.common.closeNotice} onClick={() => remove(toast.id)}>
              <Icon name="close" size={16} />
            </Button>
          </motion.div>
        ))}
        </AnimatePresence>
      </div>
    </ToastContext.Provider>
  );
}
