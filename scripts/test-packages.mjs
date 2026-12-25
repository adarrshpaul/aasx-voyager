// Release check for the four AASX packages. Packs each one, installs the tarballs in an empty folder,
// then imports every public entry point the way a user would.
//   node scripts/test-packages.mjs             test the local folders
//   node scripts/test-packages.mjs --npm 0.3.0 test a version or tag that is already on npm
import { execFileSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = join(dirname(fileURLToPath(import.meta.url)), "..", "packages");
const names = ["aasx-parser", "aasx-toolkit", "aasx-viewmodel", "aasx-viewer"];
const at = process.argv.indexOf("--npm");
const published = at > 0 ? process.argv[at + 1] : null;
const dir = mkdtempSync(join(tmpdir(), "aasx-pack-"));
// `npm test` passes its own settings down as npm_config_*. A user's install would not have them.
const env = Object.fromEntries(Object.entries(process.env).filter(([key]) => !key.toLowerCase().startsWith("npm_")));
const run = (cmd, args) => execFileSync(cmd, args, { cwd: dir, env, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });
let failed = 0;
const check = (name, fn) => {
  try { const note = fn(); console.log("ok   ", name, note ?? ""); }
  catch (e) { failed++; console.log("FAIL ", name, "-", String(e.stderr || e.message).split("\n").find((l) => /^(\w*Error|npm error)/.test(l)) ?? e.message); }
};
const js = (code) => run("node", ["--input-type=module", "-e", code]).trim();
const must = (ok, msg) => { if (!ok) throw new Error("expected " + msg); };

try {
  writeFileSync(join(dir, "package.json"), '{"private":true,"type":"module"}');
  const specs = published
    ? names.map((n) => `${n}@${published}`)
    : names.map((n) => "./" + run("npm", ["pack", join(here, n), "--silent"]).trim().split("\n").pop());
  run("npm", ["install", "--ignore-scripts", "--no-audit", "--no-fund", ...specs, "react@19"]);

  const versions = new Set();
  for (const n of names) {
    const pkg = JSON.parse(readFileSync(join(dir, "node_modules", n, "package.json"), "utf8"));
    versions.add(pkg.version);
    check(`${n}: homepage is set`, () => must(/^https:\/\//.test(pkg.homepage ?? ""), "a homepage"));
    for (const [entry, target] of Object.entries(pkg.exports)) {
      if (typeof target === "string" || entry === "./angular") continue; // test-aasx-frameworks.mjs builds Angular apps
      check(`import ${join(n, entry)}`, () => js(`await import(${JSON.stringify(join(n, entry))})`));
    }
  }
  check("all packages have the same major.minor", () => must(new Set([...versions].map((v) => v.split(".").slice(0, 2).join("."))).size === 1, "one major.minor, got " + [...versions]));
  for (const n of ["aasx-parser", "aasx-toolkit"]) {
    check(`${n}: opens the sample, named and default export`, () => js(`
      import d, * as m from "${n}";
      for (const x of [m, d]) { const p = await x.open(await x.getSampleAasx()); if (p.shells.length !== 1 || p.submodels.length !== 3) throw new Error("expected 1 shell and 3 submodels"); JSON.parse(p.toJSON()); p.free(); }`));
    check(`${n}: every default export is defined`, () => js(`
      import d from "${n}"; for (const [k, v] of Object.entries(d)) if (typeof v !== "function") throw new Error("expected a function: " + k);`));
  }
  check("aasx-toolkit: default toViewModel equals the named one", () => js(`
    import d, { toViewModel } from "aasx-toolkit"; if (d.toViewModel !== toViewModel) throw new Error("expected the same function");`));
  check("aasx-viewmodel: finds attached files", () => js(`
    import { toViewModel } from "aasx-viewmodel";
    const el = (modelType, idShort, value, more) => ({ modelType, idShort, value, ...more });
    const pdf = (value) => el("File", undefined, value, { contentType: "application/pdf" });
    // The nesting of the IDTA 02004 template: Documents, DocumentVersions, DigitalFiles
    const version = el("SubmodelElementCollection", undefined, [el("MultiLanguageProperty", "Title", [{ language: "en", text: "Manual" }]),
      el("SubmodelElementList", "DigitalFiles", [pdf("/aasx/my%20manual.pdf"), pdf("https://example.com/web.pdf"), pdf("/aasx/lost.pdf")])]);
    const submodels = [{ id: "d", idShort: "HandoverDocumentation", submodelElements: [
      el("SubmodelElementCollection", "Document00", [el("SubmodelElementList", "DocumentVersions", [version])]), el("SubmodelElementCollection", "Empty", []),
      el("ReferenceElement", "Ref", { keys: [{ type: "Submodel", value: "urn:x" }] })] },
      { id: "t", idShort: "TechnicalData", submodelElements: [el("Blob", "Pic", "iVBORw0K", { contentType: "image/png" })] }];
    const parts = { "[Content_Types].xml": "application/xml", "_rels/.rels": "x", "aasx/aasx-origin": "text/plain", "aasx/_rels/aasx-origin.rels": "x", "aasx/env.xml": "text/xml", "aasx/my manual.pdf": "application/octet-stream", "aasx/drawing.step": "model/step" };
    const pkg = { shells: [{ id: "a" }], submodels, conceptDescriptions: [], files: () => Object.entries(parts).map(([path, contentType]) => ({ path, contentType })),
      file: () => new TextEncoder().encode('<Relationship Type="http://admin-shell.io/aasx/relationships/aas-spec" Target="/aasx/env.xml"/>'), fileDataUrl: (p) => { if (!parts[p]) throw new Error("no " + p); return "data:" + parts[p] + ";base64,AAAA"; } };
    const vm = JSON.parse(JSON.stringify(toViewModel(pkg)));
    const got = vm.files.filter((f) => f.role === "attachment").map((f) => [f.name, f.title, f.kind, f.status].join("|")).join("\\n");
    const want = ["my manual.pdf|Manual|pdf|embedded", "web.pdf|Manual|pdf|external", "lost.pdf|Manual|pdf|missing", "Pic.png|Pic|image|embedded", "drawing.step|drawing.step|other|embedded"].join("\\n");
    if (got !== want) throw new Error("expected " + want + " got " + got);
    if (!vm.files[0].dataUrl.startsWith("data:application/pdf;")) throw new Error("expected the PDF type");
    if (vm.documentation.documents.length !== 3) throw new Error("expected 3 documents, got " + vm.documentation.documents.length);
    if (JSON.stringify(vm.tree).includes("[object")) throw new Error("expected no raw objects");`));
  check("aasx-viewmodel: reads time series", () => { cpSync(join(here, "../tests/fixtures/history.aasx"), join(dir, "h.aasx")); js(`
    import { readFileSync } from "node:fs"; import { open } from "aasx-parser"; import { toViewModel } from "aasx-viewmodel";
    const vm = toViewModel(await open(readFileSync("h.aasx"))); const [a, b, c] = vm.timeSeries[0].segments;
    if (a.kind !== "internal" || a.rows.length !== 6 || a.rows[2][1] !== "Error") throw new Error("expected 6 alarms");
    if (vm.files[b.file].name !== "machine-values.csv") throw new Error("expected the CSV file");
    if (c.kind !== "linked" || !c.endpoint || !c.query) throw new Error("expected a database link");
    if (vm.files.some((f) => f.status !== "embedded")) throw new Error("expected all files to be readable");`); });
  for (const n of names) check(`${n}: README makes no provenance claim`, () => must(!/npm.provenance/i.test(readFileSync(join(dir, "node_modules", n, "README.md"), "utf8")), "no claim without an attestation"));
  check("command line: sample, inspect, to-json", () => {
    const cli = join("node_modules", "aasx-parser", "bin", "cli.js");
    run("node", [cli, "sample", "-o", "s.aasx"]); must(/Shells/.test(run("node", [cli, "inspect", "s.aasx"])), "a list of shells");
    run("node", [cli, "to-json", "s.aasx", "-o", "s.json"]); must(JSON.parse(readFileSync(join(dir, "s.json"), "utf8")).submodels.length === 3, "3 submodels in the JSON");
  });
} finally { rmSync(dir, { recursive: true, force: true }); }
console.log(failed ? `${failed} failed` : "all passed");
process.exit(failed ? 1 : 0);
