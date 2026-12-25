// Damages real packages in many ways. A file either opens or gives a normal error: no crash of the WebAssembly, no exception in
// the view model or the viewer. The random numbers start from a fixed seed, so a failure can be repeated. SEED and CASES change that.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { open, getSampleAasx } from "../packages/aasx-parser/index.js";
import { toHeadlessViewModel } from "../packages/aasx-parser/headless.js";
import { toViewModel } from "../packages/aasx-viewmodel/index.js";
import { fmt } from "../packages/aasx-viewer/src/html.js";
import * as sections from "../packages/aasx-viewer/src/render/sections.js";
import { zip } from "./helpers.mjs";

const SEED = Number(process.env.SEED ?? 1);
const CASES = Number(process.env.CASES ?? 4000);
let state = SEED;
const random = (n) => {
  state = (Math.imul(state, 1103515245) + 12345) >>> 0;
  return (state >>> 8) % n;
};

const DAMAGE = [
  (data) => { for (let i = 0; i <= random(5); i++) data[random(data.length)] = random(256); return data; },
  (data) => { const at = random(data.length); return Buffer.concat([data.subarray(0, at), data.subarray(at + random(300))]); },
  (data) => { const parts = data.toString().split(/(?=[<{])/); const [a, b] = [random(parts.length), random(parts.length)]; [parts[a], parts[b]] = [parts[b], parts[a]]; return Buffer.from(parts.join("")); },
  (data) => { const parts = data.toString().split(/(?=[<{])/); const at = random(parts.length); parts.splice(at, 0, ...parts.slice(at, at + random(20))); return Buffer.from(parts.join("")); },
];

test(`${CASES} damaged packages, seed ${SEED}`, async () => {
  const originals = [];
  for (const bytes of [await getSampleAasx(), new Uint8Array(readFileSync(new URL("./fixtures/history.aasx", import.meta.url)))]) {
    const pkg = await open(bytes);
    originals.push({ bytes, entries: pkg.files().map(({ path }) => [path, Buffer.from(pkg.file(path))]) });
    pkg.free();
  }
  let opened = 0;
  for (let i = 0; i < CASES; i++) {
    const { bytes, entries } = originals[random(originals.length)];
    let input;
    if (random(4) === 0) input = new Uint8Array(DAMAGE[0](Buffer.from(bytes)));
    else {
      const target = entries.findIndex(([path]) => /\.aas\.(xml|json)$/.test(path));
      const damage = DAMAGE[random(DAMAGE.length)];
      input = zip(entries.map(([path, data], n) => [path, n === target ? damage(Buffer.from(data)) : data]));
    }
    let pkg;
    try {
      pkg = await open(input);
    } catch (error) {
      assert.ok(!(error instanceof WebAssembly.RuntimeError), `case ${i}: the WebAssembly crashed: ${error}`);
      continue;
    }
    opened++;
    try {
      toHeadlessViewModel(pkg);
      const vm = toViewModel(pkg, { language: "de" });
      for (const [name, render] of Object.entries(sections)) {
        if (name === "dataTable") continue;
        assert.doesNotMatch(fmt(render(vm, name === "hierarchy" ? new Set() : false)), /\[object /, name);
      }
      pkg.toJSON();
    } catch (error) {
      error.message = `case ${i}: ${error.message}`;
      throw error;
    }
    pkg.free();
  }
  assert.ok(opened > CASES / 50, `only ${opened} packages opened, so the test checks too little`);
});
