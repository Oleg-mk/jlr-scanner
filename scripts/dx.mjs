#!/usr/bin/env node
// Runs the Tauri tool for ProwlOne DX (ADR-0047): with two applications in the
// repository the tool takes the one it finds first, which `.taurignore` makes
// ProwlOne. Here it is told where the other one is.
//
//   node scripts/dx.mjs dev
//   node scripts/dx.mjs build --no-bundle
//   node scripts/dx.mjs build --no-sign --config apps/dx/src-tauri/tauri.alpha.conf.json   (its installer)
import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const tool = join(root, "node_modules", "@tauri-apps", "cli", "tauri.js");
const { status } = spawnSync(process.execPath, [tool, ...process.argv.slice(2)], {
  cwd: root,
  stdio: "inherit",
  env: { ...process.env, TAURI_APP_PATH: "apps/dx/src-tauri", TAURI_FRONTEND_PATH: "." },
});
process.exit(status ?? 1);
