//! In-memory generator for a complete AAS V3.0 AASX demo package
//! ("ACME Smart Linear Actuator Digital Twin"). All product data is illustrative demo data.

use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

pub const SAMPLE_ENV_PATH: &str = "aasx/aasenv-root.aas.xml";
pub const SAMPLE_SVG_PATH: &str = "aasx/files/motor.svg";
pub const SAMPLE_PDF_PATH: &str = "aasx/files/datasheet.pdf";

pub const SHELL_ID: &str = "https://example.com/aas/smart-actuator-0001";
pub const ASSET_ID: &str = "https://example.com/asset/smart-actuator/SN-2026-004711";
pub const SM_NAMEPLATE_ID: &str = "https://example.com/sm/smart-actuator-0001/nameplate";
pub const SM_TECHDATA_ID: &str = "https://example.com/sm/smart-actuator-0001/technical-data";
pub const SM_DOCS_ID: &str = "https://example.com/sm/smart-actuator-0001/documentation";

const NS_V3: &str = "https://admin-shell.io/aas/3/0";
const DS_IEC61360: &str = "https://admin-shell.io/DataSpecificationTemplates/DataSpecificationIec61360/3/0";
const CD_BASE: &str = "https://example.com/cd/";

// IDTA 02006-2-0 Digital Nameplate semantic ids (eCl@ss IRDIs)
pub const IRDI_MANUFACTURER_NAME: &str = "0173-1#02-AAO677#002";
pub const IRDI_SERIAL_NUMBER: &str = "0173-1#02-AAM556#002";
pub const IRDI_YEAR_OF_CONSTRUCTION: &str = "0173-1#02-AAP906#001";
pub const IRDI_ORDER_CODE: &str = "0173-1#02-AAO227#002";
pub const IRDI_PRODUCT_DESIGNATION: &str = "0173-1#02-AAW338#001";

pub fn xml_escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&apos;"),
            c => o.push(c),
        }
    }
    o
}

/// Tiny indenting XML writer for the V3 environment.
struct X {
    s: String,
    depth: usize,
}

impl X {
    fn new() -> Self {
        X { s: String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n"), depth: 0 }
    }
    fn pad(&mut self) {
        for _ in 0..self.depth {
            self.s.push_str("  ");
        }
    }
    fn open(&mut self, tag: &str) {
        self.pad();
        self.s.push_str(&format!("<{tag}>\n"));
        self.depth += 1;
    }
    fn open_attr(&mut self, tag: &str, attrs: &str) {
        self.pad();
        self.s.push_str(&format!("<{tag} {attrs}>\n"));
        self.depth += 1;
    }
    fn close(&mut self, tag: &str) {
        self.depth -= 1;
        self.pad();
        self.s.push_str(&format!("</{tag}>\n"));
    }
    fn leaf(&mut self, tag: &str, text: &str) {
        self.pad();
        self.s.push_str(&format!("<{tag}>{}</{tag}>\n", xml_escape(text)));
    }

    fn langs(&mut self, tag: &str, item: &str, values: &[(&str, &str)]) {
        if values.is_empty() {
            return;
        }
        self.open(tag);
        for (lang, text) in values {
            self.open(item);
            self.leaf("language", lang);
            self.leaf("text", text);
            self.close(item);
        }
        self.close(tag);
    }

    fn reference(&mut self, tag: &str, ref_type: &str, keys: &[(&str, &str)]) {
        self.open(tag);
        self.leaf("type", ref_type);
        self.open("keys");
        for (t, v) in keys {
            self.open("key");
            self.leaf("type", t);
            self.leaf("value", v);
            self.close("key");
        }
        self.close("keys");
        self.close(tag);
    }

    fn semantic(&mut self, id: &str) {
        self.reference("semanticId", "ExternalReference", &[("GlobalReference", id)]);
    }

    fn head(&mut self, id_short: &str, desc: &[(&str, &str)]) {
        self.leaf("idShort", id_short);
        self.langs("description", "langStringTextType", desc);
    }

    fn property(&mut self, id_short: &str, semantic: &str, value_type: &str, value: &str, desc: &[(&str, &str)]) {
        self.open("property");
        self.head(id_short, desc);
        self.semantic(semantic);
        self.leaf("valueType", value_type);
        self.leaf("value", value);
        self.close("property");
    }

    fn mlp(&mut self, id_short: &str, semantic: &str, values: &[(&str, &str)]) {
        self.open("multiLanguageProperty");
        self.leaf("idShort", id_short);
        self.semantic(semantic);
        self.langs("value", "langStringTextType", values);
        self.close("multiLanguageProperty");
    }

    fn file(&mut self, id_short: &str, semantic: &str, path: &str, content_type: &str) {
        self.open("file");
        self.leaf("idShort", id_short);
        self.semantic(semantic);
        self.leaf("value", path);
        self.leaf("contentType", content_type);
        self.close("file");
    }
}

struct Cd<'a> {
    id_short: &'a str,
    id: String,
    preferred_en: &'a str,
    preferred_de: &'a str,
    short_name: &'a str,
    unit: Option<&'a str>,
    data_type: &'a str,
    definition: &'a str,
}

