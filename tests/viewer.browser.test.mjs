// The web component and the React component in a real Chrome, with the real parser and view model.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { extname, join, normalize, sep } from "node:path";
import { after, before, beforeEach, afterEach, test } from "node:test";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";
import { chromium } from "playwright-core";

const root = fileURLToPath(new URL("..", import.meta.url));
const TYPES = { ".js": "text/javascript", ".wasm": "application/wasm" };
let server, address, browser, page, problems, react;

before(async () => {
  const bundle = await build({
    stdin: { resolveDir: root, contents: `
      import * as React from "react"; import { createRoot } from "react-dom/client"; import { flushSync } from "react-dom";
      import { AasxViewer } from "./packages/aasx-viewer/src/react/index.js";
      window.show = (props) => { window.root ??= createRoot(document.querySelector("#app")); flushSync(() => window.root.render(props && React.createElement(AasxViewer, props))); };` },
    bundle: true, write: false, format: "esm", define: { "process.env.NODE_ENV": '"production"' },
  });
  react = bundle.outputFiles[0].text;
  server = createServer((request, response) => {
    const url = new URL(request.url, "http://localhost");
    const path = normalize(join(root, decodeURIComponent(url.pathname)));
    if (url.pathname === "/") return response.setHeader("content-type", "text/html").end('<!doctype html><div id="app"></div>');
    if (url.pathname === "/react.js") return response.setHeader("content-type", "text/javascript").end(react);
    if (url.pathname === "/none.json") return response.writeHead(404, { "content-type": "application/json" }).end('{"error":"not found"}');
    if (url.pathname === "/model.json") return response.setHeader("content-type", "application/json").end('{"shell":{"displayName":"From a URL"}}');
    if (!path.startsWith(join(root, "packages") + sep) && !path.startsWith(join(root, "tests") + sep)) return response.writeHead(404).end();
    try {
      response.setHeader("content-type", TYPES[extname(path)] ?? "application/octet-stream").end(readFileSync(path));
    } catch {
      response.writeHead(404).end();
    }
  }).listen(0, "127.0.0.1");
  await new Promise((resolve) => server.once("listening", resolve));
  address = `http://127.0.0.1:${server.address().port}/`;
  browser = await chromium.launch({ channel: "chrome" });
});
after(async () => {
  await browser?.close();
  server?.close();
});
beforeEach(async () => {
  page = await browser.newPage();
  problems = [];
  page.on("pageerror", (error) => problems.push(String(error)));
  page.on("dialog", (dialog) => { problems.push(`a script ran: ${dialog.message()}`); dialog.dismiss(); });
  await page.goto(address);
  await page.evaluate(async () => {
    window.parser = await import("/packages/aasx-parser/index.js");
    window.models = await import("/packages/aasx-viewmodel/index.js");
    await import("/packages/aasx-viewer/src/index.js");
    window.settle = () => new Promise((resolve) => setTimeout(resolve, 60));
    window.view = async (model, attributes = {}) => {
      const viewer = document.createElement("aasx-viewer");
      for (const [name, value] of Object.entries(attributes)) viewer.setAttribute(name, value);
      document.body.append(viewer);
      viewer.model = model;
      await settle();
      return viewer;
    };
    window.load = async () => {
      const pkg = await parser.open(await (await fetch("/tests/fixtures/history.aasx")).arrayBuffer());
      const model = models.toViewModel(pkg);
      pkg.free();
      return model;
    };
  });
});
afterEach(async () => {
  await page.close();
  assert.deepEqual(problems, []);
});

