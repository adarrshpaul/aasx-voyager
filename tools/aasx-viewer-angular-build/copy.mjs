import { readFileSync, writeFileSync } from 'node:fs';
const at = (path) => new URL(path, import.meta.url);
const js = readFileSync(at('out/index.js'), 'utf8');
if (!js.includes('ɵɵngDeclareComponent')) throw new Error('expected a library build (partial compilation)');
writeFileSync(at('../../packages/aasx-viewer/src/angular/index.js'), js);
writeFileSync(at('../../packages/aasx-viewer/angular/index.d.ts'), readFileSync(at('out/index.d.ts'), 'utf8'));
