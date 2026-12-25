// Data can come from any program, so its shape can be wrong. This copies it into the shape that the view model expects:
// lists hold only objects, and names and identifiers are text. packages/aasx-viewmodel/tidy.js is the same file.

const TEXT = new Set([
  "id", "idShort", "modelType", "contentType", "language", "text", "name", "unit", "valueType", "globalAssetId",
  "assetKind", "entityType", "min", "max",
]);
const LISTS = new Set([
  "submodelElements", "statements", "annotations", "keys", "embeddedDataSpecifications", "specificAssetIds",
]);
const OBJECTS = new Set(["semanticId", "assetInformation", "dataSpecificationContent", "first", "second"]);
const isObject = (value) => value !== null && typeof value === "object" && !Array.isArray(value);
const toText = (value) => (typeof value === "object" ? "" : String(value));

function tidyObject(object) {
  const out = {};
  for (const [key, value] of Object.entries(object)) {
    if (value === null || value === undefined) continue;
    if (TEXT.has(key)) out[key] = toText(value);
    else if (LISTS.has(key)) out[key] = tidyList(value);
    else if (OBJECTS.has(key) && !isObject(value)) continue;
    else if (Array.isArray(value)) out[key] = tidyList(value);
    else out[key] = isObject(value) ? tidyObject(value) : value;
  }
  // The value of a key in a reference is always text.
  if (out.keys) for (const key of out.keys) key.value = toText(key.value ?? "");
  if (/^SubmodelElement(Collection|List)$/.test(out.modelType) && !Array.isArray(out.value)) out.value = [];
  if (/^(File|Blob)$/.test(out.modelType) && "value" in out) out.value = toText(out.value);
  return out;
}

export function tidyList(value) {
  return Array.isArray(value) ? value.filter(isObject).map(tidyObject) : [];
}

/** The text of a reference: the value of its last key. */
export const referenceText = (reference) => {
  const last = isObject(reference) && Array.isArray(reference.keys) ? reference.keys.at(-1) : null;
  return last ? toText(last.value ?? "") : "";
};

/** A damaged picture must not stop the rest of the package from showing. */
export function thumbnailOf(pkg) {
  if (typeof pkg.thumbnailDataUrl !== "function") return null;
  try {
    return pkg.thumbnailDataUrl();
  } catch {
    return null;
  }
}
