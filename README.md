# AASX Voyager

Libraries that open Asset Administration Shell files (`.aasx`, IEC 63278) in JavaScript and show them on a web page. An `.aasx`
file holds the digital twin of a machine: its nameplate, technical data and manuals.

[![The viewer in an Angular app and a React app, side by side, with the alarm history of a sample product](packages/aasx-viewer/preview.jpg)](https://aasx.paulcreates.online/demo/)

[**Open a file in your browser**](https://aasx.paulcreates.online/) · [Framework demo](https://aasx.paulcreates.online/demo/) · [Guide and limits](https://paulcreates.online/aasx-viewer)

## Try it

```bash
npx aasx-parser sample -o demo.aasx           # make a sample file
npx aasx-parser inspect demo.aasx             # list what's inside
npx aasx-parser to-json demo.aasx -o env.json # export it as JSON
```

In code:

```js
import { readFile } from "node:fs/promises";
import { open } from "aasx-parser";

const pkg = await open(await readFile("demo.aasx"));
console.log(pkg.submodels.map((submodel) => submodel.idShort)); // Nameplate, TechnicalData, HandoverDocumentation
pkg.free();
```

## Packages

| Package | Use it to |
|---|---|
| [`aasx-parser`](packages/aasx-parser) | Read a file, get the documents out, export JSON. Rust compiled to WebAssembly, with a command-line tool |
| [`aasx-viewmodel`](packages/aasx-viewmodel) | Turn the data into simple objects for your own design |
| [`aasx-viewer`](packages/aasx-viewer) | Show a file with a web component in React, Angular, Vue, Svelte or plain HTML |
| [`aasx-toolkit`](packages/aasx-toolkit) | Get the parser and a view model in one install |

The parser is in [`crate`](crate). It makes no network requests, and the file stays in memory on your device.

> **Use 0.4.0 or later.** Earlier versions on npm don't have the size and ZIP-bomb limits, and can show a wrong carbon footprint. See
> the [changelog](CHANGELOG.md).

## What it doesn't do

- It reads files. It doesn't edit or save them.
- It isn't a server and has no AAS REST API. [Eclipse BaSyx](https://eclipse.dev/basyx/) does that.
- It doesn't certify anything. To check a file against the official rules, pass the result of `toAasCore()` to
  [`aas-core3.0`](https://github.com/aas-core-works/aas-core3.0-typescript), or use IDTA's
  [`aas-test-engines`](https://github.com/admin-shell-io/aas-test-engines).
- It finds digital signatures, but doesn't verify them.

## Build it

See [CONTRIBUTING.md](CONTRIBUTING.md). The tests cover the Rust parser, the limits on the built
WebAssembly, thousands of damaged files, the view model, the viewer and the React component in a real Chrome, the type files, and a
clean install of all four packages. The Angular component is only compiled, not tested.

## Who makes this

[Adarrsh Paul](https://github.com/adarrshpaul), with AI coding agents writing much of the code. It's a personal project and isn't
affiliated with IDTA, the Eclipse Foundation or any company. Attributions are in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
