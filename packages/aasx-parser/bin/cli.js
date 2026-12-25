#!/usr/bin/env node

import { readFileSync, writeFileSync } from 'node:fs';
import { resolve, basename } from 'node:path';
import { fileURLToPath } from 'node:url';
import { open, getSampleAasx } from '../index.js';

const pkgJson = JSON.parse(
  readFileSync(fileURLToPath(new URL('../package.json', import.meta.url)), 'utf-8')
);

// Names in a file can hold terminal control codes, which could hide or fake output. They are not printed.
const printable = (data) =>
  JSON.parse(JSON.stringify(data, (_, value) => (typeof value === 'string' ? value.replace(/[\u0000-\u001f\u007f-\u009f]/g, ' ') : value)));

const args = process.argv.slice(2);
const command = args[0];

function printHelp() {
  console.log(`
\x1b[1m\x1b[36maasx\x1b[0m \x1b[90mv${pkgJson.version}\x1b[0m — Read Asset Administration Shell (.aasx) packages

\x1b[1mUSAGE:\x1b[0m
  $ npx aasx-parser <command> [options]

\x1b[1mCOMMANDS:\x1b[0m
  \x1b[32minspect\x1b[0m <file.aasx>           Inspect shells, submodels, and embedded files in terminal
  \x1b[32mto-json\x1b[0m <file.aasx> [-o out]   Export AAS V3 standardized JSON to stdout or file
  \x1b[32msample\x1b[0m  [-o sample.aasx]       Extract built-in ACME Digital Twin sample package

\x1b[1mOPTIONS:\x1b[0m
  -o, --output <path>            Write output to specified file
  -h, --help                     Show this help message
  -v, --version                  Show version number

\x1b[1mEXAMPLES:\x1b[0m
  $ npx aasx-parser inspect battery_passport.aasx
  $ npx aasx-parser to-json battery_passport.aasx -o passport.json
  $ npx aasx-parser sample -o test.aasx
`);
}

async function runInspect(filePath) {
  if (!filePath) {
    console.error('\x1b[31mError:\x1b[0m Missing file path. Usage: npx aasx-parser inspect <file.aasx>');
    process.exit(1);
  }

  const fullPath = resolve(process.cwd(), filePath);
  let bytes;
  try {
    bytes = readFileSync(fullPath);
  } catch (err) {
    console.error(`\x1b[31mError:\x1b[0m Unable to read file at ${fullPath}: ${err.message}`);
    process.exit(1);
  }

  const t0 = performance.now();
  const pkg = await open(bytes);
  const parseMs = (performance.now() - t0).toFixed(2);

  const { shells, submodels, files } = printable({ shells: pkg.shells, submodels: pkg.submodels, files: pkg.files() });

  console.log(`\n\x1b[1m\x1b[36m⚡ AASX Container Inspector\x1b[0m \x1b[90m(WASM Engine · parsed in ${parseMs}ms)\x1b[0m`);
  console.log(`\x1b[90mFile:\x1b[0m \x1b[1m${basename(fullPath)}\x1b[0m \x1b[90m(${(bytes.length / 1024).toFixed(1)} KB)\x1b[0m\n`);

  console.log(`\x1b[1m\x1b[33m▶ Asset Administration Shells (${shells.length})\x1b[0m`);
  if (shells.length === 0) {
    console.log(`  \x1b[90m(None declared)\x1b[0m`);
  } else {
    for (const shell of shells) {
      console.log(`  • \x1b[1m${shell.idShort || 'Unnamed Shell'}\x1b[0m`);
      console.log(`    \x1b[90mID:\x1b[0m             ${shell.id || 'N/A'}`);
      if (shell.administration) {
        console.log(`    \x1b[90mAdmin:\x1b[0m          v${shell.administration.version || '?'}.${shell.administration.revision || '?'}`);
      }
      if (shell.assetInformation) {
        console.log(`    \x1b[90mGlobalAssetId:\x1b[0m  ${shell.assetInformation.globalAssetId || 'N/A'}`);
        console.log(`    \x1b[90mAssetKind:\x1b[0m      ${shell.assetInformation.assetKind || 'Instance'}`);
        if (shell.assetInformation.specificAssetIds && shell.assetInformation.specificAssetIds.length > 0) {
          const sIds = shell.assetInformation.specificAssetIds.map(s => `${s.name}=${s.value}`).join(', ');
          console.log(`    \x1b[90mSpecificAssetIds:\x1b[0m ${sIds}`);
        }
      }
    }
  }

  console.log(`\n\x1b[1m\x1b[35m▶ Submodels (${submodels.length})\x1b[0m`);
  if (submodels.length === 0) {
    console.log(`  \x1b[90m(No submodels found)\x1b[0m`);
  } else {
    for (const sm of submodels) {
      const elemCount = (sm.submodelElements || []).length;
      let semKey = 'N/A';
      if (sm.semanticId && sm.semanticId.keys && sm.semanticId.keys.length > 0) {
        semKey = sm.semanticId.keys[0].value || 'N/A';
      }
      console.log(`  • \x1b[1m${sm.idShort || 'Unnamed Submodel'}\x1b[0m \x1b[90m(${elemCount} elements)\x1b[0m`);
      console.log(`    \x1b[90mID:\x1b[0m          ${sm.id || 'N/A'}`);
      if (sm.administration) {
        console.log(`    \x1b[90mAdmin:\x1b[0m       v${sm.administration.version || '?'}.${sm.administration.revision || '?'}`);
      }
      console.log(`    \x1b[90mSemanticId:\x1b[0m  ${semKey}`);
      if (sm.qualifiers && sm.qualifiers.length > 0) {
        const qList = sm.qualifiers.map(q => `${q.type}=${q.value || ''}`).join(', ');
        console.log(`    \x1b[90mQualifiers:\x1b[0m  ${qList}`);
      }
    }
  }

  console.log(`\n\x1b[1m\x1b[34m▶ Embedded Attachments & Files (${files.length})\x1b[0m`);
  if (files.length === 0) {
    console.log(`  \x1b[90m(No embedded files)\x1b[0m`);
  } else {
    for (const f of files) {
      console.log(`  • \x1b[32m${f.path}\x1b[0m \x1b[90m[${f.contentType}]\x1b[0m`);
    }
  }

  let thumb = null;
  try {
    thumb = pkg.thumbnailDataUrl();
  } catch {
    // A damaged picture must not hide the rest.
  }
  console.log(`\n\x1b[90mThumbnail:\x1b[0m ${thumb ? '\x1b[32mPresent (Base64)\x1b[0m' : '\x1b[90mNone\x1b[0m'}`);
  console.log(`\x1b[90mConcept Descriptions:\x1b[0m ${pkg.conceptDescriptions.length}\n`);

  pkg.free();
}

