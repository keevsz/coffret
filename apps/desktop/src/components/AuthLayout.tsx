import { motion } from "motion/react";
import type { ReactNode } from "react";
import { rise } from "../lib/motion";
import { Dial } from "./Dial";
import "./AuthLayout.css";

type Props = { title: string; opening?: boolean; children: ReactNode };

/** Marco de las pantallas sin bóveda abierta: crear y desbloquear. */
export function AuthLayout({ title, opening = false, children }: Props) {
  return (
    <main className="auth">
      <motion.div className="auth-card glass" {...rise}>
        <header className="auth-header">
          <Dial size={64} turned={opening} />
          <div>
            <p className="muted">Contraseñas</p>
            <h1>{title}</h1>
          </div>
        </header>
        {children}
      </motion.div>
    </main>
  );
}
