# Changelog

## 0.4.0

- The WebAssembly file is built from the current Rust source. In 0.3.1 it was older, and it did not have the size, file-count
  and ZIP-bomb limits that the README described.
- An XML element with more than 256 attributes is refused. Before, a small crafted file could keep the parser busy.
- `zip`, `quick-xml` and `serde_json` are updated. The old versions had published security advisories.
- Exported JSON leaves out `conceptDescriptions` when there are none. It keeps `supplementalSemanticIds`, both ends of a relationship, and spaces at the end of a text.
- The IDs in the built-in samples use `example.com`.
- **The carbon footprint could be a wrong number.** With the elements of IDTA 02023, the view model took a digit group from the life
  cycle phase or the reference quantity. Now it takes only the CO2 amount, as written in the file. `valueCount` says how many there are.
- One damaged picture no longer stops a whole package from showing. The file has the new status `damaged`.
- References show their value and not `[object Object]`.
- Data with a wrong shape no longer makes the view model throw.
- After a failed load of the WebAssembly, for example with no network, the next call tries again.
- `aasx-viewer`: an HTTP error from `src` gives the `aasx-error` event.
- The command line doesn't print control codes from a file, and an error is one line.
- Node.js 22 or later is needed for the packages. Older versions no longer get security updates.
- The JavaScript is readable source. Earlier releases had minified files.
- `aasx-viewmodel`: the README example no longer puts text from a file into `innerHTML`.

Earlier versions are on npm. Their source is not in this repository.
