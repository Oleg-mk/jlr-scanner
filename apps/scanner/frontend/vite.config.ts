import react from "@vitejs/plugin-react";
import { readFileSync } from "node:fs";
import { defineConfig } from "vitest/config";

// The build's identity, shown in the footer and written into every report:
// the version from package.json, and the commit CI built (a local build
// says "local"). Kept with the code, so a tester's screenshot names the build.
const version = JSON.parse(readFileSync(new URL("./package.json", import.meta.url), "utf8")).version as string;
const sha = (process.env.VITE_BUILD_SHA ?? process.env.GITHUB_SHA ?? "local").slice(0, 7);

export default defineConfig({
  plugins: [react()],
  define: {
    __APP_VERSION__: JSON.stringify(version),
    __BUILD_SHA__: JSON.stringify(sha),
  },
  clearScreen: false,
  server: {
    host: "127.0.0.1",
    port: 1420,
    strictPort: true,
  },
  test: {
    environment: "jsdom",
    setupFiles: "./src/test/setup.ts",
    // Two workers, not one per core: on the owner's 24-core PC a full-width
    // run beside the app, Docker and a build froze the machine (2026-11-27).
    // The cap lives here so that it does not depend on who types the command.
    maxWorkers: 2,
    // Longer than a test waits for one thing to appear (src/test/setup.ts),
    // so that a missing thing is named and not only called a timeout.
    testTimeout: 20_000,
    // Tests skip stylesheets, and hand back an empty text for one read as
    // text. The readable report's styles are read as text for the saved
    // page (ADR-0031), and the page's own and the look's by the tests that
    // hold one to the other, so those are let through.
    css: { include: [/printReport\.css/, /(?:styles|look)\.css\?raw/] },
  },
});
