import react from "@vitejs/plugin-react";
import { readFileSync } from "node:fs";
import { defineConfig } from "vitest/config";

const version = JSON.parse(readFileSync(new URL("./package.json", import.meta.url), "utf8")).version as string;

export default defineConfig({
  plugins: [react()],
  define: { __APP_VERSION__: JSON.stringify(version) },
  clearScreen: false,
  // Beside ProwlOne's window, which has 1420.
  server: { host: "127.0.0.1", port: 1421, strictPort: true },
  test: {
    environment: "jsdom",
    setupFiles: "./src/test/setup.ts",
    // Two workers, not one per core, as ProwlOne's window has it.
    maxWorkers: 2,
    testTimeout: 20_000,
    // The two stylesheets are read as text by the test that holds one to the other.
    css: { include: [/(?:dx|look)\.css\?raw/] },
  },
});
