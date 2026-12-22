import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./app/App";
import { QuickApp } from "./app/QuickApp";
import { isQuickWindow } from "./lib/api";
import { disableBrowserDefaults } from "./lib/browserDefaults";
import { trackKeyboardFocus } from "./lib/focusRing";
import { followWindowTheme } from "./lib/theme";
import "@fontsource-variable/geist/index.css";
import "@fontsource-variable/geist-mono/index.css";
import "./styles/tokens.css";
import "./styles/base.css";

disableBrowserDefaults();
trackKeyboardFocus();

const root = document.getElementById("root");
if (root) {
  // Primero el tema, para no enseñar un instante el que no es.
  void followWindowTheme()
    .catch(() => {})
    .then(() =>
      createRoot(root).render(
        <StrictMode>
          {isQuickWindow ? <QuickApp /> : <App />}
        </StrictMode>,
      ),
    );
}
