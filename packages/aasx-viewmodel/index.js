import { attachedFiles, documentsOf, treeOf } from "./attachments.js";
import { isTimeSeries, timeSeriesOf } from "./timeseries.js";
import { referenceText, thumbnailOf, tidyList } from "./tidy.js";
var SEMANTIC_IDS = {
  NAMEPLATE_SUBMODEL: [
    "https://admin-shell.io/idta/nameplate/2/0/nameplate",
    "https://admin-shell.io/idta/nameplate/1/0/nameplate",
    "https://admin-shell.io/idta/nameplate/3/0/nameplate",
    "nameplate",
  ],
  MANUFACTURER_NAME: ["0173-1#02-aao677#002", "manufacturername", "manufacturer"],
  PRODUCT_DESIGNATION: [
    "0173-1#02-aaw338#001",
    "manufacturerproductdesignation",
    "productdesignation",
    "productname",
    "designation",
  ],
  SERIAL_NUMBER: ["0173-1#02-aam556#002", "serialnumber", "serial_number", "serial"],
  YEAR_OF_CONSTRUCTION: [
    "0173-1#02-aap906#001",
    "yearofconstruction",
    "year_of_construction",
    "manufacturingdate",
  ],
  ORDER_CODE: ["0173-1#02-aao227#002", "ordercode", "manufacturerordercode", "ordernumber", "partnumber"],
  TECHNICAL_DATA_SUBMODEL: [
    "https://admin-shell.io/zvei/technicaldata/submodel/1/2",
    "https://admin-shell.io/idta/technicaldata",
    "technicaldata",
  ],
  DOCUMENTATION_SUBMODEL: [
    "0173-1#01-ahf578#001",
    "https://admin-shell.io/vdi/2770/1/0",
    "documentation",
    "handoverdocumentation",
  ],
  PCF_SUBMODEL: ["https://admin-shell.io/idta/carbonfootprint", "pcf", "carbonfootprint"],
};
function getLocalizedText(value, language) {
  language = language || "en";
  if (!value) {
    return "";
  }
  if (typeof value == "string") {
    return value;
  }
  if (!Array.isArray(value) || value.length === 0) {
    return "";
  }
  var match = value.find(function (entry) {
    return entry.language && entry.language.toLowerCase().startsWith(language.toLowerCase());
  });
  if (match && match.text) {
    return match.text;
  }
  var english = value.find(function (entry) {
    return entry.language && entry.language.toLowerCase().startsWith("en");
  });
  return english && english.text ? english.text : value[0].text || "";
}
function findElement(elements, names) {
  if (!elements || !Array.isArray(elements)) {
    return null;
  }
  var wanted = names.map(function (name) {
    return name.toLowerCase();
  });
  for (var i = 0; i < elements.length; i++) {
    var element = elements[i];
    if (!(!element || typeof element != "object")) {
      var idShort = (element.idShort || "").toLowerCase();
      if (wanted.indexOf(idShort) !== -1) {
        return element;
      }
      if (element.semanticId && element.semanticId.keys && element.semanticId.keys.length > 0) {
        for (var k = 0; k < element.semanticId.keys.length; k++)
          for (
            var key = element.semanticId.keys[k], keyValue = (key.value || "").toLowerCase(), w = 0;
            w < wanted.length;
            w++
          )
            if (keyValue.indexOf(wanted[w]) !== -1) {
              return element;
            }
      }
      var children = element.value || element.statements || [];
      if (Array.isArray(children) && children.length > 0 && typeof children[0] == "object") {
        var found = findElement(children, names);
        if (found) {
          return found;
        }
      }
    }
  }
  return null;
}
function elementText(element, language) {
  language = language || "en";
  if (!element) {
    return "";
  }
  if (element.modelType === "MultiLanguageProperty") {
    return getLocalizedText(element.value, language);
  }
  if (element.value && typeof element.value == "object" && !Array.isArray(element.value)) {
    return referenceText(element.value);
  }
  if (element.modelType === "Range") {
    var min = element.min !== undefined && element.min !== null ? String(element.min) : "";
    var max = element.max !== undefined && element.max !== null ? String(element.max) : "";
    return min !== "" && max !== ""
      ? min + " .. " + max
      : min !== ""
        ? ">= " + min
        : max !== ""
          ? "<= " + max
          : "";
  }
  return (element.modelType === "SubmodelElementList" || element.modelType === "SubmodelElementCollection") &&
    Array.isArray(element.value)
    ? element.value
        .map(function (child) {
          return elementText(child, language);
        })
        .filter(Boolean)
        .join(", ")
    : Array.isArray(element.value)
      ? element.value.length > 0 &&
        (element.value[0].language !== undefined || element.value[0].text !== undefined)
        ? getLocalizedText(element.value, language)
        : element.value
            .map(function (child) {
              return elementText(child, language);
            })
            .filter(Boolean)
            .join(", ")
      : element.value !== undefined && element.value !== null
        ? String(element.value)
        : "";
}
function buildNameplate(pkg, submodel, language) {
  var elements = submodel ? submodel.submodelElements || [] : [];
  var manufacturer = findElement(elements, SEMANTIC_IDS.MANUFACTURER_NAME);
  var product = findElement(elements, SEMANTIC_IDS.PRODUCT_DESIGNATION);
  var serial = findElement(elements, SEMANTIC_IDS.SERIAL_NUMBER);
  var year = findElement(elements, SEMANTIC_IDS.YEAR_OF_CONSTRUCTION);
  var orderCode = findElement(elements, SEMANTIC_IDS.ORDER_CODE);
  var markings = [];
  var markingList = findElement(elements, ["markings"]);
  if (markingList && markingList.value && Array.isArray(markingList.value)) {
    for (var i = 0; i < markingList.value.length; i++) {
      var marking = markingList.value[i];
      var parts = marking.value || [];
      var nameElement = findElement(parts, ["markingname", "name"]);
      var fileElement = findElement(parts, ["markingfile", "file"]);
      var name = elementText(nameElement, language) || marking.idShort || "Marking";
      var fileUrl = null;
      if (fileElement && fileElement.value && typeof pkg.fileDataUrl == "function") {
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
    submodelId: submodel ? submodel.id : null,
    manufacturerName: elementText(manufacturer, language),
    productDesignation: elementText(product, language),
    serialNumber: elementText(serial, language),
    yearOfConstruction: elementText(year, language),
    orderCode: elementText(orderCode, language),
    markings: markings,
  };
}
function buildProperty(element, concepts, language) {
  var unit = "";
  var label = element.idShort || "Property";
  if (element.semanticId && element.semanticId.keys && element.semanticId.keys.length > 0) {
    var conceptId = element.semanticId.keys[0].value;
    var concept = concepts.get(conceptId);
    if (concept && concept.embeddedDataSpecifications && concept.embeddedDataSpecifications.length > 0) {
      var content = concept.embeddedDataSpecifications[0].dataSpecificationContent;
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
  var value = elementText(element, language);
  var formatted = unit ? value + " " + unit : value;
  return {
    key: element.idShort || "",
    label: label,
    value: value,
    unit: unit,
    formatted: formatted,
    valueType: element.valueType || "",
  };
}
function buildTechnicalData(pkg, submodel, concepts, language) {
  var sections = [];
  var elements = submodel.submodelElements || [];
  var general = [];
  for (var i = 0; i < elements.length; i++) {
    var element = elements[i];
    if (element.modelType === "SubmodelElementCollection") {
      var properties = (element.value || []).map(function (child) {
        return buildProperty(child, concepts, language);
      });
      sections.push({
        title: element.idShort || "Section",
        properties: properties,
      });
    } else {
      general.push(buildProperty(element, concepts, language));
    }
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
// The CO2 amount: ECLASS 0173-1#02-ABG855 in IDTA 02023, or one of its usual names. Other elements also have "pcf" in their
// name, for example the reference quantity and the life cycle phase, so a part of a name is not enough.
var CO2_ID = /^0173-1#02-abg855(#|$)/i;
var CO2_NAME = /^(pcf|total|product)*_?(co2_?(eq?|equivalent)?_?(footprint|emissions?)?|carbonfootprint|gwp)_?(total|value|kg)?$/i;
var NUMBER = /^[-+]?\d+(\.\d+)?(e[-+]?\d+)?$/i;
function buildCarbonFootprint(pkg, submodel, language) {
  var amounts = [];
  var result = {
    submodelId: submodel.id,
    totalCo2e: null,
    valueCount: 0,
    unit: "",
    calculationMethod: null,
    hasData: false,
  };
  function visit(list) {
    for (var element of list || []) {
      var idShort = element.idShort || "";
      var keys = (element.semanticId && element.semanticId.keys) || [];
      var isAmount = CO2_NAME.test(idShort) || keys.some((key) => CO2_ID.test(key.value));
      var isGroup = Array.isArray(element.value) && element.modelType !== "MultiLanguageProperty";
      var text = elementText(element, language).trim();
      if (!isGroup && isAmount && NUMBER.test(text)) {
        amounts.push(text);
      } else if (!result.calculationMethod && /method|standard|rulebook/i.test(idShort) && text) {
        result.calculationMethod = text;
      } else if (!isGroup && !result.unit && /^(co2_?(eq?)?_?|pcf_?)?unit$/i.test(idShort)) {
        result.unit = text;
      }
      if (isGroup) visit(element.value);
    }
  }
  visit(submodel.submodelElements);
  if (amounts.length) {
    // The text of the file, not a rounded number: 0.004 must not become 0.00.
    result.totalCo2e = amounts[0];
    result.valueCount = amounts.length;
    result.hasData = true;
  }
  return result;
}
function toViewModel(pkg, options) {
  options = options || {};
  var language = options.language || "en";
  var environment = pkg.environment || {};
  var shells = tidyList(pkg.shells || environment.assetAdministrationShells);
  var submodels = tidyList(pkg.submodels || environment.submodels);
  var conceptDescriptions = tidyList(pkg.conceptDescriptions || environment.conceptDescriptions);
  var concepts = new Map();
  for (var i = 0; i < conceptDescriptions.length; i++) {
    var concept = conceptDescriptions[i];
    if (concept.id) {
      concepts.set(concept.id, concept);
    }
  }
  var firstShell = shells[0] || {};
  var assetInfo = firstShell.assetInformation || {};
  var specificAssetIds = {};
  if (assetInfo.specificAssetIds && Array.isArray(assetInfo.specificAssetIds)) {
    for (var j = 0; j < assetInfo.specificAssetIds.length; j++) {
      var assetId = assetInfo.specificAssetIds[j];
      if (assetId.name) {
        specificAssetIds[assetId.name] = assetId.value;
      }
    }
  }
  var shell = {
    id: firstShell.id || "",
    idShort: firstShell.idShort || "",
    displayName: getLocalizedText(firstShell.displayName, language) || firstShell.idShort || "",
    description: getLocalizedText(firstShell.description, language),
    assetKind: assetInfo.assetKind || "",
    globalAssetId: assetInfo.globalAssetId || "",
    specificAssetIds: specificAssetIds,
    thumbnailUrl: thumbnailOf(pkg),
  };
  var files = attachedFiles(pkg, submodels, function (element) {
    return getLocalizedText(element, language);
  });
  var nameplate = null;
  var technicalData = null;
  var documentation = null;
  var carbonFootprint = null;
  var customSubmodels = [];
  for (var s = 0; s < submodels.length; s++) {
    var submodel = submodels[s];
    var semanticId =
      submodel.semanticId && submodel.semanticId.keys && submodel.semanticId.keys[0]
        ? (submodel.semanticId.keys[0].value || "").toLowerCase()
        : "";
    var idShort = (submodel.idShort || "").toLowerCase();
    var isNameplate =
      SEMANTIC_IDS.NAMEPLATE_SUBMODEL.some(function (item) {
        return semanticId.indexOf(item) !== -1;
      }) || idShort.indexOf("nameplate") !== -1;
    var isTechnicalData =
      SEMANTIC_IDS.TECHNICAL_DATA_SUBMODEL.some(function (item) {
        return semanticId.indexOf(item) !== -1;
      }) || idShort.indexOf("technicaldata") !== -1;
    var isDocumentation =
      SEMANTIC_IDS.DOCUMENTATION_SUBMODEL.some(function (item) {
        return semanticId.indexOf(item) !== -1;
      }) || idShort.indexOf("documentation") !== -1;
    var isCarbonFootprint =
      SEMANTIC_IDS.PCF_SUBMODEL.some(function (item) {
        return semanticId.indexOf(item) !== -1;
      }) ||
      idShort.indexOf("carbonfootprint") !== -1 ||
      idShort.indexOf("pcf") !== -1;
    if (isNameplate) {
      nameplate = buildNameplate(pkg, submodel, language);
    } else if (isTechnicalData) {
      technicalData = buildTechnicalData(pkg, submodel, concepts, language);
    } else if (isDocumentation) {
      documentation = {
        submodelId: submodel.id,
        documents: documentsOf(submodel, files),
      };
    } else if (isCarbonFootprint) {
      carbonFootprint = buildCarbonFootprint(pkg, submodel, language);
    } else {
      customSubmodels.push({
        id: submodel.id,
        idShort: submodel.idShort,
        semanticId: semanticId,
        elementsCount: (submodel.submodelElements || []).length,
        tree: treeOf(
          submodel.submodelElements,
          files,
          function (element) {
            return elementText(element, language);
          },
          submodel.idShort || "Submodel",
        ),
      });
    }
  }
  if (!nameplate) {
    nameplate = buildNameplate(pkg, null, language);
  }
  if (!nameplate.manufacturerName) {
    for (var j = 0; j < submodels.length; j++) {
      var manufacturer = findElement(submodels[j].submodelElements, SEMANTIC_IDS.MANUFACTURER_NAME);
      if (manufacturer) {
        nameplate.manufacturerName = elementText(manufacturer, language);
        nameplate.manufacturerSource =
          (submodels[j].idShort || "Submodel") + "/" + (manufacturer.idShort || "ManufacturerName");
        break;
      }
    }
  }
  if (!nameplate.productDesignation) {
    for (var p1 = 0; p1 < submodels.length; p1++) {
      var product = findElement(submodels[p1].submodelElements, SEMANTIC_IDS.PRODUCT_DESIGNATION);
      if (product) {
        nameplate.productDesignation = elementText(product, language);
        nameplate.productDesignationSource =
          (submodels[p1].idShort || "Submodel") + "/" + (product.idShort || "ProductDesignation");
        break;
      }
    }
    if (!nameplate.productDesignation) {
      for (var p2 = 0; p2 < submodels.length; p2++) {
        var partNumber = findElement(submodels[p2].submodelElements, [
          "manufacturerpartnumber",
          "productarticlenumber",
          "partnumber",
        ]);
        if (partNumber) {
          nameplate.productDesignation = elementText(partNumber, language);
          nameplate.productDesignationSource =
            (submodels[p2].idShort || "Submodel") + "/" + (partNumber.idShort || "PartNumber");
          break;
        }
      }
    }
    if (!nameplate.productDesignation) {
      nameplate.productDesignation = shell.displayName || shell.idShort || "";
    }
  }
  if (!nameplate.serialNumber) {
    for (var idName in specificAssetIds) {
      var idNameLower = idName.toLowerCase();
      if (idNameLower.indexOf("serial") !== -1 || idNameLower === "sn") {
        nameplate.serialNumber = specificAssetIds[idName];
        nameplate.serialNumberSource = "AssetInformation/specificAssetIds/" + idName;
        break;
      }
    }
    if (!nameplate.serialNumber) {
      for (var p3 = 0; p3 < submodels.length; p3++) {
        var serial = findElement(submodels[p3].submodelElements, SEMANTIC_IDS.SERIAL_NUMBER);
        if (serial) {
          nameplate.serialNumber = elementText(serial, language);
          nameplate.serialNumberSource =
            (submodels[p3].idShort || "Submodel") + "/" + (serial.idShort || "SerialNumber");
          break;
        }
      }
    }
  }
  if (!nameplate.orderCode) {
    for (var p4 = 0; p4 < submodels.length; p4++) {
      var orderCode = findElement(submodels[p4].submodelElements, SEMANTIC_IDS.ORDER_CODE);
      if (orderCode) {
        nameplate.orderCode = elementText(orderCode, language);
        nameplate.orderCodeSource =
          (submodels[p4].idShort || "Submodel") + "/" + (orderCode.idShort || "OrderCode");
        break;
      }
    }
  }
  if (!nameplate.yearOfConstruction) {
    for (var p5 = 0; p5 < submodels.length; p5++) {
      var year = findElement(submodels[p5].submodelElements, SEMANTIC_IDS.YEAR_OF_CONSTRUCTION);
      if (year) {
        nameplate.yearOfConstruction = elementText(year, language);
        nameplate.yearOfConstructionSource =
          (submodels[p5].idShort || "Submodel") + "/" + (year.idShort || "YearOfConstruction");
        break;
      }
    }
  }
  var productImages = [];
  var companyLogos = [];
  function collectImages(elements, submodelName) {
    if (!(!elements || !Array.isArray(elements))) {
      for (var i = 0; i < elements.length; i++) {
        var element = elements[i];
        if (!(!element || typeof element != "object")) {
          var idShort = (element.idShort || "").toLowerCase();
          var path =
            element.value !== undefined && typeof element.value == "string" ? element.value.trim() : "";
          var hasImageExtension =
            path.toLowerCase().endsWith(".png") ||
            path.toLowerCase().endsWith(".jpg") ||
            path.toLowerCase().endsWith(".jpeg") ||
            path.toLowerCase().endsWith(".svg") ||
            path.toLowerCase().endsWith(".gif") ||
            path.toLowerCase().endsWith(".webp");
          var hasImageType = element.contentType && element.contentType.toLowerCase().indexOf("image/") === 0;
          if (
            hasImageExtension ||
            hasImageType ||
            idShort.indexOf("image") !== -1 ||
            idShort.indexOf("picture") !== -1 ||
            idShort.indexOf("logo") !== -1
          ) {
            var imagePath = path;
            var dataUrl = null;
            if (imagePath && typeof pkg.fileDataUrl == "function") {
              try {
                dataUrl = pkg.fileDataUrl(imagePath);
              } catch {}
            }
            if (dataUrl || imagePath) {
              var image = {
                idShort: element.idShort || "Image",
                path: imagePath,
                dataUrl: dataUrl,
                source: (submodelName || "Submodel") + "/" + (element.idShort || "File"),
              };
              if (idShort.indexOf("logo") !== -1) {
                companyLogos.push(image);
              } else {
                productImages.push(image);
              }
            }
          }
          var children = element.value || element.statements || [];
          if (Array.isArray(children) && children.length > 0 && typeof children[0] == "object") {
            collectImages(children, submodelName);
          }
        }
      }
    }
  }
  for (var m = 0; m < submodels.length; m++)
    collectImages(submodels[m].submodelElements, submodels[m].idShort);
  if (!shell.thumbnailUrl) {
    if (productImages.length > 0 && productImages[0].dataUrl) {
      shell.thumbnailUrl = productImages[0].dataUrl;
      shell.thumbnailPath = productImages[0].path;
    } else if (companyLogos.length > 0 && companyLogos[0].dataUrl) {
      shell.thumbnailUrl = companyLogos[0].dataUrl;
      shell.thumbnailPath = companyLogos[0].path;
    } else if (typeof pkg.files == "function") {
      var parts = pkg.files() || [];
      for (var n = 0; n < parts.length; n++) {
        var partPath = (parts[n].path || parts[n] || "").toString();
        var partPathLower = partPath.toLowerCase();
        if (
          (partPathLower.endsWith(".png") ||
            partPathLower.endsWith(".jpg") ||
            partPathLower.endsWith(".jpeg") ||
            partPathLower.endsWith(".svg") ||
            partPathLower.endsWith(".webp")) &&
          typeof pkg.fileDataUrl == "function"
        ) {
          try {
            var dataUrl = pkg.fileDataUrl(partPath);
            if (dataUrl) {
              shell.thumbnailUrl = dataUrl;
              shell.thumbnailPath = partPath;
              break;
            }
          } catch {}
        }
      }
    }
  }
  var tree = submodels.map(function (item) {
    return {
      id: item.id,
      label: item.idShort || "Submodel",
      type: "Submodel",
      children: treeOf(
        item.submodelElements,
        files,
        function (element) {
          return elementText(element, language);
        },
        item.idShort || "Submodel",
      ),
    };
  });
  var filesCount = typeof pkg.files == "function" ? pkg.files().length : (pkg.files && pkg.files.length) || 0;
  return {
    shell: shell,
    nameplate: nameplate,
    technicalData: technicalData,
    documentation: documentation,
    carbonFootprint: carbonFootprint,
    customSubmodels: customSubmodels,
    productImages: productImages,
    companyLogos: companyLogos,
    tree: tree,
    files: files,
    timeSeries: submodels.filter(isTimeSeries).map(function (submodel) {
      return timeSeriesOf(submodel, files, function (element) {
        return elementText(element, language);
      });
    }),
    filesCount: filesCount,
  };
}
export { toViewModel as toHeadlessViewModel, toViewModel, getLocalizedText };
export default {
  toHeadlessViewModel: toViewModel,
  toViewModel: toViewModel,
  getLocalizedText: getLocalizedText,
};