test("shows every section of a real package", async () => {
  const text = await page.evaluate(async () => (await view(await load())).shadowRoot.textContent);
  for (const expected of ["Digital Nameplate", "ACME", "Technical Data", "Handover Documentation", "IDTA 02008", "Images and attached files", "Hierarchy"]) assert.ok(text.includes(expected), expected);
  assert.doesNotMatch(text, /\[object|undefined|NaN/);
});

test("the sections attribute limits what is shown, and can change", async () => {
  const [first, second] = await page.evaluate(async () => {
    const viewer = await view(await load(), { sections: "nameplate" });
    const before = viewer.shadowRoot.textContent;
    viewer.setAttribute("sections", "hierarchy");
    await settle();
    return [before, viewer.shadowRoot.textContent];
  });
  assert.ok(first.includes("Digital Nameplate") && !first.includes("Hierarchy"));
  assert.ok(second.includes("Hierarchy") && !second.includes("Digital Nameplate"));
});

test("hostile text in every field stays text", async () => {
  const found = await page.evaluate(async () => {
    const attacks = ['<img src=x onerror="alert(1)">', '"><script>alert(2)</script>', "' onmouseover='alert(3)", "</style><svg onload=alert(4)>", "javascript:alert(5)", '" autofocus onfocus="alert(6)'];
    const bad = [];
    for (const attack of attacks) {
      const poison = (value, key) => Array.isArray(value) ? value.map((v) => poison(v)) : value && typeof value === "object" ? Object.fromEntries(Object.entries(value).map(([k, v]) => [k, poison(v, k)]))
        : typeof value === "string" && !["kind", "status", "role"].includes(key) ? attack : value;
      const viewer = await view(poison(await load()));
      for (const node of viewer.shadowRoot.querySelectorAll("*")) {
        if (node.tagName === "SCRIPT") bad.push("script");
        for (const { name, value } of node.attributes) {
          if (name.startsWith("on") || name === "autofocus") bad.push(`${node.tagName} ${name}`);
          if (["href", "src"].includes(name) && /^\s*javascript:/i.test(value)) bad.push(`${node.tagName} ${name}=${value}`);
        }
      }
      for (const node of viewer.shadowRoot.querySelectorAll("[data-select], summary, a")) { node.dispatchEvent(new MouseEvent("mouseover", { bubbles: true })); }
      viewer.remove();
    }
    await new Promise((resolve) => setTimeout(resolve, 200));
    return bad;
  });
  assert.deepEqual(found, []);
});

test("an attached web page is shown as text and never runs", async () => {
  const result = await page.evaluate(async () => {
    const code = '<script>window.hacked = true; alert("ran")</script>';
    const file = (name, contentType, kind) => ({ path: name, name, title: name, contentType, kind, status: "embedded", dataUrl: `data:${contentType};base64,${btoa(code)}`, url: null, usedBy: [], role: "attachment" });
    const viewer = await view({ files: [file("page.html", "text/html", "text"), file("fake.pdf", "text/html", "pdf")] });
    const root = viewer.shadowRoot;
    root.querySelector('[data-open="0"]').click();
    await settle();
    const text = root.querySelector("dialog pre").textContent;
    root.querySelector("dialog").close();
    root.querySelector('[data-open="1"]').click();
    await settle();
    const frame = root.querySelector("dialog iframe");
    const type = frame && (await (await fetch(frame.src)).blob()).type;
    return { text, type, hacked: window.hacked };
  });
  assert.match(result.text, /<script>/);
  assert.equal(result.type, "application/pdf");
  assert.equal(result.hacked, undefined);
});

test("Download gives the same bytes, and the page can stop it", async () => {
  const index = await page.evaluate(async () => {
    const model = await load();
    window.viewer = await view(model);
    return model.files.findIndex((file) => file.name === "machine-values.csv");
  });
  const [download] = await Promise.all([page.waitForEvent("download"), page.locator(`[data-download="${index}"]`).first().click()]);
  assert.equal(download.suggestedFilename(), "machine-values.csv");
  const expected = await page.evaluate(async () => {
    const pkg = await parser.open(await (await fetch("/tests/fixtures/history.aasx")).arrayBuffer());
    return [...pkg.file("/aasx/files/machine-values.csv")];
  });
  assert.deepEqual([...readFileSync(await download.path())], expected);

  let again = 0;
  page.on("download", () => again++);
  const name = await page.evaluate(async (index) => {
    let seen;
    viewer.addEventListener("aasx-download-file", (event) => { seen = event.detail.name; event.preventDefault(); });
    viewer.shadowRoot.querySelector(`[data-download="${index}"]`).click();
    await new Promise((resolve) => setTimeout(resolve, 200));
    return seen;
  }, index);
  assert.equal(name, "machine-values.csv");
  assert.equal(again, 0);
});

test("a click on a value tells the page, and an open branch stays open after new data", async () => {
  const [selected, open] = await page.evaluate(async () => {
    const model = await load();
    const viewer = await view(model);
    let selected;
    viewer.addEventListener("aasx-select", (event) => (selected = event.detail.id));
    viewer.shadowRoot.querySelector(".kv-value[data-select]").click();
    const branch = viewer.shadowRoot.querySelector("details[data-id]");
    branch.open = true;
    await settle();
    viewer.model = { ...model };
    await settle();
    return [selected, viewer.shadowRoot.querySelector(`details[data-id="${CSS.escape(branch.dataset.id)}"]`).open];
  });
  assert.equal(selected, "Manufacturer");
  assert.equal(open, true);
});

test("src loads a view model, and a failure gives an event", async () => {
  const [text, failures] = await page.evaluate(async () => {
    const viewer = document.createElement("aasx-viewer");
    let failures = 0;
    viewer.addEventListener("aasx-error", () => failures++);
    viewer.setAttribute("src", "/model.json");
    document.body.append(viewer);
    await new Promise((resolve) => setTimeout(resolve, 300));
    const text = viewer.shadowRoot.textContent;
    viewer.setAttribute("src", "/none.json");
    await new Promise((resolve) => setTimeout(resolve, 300));
    return [text, failures];
  });
  assert.match(text, /From a URL/);
  assert.equal(failures, 1);
});

test("a damaged or missing file says so", async () => {
  const text = await page.evaluate(async () => {
    const file = (name, status) => ({ path: name, name, title: name, contentType: "application/pdf", kind: "pdf", status, dataUrl: null, url: null, usedBy: [], role: "attachment" });
    return (await view({ files: [file("a.pdf", "missing"), file("b.pdf", "damaged")] })).shadowRoot.textContent;
  });
  assert.match(text, /Not in this package/);
  assert.match(text, /This file is damaged/);
});

test("the React component passes the model, updates it, and calls the newest handler", async () => {
  const result = await page.evaluate(async () => {
    await import("/react.js");
    const model = await load();
    const calls = [];
    const ref = { current: null };
    show({ model, sections: "nameplate", className: "mine", ref, onNodeSelect: () => calls.push("old") });
    await settle();
    show({ model, sections: "nameplate", className: "mine", ref, onNodeSelect: (detail) => calls.push(detail.id) });
    await settle();
    const viewer = document.querySelector("#app aasx-viewer");
    viewer.shadowRoot.querySelector("[data-select]").click();
    const first = viewer.shadowRoot.textContent;
    show({ model: { nameplate: { manufacturerName: "Second GmbH" } }, sections: "nameplate" });
    await settle();
    const second = viewer.shadowRoot.textContent;
    const same = ref.current === viewer || ref.current === null;
    show(null);
    return { first, second, calls, same, className: viewer.className, left: document.querySelectorAll("#app aasx-viewer").length };
  });
  assert.match(result.first, /ACME/);
  assert.match(result.second, /Second GmbH/);
  assert.deepEqual(result.calls, ["Manufacturer"]);
  assert.equal(result.same, true);
  assert.equal(result.left, 0);
});
