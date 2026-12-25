import assert from "node:assert/strict";
import { test } from "node:test";
import { open, getSampleAasx } from "../packages/aasx-parser/index.js";
import { toViewModel } from "../packages/aasx-viewmodel/index.js";
import { html, safeUrl } from "../packages/aasx-viewer/src/html.js";

test("the sample becomes a view model", async () => {
  const pkg = await open(await getSampleAasx());
  const vm = toViewModel(pkg, { language: "en" });
  assert.match(vm.nameplate.manufacturerName, /ACME/);
  assert.ok(vm.technicalData.sections.length > 0);
  assert.ok(vm.documentation.documents.length > 0);
  assert.ok(vm.files.some((file) => file.kind === "pdf"));
  pkg.free();
});

test("the viewer escapes text from a file", () => {
  assert.equal(html`<b>${'<img src=x onerror="alert(1)">'}</b>`.v, "<b>&lt;img src=x onerror=&quot;alert(1)&quot;&gt;</b>");
  assert.equal(safeUrl("javascript:alert(1)"), "");
  assert.equal(safeUrl("https://example.com/a.pdf"), "https://example.com/a.pdf");
});
