import type { ReactNode } from "react";
import { Icon } from "./Icon";
import "./AuthLayout.css";

/** Marco de las pantallas sin bóveda abierta: crear y desbloquear. */
export function AuthLayout({ title, children }: { title: string; children: ReactNode }) {
  return (
    <main className="auth">
      <div className="auth-card">
        <div className="auth-brand">
          <span className="brand-mark">
            <Icon name="vault" size={24} />
          </span>
          <span>Contraseñas</span>
        </div>
        <h1>{title}</h1>
        {children}
      </div>
    </main>
  );
}