async function runToJson(filePath, outPath) {
  if (!filePath) {
    console.error('\x1b[31mError:\x1b[0m Missing file path. Usage: npx aasx-parser to-json <file.aasx> [-o out.json]');
    process.exit(1);
  }

  const fullPath = resolve(process.cwd(), filePath);
  let bytes;
  try {
    bytes = readFileSync(fullPath);
  } catch (err) {
    console.error(`\x1b[31mError:\x1b[0m Unable to read file at ${fullPath}: ${err.message}`);
    process.exit(1);
  }

  const pkg = await open(bytes);
  const jsonStr = pkg.toJSON();
  pkg.free();

  if (outPath) {
    const dest = resolve(process.cwd(), outPath);
    writeFileSync(dest, jsonStr, 'utf-8');
    console.log(`\x1b[32m✓\x1b[0m Exported AAS JSON to \x1b[1m${dest}\x1b[0m (${(Buffer.byteLength(jsonStr) / 1024).toFixed(1)} KB)`);
  } else {
    process.stdout.write(jsonStr);
  }
}

async function runSample(outPath) {
  const bytes = await getSampleAasx();
  const dest = resolve(process.cwd(), outPath || 'sample.aasx');
  writeFileSync(dest, bytes);
  console.log(`\x1b[32m✓\x1b[0m Extracted sample package to \x1b[1m${dest}\x1b[0m (${(bytes.length / 1024).toFixed(1)} KB)`);
  console.log(`\x1b[90mTip: Run\x1b[0m npx aasx-parser inspect ${basename(dest)} \x1b[90mto examine it.\x1b[0m`);
}

async function main() {
  if (!command || command === '-h' || command === '--help' || command === 'help') {
    printHelp();
    return;
  }

  if (command === '-v' || command === '--version') {
    console.log(`aasx v${pkgJson.version}`);
    return;
  }

  if (command === 'inspect') {
    await runInspect(args[1]);
    return;
  }

  if (command === 'to-json') {
    let outPath = null;
    for (let i = 2; i < args.length; i++) {
      if ((args[i] === '-o' || args[i] === '--output') && args[i + 1]) {
        outPath = args[i + 1];
        break;
      }
    }
    await runToJson(args[1], outPath);
    return;
  }

  if (command === 'sample') {
    let outPath = 'sample.aasx';
    for (let i = 1; i < args.length; i++) {
      if ((args[i] === '-o' || args[i] === '--output') && args[i + 1]) {
        outPath = args[i + 1];
        break;
      }
    }
    await runSample(outPath);
    return;
  }

  console.error(`\x1b[31mUnknown command:\x1b[0m ${command}`);
  printHelp();
  process.exit(1);
}

main().catch(err => {
  console.error(`\x1b[31mError:\x1b[0m ${printable(err.message)}`);
  process.exit(1);
});
