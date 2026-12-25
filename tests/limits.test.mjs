// Hostile packages must be refused by the built WebAssembly, not only by the Rust tests.
// aasx-parser 0.3.1 on npm was built from older Rust code and opened both of these.
import assert from "node:assert/strict";
import { test } from "node:test";
import { open } from "../packages/aasx-parser/index.js";
import { sampleEntries, zip } from "./helpers.mjs";

test("the test's own ZIP writer makes a package that opens", async () => {
  const pkg = await open(zip(await sampleEntries()));
  assert.equal(pkg.submodels.length, 3);
  pkg.free();
});

test("a ZIP bomb is refused", async () => {
  const bomb = zip([...(await sampleEntries()), ["aasx/files/big.bin", Buffer.alloc(120 * 1024 * 1024)]]);
  await assert.rejects(() => open(bomb), /ZipBombDetected/);
});

test("a package with too many files is refused", async () => {
  const many = Array.from({ length: 10_001 }, (_, i) => [`aasx/files/${i}.txt`, Buffer.from("x")]);
  await assert.rejects(async () => open(zip([...(await sampleEntries()), ...many])), /EntryCountLimitExceeded/);
});

test("a file that is not a package gives an error", async () => {
  await assert.rejects(() => open(new TextEncoder().encode("hello")), /not a ZIP/);
});

test("an XML element with thousands of attributes is refused", async () => {
  const attributes = Array.from({ length: 5000 }, (_, i) => ` a${i}="x"`).join("");
  const entries = (await sampleEntries()).map(([path, data]) => [
    path,
    path.endsWith(".aas.xml") ? Buffer.from(data.toString().replace(/<(\w*:?environment)/i, `<$1${attributes}`)) : data,
  ]);
  await assert.rejects(() => open(zip(entries)), /AttributeLimitExceeded/);
});
