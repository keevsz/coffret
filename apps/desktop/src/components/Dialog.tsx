import { Dialog as Base } from "@base-ui/react/dialog";
import { motion, useIsPresent } from "motion/react";
import { useRef, type ReactNode } from "react";
import { enter, leave } from "../lib/motion";
import "./Dialog.css";

type Props = {
  title: string;
  onClose: () => void;
  children: ReactNode;
  wide?: boolean;
};

/**
 * Quien lo muestra debe envolverlo en `<AnimatePresence propagate>` para que se vea salir.
 * Base UI se encarga del foco, de Escape y de los diálogos anidados.
 */
export function Dialog({ title, onClose, children, wide }: Props) {
  const open = useIsPresent();
  const popup = useRef<HTMLDivElement>(null);
  const opener = useRef(document.activeElement);

  return (
    <Base.Root open={open} onOpenChange={(next) => !next && onClose()} disablePointerDismissal>
      <Base.Portal keepMounted>
        <Base.Backdrop
          forceRender
          className="dialog-backdrop"
          render={
            <motion.div
              initial={{ opacity: 0 }}
              animate={{ opacity: 1, transition: enter }}
              exit={{ opacity: 0, transition: leave }}
            />
          }
        />
        <Base.Viewport className="dialog-viewport">
          <Base.Popup
            ref={popup}
            className={wide ? "dialog dialog-wide" : "dialog"}
            initialFocus={() => popup.current?.querySelector<HTMLElement>("[data-autofocus]") ?? true}
            finalFocus={() => {
              const before = opener.current;
              if (before instanceof HTMLElement && before.isConnected && before !== document.body) return before;
              // Si quien abrió el diálogo ya no existe (p. ej. al borrar), vamos al buscador.
              return document.querySelector<HTMLElement>("[data-focus-fallback]") ?? false;
            }}
            render={
              <motion.div
                initial={{ opacity: 0, y: 14, scale: 0.98 }}
                animate={{ opacity: 1, y: 0, scale: 1, transition: enter }}
                exit={{ opacity: 0, y: 6, scale: 0.98, transition: leave }}
              />
            }
          >
            <Base.Title>{title}</Base.Title>
            {children}
          </Base.Popup>
        </Base.Viewport>
      </Base.Portal>
    </Base.Root>
  );
}