fn concept_descriptions() -> Vec<Cd<'static>> {
    let cd = |s: &str| format!("{CD_BASE}{s}");
    vec![
        Cd { id_short: "ManufacturerName", id: IRDI_MANUFACTURER_NAME.into(), preferred_en: "Manufacturer name", preferred_de: "Herstellername", short_name: "ManufacturerName", unit: None, data_type: "STRING_TRANSLATABLE", definition: "Legally valid designation of the natural or judicial person which is directly responsible for the design, production, packaging and labeling of a product." },
        Cd { id_short: "SerialNumber", id: IRDI_SERIAL_NUMBER.into(), preferred_en: "Serial number", preferred_de: "Seriennummer", short_name: "SerialNumber", unit: None, data_type: "STRING", definition: "Unique combination of numbers and letters used to identify the device once it has been manufactured." },
        Cd { id_short: "YearOfConstruction", id: IRDI_YEAR_OF_CONSTRUCTION.into(), preferred_en: "Year of construction", preferred_de: "Baujahr", short_name: "YearOfConstruction", unit: None, data_type: "STRING", definition: "Year as completion date of object." },
        Cd { id_short: "ManufacturerOrderCode", id: IRDI_ORDER_CODE.into(), preferred_en: "Manufacturer order code", preferred_de: "Herstellerbestellnummer", short_name: "OrderCode", unit: None, data_type: "STRING", definition: "Unique combination of numbers and letters issued by the manufacturer that is used to identify the device for ordering." },
        Cd { id_short: "MaxPayload", id: cd("MaxPayload"), preferred_en: "Maximum payload", preferred_de: "Maximale Nutzlast", short_name: "m_max", unit: Some("kg"), data_type: "REAL_MEASURE", definition: "Maximum mass that may be moved by the slide at the rated dynamic response." },
        Cd { id_short: "OperatingPressure", id: cd("OperatingPressure"), preferred_en: "Operating pressure", preferred_de: "Betriebsdruck", short_name: "p_op", unit: Some("bar"), data_type: "REAL_MEASURE", definition: "Nominal pneumatic supply pressure of the gripper module." },
        Cd { id_short: "StrokeLength", id: cd("StrokeLength"), preferred_en: "Stroke length", preferred_de: "Hublänge", short_name: "s", unit: Some("mm"), data_type: "REAL_MEASURE", definition: "Usable travel of the slide between the mechanical end positions." },
        Cd { id_short: "OperatingTemperature", id: cd("OperatingTemperature"), preferred_en: "Ambient operating temperature", preferred_de: "Umgebungstemperatur", short_name: "T_amb", unit: Some("°C"), data_type: "REAL_MEASURE", definition: "Permissible ambient temperature range during operation." },
    ]
}

fn cd_id(id_short: &str) -> String {
    concept_descriptions().into_iter().find(|c| c.id_short == id_short).map(|c| c.id).unwrap_or_default()
}

