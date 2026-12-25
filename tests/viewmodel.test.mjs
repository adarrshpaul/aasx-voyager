import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { open, getSampleAasx } from "../packages/aasx-parser/index.js";
import { fromEnvironment, toHeadlessViewModel } from "../packages/aasx-parser/headless.js";
import { getLocalizedText, toViewModel } from "../packages/aasx-viewmodel/index.js";
import { fmt } from "../packages/aasx-viewer/src/html.js";
import { passport } from "../packages/aasx-viewer/src/render/sections.js";
import { changedSample, fakePackage } from "./helpers.mjs";

const keys = (value) => ({ type: "ExternalReference", keys: [{ type: "GlobalReference", value }] });
const property = (idShort, value, more = {}) => ({ modelType: "Property", idShort, value, ...more });
const group = (idShort, value) => ({ modelType: "SubmodelElementCollection", idShort, value });
const file = (idShort, value, contentType = "") => ({ modelType: "File", idShort, value, contentType });
const submodel = (idShort, submodelElements, more = {}) => ({ modelType: "Submodel", id: `urn:${typeof idShort === "string" ? idShort : "x"}`, idShort, submodelElements, ...more });

test("the sample becomes a view model", async () => {
  const pkg = await open(await getSampleAasx());
  const vm = toViewModel(pkg, { language: "en" });
  assert.match(vm.nameplate.manufacturerName, /ACME/);
  assert.ok(vm.technicalData.sections.length > 0);
  assert.ok(vm.documentation.documents.length > 0);
  assert.ok(vm.files.some((entry) => entry.kind === "pdf"));
  assert.doesNotMatch(JSON.stringify([vm, toHeadlessViewModel(pkg)]), /\[object/);
  pkg.free();
});

test("text comes in the asked language, then English, then the first one", () => {
  const text = [{ language: "fr", text: "Moteur" }, { language: "en-US", text: "Motor" }, { language: "de", text: "Antrieb" }];
  assert.equal(getLocalizedText(text, "de"), "Antrieb");
  assert.equal(getLocalizedText(text, "DE"), "Antrieb");
  assert.equal(getLocalizedText(text, "ja"), "Motor");
  assert.equal(getLocalizedText(text.slice(0, 1), "ja"), "Moteur");
  for (const nothing of [null, undefined, [], {}, 5]) assert.equal(getLocalizedText(nothing, "en"), "");
});

test("the nameplate is found by semantic ID, whatever the names are", () => {
  const vm = toViewModel(fakePackage([
    submodel("X1", [
      property("A", "Müller GmbH", { semanticId: keys("0173-1#02-AAO677#002") }),
      property("B", "2024", { semanticId: keys("0173-1#02-AAP906#001") }),
      property("C", "SN-7", { semanticId: keys("0173-1#02-AAM556#002") }),
    ], { semanticId: keys("https://admin-shell.io/idta/nameplate/3/0/Nameplate") }),
  ]));
  assert.equal(vm.nameplate.manufacturerName, "Müller GmbH");
  assert.equal(vm.nameplate.yearOfConstruction, "2024");
  assert.equal(vm.nameplate.serialNumber, "SN-7");
});

test("without a nameplate, the values come from other places and name their source", () => {
  const vm = toViewModel(fakePackage([submodel("TechnicalData", [group("General", [property("ManufacturerName", "ACME")])])], {
    shells: [{ idShort: "Pump", assetInformation: { specificAssetIds: [{ name: "SerialNumber", value: "42" }] } }],
  }));
  assert.equal(vm.nameplate.manufacturerName, "ACME");
  assert.equal(vm.nameplate.manufacturerSource, "TechnicalData/ManufacturerName");
  assert.equal(vm.nameplate.serialNumber, "42");
  assert.equal(vm.nameplate.serialNumberSource, "AssetInformation/specificAssetIds/SerialNumber");
  assert.equal(vm.nameplate.productDesignation, "Pump");
});

test("technical data has units and labels from the concept description", () => {
  const vm = toViewModel(fakePackage([
    submodel("TechnicalData", [
      property("Colour", "red"),
      group("Limits", [
        property("maxTemp", 70, { semanticId: keys("urn:temp") }),
        { modelType: "Range", idShort: "Pressure", min: 1, max: 6 },
        { modelType: "Range", idShort: "Low", min: 0 },
        { modelType: "ReferenceElement", idShort: "Link", value: keys("https://example.com/a") },
      ]),
    ]),
  ], { concepts: [{ id: "urn:temp", embeddedDataSpecifications: [{ dataSpecificationContent: { unit: "°C", preferredName: [{ language: "de", text: "Höchsttemperatur" }] } }] }] }), { language: "de" });
  const [general, limits] = vm.technicalData.sections;
  assert.equal(general.properties[0].value, "red");
  assert.deepEqual(limits.properties.map((p) => p.formatted), ["70 °C", "1 .. 6", ">= 0", "https://example.com/a"]);
  assert.equal(limits.properties[0].label, "Höchsttemperatur");
});

test("each attached file says if it is embedded, external, missing or damaged", () => {
  const vm = toViewModel(fakePackage([submodel("Files", [
    file("Good", "/aasx/a.pdf"), file("Web", "https://example.com/b.pdf"), file("Lost", "/aasx/c.pdf"), file("Bad", "/aasx/d.png"),
    { modelType: "Blob", idShort: "Note", contentType: "text/plain", value: "aGk=" },
  ])], { files: { "/aasx/a.pdf": "data:application/octet-stream;base64,JVBERg==", "/aasx/d.png": "damaged" } }));
  assert.deepEqual(vm.files.map((f) => [f.name, f.kind, f.status]), [
    ["a.pdf", "pdf", "embedded"], ["b.pdf", "pdf", "external"], ["c.pdf", "pdf", "missing"], ["d.png", "image", "damaged"], ["Note.txt", "text", "embedded"],
  ]);
  assert.match(vm.files[0].dataUrl, /^data:application\/pdf;/);
  assert.equal(vm.tree[0].children[1].file, 1);
});

test("one damaged picture does not stop the rest of a real package", async () => {
  const bytes = Buffer.from(readFileSync(new URL("./fixtures/history.aasx", import.meta.url)));
  // Changes the stored checksum of the picture in the ZIP directory.
  const name = Buffer.from("aasx/files/actuator.png");
  const at = bytes.lastIndexOf(name);
  bytes[at - 30] ^= 0xff;
  const pkg = await open(new Uint8Array(bytes));
  assert.throws(() => pkg.file("/aasx/files/actuator.png"), /checksum/i);
  const vm = toViewModel(pkg);
  assert.match(vm.nameplate.manufacturerName, /ACME/);
  assert.equal(vm.files.find((f) => f.name === "actuator.png").status, "damaged");
  assert.match(toHeadlessViewModel(pkg).nameplate.manufacturerName, /ACME/);
  pkg.free();
});

test("time series: the records, the file and the database link", async () => {
  const pkg = await open(new Uint8Array(readFileSync(new URL("./fixtures/history.aasx", import.meta.url))));
  const [internal, external, linked] = toViewModel(pkg).timeSeries[0].segments;
  assert.equal(internal.rows.length, 6);
  assert.ok(internal.rows.every((row) => row.length === internal.columns.length));
  assert.equal(external.kind, "external");
  assert.ok(linked.endpoint && linked.query);
  pkg.free();
});

const footprint = (...groups) => toViewModel(fakePackage([submodel("CarbonFootprint", groups.map((elements) => group("ProductCarbonFootprint", elements)))])).carbonFootprint;

test("the carbon footprint is the CO2 amount, not another number near it", () => {
  // The elements of IDTA 02023. Version 0.3 took 173 from the life cycle phase.
  const official = [
    property("PCFCalculationMethod", "GHG Protocol"), property("PCFCO2eq", "17.2"), property("PCFReferenceValueForCalculation", "piece"),
    property("PCFQuantityOfMeasureForCalculation", "5"), property("PCFLifeCyclePhase", "0173-1#07-ABU208#003"),
  ];
  assert.equal(footprint(official).totalCo2e, "17.2");
  assert.equal(footprint([...official].reverse()).totalCo2e, "17.2");
  assert.equal(footprint(official).calculationMethod, "GHG Protocol");
  assert.equal(footprint([property("TotalCO2Footprint", "42.5"), property("CO2Unit", "kg CO2e / kWh")]).unit, "kg CO2e / kWh");
  for (const name of ["TotalCO2Footprint", "PcfCO2eq", "PCFCO2eq", "co2_eq", "ProductCarbonFootprint"]) assert.equal(footprint([property(name, "42.5")]).totalCo2e, "42.5", name);
  assert.equal(footprint([property("Wert", "3.5", { semanticId: keys("0173-1#02-ABG855#003") })]).totalCo2e, "3.5");
});

test("the carbon footprint is not rounded, guessed or added up", () => {
  assert.equal(footprint([property("PcfCO2eq", "0.004")]).totalCo2e, "0.004");
  for (const text of ["", "about 5", "12,5", "0173-1#07", "NaN"]) assert.equal(footprint([property("PcfCO2eq", text)]).hasData, false, text);
  const several = footprint([property("PcfCO2eq", "1")], [property("PcfCO2eq", "2")]);
  assert.deepEqual([several.totalCo2e, several.valueCount], ["1", 2]);
  assert.match(fmt(passport({ carbonFootprint: several })), /first of 2 values in this file/);
});

test("an element without a known meaning is still in the tree", () => {
  const vm = toViewModel(fakePackage([submodel("Maintenance", [{ modelType: "Entity", idShort: "Part", statements: [property("Interval", "500 h")] }])]));
  assert.equal(vm.customSubmodels[0].tree[0].children[0].value, "500 h");
});

test("data with a wrong shape never throws", () => {
  const wrong = [null, 0, "", "x", [], {}, [null], [[]], [{}], [5], { keys: null }, { keys: [null] }, true];
  for (const value of wrong) {
    const environments = [
      { assetAdministrationShells: value, submodels: value, conceptDescriptions: value },
      { assetAdministrationShells: [value], submodels: [value], conceptDescriptions: [value] },
      { assetAdministrationShells: [{ idShort: value, assetInformation: value, displayName: value }],
        submodels: ["Nameplate", "TechnicalData", "HandoverDocumentation", "CarbonFootprint", "TimeSeries", value].flatMap((idShort) => [
          submodel(idShort, value), submodel(idShort, [value]), submodel(idShort, [group(value, value), property("Markings", value), file("F", value, value)], { semanticId: value }),
          submodel(idShort, [group("Markings", [value]), group("Section", [{ idShort: value, modelType: value, value, semanticId: value }])]),
        ]) },
    ];
    for (const environment of environments) {
      const views = [toViewModel({ environment }), fromEnvironment(environment)];
      const found = /.{0,80}\[object.{0,40}/.exec(JSON.stringify(views));
      assert.equal(found && found[0], null, JSON.stringify(value));
    }
  }
});

test("the view model does not change its input", () => {
  const environment = { submodels: [submodel("Nameplate", [property("ManufacturerName", 5), null])] };
  const before = structuredClone(environment);
  toViewModel({ environment });
  fromEnvironment(environment);
  assert.deepEqual(environment, before);
});

test("both copies of tidy.js are the same", () => {
  const read = (name) => readFileSync(new URL(`../packages/${name}/tidy.js`, import.meta.url), "utf8");
  assert.equal(read("aasx-parser"), read("aasx-viewmodel"));
});

test("text with entities, spaces and accents survives", async () => {
  const pkg = await open(await changedSample((name, data) => (name.endsWith(".aas.xml") ? Buffer.from(data.toString().replace(/<(\w*:?)idShort>[^<]*</, "<$1idShort>R&amp;D &lt;b&gt; &#xE4;ö 漢<")) : null)));
  assert.match(pkg.toJSON(), /R&D <b> äö 漢/);
  pkg.free();
});
