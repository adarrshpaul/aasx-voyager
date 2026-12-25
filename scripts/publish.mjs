// Publishes the four packages from a clean checkout of main. Run `npm login` first. Without --publish it only shows what would happen.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const real = process.argv.includes("--publish");
const run = (command, args, options = {}) => execFileSync(command, args, { cwd: root, encoding: "utf8", ...options });
const show = { stdio: "inherit" };
const stop = (reason) => {
  console.error(reason);
  process.exit(1);
};

if (run("git", ["status", "--porcelain"]).trim()) stop("There are changes that are not committed.");
if (real) {
  run("git", ["fetch", "-q", "origin", "main"]);
  if (run("git", ["rev-parse", "HEAD"]) !== run("git", ["rev-parse", "origin/main"])) stop("This is not the newest main of GitHub.");
  try {
    console.log(`npm user: ${run("npm", ["whoami"], { stdio: ["ignore", "pipe", "ignore"] }).trim()}`);
  } catch {
    stop("You are not signed in to npm. Run: npm login");
  }
}
run("npm", ["ci", "--ignore-scripts"], show);
run("npm", ["run", "build"], show);
run("npm", ["test"], show);

for (const name of ["aasx-parser", "aasx-viewmodel", "aasx-viewer", "aasx-toolkit"]) {
  const { version } = JSON.parse(readFileSync(`${root}packages/${name}/package.json`, "utf8"));
  let published = "";
  try {
    published = run("npm", ["view", `${name}@${version}`, "version"], { stdio: ["ignore", "pipe", "ignore"] }).trim();
  } catch {
    // npm answers with an error when this version doesn't exist.
  }
  if (published) console.log(`${name}@${version} is already on npm.`);
  else run("npm", ["publish", `./packages/${name}`, "--access", "public", ...(real ? [] : ["--dry-run"])], show);
}