pub fn sample_environment_xml() -> String {
    let mut x = X::new();
    x.open_attr("environment", &format!("xmlns=\"{NS_V3}\""));

    // ---- Shell --------------------------------------------------------------
    x.open("assetAdministrationShells");
    x.open("assetAdministrationShell");
    x.leaf("idShort", "Smart_Actuator_DigitalTwin");
    x.langs("displayName", "langStringNameType", &[("en", "Smart Linear Actuator Digital Twin"), ("de", "Smarter Linearantrieb Digitaler Zwilling")]);
    x.langs("description", "langStringTextType", &[("en", "Asset Administration Shell of an electric slide / smart actuator axis with integrated controller (demo data).")]);
    x.leaf("id", SHELL_ID);
    x.open("assetInformation");
    x.leaf("assetKind", "Instance");
    x.leaf("globalAssetId", ASSET_ID);
    x.leaf("assetType", "https://example.com/type/smart-actuator");
    x.open("defaultThumbnail");
    x.leaf("path", &format!("/{SAMPLE_SVG_PATH}"));
    x.leaf("contentType", "image/svg+xml");
    x.close("defaultThumbnail");
    x.close("assetInformation");
    x.open("submodels");
    for id in [SM_NAMEPLATE_ID, SM_TECHDATA_ID, SM_DOCS_ID] {
        x.reference("reference", "ModelReference", &[("Submodel", id)]);
    }
    x.close("submodels");
    x.close("assetAdministrationShell");
    x.close("assetAdministrationShells");

    x.open("submodels");

    // ---- Submodel 1: Digital Nameplate (IDTA 02006) ---------------------------
    x.open("submodel");
    x.head("Nameplate", &[("en", "Digital Nameplate for industrial equipment (IDTA 02006-2-0)")]);
    x.leaf("id", SM_NAMEPLATE_ID);
    x.leaf("kind", "Instance");
    x.semantic("https://admin-shell.io/idta/nameplate/2/0/Nameplate");
    x.open("submodelElements");
    x.mlp("ManufacturerName", IRDI_MANUFACTURER_NAME, &[("en", "ACME Industrial Automation GmbH"), ("de", "ACME Industrial Automation GmbH")]);
    x.mlp("ManufacturerProductDesignation", IRDI_PRODUCT_DESIGNATION, &[("en", "Electric slide actuator with integrated servo controller"), ("de", "Elektrischer Schlittenantrieb mit integriertem Servoregler")]);
    x.property("SerialNumber", IRDI_SERIAL_NUMBER, "xs:string", "SN-2026-004711", &[]);
    x.property("YearOfConstruction", IRDI_YEAR_OF_CONSTRUCTION, "xs:string", "2026", &[]);
    x.property("OrderCode", IRDI_ORDER_CODE, "xs:string", "ACME-LA-18-200-DEMO", &[("en", "Manufacturer order code")]);
    x.open("submodelElementCollection");
    x.leaf("idShort", "Markings");
    x.semantic("https://admin-shell.io/idta/nameplate/2/0/Nameplate/Markings");
    x.open("value");
    x.open("submodelElementCollection");
    x.leaf("idShort", "Marking");
    x.semantic("https://admin-shell.io/idta/nameplate/2/0/Nameplate/Markings/Marking");
    x.open("value");
    x.property("MarkingName", "https://admin-shell.io/idta/nameplate/2/0/Nameplate/Markings/Marking/MarkingName", "xs:string", "CE", &[("en", "CE conformity marking")]);
    x.file("MarkingFile", "https://admin-shell.io/idta/nameplate/2/0/Nameplate/Markings/Marking/MarkingFile", &format!("/{SAMPLE_SVG_PATH}"), "image/svg+xml");
    x.close("value");
    x.close("submodelElementCollection");
    x.close("value");
    x.close("submodelElementCollection");
    x.close("submodelElements");
    x.close("submodel");

    // ---- Submodel 2: Technical Data ----------------------------------------
    x.open("submodel");
    x.head("TechnicalData", &[("en", "Technical properties of the slide / gripper module")]);
    x.leaf("id", SM_TECHDATA_ID);
    x.leaf("kind", "Instance");
    x.semantic("https://admin-shell.io/ZVEI/TechnicalData/Submodel/1/2");
    x.open("submodelElements");
    x.property("MaxPayload", &cd_id("MaxPayload"), "xs:double", "4.5", &[("en", "Maximum payload in kg")]);
    x.property("OperatingPressure", &cd_id("OperatingPressure"), "xs:double", "6.0", &[("en", "Nominal operating pressure in bar")]);
    x.property("StrokeLength", &cd_id("StrokeLength"), "xs:double", "200", &[("en", "Stroke length in mm")]);
    x.open("range");
    x.head("OperatingTemperature", &[("en", "Ambient operating temperature range in °C")]);
    x.semantic(&cd_id("OperatingTemperature"));
    x.leaf("valueType", "xs:double");
    x.leaf("min", "0");
    x.leaf("max", "50");
    x.close("range");
    x.open("submodelElementList");
    x.leaf("idShort", "SupportedProtocols");
    x.leaf("orderRelevant", "false");
    x.leaf("typeValueListElement", "Property");
    x.leaf("valueTypeListElement", "xs:string");
    x.open("value");
    for p in ["IO-Link", "EtherCAT", "OPC UA"] {
        x.open("property");
        x.leaf("valueType", "xs:string");
        x.leaf("value", p);
        x.close("property");
    }
    x.close("value");
    x.close("submodelElementList");
    x.open("entity");
    x.head("IntegratedController", &[("en", "Servo controller integrated into the slide housing")]);
    x.open("statements");
    x.property("FirmwareVersion", "https://example.com/cd/FirmwareVersion", "xs:string", "2.4.1", &[]);
    x.close("statements");
    x.leaf("entityType", "SelfManagedEntity");
    x.leaf("globalAssetId", "https://example.com/asset/acme-ctrl/0042");
    x.close("entity");
    x.open("operation");
    x.head("Calibrate", &[("en", "Run a homing/calibration cycle")]);
    x.open("inputVariables");
    x.open("operationVariable");
    x.open("value");
    x.property("Velocity", "https://example.com/cd/Velocity", "xs:double", "50", &[]);
    x.close("value");
    x.close("operationVariable");
    x.close("inputVariables");
    x.open("outputVariables");
    x.open("operationVariable");
    x.open("value");
    x.property("Success", "https://example.com/cd/Success", "xs:boolean", "true", &[]);
    x.close("value");
    x.close("operationVariable");
    x.close("outputVariables");
    x.close("operation");
    x.close("submodelElements");
    x.close("submodel");

    // ---- Submodel 3: Documentation -----------------------------------------
    x.open("submodel");
    x.head("HandoverDocumentation", &[("en", "Documentation and embedded files")]);
    x.leaf("id", SM_DOCS_ID);
    x.leaf("kind", "Instance");
    x.semantic("0173-1#01-AHF578#001");
    x.open("submodelElements");
    x.open("submodelElementCollection");
    x.leaf("idShort", "Document01");
    x.open("value");
    x.mlp("Title", "https://example.com/cd/DocumentTitle", &[("en", "Operating instructions and data sheet"), ("de", "Bedienungsanleitung und Datenblatt")]);
    x.file("DigitalFile_PDF", "https://example.com/cd/DigitalFile", &format!("/{SAMPLE_PDF_PATH}"), "application/pdf");
    x.file("Schematic_SVG", "https://example.com/cd/DigitalFile", &format!("/{SAMPLE_SVG_PATH}"), "image/svg+xml");
    x.close("value");
    x.close("submodelElementCollection");
    x.open("blob");
    x.leaf("idShort", "ConfigSnippet");
    x.leaf("value", "eyJheGlzIjoiQUNNRSIsInN0cm9rZSI6MjAwfQ==");
    x.leaf("contentType", "application/json");
    x.close("blob");
    x.open("referenceElement");
    x.leaf("idShort", "NameplateRef");
    x.reference("value", "ModelReference", &[("Submodel", SM_NAMEPLATE_ID)]);
    x.close("referenceElement");
    x.open("relationshipElement");
    x.leaf("idShort", "DatasheetDescribesStroke");
    x.reference("first", "ModelReference", &[("Submodel", SM_DOCS_ID), ("SubmodelElementCollection", "Document01"), ("File", "DigitalFile_PDF")]);
    x.reference("second", "ModelReference", &[("Submodel", SM_TECHDATA_ID), ("Property", "StrokeLength")]);
    x.close("relationshipElement");
    x.close("submodelElements");
    x.close("submodel");

    x.close("submodels");

    // ---- Concept descriptions (IEC 61360) ----------------------------------
    x.open("conceptDescriptions");
    for cd in concept_descriptions() {
        x.open("conceptDescription");
        x.leaf("idShort", cd.id_short);
        x.leaf("id", &cd.id);
        x.open("embeddedDataSpecifications");
        x.open("embeddedDataSpecification");
        x.reference("dataSpecification", "ExternalReference", &[("GlobalReference", DS_IEC61360)]);
        x.open("dataSpecificationContent");
        x.open("dataSpecificationIec61360");
        x.langs("preferredName", "langStringPreferredNameTypeIec61360", &[("en", cd.preferred_en), ("de", cd.preferred_de)]);
        x.langs("shortName", "langStringShortNameTypeIec61360", &[("en", cd.short_name)]);
        if let Some(u) = cd.unit {
            x.leaf("unit", u);
        }
        x.leaf("dataType", cd.data_type);
        x.langs("definition", "langStringDefinitionTypeIec61360", &[("en", cd.definition)]);
        x.close("dataSpecificationIec61360");
        x.close("dataSpecificationContent");
        x.close("embeddedDataSpecification");
        x.close("embeddedDataSpecifications");
        x.close("conceptDescription");
    }
    x.close("conceptDescriptions");

    x.close("environment");
    x.s
}

