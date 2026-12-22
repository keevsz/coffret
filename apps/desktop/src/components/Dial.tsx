import { motion } from "motion/react";
import { slide } from "../lib/motion";
import "./Dial.css";

const TICKS = Array.from({ length: 12 }, (_, index) => index * 30);

/** La rueda de la caja fuerte. Es el símbolo de la aplicación y gira al abrir. */
export function Dial({ size = 44, turned = false }: { size?: number; turned?: boolean }) {
  return (
    <span className="dial">
      <svg width={size} height={size} viewBox="0 0 48 48" fill="none" strokeLinecap="round" aria-hidden="true">
        <circle cx="24" cy="24" r="23" className="dial-rim" />
        <motion.g initial={false} animate={{ rotate: turned ? 120 : 0 }} transition={slide}>
          {/* El círculo centra el giro. */}
          <circle cx="24" cy="24" r="19" className="dial-face" />
          {TICKS.map((angle) => (
            <path key={angle} d="M24 7.500v3" transform={`rotate(${angle} 24 24)`} className="dial-tick" />
          ))}
          <circle cx="24" cy="24" r="5.500" className="dial-hub" />
          <path d="M24 18.500V13" className="dial-mark" />
        </motion.g>
      </svg>
    </span>
  );
}
