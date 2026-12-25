// Compiled, not run: the type files must describe what the packages export.
import { open, init, getSampleAasx, type AasxPackage } from "aasx-parser";
import { fromEnvironment, toHeadlessViewModel } from "aasx-parser/headless";
import { toViewModel, getLocalizedText } from "aasx-viewmodel";
import { AasxViewerElement, defineAasxViewer } from "aasx-viewer";
import { openAasx } from "aasx-toolkit";

export async function use(file: File): Promise<string> {
  await init({ wasm: new Uint8Array() });
  const pkg: AasxPackage = await open(file);
  const vm = toViewModel(pkg, { language: "de" });
  const status: "embedded" | "external" | "missing" | "damaged" | undefined = vm.files[0]?.status;
  defineAasxViewer("my-viewer");
  const viewer = new AasxViewerElement();
  viewer.model = vm;
  const name: string = vm.nameplate?.manufacturerName ?? getLocalizedText([{ language: "en", text: "none" }], "en");
  const bytes: Uint8Array = pkg.file("/aasx/a.pdf");
  toHeadlessViewModel(pkg);
  fromEnvironment(pkg.environment);
  const { package: other, viewModel } = await openAasx(await getSampleAasx(), { language: "en" });
  other.free();
  pkg.free();
  // @ts-expect-error a path is not a package
  await open("demo.aasx");
  return `${name} ${status} ${bytes.length} ${viewModel.shell.idShort}`;
}
