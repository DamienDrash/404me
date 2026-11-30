import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

// Tauri expects a fixed port and no clearing of its console output.
export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 1420, strictPort: true, host: "localhost" },
  envPrefix: ["VITE_", "TAURI_ENV_"],
  build: {
    target: "es2022",
    sourcemap: false,
    // No inlined assets: keeps everything a plain file under the strict CSP.
    assetsInlineLimit: 0,
    rollupOptions: {
      output: {
        // One chunk per UI language instead of one large bundle. All are still
        // loaded at start (the app reads them from disk, not the network); this
        // keeps each file small and the build free of size warnings.
        manualChunks(id) {
          const m = id.match(/\/locales\/(\w+)\.json$/);
          return m ? `locale-${m[1]}` : undefined;
        },
      },
    },
  },
});
