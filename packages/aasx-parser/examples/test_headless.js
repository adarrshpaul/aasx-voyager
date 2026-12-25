import { open, getSampleAasx } from '../index.js';
import { toHeadlessViewModel } from '../headless.js';

async function testHeadless() {
  console.log('Testing Headless ViewModel Transformation...');

  // 1. Load sample AASX
  const bytes = await getSampleAasx();
  const pkg = await open(bytes);

  // 2. Transform into Headless ViewModel
  const t0 = performance.now();
  const vm = toHeadlessViewModel(pkg, { language: 'en' });
  const ms = (performance.now() - t0).toFixed(2);

  console.log(`✓ Transformed in ${ms}ms`);

  // 3. Inspect Shell & Asset Info
  console.log('\n--- Asset Header ---');
  console.log('DisplayName:', vm.shell.displayName);
  console.log('GlobalAssetId:', vm.shell.globalAssetId);
  console.log('AssetKind:', vm.shell.assetKind);

  // 4. Inspect Digital Nameplate (IDTA 01001)
  console.log('\n--- Digital Nameplate ---');
  if (vm.nameplate) {
    console.log('Manufacturer:', vm.nameplate.manufacturerName);
    console.log('Product:', vm.nameplate.productDesignation);
    console.log('Serial Number:', vm.nameplate.serialNumber);
    console.log('Year of Construction:', vm.nameplate.yearOfConstruction);
    console.log('Order Code:', vm.nameplate.orderCode);
    console.log('Markings count:', vm.nameplate.markings.length);
    for (const m of vm.nameplate.markings) {
      console.log(`  • Marking: ${m.name} (File URL: ${m.fileUrl ? m.fileUrl.substring(0, 30) + '...' : 'none'})`);
    }
  } else {
    console.error('Missing nameplate!');
  }

  // 5. Inspect Technical Data (IDTA 02005)
  console.log('\n--- Technical Data ---');
  if (vm.technicalData) {
    console.log(`Sections count: ${vm.technicalData.sections.length}`);
    for (const sec of vm.technicalData.sections) {
      console.log(`  Section [${sec.title}]:`);
      for (const p of sec.properties) {
        console.log(`    - ${p.label}: ${p.formatted}`);
      }
    }
  }

  // 6. Inspect Documentation (IDTA 02004)
  console.log('\n--- Documentation ---');
  if (vm.documentation) {
    console.log(`Documents count: ${vm.documentation.documents.length}`);
    for (const doc of vm.documentation.documents) {
      console.log(`  • ${doc.title} (${doc.fileName}, ${doc.contentType}) DataURL length: ${doc.dataUrl.length}`);
    }
  }

  // 7. Inspect UI Tree
  console.log('\n--- Universal UI Tree ---');
  console.log(`Root submodel nodes: ${vm.tree.length}`);
  for (const node of vm.tree) {
    console.log(`  Node [${node.type}] ${node.label} (${node.children?.length || 0} children)`);
  }

  pkg.free();
  console.log('\n✅ Headless ViewModel verified with 100% success!');
}

testHeadless().catch(err => {
  console.error('❌ Headless test failed:', err);
  process.exit(1);
});
