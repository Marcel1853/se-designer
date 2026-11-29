import { defineConfig } from "vite";

// Frontend liegt in ui/, Tauri lädt im Entwicklungsmodus http://localhost:5173
export default defineConfig({
  root: "ui",
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  build: { outDir: "dist", emptyOutDir: true, target: "es2022" },
});
