use std::io::{Cursor, Read};

use crate::model::*;
use crate::sample::*;
use crate::*;

fn sample_pkg() -> AasxPackage {
    read_aasx(&generate_sample_aasx()).expect("sample parses")
}

fn find<'a>(els: &'a [SubmodelElement], id_short: &str) -> &'a SubmodelElement {
    els.iter()
        .find(|e| e.id_short.as_deref() == Some(id_short))
        .unwrap_or_else(|| panic!("element {id_short} not found"))
}

fn prop_value(el: &SubmodelElement) -> (&str, &str) {
    match &el.kind {
        ElementKind::Property { value_type, value, .. } => (value_type, value.as_deref().unwrap_or("")),
        k => panic!("expected Property, got {}", k.model_type()),
    }
}

const RELS_CT: &[u8] = br#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="text/xml"/><Default Extension="json" ContentType="application/json"/><Default Extension="png" ContentType="image/png"/></Types>"#;

/// Build a package whose origin points at `env_path`.
fn package_with_env(env_path: &str, env: &[u8], extra: &[(&str, &[u8])]) -> Vec<u8> {
    let root = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Type="http://www.admin-shell.io/aasx/relationships/aasx-origin" Target="/aasx/aasx-origin" Id="R1"/></Relationships>"#;
    let origin = format!(
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Type="http://www.admin-shell.io/aasx/relationships/aas-spec" Target="/{env_path}" Id="R2"/></Relationships>"#
    );
    let mut parts: Vec<(&str, &[u8])> = vec![
        ("[Content_Types].xml", RELS_CT),
        ("_rels/.rels", root.as_bytes()),
        ("aasx/aasx-origin", b""),
        ("aasx/_rels/aasx-origin.rels", origin.as_bytes()),
        (env_path, env),
    ];
    parts.retain(|(name, _)| !extra.iter().any(|(extra_name, _)| extra_name == name));
    parts.extend_from_slice(extra);
    write_zip(&parts)
}

// ---------------------------------------------------------------------------
// Sample generation
// ---------------------------------------------------------------------------

#[test]
fn sample_is_valid_zip_with_opc_parts() {
    let bytes = generate_sample_aasx();
    assert_eq!(&bytes[..4], b"PK\x03\x04", "local file header signature");
    let mut zip = zip::ZipArchive::new(Cursor::new(&bytes)).expect("valid zip");
    let names: Vec<String> = zip.file_names().map(|n| n.unwrap().into_owned()).collect();
    for required in [
        "[Content_Types].xml",
        "_rels/.rels",
        "aasx/aasx-origin",
        "aasx/_rels/aasx-origin.rels",
        "aasx/aasenv-root.aas.xml",
        "aasx/_rels/aasenv-root.aas.xml.rels",
        "aasx/files/motor.svg",
        "aasx/files/datasheet.pdf",
        "docProps/core.xml",
    ] {
        assert!(names.iter().any(|n| n == required), "missing {required}");
    }
    let mut env = String::new();
    zip.by_name(SAMPLE_ENV_PATH).unwrap().read_to_string(&mut env).unwrap();
    assert!(env.contains("xmlns=\"https://admin-shell.io/aas/3/0\""));
    // the generated XML must itself be well-formed
    crate::xmldom::parse(env.as_bytes()).expect("well-formed environment XML");
    assert_eq!(zip.by_name(SAMPLE_ENV_PATH).unwrap().compression(), zip::CompressionMethod::Deflated);
}

#[test]
fn sample_generation_is_deterministic() {
    assert_eq!(generate_sample_aasx(), generate_sample_aasx());
}

#[test]
fn sample_pdf_has_valid_xref_offsets() {
    let pdf = sample_pdf();
    let text = String::from_utf8(pdf.clone()).unwrap();
    assert!(text.starts_with("%PDF-1.4"));
    assert!(text.trim_end().ends_with("%%EOF"));
    let startxref: usize = text.rsplit("startxref\n").next().unwrap().lines().next().unwrap().parse().unwrap();
    assert!(text[startxref..].starts_with("xref"));
    for (i, line) in text[startxref..].lines().skip(3).take(5).enumerate() {
        let off: usize = line[..10].parse().unwrap();
        assert!(text[off..].starts_with(&format!("{} 0 obj", i + 1)), "object {} offset", i + 1);
    }
}

// ---------------------------------------------------------------------------
// Parsing the sample
// ---------------------------------------------------------------------------

#[test]
fn package_metadata_is_resolved() {
    let pkg = sample_pkg();
    assert_eq!(pkg.aas_version, "3.0");
    assert_eq!(pkg.origin_path.as_deref(), Some("aasx/aasx-origin"));
    assert_eq!(pkg.spec_parts.len(), 1);
    assert_eq!(pkg.spec_parts[0].path, SAMPLE_ENV_PATH);
    assert_eq!(pkg.spec_parts[0].format, "xml");
    assert_eq!(pkg.thumbnail_path.as_deref(), Some(SAMPLE_SVG_PATH));
    // one absolute and one relative aas-suppl target
    assert_eq!(pkg.supplementary_files, vec![SAMPLE_SVG_PATH.to_string(), SAMPLE_PDF_PATH.to_string()]);
    assert!(pkg.warnings.is_empty(), "unexpected warnings: {:?}", pkg.warnings);

    let svg = pkg.files.iter().find(|f| f.path == SAMPLE_SVG_PATH).unwrap();
    assert_eq!(svg.content_type, "image/svg+xml");
    assert_eq!(svg.size as usize, sample_svg().len());
    let origin = pkg.files.iter().find(|f| f.path == "aasx/aasx-origin").unwrap();
    assert_eq!(origin.content_type, "text/plain");
    assert!(pkg.relationships.iter().any(|r| r.rel_type.ends_with("/aas-spec") && r.target == SAMPLE_ENV_PATH));

    // IDTA-01005 v3.0 Dublin Core properties & security checks
    let cp = pkg.core_properties.as_ref().expect("core properties parsed");
    assert_eq!(cp.title.as_deref(), Some("Smart Linear Actuator Digital Twin"));
    assert_eq!(cp.creator.as_deref(), Some("Foundry I4.0 Engineering"));
    assert_eq!(cp.version.as_deref(), Some("3.0"));
    assert_eq!(cp.revision.as_deref(), Some("1.0"));
    assert_eq!(cp.content_status.as_deref(), Some("Draft (IDTA-01005 v3.0 self-tested)"));
    assert!(!pkg.security.is_signed);
    assert_eq!(pkg.security.signature_parts.len(), 0);
}