pub fn sample_svg() -> String {
    r##"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 220" width="400" height="220">
  <title>ACME Linear Actuator – slide schematic (demo)</title>
  <rect x="0" y="0" width="400" height="220" fill="#f4f6f8"/>
  <rect x="30" y="120" width="340" height="40" rx="6" fill="#0091dc" stroke="#00557f" stroke-width="2"/>
  <rect x="140" y="86" width="90" height="34" rx="4" fill="#d0d7de" stroke="#57606a" stroke-width="2"/>
  <rect x="160" y="56" width="18" height="30" fill="#57606a"/>
  <rect x="192" y="56" width="18" height="30" fill="#57606a"/>
  <rect x="330" y="128" width="30" height="24" rx="3" fill="#00557f"/>
  <line x1="40" y1="185" x2="360" y2="185" stroke="#24292f" stroke-width="1.5"/>
  <polygon points="40,185 50,180 50,190" fill="#24292f"/>
  <polygon points="360,185 350,180 350,190" fill="#24292f"/>
  <text x="200" y="205" font-family="sans-serif" font-size="13" text-anchor="middle" fill="#24292f">Stroke 200 mm</text>
  <text x="200" y="30" font-family="sans-serif" font-size="16" font-weight="bold" text-anchor="middle" fill="#24292f">Smart Actuator Twin</text>
  <text x="345" y="145" font-family="sans-serif" font-size="9" text-anchor="middle" fill="#ffffff">CTRL</text>
  <text x="20" y="40" font-family="sans-serif" font-size="14" font-weight="bold" fill="#24292f">CE</text>
</svg>
"##
    .to_string()
}

