// aasx-toolkit is aasx-parser plus the view model in one package. This writes its files, so there is one source to edit.
import { cpSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const parser = (path) => fileURLToPath(new URL(`../packages/aasx-parser/${path}`, import.meta.url));
const toolkit = (path) => fileURLToPath(new URL(`../packages/aasx-toolkit/${path}`, import.meta.url));
const replaceOnce = (text, from, to) => {
  if (text.split(from).length !== 2) throw new Error(`expected exactly one: ${from}`);
  return text.replace(from, () => to);
};

for (const path of ["wasm", "bin", "headless.js", "headless.d.ts", "tidy.js"]) cpSync(parser(path), toolkit(path), { recursive: true });

let js = readFileSync(parser("index.js"), "utf8");
const names = "open, openAasx, init, getSampleAasx, AasxPackage, toHeadlessViewModel, toViewModel, fromEnvironment, getLocalizedText";
js = replaceOnce(js, "export default { open, init, getSampleAasx, AasxPackage };", `/** Opens a file and builds its view model in one call. */
export async function openAasx(input, options = {}) {
  const pkg = await open(input);
  const viewModel = toHeadlessViewModel(pkg, options);
  return { package: pkg, viewModel, ...viewModel };
}

const toViewModel = toHeadlessViewModel;
export { toHeadlessViewModel, toViewModel, fromEnvironment, getLocalizedText };
export default { ${names} };`);
writeFileSync(toolkit("index.js"), `// Written by scripts/sync-toolkit.mjs. Edit packages/aasx-parser instead.
import { toHeadlessViewModel, fromEnvironment, getLocalizedText } from "./headless.js";
${js}`);

let types = readFileSync(parser("index.d.ts"), "utf8");
types = replaceOnce(types, "  AasxPackage: typeof AasxPackage;\n};", `  AasxPackage: typeof AasxPackage;
  openAasx: typeof openAasx;
  toHeadlessViewModel: typeof toHeadlessViewModel;
  toViewModel: typeof toHeadlessViewModel;
  fromEnvironment: typeof fromEnvironment;
  getLocalizedText: typeof getLocalizedText;
};`);
writeFileSync(toolkit("index.d.ts"), `// Written by scripts/sync-toolkit.mjs. Edit packages/aasx-parser instead.
import { toHeadlessViewModel, fromEnvironment, getLocalizedText } from "./headless.js";
export { toHeadlessViewModel, toHeadlessViewModel as toViewModel, fromEnvironment, getLocalizedText } from "./headless.js";
type ViewModel = ReturnType<typeof toHeadlessViewModel>;
/** Opens a file and builds its view model in one call. */
export declare function openAasx(
  input: Uint8Array | ArrayBuffer | Blob,
  options?: Parameters<typeof toHeadlessViewModel>[1],
): Promise<{ package: AasxPackage; viewModel: ViewModel } & ViewModel>;
${types}`);