#[test]
fn detects_digital_signatures_per_idta_01005() {
    let sig_root_rels = br#"<?xml version="1.0" encoding="utf-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Type="http://admin-shell.io/aasx/relationships/aasx-origin" Target="/aasx/aasx-origin" Id="R1" />
  <Relationship Type="http://schemas.openxmlformats.org/package/2006/relationships/digital-signature/origin" Target="/_xmlsignatures/origin.sigs" Id="Rsig" />
</Relationships>"#;
    let sig_origin_rels = br#"<?xml version="1.0" encoding="utf-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Type="http://schemas.openxmlformats.org/package/2006/relationships/digital-signature/signature" Target="sig1.xml" Id="Rsig1" />
</Relationships>"#;
    let pkg_bytes = package_with_env(
        "aasx/aasenv.xml",
        sample_environment_xml().as_bytes(),
        &[
            ("_rels/.rels", sig_root_rels),
            ("_xmlsignatures/origin.sigs", b""),
            ("_xmlsignatures/_rels/origin.sigs.rels", sig_origin_rels),
            ("_xmlsignatures/sig1.xml", b"<Signature xmlns=\"http://www.w3.org/2000/09/xmldsig#\"/>"),
        ],
    );
    let pkg = read_aasx(&pkg_bytes).expect("signed package parses");
    assert!(pkg.security.is_signed, "package should be flagged as signed");
    assert_eq!(pkg.security.signature_origin_path.as_deref(), Some("_xmlsignatures/origin.sigs"));
    assert_eq!(pkg.security.signature_parts, vec!["_xmlsignatures/sig1.xml".to_string()]);
}

#[test]
fn shell_is_populated() {
    let pkg = sample_pkg();
    let env = &pkg.environment;
    assert_eq!(env.asset_administration_shells.len(), 1);
    let aas = &env.asset_administration_shells[0];
    assert_eq!(aas.id, SHELL_ID);
    assert_eq!(aas.id_short.as_deref(), Some("Smart_Actuator_DigitalTwin"));
    assert_eq!(aas.display_name[0], LangString { language: "en".into(), text: "Smart Linear Actuator Digital Twin".into() });
    assert_eq!(aas.display_name.len(), 2);
    assert!(aas.description[0].text.contains("smart actuator"));
    let ai = &aas.asset_information;
    assert_eq!(ai.asset_kind, "Instance");
    assert_eq!(ai.global_asset_id.as_deref(), Some(ASSET_ID));
    assert_eq!(ai.asset_type.as_deref(), Some("https://example.com/type/smart-actuator"));
    let thumb = ai.default_thumbnail.as_ref().unwrap();
    assert_eq!(thumb.path, "/aasx/files/motor.svg");
    assert_eq!(thumb.content_type.as_deref(), Some("image/svg+xml"));
    let refs: Vec<&str> = aas.submodels.iter().map(|r| r.first_value().unwrap()).collect();
    assert_eq!(refs, vec![SM_NAMEPLATE_ID, SM_TECHDATA_ID, SM_DOCS_ID]);
    assert!(aas.submodels.iter().all(|r| r.ref_type == "ModelReference" && r.keys[0].key_type == "Submodel"));
    // every shell submodel reference resolves
    for r in &aas.submodels {
        assert!(env.submodel(r.first_value().unwrap()).is_some());
    }
}

#[test]
fn nameplate_submodel_is_populated() {
    let pkg = sample_pkg();
    let sm = pkg.environment.submodel(SM_NAMEPLATE_ID).unwrap();
    assert_eq!(sm.id_short.as_deref(), Some("Nameplate"));
    assert_eq!(sm.kind.as_deref(), Some("Instance"));
    let sem = sm.semantic_id.as_ref().unwrap();
    assert_eq!(sem.ref_type, "ExternalReference");
    assert_eq!(sem.first_value(), Some("https://admin-shell.io/idta/nameplate/2/0/Nameplate"));

    let els = &sm.submodel_elements;
    assert_eq!(prop_value(find(els, "SerialNumber")), ("xs:string", "SN-2026-004711"));
    assert_eq!(prop_value(find(els, "YearOfConstruction")), ("xs:string", "2026"));
    assert_eq!(prop_value(find(els, "OrderCode")), ("xs:string", "ACME-LA-18-200-DEMO"));
    assert_eq!(find(els, "SerialNumber").semantic_id.as_ref().unwrap().first_value(), Some(IRDI_SERIAL_NUMBER));

    match &find(els, "ManufacturerName").kind {
        ElementKind::MultiLanguageProperty { value } => {
            assert_eq!(value.len(), 2);
            assert_eq!(value[0].language, "en");
            assert_eq!(value[0].text, "ACME Industrial Automation GmbH", "XML entities are unescaped");
        }
        k => panic!("expected MLP, got {}", k.model_type()),
    }

    let markings = find(els, "Markings");
    assert_eq!(markings.model_type(), "SubmodelElementCollection");
    let marking = find(markings.children(), "Marking");
    assert_eq!(prop_value(find(marking.children(), "MarkingName")).1, "CE");
    match &find(marking.children(), "MarkingFile").kind {
        ElementKind::File { content_type, value } => {
            assert_eq!(content_type, "image/svg+xml");
            assert_eq!(value.as_deref(), Some("/aasx/files/motor.svg"));
        }
        k => panic!("expected File, got {}", k.model_type()),
    }
}

