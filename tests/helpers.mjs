import { crc32, deflateRawSync } from "node:zlib";
import { open, getSampleAasx } from "../packages/aasx-parser/index.js";

/** Writes a small ZIP file. */
export function zip(entries) {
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

export async function sampleEntries() {
  const pkg = await open(await getSampleAasx());
  const entries = pkg.files().map(({ path }) => [path, Buffer.from(pkg.file(path))]);
  pkg.free();
  return entries;
}

/** The sample with some of its files replaced. `change` gets the path and the bytes. */
export async function changedSample(change) {
  return zip((await sampleEntries()).map(([path, data]) => [path, change(path, data) ?? data]));
}

/** A package-like object made by hand, for the view model. */
export function fakePackage(submodels, { files = {}, shells = [{}], concepts = [] } = {}) {
  const read = (path) => {
    const found = files[path];
    if (found === undefined) throw new Error("not found");
    if (found === "damaged") throw new Error("Invalid checksum");
    return found;
  };
  return {
    shells, submodels, conceptDescriptions: concepts,
    files: () => Object.keys(files).map((path) => ({ path, contentType: "" })),
    file: read, fileDataUrl: read, thumbnailDataUrl: () => null,
  };
}
