// Files inside an .aasx package: images, PDFs and everything else, with the element that uses each one.

const list = (v) => (Array.isArray(v) ? v : []);
const part = (path) => { let p = String(path ?? '').replace(/^\/+/, ''); try { p = decodeURIComponent(p); } catch { /* a plain % in the name */ } return p.toLowerCase(); };
const isExternal = (value) => /^(https?|ftp):/i.test(value);

const TYPES = { pdf: 'application/pdf', png: 'image/png', jpg: 'image/jpeg', jpeg: 'image/jpeg', gif: 'image/gif', webp: 'image/webp', svg: 'image/svg+xml', avif: 'image/avif', bmp: 'image/bmp',
  csv: 'text/csv', tsv: 'text/tab-separated-values', json: 'application/json', xml: 'application/xml', rdf: 'application/rdf+xml', ttl: 'text/turtle', yaml: 'application/yaml', yml: 'application/yaml', txt: 'text/plain', log: 'text/plain', md: 'text/markdown', html: 'text/html',
  mp4: 'video/mp4', webm: 'video/webm', mp3: 'audio/mpeg', wav: 'audio/wav', step: 'model/step', stp: 'model/step', glb: 'model/gltf-binary', gltf: 'model/gltf+json', stl: 'model/stl', dxf: 'image/vnd.dxf', zip: 'application/zip' };
const GENERIC = /^$|^application\/(octet-stream|x-unknown)$|^text\/plain$/i;

