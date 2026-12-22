import { CSPProvider } from "@base-ui/react/csp-provider";
import { MotionConfig } from "motion/react";
import type { ReactNode } from "react";
import { ToastProvider } from "../components/Toast";
import { LanguageProvider } from "../lib/i18n";

/** Lo que necesitan las dos ventanas. */
export function Providers({ children }: { children: ReactNode }) {
  return (
    <CSPProvider disableStyleElements>
      <MotionConfig reducedMotion="user">
        <LanguageProvider>
          <ToastProvider>{children}</ToastProvider>
        </LanguageProvider>
      </MotionConfig>
    </CSPProvider>
  );
}
