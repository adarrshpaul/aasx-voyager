# aasx-viewer

[![npm version](https://img.shields.io/npm/v/aasx-viewer.svg?style=flat-square&color=38bdf8)](https://www.npmjs.com/package/aasx-viewer)
[![license](https://img.shields.io/npm/l/aasx-viewer.svg?style=flat-square&color=22c55e)](./LICENSE)
[![bundle size](https://img.shields.io/badge/bundle-zero--dependency-purple.svg?style=flat-square)](https://www.npmjs.com/package/aasx-viewer)
[![IEC 63278](https://img.shields.io/badge/standard-IEC%2063278%20%2F%20IDTA-blue.svg?style=flat-square)](https://industrialdigitaltwin.org/)

**aasx-viewer is a web component that shows Asset Administration Shell (AAS) data from an `.aasx` file.** It works in Angular, React, Vue, Svelte and plain HTML. Read the file with [`aasx-parser`](https://www.npmjs.com/package/aasx-parser), turn it into a view model with [`aasx-viewmodel`](https://www.npmjs.com/package/aasx-viewmodel), then pass that to the component.

**[Try the live demo](https://aasx.paulcreates.online/demo/)**: this package running in real Angular, React, Vue, Svelte and plain JavaScript apps, two at a time. Open your own `.aasx` file there. It stays in your browser.

[![The live demo: aasx-viewer in an Angular app and a React app, side by side, with the alarm history of a sample product](preview.jpg)](https://aasx.paulcreates.online/demo/)

[Full AASX viewer app](https://aasx.paulcreates.online/) · [Guide and limits](https://paulcreates.online/aasx-viewer/)

---

## Features

- **Cross-Framework Native:** One single component that runs natively in Angular, React, Vue, Svelte, or plain HTML.
- **Shadow DOM:** The page's CSS classes (Tailwind, Bootstrap, Angular Material) do not change the viewer. Style it with the CSS properties below.
- **Themeable:** Dark & Light modes with instant CSS token customization (`--aasx-accent`, `--aasx-bg`, `--aasx-fg`, `--aasx-border`).
- **Sections for these IDTA submodels:**
  - 🏷️ **Digital Nameplate** (IDTA 02006)
  - ⚙️ **Technical Data & Physical Units** (IDTA 02003)
  - 📄 **Handover Documentation** (IDTA 02004 / VDI 2770)
  - 🌳 **Submodel Hierarchy Tree** with accessible keyboard navigation
  - 🌱 **Carbon Footprint** (IDTA 02023)
  - 📈 **Time series and event history**, such as alarms (IDTA 02008)
- **All files in the package:** opens images, PDFs, CSV, JSON, text and media, and downloads any other type.
- **No runtime dependencies:** no Lit, Stencil or polyfills.

---

## Installation

```bash
# npm
npm install aasx-viewer aasx-parser aasx-viewmodel

# yarn
yarn add aasx-viewer aasx-parser aasx-viewmodel

# pnpm
pnpm add aasx-viewer aasx-parser aasx-viewmodel
```

---

## Usage Guide

### Read the file

This step is the same in every framework:

```js
import { open } from 'aasx-parser';
import { toViewModel } from 'aasx-viewmodel';

const file = await open(bytes); // a File, Blob or Uint8Array
const viewModel = toViewModel(file);
file.free();
```

### 1. Angular 18 to 22

Supports modern Angular standalone components, Angular Signals (`input()` / `output()`), and zoneless change detection:

```typescript
import { Component, signal } from '@angular/core';
import { AasxViewerComponent } from 'aasx-viewer/angular';
import 'aasx-viewer/styles.css';
import type { DigitalTwinViewModel } from 'aasx-viewmodel';

@Component({
  selector: 'app-digital-twin-page',
  standalone: true,
  imports: [AasxViewerComponent],
  template: `
    <div class="twin-container">
      <h2>Asset Digital Twin</h2>
      <aasx-viewer-ng
        [model]="viewModel()"
        theme="dark"
        sections="identification nameplate technical timeseries documentation files hierarchy passport"
        (nodeSelect)="onPropertySelect($event)">
      </aasx-viewer-ng>
    </div>
  `
})
export class DigitalTwinPageComponent {
  readonly viewModel = signal<DigitalTwinViewModel | null>(null);

  onPropertySelect(event: { id: string }) {
    console.log('Selected property or node:', event.id);
  }
}
```

*Note: You can also use `<aasx-viewer>` directly in any Angular template by adding `schemas: [CUSTOM_ELEMENTS_SCHEMA]` to your `@Component`.*

---

### 2. React 18 and 19

The file starts with `'use client'`, for frameworks that use React Server Components:

```tsx
'use client';
import React, { useState } from 'react';
import { AasxViewer } from 'aasx-viewer/react';
import 'aasx-viewer/styles.css';
import type { DigitalTwinViewModel } from 'aasx-viewmodel';

export function ProductPassportView({ vm }: { vm: DigitalTwinViewModel }) {
  const [selectedId, setSelectedId] = useState<string | null>(null);

  return (
    <div style={{ maxWidth: '960px', margin: '0 auto' }}>
      <AasxViewer
        model={vm}
        theme="dark"
        sections="identification nameplate technical timeseries documentation files hierarchy passport"
        onNodeSelect={(detail) => setSelectedId(detail.id)}
      />
      {selectedId && <p>Clicked element: {selectedId}</p>}
    </div>
  );
}
```

---

### 3. Vue 3

Tell Vue that `aasx-viewer` is a web component. In `vite.config.js`:

```js
vue({ template: { compilerOptions: { isCustomElement: (tag) => tag === 'aasx-viewer' } } })
```

```vue
<script setup>
import 'aasx-viewer';
defineProps(['viewModel']);
</script>

<template>
  <aasx-viewer :model.prop="viewModel" theme="light" @aasx-select="(e) => console.log(e.detail.id)" />
</template>
```

### 4. Svelte 5

```svelte
<script>
  import 'aasx-viewer';
  let { viewModel } = $props();
</script>

<aasx-viewer model={viewModel} theme="light" onaasx-select={(e) => console.log(e.detail.id)}></aasx-viewer>
```

### 5. Plain HTML, no build step

```html
<input type="file" id="file" accept=".aasx">
<aasx-viewer id="viewer" theme="light"></aasx-viewer>

<script type="module">
  import 'https://cdn.jsdelivr.net/npm/aasx-viewer/src/index.js';
  import { open } from 'https://cdn.jsdelivr.net/npm/aasx-parser/index.js';
  import { toViewModel } from 'https://cdn.jsdelivr.net/npm/aasx-viewmodel/index.js';

  document.getElementById('file').onchange = async (event) => {
    const file = await open(event.target.files[0]);
    document.getElementById('viewer').model = toViewModel(file);
    file.free();
  };
</script>
```

---

## Files, documents and history

The viewer gives access to every file in the package:

| File | What the user can do |
|---|---|
| Images | Thumbnail, full view, download |
| PDF | Opens in the page on a computer and in its own tab on a phone, download |
| CSV and JSON lists | Table, a chart for each column of numbers, download |
| Other text, JSON and XML | Shown as text, download. HTML is shown as text and never runs |
| Audio and video | Player, download |
| Other types, for example CAD | Download |

A File element with a web address gets a link. When the package names a file but does not contain it, the viewer says so.

Time series and event history (IDTA 02008), such as alarms, appear as tables and charts. For records in an outside database, the viewer shows the endpoint and the query. It does not connect to the database.

To handle a file yourself, cancel the event:

```js
viewer.addEventListener('aasx-open-file', (event) => {
  event.preventDefault();
  myPreview(event.detail); // name, contentType, dataUrl, usedBy
});
```

`aasx-download-file` works the same way. Files and time series need `aasx-viewmodel` 0.3.2 or later.

## Custom Theming

Customize the look and feel using standard CSS Custom Properties:

```css
aasx-viewer {
  --aasx-accent: #0284c7;     /* Primary brand color */
  --aasx-bg: #ffffff;         /* Background color */
  --aasx-fg: #0f172a;         /* Text color */
  --aasx-muted: #64748b;      /* Subtitles & metadata */
  --aasx-border: #e2e8f0;     /* Border lines */
  --aasx-radius: 12px;        /* Corner radius */
}
```

---

## Related packages

| Package | Use it to |
|---|---|
| [`aasx-parser`](https://www.npmjs.com/package/aasx-parser) | Open and read AASX files |
| [`aasx-toolkit`](https://www.npmjs.com/package/aasx-toolkit) | The parser and the view model in one install |
| [`aasx-viewmodel`](https://www.npmjs.com/package/aasx-viewmodel) | Turn AAS data into simple objects for your own UI |

## License

[MIT OR Apache-2.0](./LICENSE-MIT) © 2026 Adarrsh. See `THIRD_PARTY_NOTICES.md` for attributions.