function typeOf(name, ...declared) {
  const known = declared.find((t) => t && !GENERIC.test(t));
  return known || TYPES[name.split('.').pop().toLowerCase()] || declared.find(Boolean) || 'application/octet-stream';
}
function kindOf(type) {
  if (/^image\/(png|jpe?g|gif|webp|avif|bmp|svg\+xml)/i.test(type)) return 'image';
  if (/^application\/(x-)?pdf/i.test(type)) return 'pdf';
  if (/^(video|audio)\//i.test(type)) return type.slice(0, 5).toLowerCase();
  return /^text\/|[/+](json|xml|yaml|x-yaml|sql|javascript|n-triples|trig)\b|relationships|core-properties/i.test(type) ? 'text' : 'other';
}

/** The child elements of any element, submodel or entity. An Operation has only parameters, not children. */
export function childElements(el) {
  if (el.submodelElements) return list(el.submodelElements);
  if (el.modelType === 'Entity') return list(el.statements);
  if (el.modelType === 'AnnotatedRelationshipElement') return list(el.annotations);
  return /^SubmodelElement(Collection|List)$/.test(el.modelType) ? list(el.value) : [];
}

/** Calls visit(element, ancestors) for each element. The first ancestor is the submodel. */
function walk(el, ancestors, visit) {
  for (const child of childElements(el)) {
    if (!child || typeof child !== 'object') continue;
    visit(child, [el, ...ancestors]);
    walk(child, [el, ...ancestors], visit);
  }
}

/** The parts that only describe the package: relationships, content types, the origin and the AAS environment. */
function packageParts(pkg, all) {
  const parts = new Set();
  for (const f of all) {
    const p = part(f.path);
    if (!/(^|\/)_rels\/|^\[content_types\]\.xml$|(^|\/)aasx-origin$/.test(p) && !/core-properties/.test(f.contentType)) continue;
    parts.add(p);
    if (!p.endsWith('aasx-origin.rels')) continue;
    try {
      const xml = new TextDecoder().decode(pkg.file(f.path));
      for (const tag of xml.match(/<(\w+:)?Relationship\s[^>]*>/g) || []) {
        const target = /\sTarget\s*=\s*["']([^"']+)/.exec(tag);
        if (/aas-spec/.test(tag) && target) parts.add(part(target[1].startsWith('/') ? target[1] : `aasx/${target[1]}`));
      }
    } catch { /* then the environment file stays in the list */ }
  }
  return parts;
}

function titleOf(el, ancestors, text) {
  for (const a of ancestors.slice(0, -1)) {
    const title = childElements(a).find((c) => /^title(__?\d+__?)?$/i.test(c.idShort || ''));
    const found = title && text(title.value);
    if (found) return found;
  }
  return text(el.displayName) || text(el.description);
}

export const nameOf = (el, index) => el.idShort || `[${index}]`;
function pathOf(el, ancestors) {
  const chain = [el, ...ancestors].reverse();
  return chain.map((e, i) => (i ? nameOf(e, childElements(chain[i - 1]).indexOf(e)) : e.idShort || 'Submodel')).join('/');
}

/**
 * All files of the package. `role` is "package" for the parts that only describe the package. `status` is "embedded" (dataUrl holds the bytes), "external" (url is a web
 * address), "missing" (an element names a file that the package does not contain) or "damaged" (the bytes cannot be read).
 */
export function attachedFiles(pkg, submodels, text) {
  const all = typeof pkg.files === 'function' ? pkg.files() : [];
  const inside = new Map(all.map((f) => [part(f.path), f]));
  const skip = packageParts(pkg, all);
  const files = new Map();
  const read = (path) => { try { return pkg.fileDataUrl(path) || null; } catch { return null; } };
  const withType = (url, type) => url && url.replace(/^data:[^;,]*/, `data:${type}`);

  const add = (key, path, declared, extra) => {
    let name = path.split(/[?#]/)[0].split('/').pop() || path;
    try { name = decodeURIComponent(name); } catch { /* a plain % in the name */ }
    const found = inside.get(part(path));
    const contentType = typeOf(name, declared, found && found.contentType);
    const external = !found && isExternal(path);
    const dataUrl = found ? withType(read(found.path), contentType) : null;
    const file = { path, name, title: name, contentType, kind: kindOf(contentType), status: external ? 'external' : dataUrl ? 'embedded' : found ? 'damaged' : 'missing', dataUrl, url: external ? path : null, usedBy: [], role: 'attachment', ...extra };
    files.set(key, file);
    return file;
  };

  for (const sm of submodels) walk(sm, [], (el, ancestors) => {
    if (typeof el.value !== 'string' || !el.value.trim()) return;
    const usedBy = pathOf(el, ancestors);
    if (el.modelType === 'Blob') {
      const type = el.contentType || 'application/octet-stream';
      const extension = Object.keys(TYPES).find((k) => TYPES[k] === type) || type.split('/').pop().replace(/^(octet-stream|x-.*)$/, 'bin').replace(/\W.*$/, '');
      const name = `${el.idShort || 'blob'}.${extension}`;
      files.set(`blob:${usedBy}`, { path: '', name, title: titleOf(el, [], text) || el.idShort || name, contentType: type, kind: kindOf(type), status: 'embedded', dataUrl: `data:${type};base64,${el.value.replace(/\s/g, '')}`, url: null, usedBy: [usedBy], role: 'attachment' });
    } else if (el.modelType === 'File') {
      const path = el.value.trim();
      const key = isExternal(path) ? path : part(path);
      const file = files.get(key) || add(key, path, el.contentType);
      if (!file.usedBy.length) file.title = titleOf(el, ancestors, text) || file.name;
      file.usedBy.push(usedBy);
    }
  });
  // Then the files that no element names. Last, the parts that describe the package itself.
  for (const role of ['attachment', 'package']) {
    for (const f of all) if (!files.has(part(f.path)) && skip.has(part(f.path)) === (role === 'package')) add(part(f.path), f.path, f.contentType, { role });
  }
  return [...files.values()];
}

/** The documents of a Handover Documentation submodel, at any depth. A document without a file is not listed. */
export function documentsOf(submodel, files) {
  const own = `${submodel.idShort || 'Submodel'}/`;
  const rank = (f) => (f.kind === 'pdf' ? 0 : f.kind === 'image' ? 2 : 1);
  return files.filter((f) => f.path).sort((a, b) => rank(a) - rank(b)).flatMap((f) => f.usedBy.filter((u) => u.startsWith(own)).slice(0, 1).map((u) => {
    const steps = u.split('/');
    return { id: steps.length > 2 ? steps[1] : steps.at(-1), title: f.title, fileName: f.name, path: f.path, contentType: f.contentType, dataUrl: f.dataUrl || f.url || '', status: f.status };
  }));
}

const reference = (r) => (r && list(r.keys).length ? String(r.keys.at(-1).value) : '');

/** Tree nodes for the hierarchy. A node of a File or Blob has `file`, the index of its file in the list. */
export function treeOf(elements, files, valueOf, parentPath) {
  return list(elements).filter((e) => e && typeof e === 'object').map((el, index) => {
    const path = `${parentPath}/${nameOf(el, index)}`;
    const node = { id: nameOf(el, index), label: nameOf(el, index), type: el.modelType || 'Property', value: '' };
    const children = childElements(el);
    const onlyValues = el.modelType === 'SubmodelElementList' && children.every((c) => /^(Property|MultiLanguageProperty|Range)$/.test(c.modelType));
    const file = files.findIndex((f) => f.usedBy.includes(path));
    if (file >= 0) { node.file = file; node.value = files[file].name; }
    else if (el.modelType === 'ReferenceElement') node.value = reference(el.value);
    else if (/RelationshipElement$/.test(el.modelType)) node.value = [reference(el.first), reference(el.second)].filter(Boolean).join(' → ');
    else if (el.modelType === 'Entity') node.value = el.globalAssetId || '';
    else if (!/^(SubmodelElementCollection|Operation|Capability|BasicEventElement)$/.test(el.modelType) && (onlyValues || !children.length)) node.value = valueOf(el);
    if (children.length && !onlyValues) node.children = treeOf(children, files, valueOf, path);
    return node;
  });
}