fn pdf_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('(', "\\(").replace(')', "\\)")
}

/// Minimal single-page PDF 1.4 with a correct xref table.
pub fn sample_pdf() -> Vec<u8> {
    let lines = [
        "Max. payload: 4.5 kg",
        "Operating pressure: 6.0 bar",
        "Stroke length: 200 mm",
        "Ambient temperature: 0 .. 50 C",
        "Order code: ACME-LA-18-200-DEMO (demo data)",
    ];
    let mut content = String::from("BT\n/F1 18 Tf\n72 740 Td\n(ACME Linear Actuator - Data sheet) Tj\n/F1 11 Tf\n");
    for l in lines {
        content.push_str(&format!("0 -22 Td\n({}) Tj\n", pdf_escape(l)));
    }
    content.push_str("ET\n");

    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>".to_string(),
        format!("<< /Length {} >>\nstream\n{}endstream", content.len(), content),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
    ];
    let mut out = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();
    for (i, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.push_str(&format!("{} 0 obj\n{}\nendobj\n", i + 1, body));
    }
    let xref = out.len();
    out.push_str(&format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1));
    for o in offsets {
        out.push_str(&format!("{o:010} 00000 n \n"));
    }
    out.push_str(&format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objects.len() + 1));
    out.into_bytes()
}

