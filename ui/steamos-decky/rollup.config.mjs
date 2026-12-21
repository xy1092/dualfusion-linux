import { readFileSync } from "node:fs";
import { nodeResolve } from "@rollup/plugin-node-resolve";
import typescript from "@rollup/plugin-typescript";
import externalGlobals from "rollup-plugin-external-globals";

const manifest = JSON.parse(readFileSync(new URL("./plugin.json", import.meta.url)));

// Same host globals as @decky/rollup; bundle @decky/api with this plugin's manifest.
const globals = {
  react: "SP_REACT",
  "react/jsx-runtime": "SP_JSX",
  "react-dom": "SP_REACTDOM",
  "@decky/ui": "DFL",
  "@decky/manifest": JSON.stringify(manifest),
};

export default {
  input: "src/index.tsx",
  external: Object.keys(globals),
  plugins: [typescript(), nodeResolve({ browser: true }), externalGlobals(globals)],
  context: "window",
  output: { file: "dist/index.js", format: "esm", exports: "default" },
};
