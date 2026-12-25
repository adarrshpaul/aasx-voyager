# aasx-viewmodel

[![npm version](https://img.shields.io/npm/v/aasx-viewmodel.svg?style=flat-square&color=38bdf8)](https://www.npmjs.com/package/aasx-viewmodel)
[![license](https://img.shields.io/npm/l/aasx-viewmodel.svg?style=flat-square&color=22c55e)](./LICENSE)
[![bundle size](https://img.shields.io/badge/bundle-zero--dependency-purple.svg?style=flat-square)](https://www.npmjs.com/package/aasx-viewmodel)
[![IEC 63278](https://img.shields.io/badge/standard-IEC%2063278%20%2F%20IDTA-blue.svg?style=flat-square)](https://industrialdigitaltwin.org/)

**aasx-viewmodel turns Asset Administration Shell (AAS) data into simple objects that you can bind to your own UI.** Read the `.aasx` file with [`aasx-parser`](https://www.npmjs.com/package/aasx-parser) first. It has no dependencies and no WebAssembly.

[Open the online AASX viewer](https://aasx.paulcreates.online/) · [Guide and limits](https://paulcreates.online/aasx-viewer/)

---

## Why

You already have a design system. This package gives you the data in a flat shape and leaves the look to you. It reads the
Digital Nameplate (IDTA 02006), Technical Data (IDTA 02003), Handover Documentation (IDTA 02004 / VDI 2770) and Carbon
Footprint (IDTA 02023) submodels. It doesn't touch the page, so it also runs in Node.js and web workers.

---

## Installation

```bash
# npm
npm install aasx-viewmodel aasx-parser

# pnpm
pnpm add aasx-viewmodel aasx-parser

# yarn
yarn add aasx-viewmodel aasx-parser
```


---

## Quickstart

```js
import { open } from 'aasx-parser';
import { toViewModel } from 'aasx-viewmodel';

const pkg = await open(fileBuffer);
const vm = toViewModel(pkg, { language: 'en' });

document.querySelector('#maker').textContent = vm.nameplate.manufacturerName;
document.querySelector('#serial').textContent = vm.nameplate.serialNumber;

pkg.free();
```

**The values come from the file, so treat them as untrusted.** Use `textContent` or your framework's normal binding. Don't put
them in `innerHTML`: a crafted file could then run a script on your page.

---

## Headless ViewModel Schema

The returned `DigitalTwinViewModel` structure is standardized across all IDTA submodels:

### 1. `vm.shell` (Asset Identification)
```typescript
{
  id: "https://example.com/aas/smart-actuator-0001",
  displayName: "ACME Smart Actuator Digital Twin",
  assetKind: "Instance",
  globalAssetId: "urn:example:asset:sn-004711",
  specificAssetIds: {
    serialNumber: "SN-2026-004711",
    partNumber: "AM-LA-32-100"
  },
  thumbnailUrl: "data:image/svg+xml;base64,..."
}
```

### 2. `vm.nameplate` (Digital Nameplate - IDTA 02006)
```typescript
{
  manufacturerName: "ACME Industrial Automation GmbH",
  productDesignation: "Smart Linear Actuator AM-LA-32-100",
  serialNumber: "SN-2026-004711",
  yearOfConstruction: "2026",
  orderCode: "AM-LA-32-100-CAN",
  markings: [
    { name: "CE", fileUrl: "data:image/svg+xml;base64,..." }
  ]
}
```

### 3. `vm.technicalData` (Technical Properties & Physical Units - IDTA 02003)
```typescript
{
  sections: [
    {
      title: "General",
      properties: [
        { label: "Maximum payload", value: "4.5", unit: "kg", formatted: "4.5 kg" },
        { label: "Operating pressure", value: "6.0", unit: "bar", formatted: "6.0 bar" },
        { label: "Stroke length", value: "200", unit: "mm", formatted: "200 mm" }
      ]
    }
  ]
}
```

### 4. `vm.documentation` (Handover Documents - IDTA 02004 / VDI 2770)
```typescript
{
  documents: [
    {
      id: "DOC-01",
      title: "Operating Manual",
      fileName: "datasheet.pdf",
      contentType: "application/pdf",
      dataUrl: "data:application/pdf;base64,..." // Ready for <a download> or PDF viewer
    }
  ]
}
```

### 5. `vm.files` (Images, PDFs and other attachments)
Every file in the package. `role` is `"package"` for the parts that only describe the package, such as its relationships.

```typescript
[
  {
    name: "datasheet.pdf",
    title: "Operating instructions and data sheet", // Title of the document that uses the file, or the file name
    kind: "pdf",                                    // "image", "pdf", "text", "audio", "video" or "other"
    contentType: "application/pdf",
    status: "embedded",                             // "external": see url. "missing": named, but not in the package. "damaged": its bytes cannot be read
    dataUrl: "data:application/pdf;base64,...",
    url: null,
    path: "/aasx/files/datasheet.pdf",
    usedBy: ["HandoverDocumentation/Document01/DigitalFile_PDF"]
  }
]
```

```js
const pictures = vm.files.filter((f) => f.kind === "image" && f.dataUrl);
```

All files are read into the view model, so a large package needs memory. For single files, use `pkg.files()` and `pkg.file(path)` of `aasx-parser`.

### 6. `vm.timeSeries` (Time series and event history - IDTA 02008)
Machine values, alarms and other records. Each segment has one of three kinds:

- `internal`: `columns` and `rows` hold the records.
- `external`: `file` is the index of a CSV or JSON file in `vm.files`.
- `linked`: `endpoint` and `query` name an outside database. The library does not connect to it.

### 7. `vm.tree` (Universal Tree View Hierarchy)
A recursive node hierarchy `{ id, label, type, value, file, children }` (`file` is an index in `vm.files`) ready for a tree component or `<details>` elements.

---

## React / Tailwind CSS Example

```tsx
import React from 'react';
import { DigitalTwinViewModel } from 'aasx-viewmodel';

export function ProductPassportCard({ vm }: { vm: DigitalTwinViewModel }) {
  if (!vm.nameplate) return null;

  return (
    <div className="rounded-xl border border-slate-700 bg-slate-900 p-6 text-white shadow-xl">
      <div className="flex items-start justify-between">
        <div>
          <h2 className="text-xl font-bold">{vm.nameplate.manufacturerName}</h2>
          <p className="text-sm text-slate-400">{vm.nameplate.productDesignation}</p>
        </div>
        <span className="rounded bg-sky-950 px-2.5 py-1 text-xs font-mono text-sky-400">
          {vm.nameplate.serialNumber}
        </span>
      </div>

      {/* Technical Data Grid */}
      <div className="mt-6 grid grid-cols-2 gap-4 border-t border-slate-800 pt-4">
        {vm.technicalData?.sections[0]?.properties.map(p => (
          <div key={p.key}>
            <span className="text-xs text-slate-400">{p.label}</span>
            <p className="text-sm font-semibold">{p.formatted}</p>
          </div>
        ))}
      </div>
    </div>
  );
}
```

---

## Related packages

| Package | Use it to |
|---|---|
| [`aasx-parser`](https://www.npmjs.com/package/aasx-parser) | Open and read AASX files |
| [`aasx-toolkit`](https://www.npmjs.com/package/aasx-toolkit) | The parser and the view model in one install |
| [`aasx-viewer`](https://www.npmjs.com/package/aasx-viewer) | Show a package in React, Angular or plain HTML |

## License

[MIT OR Apache-2.0](./LICENSE-MIT) © 2026 Adarrsh. See `THIRD_PARTY_NOTICES.md` for attributions.
