import { defineConfig, mergeConfig } from "vitest/config";
import program from "./vite.config";

/**
 * The window over recorded answers, for the show in a browser (ADR-0066). The site has the page it stands on, the recording
 * and the one engine's picture: here are only the window's own files, with a list of them.
 */
export default mergeConfig(
  program,
  defineConfig({
    base: "/try/",
    publicDir: false,
    build: { outDir: "dist-show", manifest: "files.json", assetsInlineLimit: 0, rollupOptions: { input: "src/show/main.tsx" } },
  }),
);
