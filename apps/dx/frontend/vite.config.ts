import react from "@vitejs/plugin-react";
import { readFileSync } from "node:fs";
import { defineConfig } from "vitest/config";

// What the window says of itself: the number from package.json, which both applications of one
// release carry (ADR-0047), and the day this one was made.
const version = JSON.parse(readFileSync(new URL("./package.json", import.meta.url), "utf8")).version as string;
const builtOn = new Date().toISOString().slice(0, 10);
// Our server's address (ADR-0050), the one the window's security policy lets it ask; another only for a trial build.
const cloud = process.env.PROWLONE_CLOUD ?? "https://cloud.prowlone.com";

export default defineConfig({
  plugins: [react()],
  define: { __APP_VERSION__: JSON.stringify(version), __BUILT_ON__: JSON.stringify(builtOn), __CLOUD__: JSON.stringify(cloud) },
  clearScreen: false,
  // The oldest engines that draw this window: WebView2 on Windows renews itself, a Mac's comes with its system, and macOS 12
  // has that of Safari 15 for good. The build writes no syntax newer than theirs; of a newer call the lint is told by name.
  build: { target: ["chrome109", "safari15"] },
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
