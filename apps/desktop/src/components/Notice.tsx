import { motion } from "motion/react";
import type { ReactNode } from "react";
import { enter } from "../lib/motion";
import { Icon } from "./Icon";
import { useTexts, type Problem } from "../lib/i18n";
import "./Notice.css";

type Props = { tone?: "info" | "warning" | "error"; children: ReactNode };

export function Notice({ tone = "info", children }: Props) {
  return (
    <div className={`notice notice-${tone}`} role={tone === "error" ? "alert" : undefined}>
      <Icon name={tone === "info" ? "info" : "warning"} />
      <div>{children}</div>
    </div>
  );
}

/** El rol "alert" hace que los lectores de pantalla lo anuncien. */
export function ErrorMessage({ error }: { error: Problem | null }) {
  const t = useTexts();
  return (
    <>
      {error && (
        <motion.div
          key={error}
          initial={{ opacity: 0, x: -10 }}
          animate={{ opacity: 1, x: 0, transition: enter }}
        >
          <Notice tone="error">{t.errors[error]}</Notice>
        </motion.div>
      )}
    </>
  );
}
