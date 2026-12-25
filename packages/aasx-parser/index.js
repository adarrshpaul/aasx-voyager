import initWasm, { initSync, AasxDocument, get_sample_aasx } from "./wasm/aasx_wasm.js";

let ready = false;
let loading = null;

/** Loads the WebAssembly module once. `open()` calls this for you. */
export async function init(options = {}) {
  if (ready) return;
  if (loading) return loading;
  loading = (async () => {
    if (options.wasm) {
      const isCompiledOrBytes =
        options.wasm instanceof WebAssembly.Module ||
        (typeof ArrayBuffer !== "undefined" && options.wasm instanceof ArrayBuffer) ||
        ArrayBuffer.isView(options.wasm);
      if (isCompiledOrBytes) initSync({ module: options.wasm });
      else await initWasm(options.wasm); // a URL, Request or Response
      ready = true;
      return;
    }
    if (typeof process !== "undefined" && process.versions && process.versions.node) {
      try {
        // Imported here and not at the top, so that browser bundlers never see the node: modules.
        const [fs, { fileURLToPath }] = await Promise.all([import("node:fs"), import("node:url")]);
        const wasmPath = fileURLToPath(new URL("./wasm/aasx_bg.wasm", import.meta.url));
        const bytes = fs.readFileSync(wasmPath);
        initSync({ module: bytes });
        ready = true;
        return;
      } catch {
        // Not a plain Node file system (for example a bundled server). Try the URL below.
      }
    }
    const wasmUrl = new URL("./wasm/aasx_bg.wasm", import.meta.url);
    await initWasm(wasmUrl);
    ready = true;
  })();
  try {
    await loading;
  } finally {
    loading = null; // after a failure, for example no network, the next call tries again
  }
}

/** An open package. It holds WebAssembly memory until `free()` or the end of a `using` block. */
export class AasxPackage {
  constructor(raw, data) {
    this._raw = raw;
    this._data = data || {};
  }
  get environment() {
    return this._data.environment || {};
  }
  get shells() {
    return this.environment.assetAdministrationShells || [];
  }
  get submodels() {
    return this.environment.submodels || [];
  }
  get conceptDescriptions() {
    return this.environment.conceptDescriptions || [];
  }
  files() {
    return (this._data.files || []).map((file) => ({
      path: file.path || file.name || "",
      contentType: file.contentType || file.content_type || "application/octet-stream",
    }));
  }
  file(path) {
    if (!this._raw) throw new Error("Package handle has already been freed");
    return this._raw.extractFile(path);
  }
  fileDataUrl(path) {
    if (!this._raw) throw new Error("Package handle has already been freed");
    return this._raw.extractFileDataUrl(path);
  }
  thumbnailDataUrl() {
    if (this._data.thumbnail) return this._data.thumbnail;
    const image = (this._data.files || []).find((file) => {
      const path = (file.path || file.name || "").toLowerCase();
      return path.includes("thumbnail") || path.endsWith(".png") || path.endsWith(".jpg");
    });
    return image ? this.fileDataUrl(image.path || image.name) : null;
  }
  toJSON() {
    return this._raw ? this._raw.exportJson() : JSON.stringify(this.environment, null, 2);
  }
  toAasCore() {
    return JSON.parse(this.toJSON());
  }
  free() {
    if (this._raw) {
      this._raw.free();
      this._raw = null;
    }
  }
  [Symbol.dispose]() {
    this.free();
  }
}

/** Opens an .aasx file from a Uint8Array, ArrayBuffer, Blob or File. */
export async function open(input) {
  await init();
  let bytes;
  if (typeof Blob !== "undefined" && input instanceof Blob) bytes = new Uint8Array(await input.arrayBuffer());
  else if (input instanceof ArrayBuffer) bytes = new Uint8Array(input);
  else if (input instanceof Uint8Array) bytes = input;
  else throw new TypeError("Expected input to be Uint8Array, ArrayBuffer, or Blob");
  const raw = new AasxDocument(bytes);
  try {
    return new AasxPackage(raw, raw.package());
  } catch (error) {
    raw.free();
    throw error;
  }
}

/** The built-in sample: a fictional ACME actuator. */
export async function getSampleAasx() {
  await init();
  return get_sample_aasx();
}

export default { open, init, getSampleAasx, AasxPackage };