#[test]
fn technical_data_submodel_is_populated() {
    let pkg = sample_pkg();
    let sm = pkg.environment.submodel(SM_TECHDATA_ID).unwrap();
    let els = &sm.submodel_elements;
    assert_eq!(prop_value(find(els, "MaxPayload")), ("xs:double", "4.5"));
    assert_eq!(prop_value(find(els, "OperatingPressure")), ("xs:double", "6.0"));
    assert_eq!(prop_value(find(els, "StrokeLength")), ("xs:double", "200"));

    match &find(els, "OperatingTemperature").kind {
        ElementKind::Range { value_type, min, max } => {
            assert_eq!(value_type, "xs:double");
            assert_eq!(min.as_deref(), Some("0"));
            assert_eq!(max.as_deref(), Some("50"));
        }
        k => panic!("expected Range, got {}", k.model_type()),
    }
    match &find(els, "SupportedProtocols").kind {
        ElementKind::SubmodelElementList { order_relevant, type_value_list_element, value_type_list_element, value, .. } => {
            assert_eq!(*order_relevant, Some(false));
            assert_eq!(type_value_list_element, "Property");
            assert_eq!(value_type_list_element.as_deref(), Some("xs:string"));
            let vals: Vec<&str> = value.iter().map(|e| prop_value(e).1).collect();
            assert_eq!(vals, vec!["IO-Link", "EtherCAT", "OPC UA"]);
            assert!(value.iter().all(|e| e.id_short.is_none()));
        }
        k => panic!("expected SubmodelElementList, got {}", k.model_type()),
    }
    match &find(els, "IntegratedController").kind {
        ElementKind::Entity { entity_type, global_asset_id, statements, .. } => {
            assert_eq!(entity_type, "SelfManagedEntity");
            assert_eq!(global_asset_id.as_deref(), Some("https://example.com/asset/acme-ctrl/0042"));
            assert_eq!(prop_value(find(statements, "FirmwareVersion")).1, "2.4.1");
        }
        k => panic!("expected Entity, got {}", k.model_type()),
    }
    match &find(els, "Calibrate").kind {
        ElementKind::Operation { input_variables, output_variables, inoutput_variables } => {
            assert_eq!(input_variables.len(), 1);
            assert_eq!(input_variables[0].value.id_short.as_deref(), Some("Velocity"));
            assert_eq!(prop_value(&output_variables[0].value), ("xs:boolean", "true"));
            assert!(inoutput_variables.is_empty());
        }
        k => panic!("expected Operation, got {}", k.model_type()),
    }
}

