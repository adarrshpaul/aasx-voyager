# Security

An `.aasx` file can come from anyone, so the parser treats every file as hostile. It refuses packages over 100 MB, more than
10,000 files, more than 512 MB when unpacked, and suspicious compression ratios. It also limits XML and JSON nesting, and the number of attributes
on one XML element.
`tests/limits.test.mjs` checks the ZIP and attribute limits on the built WebAssembly.

**Version 0.3.1, the current one on npm, does not have the ZIP limits.** Don't use it for files that you don't trust.

## Known advisories

The Rust dependencies have no published advisories as of 25 December 2026, and CI checks them again on every change.

`tools/aasx-viewer-angular-build` compiles the Angular component with Angular 18, which has published advisories too. It's a
development tool. None of its dependencies are in the npm packages.

## Report a problem

Please don't open a public issue. Use **Report a vulnerability** on the Security tab, or write to adarrshdeveloper@gmail.com.
