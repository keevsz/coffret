import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**"] },
  },
  // La CSP no admite recursos incrustados como data:, así que todo va en archivos.
  build: { assetsInlineLimit: 0 },
});
