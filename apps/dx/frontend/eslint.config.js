import js from "@eslint/js";
import globals from "globals";
import reactHooks from "eslint-plugin-react-hooks";
import reactRefresh from "eslint-plugin-react-refresh";
import tseslint from "typescript-eslint";

export default tseslint.config(
  { ignores: ["dist"] },
  {
    extends: [js.configs.recommended, ...tseslint.configs.recommended],
    files: ["**/*.{ts,tsx}"],
    languageOptions: {
      ecmaVersion: 2022,
      globals: globals.browser,
    },
    plugins: {
      "react-hooks": reactHooks,
      "react-refresh": reactRefresh,
    },
    rules: {
      ...reactHooks.configs.recommended.rules,
      "react-refresh/only-export-components": ["warn", { allowConstantExport: true }],
      // Not in the engine of macOS 12 (Safari 15): the window said there that our server does not answer (2026-12-27).
      "no-restricted-properties": [
        "error",
        { object: "AbortSignal", property: "timeout", message: "Safari 16 brought it; a Mac on macOS 12 has none. Use an AbortController and a timer." },
        { object: "AbortSignal", property: "any", message: "Safari 17.4 brought it; a Mac on macOS 12 has none." },
      ],
    },
  },
);
