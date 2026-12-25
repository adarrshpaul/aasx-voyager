// Hostile packages must be refused by the built WebAssembly, not only by the Rust tests.
// aasx-parser 0.3.1 on npm was built from older Rust code and opened both of these.
import assert from "node:assert/strict";
import { test } from "node:test";
import { crc32, deflateRawSync } from "node:zlib";
import { open, getSampleAasx } from "../packages/aasx-parser/index.js";

/** Writes a small ZIP file. */
function zip(entries) {
  const files = [];
  const directory = [];
  let offset = 0;
  for (const [name, data] of entries) {
    const path = Buffer.from(name);
    const packed = deflateRawSync(data);
    const common = Buffer.alloc(26);
    common.writeUInt16LE(20, 0); // version
    common.writeUInt16LE(8, 4); // deflate
    common.writeUInt16LE(0x21, 8); // date
    common.writeUInt32LE(crc32(data), 10);
    common.writeUInt32LE(packed.length, 14);
    common.writeUInt32LE(data.length, 18);
    common.writeUInt16LE(path.length, 22);
    const tail = Buffer.alloc(14);
    tail.writeUInt32LE(offset, 10);
    files.push(Buffer.from("PK\x03\x04"), common, path, packed);
    directory.push(Buffer.from("PK\x01\x02"), Buffer.from([20, 0]), common, tail, path);
    offset += 30 + path.length + packed.length;
  }
  const list = Buffer.concat(directory);
  const end = Buffer.alloc(18);
  end.writeUInt16LE(entries.length, 4);
  end.writeUInt16LE(entries.length, 6);
  end.writeUInt32LE(list.length, 8);
  end.writeUInt32LE(offset, 12);
  return new Uint8Array(Buffer.concat([...files, list, Buffer.from("PK\x05\x06"), end]));
}

async function sampleEntries() {
  const pkg = await open(await getSampleAasx());
  const entries = pkg.files().map(({ path }) => [path, Buffer.from(pkg.file(path))]);
  pkg.free();
  return entries;
}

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
