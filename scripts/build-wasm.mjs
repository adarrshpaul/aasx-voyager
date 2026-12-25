// Compiles crate/ to WebAssembly and puts the result in packages/aasx-parser/wasm. Needs Rust and wasm-pack.
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = (path) => fileURLToPath(new URL(`../${path}`, import.meta.url));
// Cargo runs first so that --locked holds. It also lets an Intel build of wasm-pack work on an Apple silicon Mac, where it
// can't start the linker itself.
execFileSync(
  "cargo",
  ["build", "--locked", "--lib", "--release", "--target", "wasm32-unknown-unknown", "--manifest-path", root("crate/Cargo.toml")],
  { stdio: "inherit" },
);
execFileSync("wasm-pack", ["build", root("crate"), "--release", "--target", "web", "--out-name", "aasx"], { stdio: "inherit" });
mkdirSync(root("packages/aasx-parser/wasm"), { recursive: true });
copyFileSync(root("crate/pkg/aasx_bg.wasm"), root("packages/aasx-parser/wasm/aasx_bg.wasm"));
copyFileSync(root("crate/pkg/aasx.js"), root("packages/aasx-parser/wasm/aasx_wasm.js"));
