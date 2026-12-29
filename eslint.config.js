import js from "@eslint/js";
import globals from "globals";

export default [
  { ignores: ["dist/", "build/", "docs/pesquisa/medicoes/"] },
  js.configs.recommended,
  {
    languageOptions: { globals: { ...globals.browser, ...globals.node } },
    rules: {
      "max-lines": ["warn", 300],
      "max-lines-per-function": ["warn", 40],
    },
  },
];
