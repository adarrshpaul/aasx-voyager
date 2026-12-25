# Contributing

You need [Rust](https://rustup.rs) with the `wasm32-unknown-unknown` target, [wasm-pack](https://github.com/drager/wasm-pack)
and Node.js 22 or later.

```bash
npm run build      # Rust to WebAssembly, then write the aasx-toolkit files
npm test
npm run test:rust
```

- `packages/aasx-toolkit` is mostly written by `scripts/sync-toolkit.mjs`. Edit `packages/aasx-parser` instead.
- `packages/aasx-viewer/src/angular` is compiled from `tools/aasx-viewer-angular-build/src`.
- Please don't attach confidential `.aasx` files to an issue. `npx aasx-parser sample -o demo.aasx` makes a file you can share.

Your contribution is licensed under MIT or Apache-2.0, like the rest of the project.