#[test]
fn documentation_submodel_is_populated() {
    let pkg = sample_pkg();
    let sm = pkg.environment.submodel(SM_DOCS_ID).unwrap();
    let els = &sm.submodel_elements;
    let doc = find(els, "Document01");
    match &find(doc.children(), "DigitalFile_PDF").kind {
        ElementKind::File { content_type, value } => {
            assert_eq!(content_type, "application/pdf");
            assert_eq!(value.as_deref(), Some("/aasx/files/datasheet.pdf"));
        }
        k => panic!("expected File, got {}", k.model_type()),
    }
    match &find(els, "ConfigSnippet").kind {
        ElementKind::Blob { content_type, value } => {
            assert_eq!(content_type, "application/json");
            let decoded = BASE64.decode(value.as_deref().unwrap()).unwrap();
            assert_eq!(decoded, br#"{"axis":"ACME","stroke":200}"#);
        }
        k => panic!("expected Blob, got {}", k.model_type()),
    }
    match &find(els, "NameplateRef").kind {
        ElementKind::ReferenceElement { value } => assert_eq!(value.as_ref().unwrap().first_value(), Some(SM_NAMEPLATE_ID)),
        k => panic!("expected ReferenceElement, got {}", k.model_type()),
    }
    match &find(els, "DatasheetDescribesStroke").kind {
        ElementKind::RelationshipElement { first, second } => {
            assert_eq!(first.as_ref().unwrap().keys.len(), 3);
            assert_eq!(first.as_ref().unwrap().last_value(), Some("DigitalFile_PDF"));
            assert_eq!(second.as_ref().unwrap().last_value(), Some("StrokeLength"));
        }
        k => panic!("expected RelationshipElement, got {}", k.model_type()),
    }
}

#[test]
fn concept_descriptions_carry_iec61360_data() {
    let pkg = sample_pkg();
    let env = &pkg.environment;
    assert_eq!(env.concept_descriptions.len(), 8);

    let expect = [("MaxPayload", "kg"), ("OperatingPressure", "bar"), ("StrokeLength", "mm"), ("OperatingTemperature", "°C")];
    for (id_short, unit) in expect {
        let cd = env.concept_descriptions.iter().find(|c| c.id_short.as_deref() == Some(id_short)).unwrap();
        let ds = cd.iec61360().unwrap();
        assert_eq!(ds.unit.as_deref(), Some(unit), "{id_short}");
        assert_eq!(ds.data_type.as_deref(), Some("REAL_MEASURE"));
        assert_eq!(ds.preferred_name.len(), 2);
        assert!(!ds.definition[0].text.is_empty());
        assert_eq!(
            cd.embedded_data_specifications[0].data_specification.as_ref().unwrap().first_value(),
            Some("https://admin-shell.io/DataSpecificationTemplates/DataSpecificationIec61360/3/0")
        );
        assert!(cd.eclass_codes.is_empty());
    }
    let hublaenge = env.concept_descriptions.iter().find(|c| c.id_short.as_deref() == Some("StrokeLength")).unwrap();
    assert_eq!(hublaenge.iec61360().unwrap().preferred_name[1].text, "Hublänge");

    let serial = env.concept_description(IRDI_SERIAL_NUMBER).unwrap();
    assert_eq!(serial.eclass_codes, vec![IRDI_SERIAL_NUMBER.to_string()]);
    assert_eq!(serial.iec61360().unwrap().preferred_name[0].text, "Serial number");
    assert_eq!(serial.iec61360().unwrap().short_name[0].text, "SerialNumber");

    // every Technical Data property's semanticId resolves to a CD
    for el in &env.submodel(SM_TECHDATA_ID).unwrap().submodel_elements[..4] {
        let sem = el.semantic_id.as_ref().unwrap().first_value().unwrap();
        assert!(env.concept_description(sem).is_some(), "{sem}");
    }
}

#[test]
fn serialized_package_uses_v3_json_names() {
    let pkg = sample_pkg();
    let v = serde_json::to_value(&pkg).unwrap();
    assert_eq!(v["aasVersion"], "3.0");
    assert_eq!(v["environment"]["assetAdministrationShells"][0]["assetInformation"]["globalAssetId"], ASSET_ID);
    let first = &v["environment"]["submodels"][0]["submodelElements"][0];
    assert_eq!(first["modelType"], "MultiLanguageProperty");
    assert_eq!(first["idShort"], "ManufacturerName");
    assert_eq!(first["semanticId"]["keys"][0]["type"], "GlobalReference");
    assert_eq!(v["environment"]["conceptDescriptions"][4]["embeddedDataSpecifications"][0]["dataSpecificationContent"]["modelType"], "DataSpecificationIec61360");
}

// ---------------------------------------------------------------------------
// File extraction
// ---------------------------------------------------------------------------

#[test]
fn extracts_embedded_files_exactly() {
    let bytes = generate_sample_aasx();
    assert_eq!(read_file(&bytes, "aasx/files/motor.svg").unwrap(), sample_svg().into_bytes());
    assert_eq!(read_file(&bytes, "/aasx/files/datasheet.pdf").unwrap(), sample_pdf());
    // path variants used in the wild
    assert_eq!(read_file(&bytes, "/AASX/Files/Motor.SVG").unwrap(), sample_svg().into_bytes());
    assert_eq!(read_file(&bytes, "aasx\\files\\motor.svg").unwrap(), sample_svg().into_bytes());
    assert_eq!(read_file(&bytes, "/aasx/files/../files/./motor%2Esvg").unwrap(), sample_svg().into_bytes());
    // every File element in the sample points to an extractable part
    let pkg = read_aasx(&bytes).unwrap();
    fn walk(els: &[SubmodelElement], out: &mut Vec<String>) {
        for e in els {
            if let ElementKind::File { value: Some(v), .. } = &e.kind {
                out.push(v.clone());
            }
            walk(e.children(), out);
        }
    }
    let mut paths = Vec::new();
    for sm in &pkg.environment.submodels {
        walk(&sm.submodel_elements, &mut paths);
    }
    assert_eq!(paths.len(), 3);
    for p in paths {
        assert!(!read_file(&bytes, &p).unwrap().is_empty(), "{p}");
    }
}

#[test]
fn data_url_generation() {
    let bytes = generate_sample_aasx();
    let url = read_file_data_url(&bytes, "/aasx/files/motor.svg").unwrap();
    let payload = url.strip_prefix("data:image/svg+xml;base64,").expect("svg mime prefix");
    assert_eq!(BASE64.decode(payload).unwrap(), sample_svg().into_bytes());
    assert!(read_file_data_url(&bytes, "aasx/files/datasheet.pdf").unwrap().starts_with("data:application/pdf;base64,JVBERi0"));
    assert_eq!(file_content_type(&bytes, "aasx/aasx-origin").unwrap(), "text/plain");
}

#[test]
fn extraction_errors() {
    let bytes = generate_sample_aasx();
    assert_eq!(read_file(&bytes, "aasx/files/missing.step"), Err(AasxError::PartNotFound("aasx/files/missing.step".into())));
    assert!(matches!(read_file(&bytes, ""), Err(AasxError::PartNotFound(_))));
    assert!(matches!(read_file(&bytes, "aasx/files"), Err(AasxError::PartNotFound(_))));
    assert!(matches!(read_file(&bytes, "https://example.com/datasheet.pdf"), Err(AasxError::PartNotFound(_))));
    assert!(matches!(read_file(b"not a zip", "x"), Err(AasxError::InvalidPackage(_))));
}

// ---------------------------------------------------------------------------
// JSON export / round trip
// ---------------------------------------------------------------------------

#[test]
fn export_is_v3_json_and_round_trips() {
    let bytes = generate_sample_aasx();
    let json = export_environment_json(&bytes).unwrap();
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(v["assetAdministrationShells"][0]["modelType"], "AssetAdministrationShell");
    assert_eq!(v["submodels"][0]["modelType"], "Submodel");
    assert_eq!(v["conceptDescriptions"][0]["modelType"], "ConceptDescription");
    assert!(!json.contains("eclassCodes"), "non-standard fields are stripped");
    assert!(!json.contains("null"));
    assert!(!json.contains("[]"), "empty arrays are stripped");

    // JSON package → same environment as the XML package
    let json_pkg = package_with_env("aasx/env.aas.json", json.as_bytes(), &[]);
    let reparsed = read_aasx(&json_pkg).unwrap();
    assert_eq!(reparsed.spec_parts[0].format, "json");
    assert_eq!(reparsed.aas_version, "3.0");
    assert_eq!(reparsed.environment, read_aasx(&bytes).unwrap().environment);
}

#[test]
fn export_of_empty_environment_keeps_top_level_arrays() {
    let v = environment_to_v3_json(&Environment::default());
    assert_eq!(v, serde_json::json!({"assetAdministrationShells": [], "submodels": []}));
}

// ---------------------------------------------------------------------------
// AAS V2 inputs
// ---------------------------------------------------------------------------

const V2_XML: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<aas:aasenv xmlns:aas="http://www.admin-shell.io/aas/2/0" xmlns:IEC61360="http://www.admin-shell.io/IEC61360/2/0" xmlns:abac="http://www.admin-shell.io/aas/abac/2/0">
  <aas:assetAdministrationShells>
    <aas:assetAdministrationShell>
      <aas:idShort>Pump_AAS</aas:idShort>
      <aas:description><aas:langString lang="EN">Booster pump</aas:langString><aas:langString lang="DE">Druckerhöhungspumpe</aas:langString></aas:description>
      <aas:identification idType="IRI">urn:v2:aas:pump</aas:identification>
      <aas:assetRef><aas:keys><aas:key type="Asset" local="true" idType="IRI">urn:v2:asset:pump</aas:key></aas:keys></aas:assetRef>
      <aas:submodelRefs><aas:submodelRef><aas:keys><aas:key type="Submodel" local="true" idType="IRI">urn:v2:sm:tech</aas:key></aas:keys></aas:submodelRef></aas:submodelRefs>
    </aas:assetAdministrationShell>
  </aas:assetAdministrationShells>
  <aas:assets>
    <aas:asset><aas:idShort>Pump</aas:idShort><aas:identification idType="IRI">urn:v2:asset:pump</aas:identification><aas:kind>Type</aas:kind></aas:asset>
  </aas:assets>
  <aas:submodels>
    <aas:submodel>
      <aas:idShort>TechnicalData</aas:idShort>
      <aas:identification idType="IRI">urn:v2:sm:tech</aas:identification>
      <aas:kind>Instance</aas:kind>
      <aas:semanticId><aas:keys><aas:key type="GlobalReference" local="false" idType="IRI">urn:v2:sem:tech</aas:key></aas:keys></aas:semanticId>
      <aas:submodelElements>
        <aas:submodelElement><aas:property>
          <aas:idShort>MaxFlow</aas:idShort>
          <aas:semanticId><aas:keys><aas:key type="ConceptDescription" local="true" idType="IRDI">0173-1#02-AAA001#001</aas:key></aas:keys></aas:semanticId>
          <aas:valueType>double</aas:valueType><aas:value>12.5</aas:value>
        </aas:property></aas:submodelElement>
        <aas:submodelElement><aas:multiLanguageProperty>
          <aas:idShort>Label</aas:idShort>
          <aas:value><aas:langString lang="en">Pump &lt;A&gt;</aas:langString></aas:value>
        </aas:multiLanguageProperty></aas:submodelElement>
        <aas:submodelElement><aas:submodelElementCollection>
          <aas:idShort>Docs</aas:idShort><aas:ordered>false</aas:ordered>
          <aas:value>
            <aas:submodelElement><aas:file><aas:idShort>Manual</aas:idShort><aas:mimeType>application/pdf</aas:mimeType><aas:value>/aasx/manual.pdf</aas:value></aas:file></aas:submodelElement>
            <aas:submodelElement><aas:range><aas:idShort>Temp</aas:idShort><aas:valueType>int</aas:valueType><aas:min>-5</aas:min><aas:max>40</aas:max></aas:range></aas:submodelElement>
          </aas:value>
        </aas:submodelElementCollection></aas:submodelElement>
        <aas:submodelElement><aas:operation>
          <aas:idShort>Start</aas:idShort>
          <aas:inputVariable><aas:value><aas:submodelElement><aas:property><aas:idShort>Speed</aas:idShort><aas:valueType>int</aas:valueType></aas:property></aas:submodelElement></aas:value></aas:inputVariable>
        </aas:operation></aas:submodelElement>
        <aas:submodelElement><aas:entity>
          <aas:idShort>Motor</aas:idShort><aas:entityType>CoManagedEntity</aas:entityType>
          <aas:statements><aas:submodelElement><aas:property><aas:idShort>Power</aas:idShort><aas:valueType>string</aas:valueType><aas:value>5 kW</aas:value></aas:property></aas:submodelElement></aas:statements>
        </aas:entity></aas:submodelElement>
        <aas:submodelElement><aas:unknownThing><aas:idShort>X</aas:idShort></aas:unknownThing></aas:submodelElement>
      </aas:submodelElements>
    </aas:submodel>
  </aas:submodels>
  <aas:conceptDescriptions>
    <aas:conceptDescription>
      <aas:idShort>MaxFlow</aas:idShort>
      <aas:identification idType="IRDI">0173-1#02-AAA001#001</aas:identification>
      <aas:embeddedDataSpecification>
        <aas:dataSpecificationContent>
          <aas:dataSpecificationIEC61360>
            <IEC61360:preferredName><IEC61360:langString lang="EN">Max flow</IEC61360:langString></IEC61360:preferredName>
            <IEC61360:shortName><IEC61360:langString lang="EN">Q</IEC61360:langString></IEC61360:shortName>
            <IEC61360:unit>m³/h</IEC61360:unit>
            <IEC61360:dataType>REAL_MEASURE</IEC61360:dataType>
            <IEC61360:definition><IEC61360:langString lang="EN">Maximum volumetric flow</IEC61360:langString></IEC61360:definition>
          </aas:dataSpecificationIEC61360>
        </aas:dataSpecificationContent>
        <aas:dataSpecification><aas:keys><aas:key type="GlobalReference" local="false" idType="IRI">http://admin-shell.io/DataSpecificationTemplates/DataSpecificationIEC61360/2/0</aas:key></aas:keys></aas:dataSpecification>
      </aas:embeddedDataSpecification>
      <aas:isCaseOf><aas:keys><aas:key type="GlobalReference" local="false" idType="IRDI">0173-1#02-BBB002#003</aas:key></aas:keys></aas:isCaseOf>
    </aas:conceptDescription>
  </aas:conceptDescriptions>
</aas:aasenv>
"#;

#[test]
fn parses_v2_xml_environment() {
    // V2 packages typically use the www.admin-shell.io relationship namespace and .aas.xml names
    let bytes = package_with_env("aasx/pump/pump.aas.xml", V2_XML.as_bytes(), &[("aasx/manual.pdf", b"%PDF-1.4 x")]);
    let pkg = read_aasx(&bytes).unwrap();
    assert_eq!(pkg.aas_version, "2.0");
    let env = &pkg.environment;

    let aas = &env.asset_administration_shells[0];
    assert_eq!(aas.id, "urn:v2:aas:pump");
    assert_eq!(aas.description[1].text, "Druckerhöhungspumpe");
    assert_eq!(aas.asset_information.asset_kind, "Type", "kind resolved from V2 asset");
    assert_eq!(aas.asset_information.global_asset_id.as_deref(), Some("urn:v2:asset:pump"));
    assert_eq!(aas.submodels[0].ref_type, "ModelReference");
    assert_eq!(aas.submodels[0].first_value(), Some("urn:v2:sm:tech"));

    let sm = env.submodel("urn:v2:sm:tech").unwrap();
    assert_eq!(sm.semantic_id.as_ref().unwrap().ref_type, "ExternalReference");
    let els = &sm.submodel_elements;
    assert_eq!(els.len(), 5, "unknown element is skipped");
    assert!(pkg.warnings.iter().any(|w| w.contains("unknownThing")), "{:?}", pkg.warnings);
    assert_eq!(prop_value(find(els, "MaxFlow")), ("xs:double", "12.5"));
    match &find(els, "Label").kind {
        ElementKind::MultiLanguageProperty { value } => assert_eq!(value[0].text, "Pump <A>"),
        _ => panic!(),
    }
    let docs = find(els, "Docs");
    match &find(docs.children(), "Manual").kind {
        ElementKind::File { content_type, value } => {
            assert_eq!(content_type, "application/pdf");
            assert_eq!(read_file(&bytes, value.as_deref().unwrap()).unwrap(), b"%PDF-1.4 x");
        }
        _ => panic!(),
    }
    match &find(docs.children(), "Temp").kind {
        ElementKind::Range { value_type, min, max } => {
            assert_eq!((value_type.as_str(), min.as_deref(), max.as_deref()), ("xs:int", Some("-5"), Some("40")))
        }
        _ => panic!(),
    }
    match &find(els, "Start").kind {
        ElementKind::Operation { input_variables, .. } => assert_eq!(input_variables[0].value.id_short.as_deref(), Some("Speed")),
        _ => panic!(),
    }
    match &find(els, "Motor").kind {
        ElementKind::Entity { entity_type, statements, .. } => {
            assert_eq!(entity_type, "CoManagedEntity");
            assert_eq!(prop_value(&statements[0]).1, "5 kW");
        }
        _ => panic!(),
    }

    let cd = env.concept_description("0173-1#02-AAA001#001").unwrap();
    let ds = cd.iec61360().unwrap();
    assert_eq!(ds.preferred_name[0], LangString { language: "EN".into(), text: "Max flow".into() });
    assert_eq!(ds.short_name[0].text, "Q");
    assert_eq!(ds.unit.as_deref(), Some("m³/h"));
    assert_eq!(ds.data_type.as_deref(), Some("REAL_MEASURE"));
    assert_eq!(ds.definition[0].text, "Maximum volumetric flow");
    assert!(cd.embedded_data_specifications[0].data_specification.is_some());
    assert_eq!(cd.eclass_codes, vec!["0173-1#02-AAA001#001".to_string(), "0173-1#02-BBB002#003".to_string()]);
}

const V2_JSON: &str = r#"{
  "assetAdministrationShells": [{
    "idShort": "Valve_AAS",
    "identification": {"idType": "IRI", "id": "urn:v2j:aas:valve"},
    "modelType": {"name": "AssetAdministrationShell"},
    "description": [{"language": "en", "text": "Process valve"}],
    "asset": {"keys": [{"type": "Asset", "local": true, "value": "urn:v2j:asset:valve", "idType": "IRI"}]},
    "submodels": [{"keys": [{"type": "Submodel", "local": true, "value": "urn:v2j:sm:1", "idType": "IRI"}]}]
  }],
  "assets": [{"idShort": "Valve", "identification": {"idType": "IRI", "id": "urn:v2j:asset:valve"}, "kind": "Instance", "modelType": {"name": "Asset"}}],
  "submodels": [{
    "idShort": "Nameplate",
    "identification": {"idType": "IRI", "id": "urn:v2j:sm:1"},
    "modelType": {"name": "Submodel"},
    "semanticId": {"keys": [{"type": "GlobalReference", "local": false, "value": "urn:sem:np", "idType": "IRI"}]},
    "submodelElements": [
      {"modelType": {"name": "Property"}, "idShort": "Serial", "valueType": {"dataObjectType": {"name": "string"}}, "value": "V-001"},
      {"modelType": {"name": "Property"}, "idShort": "Year", "valueType": "int", "value": 2019},
      {"modelType": {"name": "MultiLanguageProperty"}, "idShort": "Name", "value": {"langString": [{"language": "de", "text": "Ventil"}]}},
      {"modelType": {"name": "SubmodelElementCollection"}, "idShort": "Files", "value": [
        {"modelType": {"name": "File"}, "idShort": "Pic", "mimeType": "image/png", "value": "/aasx/valve.png"},
        {"modelType": {"name": "Blob"}, "idShort": "Raw", "mimeType": "application/octet-stream", "value": "AAEC"}
      ]},
      {"modelType": {"name": "ReferenceElement"}, "idShort": "Ref", "value": {"keys": [{"type": "Submodel", "local": true, "value": "urn:v2j:sm:1", "idType": "IRI"}]}},
      {"modelType": {"name": "Operation"}, "idShort": "Open", "inputVariable": [{"value": {"modelType": {"name": "Property"}, "idShort": "Angle", "valueType": "double"}}]},
      {"idShort": "NoType"}
    ]
  }],
  "conceptDescriptions": [{
    "idShort": "Serial",
    "identification": {"idType": "IRDI", "id": "0173-1#02-AAM556#002"},
    "embeddedDataSpecifications": [{
      "dataSpecification": {"keys": [{"type": "GlobalReference", "value": "http://admin-shell.io/DataSpecificationTemplates/DataSpecificationIEC61360/2/0"}]},
      "dataSpecificationContent": {"preferredName": [{"language": "EN", "text": "Serial number"}], "unit": "", "dataType": "STRING"}
    }]
  }]
}"#;

