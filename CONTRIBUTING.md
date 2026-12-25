# Contributing

You need [Rust](https://rustup.rs) with the `wasm32-unknown-unknown` target, [wasm-pack](https://github.com/drager/wasm-pack)
and Node.js 22 or later.

```bash
npm ci
npm run build      # Rust to WebAssembly, then write the aasx-toolkit files
npm test
npm run test:rust
```

The browser tests use the Chrome that is on your computer.

- `packages/aasx-toolkit` is mostly written by `scripts/sync-toolkit.mjs`. Edit `packages/aasx-parser` instead.
- `packages/aasx-viewer/src/angular` is compiled from `tools/aasx-viewer-angular-build/src`.
- Please don't attach confidential `.aasx` files to an issue. `npx aasx-parser sample -o demo.aasx` makes a file you can share.

## Release (maintainer)

Put the new version into the four `package.json` files and `CHANGELOG.md`, and merge. Then run `npm login` and
`node scripts/publish.mjs --publish`. Without `--publish` it's a trial. It builds and tests everything first.

Your contribution is licensed under MIT or Apache-2.0, like the rest of the project.
