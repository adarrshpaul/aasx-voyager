# Changelog

## 0.4.0 (not released)

- The WebAssembly file is built from the current Rust source. In 0.3.1 it was older, and it did not have the size, file-count
  and ZIP-bomb limits that the README described.
- An XML element with more than 256 attributes is refused. Before, a small crafted file could keep the parser busy.
- `zip`, `quick-xml` and `serde_json` are updated. The old versions had published security advisories.
- Exported JSON leaves out `conceptDescriptions` when there are none. It keeps `supplementalSemanticIds`, both ends of a relationship, and spaces at the end of a text.
- The IDs in the built-in samples use `example.com`.
- The JavaScript is readable source. Earlier releases had minified files.
- `aasx-viewmodel`: the README example no longer puts text from a file into `innerHTML`.

Earlier versions are on npm. Their source is not in this repository.