#[test]
fn parses_v2_json_environment() {
    let bytes = package_with_env("aasx/valve.aas.json", V2_JSON.as_bytes(), &[("aasx/valve.png", b"\x89PNG")]);
    let pkg = read_aasx(&bytes).unwrap();
    assert_eq!(pkg.aas_version, "2.0");
    assert_eq!(pkg.spec_parts[0].format, "json");
    let env = &pkg.environment;
    let aas = &env.asset_administration_shells[0];
    assert_eq!(aas.id, "urn:v2j:aas:valve");
    assert_eq!(aas.asset_information.global_asset_id.as_deref(), Some("urn:v2j:asset:valve"));
    let els = &env.submodels[0].submodel_elements;
    assert_eq!(els.len(), 6);
    assert!(pkg.warnings.iter().any(|w| w.contains("without modelType")));
    assert_eq!(prop_value(find(els, "Serial")), ("xs:string", "V-001"));
    assert_eq!(prop_value(find(els, "Year")), ("xs:int", "2019"), "numeric JSON values are stringified");
    match &find(els, "Name").kind {
        ElementKind::MultiLanguageProperty { value } => assert_eq!(value[0].text, "Ventil"),
        _ => panic!(),
    }
    let files = find(els, "Files");
    match &find(files.children(), "Pic").kind {
        ElementKind::File { content_type, value } => {
            assert_eq!(content_type, "image/png");
            assert!(read_file_data_url(&bytes, value.as_deref().unwrap()).unwrap().starts_with("data:image/png;base64,"));
        }
        _ => panic!(),
    }
    match &find(els, "Open").kind {
        ElementKind::Operation { input_variables, .. } => assert_eq!(prop_value(&input_variables[0].value).0, "xs:double"),
        _ => panic!(),
    }
    let cd = &env.concept_descriptions[0];
    assert_eq!(cd.iec61360().unwrap().unit, None, "empty unit is treated as absent");
    assert_eq!(cd.eclass_codes, vec!["0173-1#02-AAM556#002".to_string()]);
}

