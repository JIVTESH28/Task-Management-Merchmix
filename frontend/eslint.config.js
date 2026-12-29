import babelParser from "@babel/eslint-parser";
import reactHooks from "eslint-plugin-react-hooks";

// typescript-eslint does not support TypeScript 7, so Babel reads the files here and `tsc` checks the types.
/** Builds the parser settings for files that use the given syntax plugins. */
const parseWith = (...plugins) => ({
  parser: babelParser,
  parserOptions: {
    requireConfigFile: false,
    babelOptions: { babelrc: false, configFile: false, parserOpts: { plugins } },
  },
});

export default [
  { ignores: ["dist", "node_modules", ".pnpm-store", "playwright-report", "test-results"] },
  { files: ["**/*.ts"], languageOptions: parseWith("typescript") },
  { files: ["**/*.tsx"], languageOptions: parseWith("typescript", "jsx") },
  {
    files: ["**/*.{ts,tsx}"],
    plugins: { "react-hooks": reactHooks },
    linterOptions: { reportUnusedDisableDirectives: "error" },
    rules: {
      ...reactHooks.configs.recommended.rules,
      "react-hooks/exhaustive-deps": "error",
      "no-debugger": "error",
      "no-dupe-keys": "error",
      "no-unreachable": "error",
      "no-self-compare": "error",
      "no-constant-condition": "error",
      eqeqeq: "error",
      "no-restricted-syntax": ["error", { selector: "JSXAttribute[name.name='dangerouslySetInnerHTML']", message: "Text must go through React's escaping." }],
    },
  },
];
