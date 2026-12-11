import { defineConfig } from "vite";

export default defineConfig({
  // Tauri 构建时前端产物输出到 src-tauri 之外，由 Tauri 走 devUrl / frontendDist
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**"] },
  },
  build: {
    outDir: "dist",
    emptyOutDir: true,
  },
});
