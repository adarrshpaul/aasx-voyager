import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";
import { open, getSampleAasx } from "../packages/aasx-parser/index.js";
import * as toolkit from "../packages/aasx-toolkit/index.js";
import { changedSample } from "./helpers.mjs";

const path = (name) => fileURLToPath(new URL(`../packages/aasx-parser/${name}`, import.meta.url));
const wasm = readFileSync(path("wasm/aasx_bg.wasm"));
const fresh = (name) => import(`../packages/aasx-parser/index.js?${name}`);
const dir = mkdtempSync(join(tmpdir(), "aasx-"));
after(() => rmSync(dir, { recursive: true }));

test("opens a Uint8Array, an ArrayBuffer and a Blob", async () => {
  const bytes = await getSampleAasx();
  for (const input of [bytes, bytes.slice().buffer, new Blob([bytes])]) {
    const pkg = await open(input);
    assert.equal(pkg.submodels.length, 3);
    pkg.free();
  }
});

test("refuses other input with a TypeError", async () => {
  for (const input of ["demo.aasx", null, undefined, 5, {}, [1, 2]]) await assert.rejects(() => open(input), TypeError);
});

test("an empty input gives an error", async () => {
  await assert.rejects(() => open(new Uint8Array()), /empty/);
});

test("files come out with the same bytes that went in", async () => {
  const picture = Buffer.from(Array.from({ length: 5000 }, (_, i) => (i * 7919) % 256));
  const pkg = await open(await changedSample((name) => (name.endsWith("motor.svg") ? picture : null)));
  const entry = pkg.files().find((file) => file.path.endsWith("motor.svg"));
  assert.deepEqual(Buffer.from(pkg.file(entry.path)), picture);
  assert.deepEqual(Buffer.from(pkg.fileDataUrl(entry.path).split(",")[1], "base64"), picture);
  assert.throws(() => pkg.file("/aasx/files/no-such-file.pdf"), /not found|no-such-file/i);
  pkg.free();
});

test("after free() a file gives a clear error, and a second free() does nothing", async () => {
  const pkg = await open(await getSampleAasx());
  pkg.free();
  pkg.free();
  assert.throws(() => pkg.file("x"), /already been freed/);
  assert.throws(() => pkg.fileDataUrl("x"), /already been freed/);
  assert.equal(pkg.submodels.length, 3, "the parsed data stays readable");
});

test("Symbol.dispose frees the package", async () => {
  const pkg = await open(await getSampleAasx());
  pkg[Symbol.dispose]();
  assert.throws(() => pkg.file("x"), /already been freed/);
});

test("the exported JSON opens again as the same environment", async () => {
  const pkg = await open(await getSampleAasx());
  assert.deepEqual(pkg.toAasCore(), JSON.parse(pkg.toJSON()));
  assert.equal(pkg.toAasCore().submodels.length, 3);
  assert.ok(pkg.toAasCore().submodels.every((submodel) => submodel.modelType === "Submodel"));
  pkg.free();
});

test("init accepts bytes, a buffer and a compiled module", async () => {
  const buffer = wasm.buffer.slice(wasm.byteOffset, wasm.byteOffset + wasm.length);
  for (const [name, source] of [["bytes", wasm], ["buffer", buffer], ["module", new WebAssembly.Module(wasm)]]) {
    const parser = await fresh(name);
    await parser.init({ wasm: source });
    assert.ok((await parser.getSampleAasx()).length > 1000);
  }
});

test("many calls at the same time load the module once and all work", async () => {
  const parser = await fresh("parallel");
  const bytes = await getSampleAasx();
  const packages = await Promise.all(Array.from({ length: 20 }, () => parser.open(bytes)));
  assert.ok(packages.every((pkg) => pkg.submodels.length === 3));
  packages.forEach((pkg) => pkg.free());
});

test("after a failed load the next call tries again", () => {
  // In its own process, because the module is loaded once for each process.
  const script = `
    import { init, getSampleAasx } from ${JSON.stringify(new URL("../packages/aasx-parser/index.js", import.meta.url).href)};
    const failed = await init({ wasm: new Uint8Array([1, 2, 3]) }).then(() => false, () => true);
    process.stdout.write(String(failed) + ' ' + ((await getSampleAasx()).length > 1000));`;
  assert.equal(execFileSync(process.execPath, ["--input-type=module", "-e", script], { encoding: "utf8" }).trim(), "true true");
});

test("opening and failing many times does not use more and more memory", async () => {
  const parser = await fresh("memory");
  const { initSync } = await import("../packages/aasx-parser/wasm/aasx_wasm.js");
  const memory = initSync({ module: wasm }).memory;
  await parser.init({ wasm });
  const good = new Uint8Array(readFileSync(new URL("./fixtures/history.aasx", import.meta.url)));
  const broken = new Uint8Array(await changedSample((name) => (name.endsWith(".aas.xml") ? Buffer.from("<environment><a>") : null)));
  const round = async () => {
    for (let i = 0; i < 150; i++) {
      (await parser.open(good)).free();
      await parser.open(broken).then((pkg) => pkg.free(), () => {});
    }
  };
  await round();
  const before = memory.buffer.byteLength;
  await round();
  await round();
  assert.equal(memory.buffer.byteLength, before);
});

test("aasx-toolkit opens a file and builds the view model in one call", async () => {
  const result = await toolkit.openAasx(await toolkit.getSampleAasx(), { language: "de" });
  assert.match(result.viewModel.nameplate.manufacturerName, /ACME/);
  assert.equal(result.nameplate, result.viewModel.nameplate);
  result.package.free();
});

const cli = (...args) => spawnSync(process.execPath, [path("bin/cli.js"), ...args], { cwd: dir, encoding: "utf8" });

test("command line: a wrong file gives one line and exit code 1", () => {
  writeFileSync(join(dir, "bad.aasx"), "hello");
  for (const args of [["inspect"], ["inspect", "none.aasx"], ["inspect", "bad.aasx"], ["to-json", "bad.aasx"], ["nonsense"]]) {
    const result = cli(...args);
    assert.equal(result.status, 1, args.join(" "));
    assert.doesNotMatch(result.stderr, /\n\s+at /, "no stack trace");
  }
});

test("command line: to-json writes valid JSON to the output", () => {
  assert.equal(cli("sample", "-o", "s.aasx").status, 0);
  assert.equal(JSON.parse(execFileSync(process.execPath, [path("bin/cli.js"), "to-json", "s.aasx"], { cwd: dir })).submodels.length, 3);
});

test("command line: control codes in a name do not reach the terminal", async () => {
  const change = (name, data) => (name.endsWith(".aas.xml") ? Buffer.from(data.toString().replace(/<(\w*:?)idShort>[^<]*</, "<$1idShort>&#x9b;2Jevil&#x85;<")) : null);
  writeFileSync(join(dir, "codes.aasx"), await changedSample(change));
  const { stdout, status } = cli("inspect", "codes.aasx");
  assert.equal(status, 0);
  assert.match(stdout, /2Jevil/);
  assert.doesNotMatch(stdout, /[\u0080-\u009f]/);
});
