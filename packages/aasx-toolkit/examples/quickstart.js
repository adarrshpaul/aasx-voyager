import { open, getSampleAasx } from '../index.js';

async function run() {
  console.log('Testing aasx npm package...');

  // 1. Fetch built-in sample bytes
  const bytes = await getSampleAasx();
  console.log(`Loaded sample package: ${bytes.length} bytes`);

  // 2. Open package
  const pkg = await open(bytes);

  // 3. Inspect shells & submodels
  console.log(`Shells count: ${pkg.shells.length}`);
  console.log(`First shell id: ${pkg.shells[0]?.id}`);
  console.log(`Submodels count: ${pkg.submodels.length}`);

  const submodelNames = pkg.submodels.map(s => s.idShort);
  console.log(`Submodels: ${submodelNames.join(', ')}`);

  // 4. Inspect embedded files
  const files = pkg.files();
  console.log(`Embedded files: ${files.length}`);

  // 5. Extract an embedded SVG
  const motorSvgBytes = pkg.file('/aasx/files/motor.svg');
  console.log(`Extracted /aasx/files/motor.svg: ${motorSvgBytes.length} bytes`);

  // 6. Verify JSON serialization
  const jsonStr = pkg.toJSON();
  console.log(`JSON serialization length: ${jsonStr.length} characters`);

  // 7. Cleanup
  pkg.free();

  console.log('✅ All aasx package checks passed successfully!');
}

run().catch(err => {
  console.error('❌ Quickstart failed:', err);
  process.exit(1);
});