// ---------------------------------------------------------------------------
// Package discovery edge cases
// ---------------------------------------------------------------------------

#[test]
fn falls_back_to_file_search_without_relationships() {
    let env = sample_environment_xml();
    let bytes = write_zip(&[("aasx/Acme/Acme.aas.xml", env.as_bytes()), ("aasx/files/readme.xml", b"<x/>")]);
    let pkg = read_aasx(&bytes).unwrap();
    assert_eq!(pkg.spec_parts[0].path, "aasx/Acme/Acme.aas.xml");
    assert!(pkg.origin_path.is_none());
    assert!(pkg.warnings.iter().any(|w| w.contains("[Content_Types].xml")));
    assert!(pkg.warnings.iter().any(|w| w.contains("file search")));
    assert_eq!(pkg.environment.submodels.len(), 3);
}

#[test]
fn falls_back_when_aas_spec_target_is_missing() {
    let env = sample_environment_xml();
    let bytes = package_with_env("aasx/elsewhere.xml", b"", &[]);
    // rebuild with spec target pointing at a non-existent part but env present under a .aas. name
    let mut zip = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
    let mut parts: Vec<(String, Vec<u8>)> = Vec::new();
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).unwrap();
        if f.name().unwrap() == "aasx/elsewhere.xml" {
            continue;
        }
        let mut buf = Vec::new();
        f.read_to_end(&mut buf).unwrap();
        parts.push((f.name().unwrap().into_owned(), buf));
    }
    parts.push(("aasx/real.aas.xml".into(), env.into_bytes()));
    let refs: Vec<(&str, &[u8])> = parts.iter().map(|(n, b)| (n.as_str(), b.as_slice())).collect();
    let pkg = read_aasx(&write_zip(&refs)).unwrap();
    assert_eq!(pkg.spec_parts[0].path, "aasx/real.aas.xml");
    assert!(pkg.warnings.iter().any(|w| w.contains("missing from the package")));
}

