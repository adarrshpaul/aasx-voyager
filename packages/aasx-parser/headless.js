import { referenceText, thumbnailOf, tidyList } from "./tidy.js";
const SEMANTIC_IDS = {
  NAMEPLATE_SUBMODEL: [
    "https://admin-shell.io/idta/nameplate/2/0/nameplate",
    "https://admin-shell.io/idta/nameplate/1/0/nameplate",
    "https://admin-shell.io/idta/nameplate/3/0/nameplate",
  ],
  MANUFACTURER_NAME: ["0173-1#02-aao677#002", "manufacturername"],
  PRODUCT_DESIGNATION: ["0173-1#02-aaw338#001", "manufacturerproductdesignation", "productdesignation"],
  SERIAL_NUMBER: ["0173-1#02-aam556#002", "serialnumber", "serial_number"],
  YEAR_OF_CONSTRUCTION: ["0173-1#02-aap906#001", "yearofconstruction", "year_of_construction"],
  ORDER_CODE: ["0173-1#02-aao227#002", "ordercode", "manufacturerordercode"],
  TECHNICAL_DATA_SUBMODEL: [
    "https://admin-shell.io/zvei/technicaldata/submodel/1/2",
    "https://admin-shell.io/idta/technicaldata",
  ],
  DOCUMENTATION_SUBMODEL: [
    "0173-1#01-ahf578#001",
    "https://admin-shell.io/vdi/2770/1/0",
    "documentation",
    "handoverdocumentation",
  ],
  PCF_SUBMODEL: ["https://admin-shell.io/idta/carbonfootprint", "pcf", "carbonfootprint"],
};
export function getLocalizedText(value, language = "en") {
  if (!value) {
    return "";
  }
  if (typeof value == "string") {
    return value;
  }
  if (!Array.isArray(value) || value.length === 0) {
    return "";
  }
  const match = value.find(
    (entry) => entry.language && entry.language.toLowerCase().startsWith(language.toLowerCase()),
  );
  if (match && match.text) {
    return match.text;
  }
  const english = value.find((entry) => entry.language && entry.language.toLowerCase().startsWith("en"));
  return english && english.text ? english.text : value[0].text || "";
}
function findElement(elements, names) {
  if (!elements || !Array.isArray(elements)) {
    return null;
  }
  const wanted = names.map((name) => name.toLowerCase());
  for (const element of elements) {
    const idShort = (element.idShort || "").toLowerCase();
    if (wanted.includes(idShort)) {
      return element;
    }
    if (element.semanticId && element.semanticId.keys && element.semanticId.keys.length > 0) {
      for (const key of element.semanticId.keys) {
        const keyValue = (key.value || "").toLowerCase();
        if (wanted.some((name) => keyValue.includes(name))) {
          return element;
        }
      }
    }
  }
  return null;
}
function elementText(element, language = "en") {
  return element
    ? element.modelType === "MultiLanguageProperty" || Array.isArray(element.value)
      ? getLocalizedText(element.value, language)
      : element.value !== undefined && element.value !== null
        ? typeof element.value == "object"
          ? referenceText(element.value)
          : String(element.value)
        : ""
    : "";
}
function buildNameplate(pkg, submodel, language) {
  const elements = submodel.submodelElements || [];
  const manufacturer = findElement(elements, SEMANTIC_IDS.MANUFACTURER_NAME);
  const product = findElement(elements, SEMANTIC_IDS.PRODUCT_DESIGNATION);
  const serial = findElement(elements, SEMANTIC_IDS.SERIAL_NUMBER);
  const year = findElement(elements, SEMANTIC_IDS.YEAR_OF_CONSTRUCTION);
  const orderCode = findElement(elements, SEMANTIC_IDS.ORDER_CODE);
  const markings = [];
  const markingList = findElement(elements, ["markings"]);
  if (markingList && markingList.value && Array.isArray(markingList.value)) {
    for (const marking of markingList.value) {
      const parts = marking.value || [];
      const nameElement = findElement(parts, ["markingname", "name"]);
      const fileElement = findElement(parts, ["markingfile", "file"]);
      const name = elementText(nameElement, language) || marking.idShort || "Marking";
      let fileUrl = null;
      if (fileElement && fileElement.value) {
        try {
          fileUrl = pkg.fileDataUrl(fileElement.value);
        } catch {}
      }
      markings.push({
        name: name,
        fileUrl: fileUrl,
      });
    }
  }
  return {
    submodelId: submodel.id,
    manufacturerName: elementText(manufacturer, language),
    productDesignation: elementText(product, language),
    serialNumber: elementText(serial, language),
    yearOfConstruction: elementText(year, language),
    orderCode: elementText(orderCode, language),
    markings: markings,
  };
}
function buildTechnicalData(pkg, submodel, concepts, language) {
  const sections = [];
  const elements = submodel.submodelElements || [];
  const general = [];
  for (const element of elements)
    if (element.modelType === "SubmodelElementCollection") {
      const properties = (element.value || []).map((child) => buildProperty(child, concepts, language));
      sections.push({
        title: element.idShort || "Section",
        properties: properties,
      });
    } else {
      general.push(buildProperty(element, concepts, language));
    }
  if (general.length > 0) {
    sections.unshift({
      title: "General",
      properties: general,
    });
  }
  return {
    submodelId: submodel.id,
    sections: sections,
  };
}
function buildProperty(element, concepts, language) {
  let unit = "";
  let label = element.idShort || "Property";
  if (element.semanticId && element.semanticId.keys && element.semanticId.keys.length > 0) {
    const conceptId = element.semanticId.keys[0].value;
    const concept = concepts.get(conceptId);
    if (concept && concept.embeddedDataSpecifications && concept.embeddedDataSpecifications.length > 0) {
      const content = concept.embeddedDataSpecifications[0].dataSpecificationContent;
      if (content) {
        if (content.unit) {
          unit = content.unit;
        }
        if (content.preferredName) {
          label = getLocalizedText(content.preferredName, language) || label;
        }
      }
    }
  }
  const value = elementText(element, language);
  const formatted = unit ? `${value} ${unit}` : value;
  return {
    key: element.idShort || "",
    label: label,
    value: value,
    unit: unit,
    formatted: formatted,
    valueType: element.valueType || "xs:string",
  };
}
function buildDocumentation(pkg, submodel, language) {
  const documents = [];
  const elements = submodel.submodelElements || [];
  for (const element of elements)
    if (element.modelType === "File") {
      let dataUrl = "";
      try {
        dataUrl = pkg.fileDataUrl(element.value);
      } catch {}
      documents.push({
        id: element.idShort || "DOC",
        title: getLocalizedText(element.description, language) || element.idShort || "Document",
        fileName: element.value ? element.value.split("/").pop() : "document",
        contentType: element.contentType || "application/pdf",
        dataUrl: dataUrl,
      });
    } else if (element.modelType === "SubmodelElementCollection") {
      const file = (element.value || []).find((child) => child.modelType === "File");
      let fileUrl = "";
      if (file && file.value) {
        try {
          fileUrl = pkg.fileDataUrl(file.value);
        } catch {}
      }
      documents.push({
        id: element.idShort || "DOC",
        title: getLocalizedText(element.description, language) || element.idShort || "Document",
        fileName: file && file.value ? file.value.split("/").pop() : "document",
        contentType: file ? file.contentType : "application/pdf",
        dataUrl: fileUrl,
      });
    }
  return {
    submodelId: submodel.id,
    documents: documents,
  };
}
function buildTree(elements, language) {
  return !elements || !Array.isArray(elements)
    ? []
    : elements.map((element, index) => {
        const node = {
          id: element.idShort || `[${index}]`,
          label: element.idShort || "Element",
          type: element.modelType || "Property",
          value: elementText(element, language),
        };
        if (
          element.value &&
          Array.isArray(element.value) &&
          element.modelType === "SubmodelElementCollection"
        ) {
          node.children = buildTree(element.value, language);
        }
        return node;
      });
}
export function toHeadlessViewModel(pkg, options = {}) {
  const language = options.language || "en";
  const shells = tidyList(pkg.shells || pkg.assetAdministrationShells);
  const submodels = tidyList(pkg.submodels);
  const conceptDescriptions = tidyList(pkg.conceptDescriptions);
  const concepts = new Map();
  for (const item of conceptDescriptions)
    if (item.id) {
      concepts.set(item.id, item);
    }
  const firstShell = shells[0] || {};
  const assetInfo = firstShell.assetInformation || {};
  const specificAssetIds = {};
  if (assetInfo.specificAssetIds && Array.isArray(assetInfo.specificAssetIds)) {
    for (const item of assetInfo.specificAssetIds)
      if (item.name) {
        specificAssetIds[item.name] = item.value;
      }
  }
  const thumbnailUrl =
    thumbnailOf(pkg) || pkg.thumbnailUrl || null;
  const shell = {
    id: firstShell.id || "",
    idShort: firstShell.idShort || "Asset",
    displayName: getLocalizedText(firstShell.displayName, language) || firstShell.idShort || "Asset",
    description: getLocalizedText(firstShell.description, language),
    assetKind: assetInfo.assetKind || "Instance",
    globalAssetId: assetInfo.globalAssetId || "",
    specificAssetIds: specificAssetIds,
    thumbnailUrl: thumbnailUrl,
  };
  let nameplate = null;
  let technicalData = null;
  let documentation = null;
  let carbonFootprint = null;
  const customSubmodels = [];
  for (const item of submodels) {
    const semanticId =
      item.semanticId && item.semanticId.keys && item.semanticId.keys[0]
        ? (item.semanticId.keys[0].value || "").toLowerCase()
        : "";
    const idShort = (item.idShort || "").toLowerCase();
    if (
      SEMANTIC_IDS.NAMEPLATE_SUBMODEL.some((id) => semanticId.includes(id)) ||
      idShort.includes("nameplate")
    ) {
      nameplate = buildNameplate(pkg, item, language);
    } else if (
      SEMANTIC_IDS.TECHNICAL_DATA_SUBMODEL.some((id) => semanticId.includes(id)) ||
      idShort.includes("technicaldata")
    ) {
      technicalData = buildTechnicalData(pkg, item, concepts, language);
    } else if (
      SEMANTIC_IDS.DOCUMENTATION_SUBMODEL.some((id) => semanticId.includes(id)) ||
      idShort.includes("documentation")
    ) {
      documentation = buildDocumentation(pkg, item, language);
    } else if (
      SEMANTIC_IDS.PCF_SUBMODEL.some((id) => semanticId.includes(id)) ||
      idShort.includes("carbonfootprint") ||
      idShort.includes("pcf")
    ) {
      carbonFootprint = {
        submodelId: item.id,
        elements: item.submodelElements || [],
      };
    } else {
      customSubmodels.push({
        id: item.id,
        idShort: item.idShort,
        semanticId: semanticId,
        elementsCount: (item.submodelElements || []).length,
        tree: buildTree(item.submodelElements, language),
      });
    }
  }
  const tree = submodels.map((submodel) => ({
    id: submodel.id,
    label: submodel.idShort || "Submodel",
    type: "Submodel",
    children: buildTree(submodel.submodelElements, language),
  }));
  const filesCount =
    typeof pkg.files == "function" ? pkg.files().length : Array.isArray(pkg.files) ? pkg.files.length : 0;
  return {
    shell: shell,
    nameplate: nameplate,
    technicalData: technicalData,
    documentation: documentation,
    carbonFootprint: carbonFootprint,
    customSubmodels: customSubmodels,
    tree: tree,
    filesCount: filesCount,
  };
}
export function fromEnvironment(environment, options = {}) {
  const env = environment || {};
  const pkg = {
    shells: env.assetAdministrationShells || env.shells || [],
    submodels: env.submodels || [],
    conceptDescriptions: env.conceptDescriptions || [],
    thumbnailDataUrl: () => null,
    files: () => [],
    fileDataUrl: () => null,
  };
  return toHeadlessViewModel(pkg, options);
}
export default {
  toHeadlessViewModel,
  fromEnvironment,
  getLocalizedText,
};
