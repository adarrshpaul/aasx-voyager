import assert from "node:assert/strict";
import { test } from "node:test";
import { html, safeUrl } from "../packages/aasx-viewer/src/html.js";
import { toCharts, toTable } from "../packages/aasx-viewer/src/table.js";

const csv = (content) => toTable({ name: "a.csv", contentType: "text/csv" }, content);
const json = (data) => toTable({ name: "a.json", contentType: "application/json" }, typeof data === "string" ? data : JSON.stringify(data));

test("CSV: quotes, separators, line ends", () => {
  assert.deepEqual(csv('a,b\r\n"x, y","say ""hi"""\r\n1,"two\nlines"\r\n'), { columns: ["a", "b"], rows: [["x, y", 'say "hi"'], ["1", "two\nlines"]] });
  assert.deepEqual(csv("a;b\n1,5;2"), { columns: ["a", "b"], rows: [["1,5", "2"]] });
  assert.deepEqual(csv("a\tb\n1\t2").rows, [["1", "2"]]);
  for (const nothing of ["", "only a title", "a,b"]) assert.equal(csv(nothing), null);
});

test("JSON: objects, lists, a list inside an object", () => {
  assert.deepEqual(json([{ a: 1 }, { b: { c: 2 } }]), { columns: ["a", "b"], rows: [["1", ""], ["", '{"c":2}']] });
  assert.deepEqual(json({ unit: "C", values: [{ t: 1 }] }).columns, ["t"]);
  assert.deepEqual(json([[1, 2], [3, 4]]).columns, ["Column 1", "Column 2"]);
  for (const nothing of ["{broken", "5", "null", "[]", "[1,2]", '"x"']) assert.equal(json(nothing), null);
});

test("charts: only number columns, and a short peak stays visible", () => {
  const rows = Array.from({ length: 5000 }, (_, i) => [String(i), i === 2501 ? "900" : "1", "on", String(i)]);
  const charts = toCharts({ columns: ["time", "pressure", "state", "machineId"], rows });
  assert.deepEqual(charts.map((c) => c.name), ["pressure"]);
  assert.equal(charts[0].high, "900");
  assert.match(charts[0].points, /,2\.0/);
  assert.ok(charts[0].points.split(" ").length <= 1200);
  assert.doesNotMatch(charts[0].points, /NaN|Infinity/);
});

test("charts: equal values and few rows", () => {
  assert.doesNotMatch(toCharts({ columns: ["a"], rows: [["5"], ["5"], ["5"]] })[0].points, /NaN/);
  assert.deepEqual(toCharts({ columns: ["a"], rows: [["1"], ["2"]] }), []);
});

test("html escapes text from a file, and safeUrl refuses script addresses", () => {
  assert.equal(html`<b>${'<img src=x onerror="alert(1)">'}</b>`.v, "<b>&lt;img src=x onerror=&quot;alert(1)&quot;&gt;</b>");
  assert.equal(html`${null}${false}${undefined}${0}${["a", "<"]}`.v, "0a&lt;");
  for (const bad of ["javascript:alert(1)", " JaVaScRiPt:alert(1)", "java\nscript:alert(1)", "vbscript:x", "file:///etc/passwd", "http://[bad", null]) assert.equal(safeUrl(bad), "");
  for (const good of ["https://example.com/a.pdf", "data:image/png;base64,AA==", "blob:https://example.com/1"]) assert.equal(safeUrl(good), good);
});
