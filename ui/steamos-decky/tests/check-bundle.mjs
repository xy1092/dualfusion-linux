// Smoke-test the built ESM entry point, not an alternative frontend implementation.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const read = name => readFileSync(new URL("../" + name, import.meta.url), "utf8");
const manifest = JSON.parse(read("plugin.json"));
const code = read("dist/index.js");
assert.equal(manifest.api_version, 1);
assert.deepEqual(manifest.flags, []);
assert.doesNotMatch(code, /^\s*import\s|\brequire\(/m);
for (const host of ["SP_JSX", "SP_REACT", "DFL"]) assert.ok(code.includes(host + "."));

const methods = new Set();
const element = (type, props) => ({ type, props });
globalThis.SP_JSX = { jsx: element, jsxs: element };
globalThis.window = {
  __DECKY_SECRET_INTERNALS_DO_NOT_USE_OR_YOU_WILL_BE_FIRED_deckyLoaderAPIInit: {
    connect(version, name) {
      assert.equal(name, manifest.name);
      return {
        _version: version,
        callable(method) {
          methods.add(method);
          return () => { throw new Error("Unexpected RPC at registration: " + method); };
        },
      };
    },
  },
};

const { default: register } = await import("../dist/index.js");
const plugin = register();
assert.equal(plugin.name, "DualFusion");
assert.equal(typeof plugin.content.type, "function");
assert.equal(plugin.icon.type().type, "svg");
const backend = new Set([...read("main.py").matchAll(/^    async def ([a-z]\w*)\(/gm)].map(m => m[1]));
assert.deepEqual(methods, backend);
console.log("PASS Decky ESM registration, SVG icon and", methods.size, "RPC bindings");