#[test]
fn rejects_non_zip_and_empty_input() {
    assert!(matches!(read_aasx(&[]), Err(AasxError::InvalidPackage(_))));
    assert!(matches!(read_aasx(b"<?xml version='1.0'?><environment/>"), Err(AasxError::InvalidPackage(_))));
    let mut truncated = generate_sample_aasx();
    truncated.truncate(truncated.len() / 2);
    assert!(read_aasx(&truncated).is_err(), "truncated archive (no central directory)");
}

#[test]
fn rejects_package_without_environment() {
    let bytes = write_zip(&[("[Content_Types].xml", RELS_CT), ("docs/readme.txt", b"hello")]);
    assert_eq!(read_aasx(&bytes).unwrap_err(), AasxError::NoEnvironment);
}

#[test]
fn malformed_environment_xml_is_reported() {
    for bad in [
        &b"<environment xmlns=\"https://admin-shell.io/aas/3/0\"><submodels><submodel>"[..],
        b"<environment><submodels></environment>",
        b"",
        b"<html><body/></html>",
        b"<a/><b/>",
    ] {
        let bytes = package_with_env("aasx/env.aas.xml", bad, &[]);
        match read_aasx(&bytes) {
            Err(AasxError::Xml(msg)) => assert!(!msg.is_empty()),
            other => panic!("expected Xml error for {:?}, got {other:?}", String::from_utf8_lossy(bad)),
        }
    }
}

#[test]
fn malformed_environment_json_is_reported() {
    for bad in [&b"{\"submodels\": [ {"[..], b"[1,2,3]", b"{\"foo\": 1}", b"null"] {
        let bytes = package_with_env("aasx/env.aas.json", bad, &[]);
        assert!(matches!(read_aasx(&bytes), Err(AasxError::Json(_))), "{:?}", String::from_utf8_lossy(bad));
    }
}

#[test]
fn deeply_nested_input_is_rejected_not_crashing() {
    let deep_xml = format!("<environment>{}{}</environment>", "<a>".repeat(5000), "</a>".repeat(5000));
    let bytes = package_with_env("aasx/env.aas.xml", deep_xml.as_bytes(), &[]);
    assert!(matches!(read_aasx(&bytes), Err(AasxError::Xml(m)) if m.contains("nesting")));

    let deep_json = format!("{{\"submodels\":{}{}}}", "[".repeat(5000), "]".repeat(5000));
    let bytes = package_with_env("aasx/env.aas.json", deep_json.as_bytes(), &[]);
    assert!(matches!(read_aasx(&bytes), Err(AasxError::Json(_))));
}

#[test]
fn tolerates_bom_missing_ids_and_bad_rels() {
    let mut env = vec![0xEF, 0xBB, 0xBF];
    env.extend_from_slice(
        br#"<environment xmlns="https://admin-shell.io/aas/3/0"><submodels><submodel><idShort>NoId</idShort></submodel><submodel><id>urn:ok</id></submodel></submodels></environment>"#,
    );
    let bytes = package_with_env("aasx/env.aas.xml", &env, &[("aasx/_rels/env.aas.xml.rels", b"<not-rels/>")]);
    let pkg = read_aasx(&bytes).unwrap();
    assert_eq!(pkg.environment.submodels.len(), 1);
    assert_eq!(pkg.environment.submodels[0].id, "urn:ok");
    assert!(pkg.warnings.iter().any(|w| w.contains("without id")));
    assert!(pkg.warnings.iter().any(|w| w.contains("malformed relationships")));
}

#[test]
fn merges_multiple_spec_parts_and_skips_broken_ones() {
    let a = br#"<environment xmlns="https://admin-shell.io/aas/3/0"><submodels><submodel><id>urn:a</id></submodel></submodels></environment>"#;
    let b = br#"{"submodels": [{"id": "urn:b", "modelType": "Submodel"}, {"id": "urn:a", "modelType": "Submodel"}]}"#;
    let root = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Type="http://admin-shell.io/aasx/relationships/aasx-origin" Target="aasx/aasx-origin" Id="R1"/></Relationships>"#;
    let origin = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
        <Relationship Type="http://admin-shell.io/aasx/relationships/aas-spec" Target="a.aas.xml" Id="R2"/>
        <Relationship Type="http://admin-shell.io/aasx/relationships/aas-spec" Target="/aasx/b.aas.json" Id="R3"/>
        <Relationship Type="http://admin-shell.io/aasx/relationships/aas-spec" Target="/aasx/c.aas.xml" Id="R4"/>
      </Relationships>"#;
    let bytes = write_zip(&[
        ("_rels/.rels", root.as_bytes()),
        ("aasx/aasx-origin", b""),
        ("aasx/_rels/aasx-origin.rels", origin.as_bytes()),
        ("aasx/a.aas.xml", a),
        ("aasx/b.aas.json", b),
        ("aasx/c.aas.xml", b"<broken"),
    ]);
    let pkg = read_aasx(&bytes).unwrap();
    assert_eq!(pkg.spec_parts.len(), 2);
    let ids: Vec<&str> = pkg.environment.submodels.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, vec!["urn:a", "urn:b"], "duplicate ids are merged");
    assert!(pkg.warnings.iter().any(|w| w.starts_with("aasx/c.aas.xml:")));
}

