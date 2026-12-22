import { AnimatePresence, motion } from "motion/react";
import { enter, leave } from "../lib/motion";
import { Icon, type IconName } from "./Icon";
import "./SwapIcon.css";

/** Un icono que se transforma en otro: copiar en hecho, mostrar en ocultar. */
export function SwapIcon({ name, size = 18 }: { name: IconName; size?: number }) {
  return (
    <span className="swap-icon">
      <AnimatePresence initial={false}>
        <motion.span
          key={name}
          initial={{ opacity: 0, scale: 0.5 }}
          animate={{ opacity: 1, scale: 1, transition: enter }}
          exit={{ opacity: 0, scale: 0.5, transition: leave }}
        >
          <Icon name={name} size={size} />
        </motion.span>
      </AnimatePresence>
    </span>
  );
}