pub const SAMPLE_CORE_PROPS_PATH: &str = "docProps/core.xml";

const CORE_PROPERTIES_XML: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties"
  xmlns:dc="http://purl.org/dc/elements/1.1/"
  xmlns:dcterms="http://purl.org/dc/terms/"
  xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
  <dc:title>Smart Linear Actuator Digital Twin</dc:title>
  <dc:subject>Asset Administration Shell IDTA-01005 Illustrative Sample</dc:subject>
  <dc:creator>Foundry I4.0 Engineering</dc:creator>
  <cp:keywords>AASX, IDTA-01005, Industry 4.0, Digital Twin, Smart Actuator</cp:keywords>
  <dc:description>Illustrative AASX package demonstrating IDTA-01005 v3.0 packaging with Digital Nameplate and Technical Data.</dc:description>
  <cp:revision>1.0</cp:revision>
  <cp:version>3.0</cp:version>
  <dcterms:created xsi:type="dcterms:W3CDTF">2026-10-18T12:00:00Z</dcterms:created>
  <dcterms:modified xsi:type="dcterms:W3CDTF">2026-10-18T16:00:00Z</dcterms:modified>
  <cp:category>Industrial Automation Twin</cp:category>
  <cp:contentStatus>Draft (IDTA-01005 v3.0 self-tested)</cp:contentStatus>
</cp:coreProperties>
"#;

const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml" />
  <Default Extension="xml" ContentType="text/xml" />
  <Default Extension="svg" ContentType="image/svg+xml" />
  <Default Extension="pdf" ContentType="application/pdf" />
  <Override PartName="/aasx/aasx-origin" ContentType="text/plain" />
  <Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml" />
</Types>
"#;

const ROOT_RELS: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Type="http://admin-shell.io/aasx/relationships/aasx-origin" Target="/aasx/aasx-origin" Id="R0a1b2c3d" />
  <Relationship Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail" Target="/aasx/files/motor.svg" Id="R4e5f6a7b" />
  <Relationship Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="/docProps/core.xml" Id="Rcore01" />
</Relationships>
"#;

const ORIGIN_RELS: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Type="http://admin-shell.io/aasx/relationships/aas-spec" Target="/aasx/aasenv-root.aas.xml" Id="R8c9d0e1f" />
</Relationships>
"#;

const SPEC_RELS: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Type="http://admin-shell.io/aasx/relationships/aas-suppl" Target="/aasx/files/motor.svg" Id="R2a3b4c5d" />
  <Relationship Type="http://admin-shell.io/aasx/relationships/aas-suppl" Target="files/datasheet.pdf" Id="R6e7f8a9b" />
</Relationships>
"#;

/// Write named parts into a deflated ZIP archive.
pub fn write_zip(parts: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for (name, data) in parts {
        zip.start_file(*name, opts).expect("in-memory zip write");
        zip.write_all(data).expect("in-memory zip write");
    }
    zip.finish().expect("in-memory zip finish").into_inner()
}

pub fn generate_sample_aasx() -> Vec<u8> {
    let env = sample_environment_xml();
    let svg = sample_svg();
    let pdf = sample_pdf();
    write_zip(&[
        ("[Content_Types].xml", CONTENT_TYPES.as_bytes()),
        ("_rels/.rels", ROOT_RELS.as_bytes()),
        ("aasx/aasx-origin", b"Intentionally empty."),
        ("aasx/_rels/aasx-origin.rels", ORIGIN_RELS.as_bytes()),
        (SAMPLE_ENV_PATH, env.as_bytes()),
        ("aasx/_rels/aasenv-root.aas.xml.rels", SPEC_RELS.as_bytes()),
        (SAMPLE_SVG_PATH, svg.as_bytes()),
        (SAMPLE_PDF_PATH, &pdf),
        (SAMPLE_CORE_PROPS_PATH, CORE_PROPERTIES_XML.as_bytes()),
    ])
}