#[test]
fn opc_path_helpers() {
    use crate::opc::*;
    assert_eq!(normalize_part_name("/aasx/files/My%20Datasheet.pdf"), "aasx/files/My Datasheet.pdf");
    assert_eq!(normalize_part_name("aasx/./a/../b.xml#frag"), "aasx/b.xml");
    assert_eq!(normalize_part_name("%zz/100%"), "%zz/100%", "invalid escapes are kept");
    assert_eq!(rels_path_for(""), "_rels/.rels");
    assert_eq!(rels_path_for("/aasx/aasx-origin"), "aasx/_rels/aasx-origin.rels");
    assert_eq!(resolve_target("aasx/aasx-origin", "env.xml"), "aasx/env.xml");
    assert_eq!(resolve_target("aasx/aasx-origin", "../env.xml"), "env.xml");
    assert_eq!(resolve_target("", "aasx/aasx-origin"), "aasx/aasx-origin");
    assert!(is_external_uri("https://x.y/z"));
    assert!(!is_external_uri("/aasx/files/a.pdf"));
    assert!(!is_external_uri("C:\\x"), "single-letter drive is not a scheme");
    assert_eq!(guess_content_type("x.STEP"), Some("application/step"));
    assert_eq!(normalize_value_type("dateTime"), "xs:dateTime");
    assert_eq!(normalize_value_type("xs:int"), "xs:int");
}

#[test]
fn iec63278_administration_specific_asset_ids_and_qualifiers_xml() {
    let xml = br#"<?xml version="1.0" encoding="utf-8"?>
<environment xmlns="https://admin-shell.io/aas/3/0">
  <assetAdministrationShells>
    <assetAdministrationShell>
      <id>urn:example:shell:with-admin</id>
      <idShort>AdminShell</idShort>
      <administration>
        <version>2</version>
        <revision>1</revision>
      </administration>
      <assetInformation>
        <assetKind>Instance</assetKind>
        <globalAssetId>urn:example:asset:001</globalAssetId>
        <specificAssetIds>
          <specificAssetId>
            <name>serialNumber</name>
            <value>SN-9988-INDUSTRIAL</value>
          </specificAssetId>
        </specificAssetIds>
      </assetInformation>
      <submodels>
        <reference>
          <type>ModelReference</type>
          <keys><key><type>Submodel</type><value>urn:example:sm:qualified</value></key></keys>
        </reference>
      </submodels>
    </assetAdministrationShell>
  </assetAdministrationShells>
  <submodels>
    <submodel>
      <id>urn:example:sm:qualified</id>
      <idShort>QualifiedSM</idShort>
      <administration>
        <version>1</version>
        <revision>0</revision>
      </administration>
      <qualifiers>
        <qualifier>
          <type>LifeCycleState</type>
          <valueType>xs:string</valueType>
          <value>Released</value>
        </qualifier>
      </qualifiers>
      <submodelElements>
        <property>
          <idShort>Speed</idShort>
          <valueType>xs:int</valueType>
          <value>1500</value>
          <qualifiers>
            <qualifier>
              <type>OperationalLimit</type>
              <value>MaxRPM</value>
            </qualifier>
          </qualifiers>
        </property>
      </submodelElements>
    </submodel>
  </submodels>
</environment>"#;

    let bytes = package_with_env("aasx/aasenv.aas.xml", xml, &[]);
    let pkg = read_aasx(&bytes).expect("valid industrial AAS package");
    let shell = &pkg.environment.asset_administration_shells[0];
    let admin = shell.administration.as_ref().expect("shell administration present");
    assert_eq!(admin.version.as_deref(), Some("2"));
    assert_eq!(admin.revision.as_deref(), Some("1"));

    let specific_ids = &shell.asset_information.specific_asset_ids;
    assert_eq!(specific_ids.len(), 1);
    assert_eq!(specific_ids[0].name, "serialNumber");
    assert_eq!(specific_ids[0].value, "SN-9988-INDUSTRIAL");

    let sm = &pkg.environment.submodels[0];
    let sm_admin = sm.administration.as_ref().expect("sm administration present");
    assert_eq!(sm_admin.version.as_deref(), Some("1"));
    assert_eq!(sm_admin.revision.as_deref(), Some("0"));
    assert_eq!(sm.qualifiers.len(), 1);
    assert_eq!(sm.qualifiers[0].qualifier_type, "LifeCycleState");
    assert_eq!(sm.qualifiers[0].value.as_deref(), Some("Released"));

    let prop = &sm.submodel_elements[0];
    assert_eq!(prop.qualifiers.len(), 1);
    assert_eq!(prop.qualifiers[0].qualifier_type, "OperationalLimit");
    assert_eq!(prop.qualifiers[0].value.as_deref(), Some("MaxRPM"));
}

#[test]
fn iec63278_administration_specific_asset_ids_and_qualifiers_json() {
    let json = br#"{
  "assetAdministrationShells": [
    {
      "id": "urn:example:shell:json",
      "idShort": "JsonShell",
      "administration": {
        "version": "3",
        "revision": "4"
      },
      "assetInformation": {
        "assetKind": "Instance",
        "globalAssetId": "urn:example:asset:json001",
        "specificAssetIds": [
          {
            "name": "partNumber",
            "value": "PN-7766-DE"
          }
        ]
      },
      "submodels": []
    }
  ],
  "submodels": [
    {
      "id": "urn:example:sm:json",
      "idShort": "JsonSM",
      "administration": {
        "version": "1",
        "revision": "2"
      },
      "qualifiers": [
        {
          "type": "SafetyClass",
          "value": "SIL2"
        }
      ],
      "submodelElements": [
        {
          "modelType": "Property",
          "idShort": "Pressure",
          "valueType": "xs:double",
          "value": "10.5",
          "qualifiers": [
            {
              "type": "Tolerance",
              "value": "+/-0.5"
            }
          ]
        }
      ]
    }
  ]
}"#;

    let bytes = package_with_env("aasx/aasenv.aas.json", json, &[]);
    let pkg = read_aasx(&bytes).expect("valid industrial AAS JSON package");
    let shell = &pkg.environment.asset_administration_shells[0];
    let admin = shell.administration.as_ref().unwrap();
    assert_eq!(admin.version.as_deref(), Some("3"));
    assert_eq!(admin.revision.as_deref(), Some("4"));
    assert_eq!(shell.asset_information.specific_asset_ids[0].name, "partNumber");
    assert_eq!(shell.asset_information.specific_asset_ids[0].value, "PN-7766-DE");

    let sm = &pkg.environment.submodels[0];
    assert_eq!(sm.administration.as_ref().unwrap().version.as_deref(), Some("1"));
    assert_eq!(sm.qualifiers[0].qualifier_type, "SafetyClass");
    assert_eq!(sm.qualifiers[0].value.as_deref(), Some("SIL2"));
    assert_eq!(sm.submodel_elements[0].qualifiers[0].qualifier_type, "Tolerance");
}

