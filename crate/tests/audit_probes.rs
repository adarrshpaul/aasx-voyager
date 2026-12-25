//! Adversarial audit probes. Each probe prints its observation; none assert,
//! so one run reports every result.

use aasx_viewer_wasm::*;
use std::io::Write;

fn zip(parts: &[(&str, &[u8])]) -> Vec<u8> {
    let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (n, b) in parts {
        w.start_file(*n, zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated)).unwrap();
        w.write_all(b).unwrap();
    }
    w.finish().unwrap().into_inner()
}

fn env_pkg(name: &str, env: &[u8]) -> Vec<u8> {
    zip(&[(name, env)])
}

const HDR: &str = "@prefix : <urn:samm:x:1.0.0#> .\n@prefix samm: <urn:samm:org.eclipse.esmf.samm:meta-model:2.1.0#> .\n@prefix samm-c: <urn:samm:org.eclipse.esmf.samm:characteristic:2.1.0#> .\n@prefix xsd: <http://www.w3.org/2001/XMLSchema#> .\n";

#[test]
fn p01_samm_escapes_and_lang() {
    let ttl = format!("{HDR}:A a samm:Aspect ; samm:preferredName \"Bewegung\"@de ; samm:description \"line1\\nline2 \\\"q\\\" caf\\u00e9\"@en ; samm:properties ( :p ) .\n:p a samm:Property ; samm:characteristic :C .\n:C a samm-c:Measurement ; samm:dataType xsd:float .\n");
    let pkg = read_aasx(&samm::generate_aasx_from_samm_ttl(&ttl).unwrap()).unwrap();
    let sm = &pkg.environment.submodels[0];
    println!("P01 description = {:?}", sm.description);
    let raw = String::from_utf8(read_file(&samm::generate_aasx_from_samm_ttl(&ttl).unwrap(), "docProps/core.xml").unwrap()).unwrap();
    println!("P01 core title line = {:?}", raw.lines().find(|l| l.contains("dc:title")));
}

#[test]
fn p02_samm_shared_property_duplicate_cd() {
    let ttl = format!("{HDR}:A a samm:Aspect ; samm:properties ( :e1 :e2 ) .\n:e1 a samm:Property ; samm:characteristic :E1C .\n:e2 a samm:Property ; samm:characteristic :E2C .\n:E1C a samm-c:SingleEntity ; samm:dataType :E1 .\n:E2C a samm-c:SingleEntity ; samm:dataType :E2 .\n:E1 a samm:Entity ; samm:properties ( :shared ) .\n:E2 a samm:Entity ; samm:properties ( :shared ) .\n:shared a samm:Property ; samm:characteristic :SC .\n:SC a samm-c:Measurement ; samm:dataType xsd:int .\n");
    let raw_aasx = samm::generate_aasx_from_samm_ttl(&ttl).unwrap();
    let raw_xml = String::from_utf8(read_file(&raw_aasx, "aasx/aasenv-root.aas.xml").unwrap()).unwrap();
    println!("P02 raw XML <aas:conceptDescription> count = {}", raw_xml.matches("<aas:conceptDescription>").count());
    let pkg = read_aasx(&raw_aasx).unwrap();
    let ids: Vec<_> = pkg.environment.concept_descriptions.iter().map(|c| c.id.clone()).collect();
    let mut d = ids.clone();
    d.sort();
    d.dedup();
    println!("P02 CD ids = {} unique = {} {:?} sm={:?}", ids.len(), d.len(), ids, pkg.environment.submodels[0].submodel_elements.iter().map(|e| (&e.id_short, e.children().len())).collect::<Vec<_>>());
}

#[test]
fn p03_samm_semantic_reference_shape() {
    let ttl = super_ttl();
    let pkg = read_aasx(&samm::generate_aasx_from_samm_ttl(&ttl).unwrap()).unwrap();
    let sm = &pkg.environment.submodels[0];
    println!("P03 submodel kind={:?} semanticId={:?}", sm.kind, sm.semantic_id);
    println!("P03 first SME semanticId={:?}", sm.submodel_elements[0].semantic_id);
    println!("P03 first SME = {:?}", sm.submodel_elements[0].kind);
}

fn super_ttl() -> String {
    format!("{HDR}:A a samm:Aspect ; samm:properties ( :p :q ) .\n:p a samm:Property ; samm:characteristic :C .\n:C a samm-c:Measurement ; samm:dataType xsd:long .\n:q a samm:Property ; samm:characteristic :D .\n:D a samm-c:Measurement ; samm:dataType xsd:dateTime ; samm-c:unit unit:newton .\n")
}

#[test]
fn p04_samm_triple_quoted_and_numeric() {
    let ttl = format!("{HDR}:A a samm:Aspect ; samm:description \"\"\"multi\nline\"\"\"@en ; samm:properties ( :p ) .\n:p a samm:Property ; samm:characteristic :C ; samm:exampleValue 42.5 .\n:C a samm-c:Measurement ; samm:dataType xsd:float .\n");
    match samm::generate_aasx_from_samm_ttl(&ttl) {
        Ok(b) => {
            let pkg = read_aasx(&b).unwrap();
            let sm = &pkg.environment.submodels[0];
            println!("P04 desc={:?} elems={:?}", sm.description, sm.submodel_elements.iter().map(|e| (&e.id_short, &e.kind)).collect::<Vec<_>>());
        }
        Err(e) => println!("P04 error {e}"),
    }
}

#[test]
fn p05_xml_v31_and_v32_namespace_versions() {
    let x31 = br#"<environment xmlns="https://admin-shell.io/aas/3/1"><submodels><submodel><id>urn:a</id></submodel></submodels></environment>"#;
    let pkg31 = read_aasx(&env_pkg("aasx/e31.aas.xml", x31)).unwrap();
    assert_eq!(pkg31.aas_version, "3.1");

    let x32 = br#"<environment xmlns="https://admin-shell.io/aas/3/2"><submodels><submodel><id>urn:b</id></submodel></submodels></environment>"#;
    let pkg32 = read_aasx(&env_pkg("aasx/e32.aas.xml", x32)).unwrap();
    assert_eq!(pkg32.aas_version, "3.2");

    let x_none = br#"<environment><submodels><submodel><id>urn:c</id></submodel></submodels></environment>"#;
    let pkg_none = read_aasx(&env_pkg("aasx/enone.aas.xml", x_none)).unwrap();
    assert_eq!(pkg_none.aas_version, "");
}

#[test]
fn p06_deep_xml_export_reimport() {
    let n = 70;
    let mut s = String::from(r#"<environment xmlns="https://admin-shell.io/aas/3/0"><submodels><submodel><id>urn:d</id><submodelElements>"#);
    for i in 0..n {
        s.push_str(&format!("<submodelElementCollection><idShort>c{i}</idShort><value>"));
    }
    s.push_str("<property><idShort>leaf</idShort><valueType>xs:string</valueType><value>x</value></property>");
    for _ in 0..n {
        s.push_str("</value></submodelElementCollection>");
    }
    s.push_str("</submodelElements></submodel></submodels></environment>");
    let bytes = env_pkg("aasx/e.aas.xml", s.as_bytes());
    let ok = read_aasx(&bytes).is_ok();
    let json = export_environment_json(&bytes).unwrap();
    let re = read_aasx(&env_pkg("aasx/e.aas.json", json.as_bytes()));
    println!("P06 XML depth {n} SMCs parsed={ok}; exported JSON re-import = {:?}", re.map(|_| "ok"));
}

#[test]
fn p07_xml_text_handling() {
    let x = "<environment xmlns=\"https://admin-shell.io/aas/3/0\"><submodels><submodel><id>urn:t</id><submodelElements>\
<property><idShort>ws</idShort><valueType>xs:string</valueType><value>  padded  </value></property>\
<property><idShort>cm</idShort><valueType>xs:string</valueType><value>a <!-- c --> b</value></property>\
<property><idShort>ent</idShort><valueType>xs:string</valueType><value>caf&#233; &#x2103; &amp;</value></property>\
<property><idShort>cdata</idShort><valueType>xs:string</valueType><value><![CDATA[<raw>]]></value></property>\
</submodelElements></submodel></submodels></environment>";
    let pkg = read_aasx(&env_pkg("aasx/e.aas.xml", x.as_bytes())).unwrap();
    for e in &pkg.environment.submodels[0].submodel_elements {
        if let ElementKind::Property { value, .. } = &e.kind {
            println!("P07 {:?} -> {:?}", e.id_short, value);
        }
    }
}

#[test]
fn p08_export_schema_required_fields() {
    let x = br#"<environment xmlns="https://admin-shell.io/aas/3/0"><submodels><submodel><id>urn:r</id><submodelElements><property><idShort>noVt</idShort></property><entity><idShort>noEt</idShort></entity></submodelElements></submodel></submodels></environment>"#;
    let json = export_environment_json(&env_pkg("aasx/e.aas.xml", x)).unwrap();
    println!("P08 export contains empty valueType: {}", json.contains("\"valueType\": \"\""));
    println!("P08 export contains empty entityType: {}", json.contains("\"entityType\": \"\""));
}

#[test]
fn p09_zip_name_with_hash() {
    let env = br#"<environment xmlns="https://admin-shell.io/aas/3/0"><submodels><submodel><id>urn:h</id></submodel></submodels></environment>"#;
    let bytes = zip(&[("aasx/e.aas.xml", env), ("aasx/files/C#1.pdf", b"%PDF"), ("aasx/files/C#2.pdf", b"%PDF2")]);
    let pkg = read_aasx(&bytes).unwrap();
    println!("P09 files = {:?}", pkg.files.iter().map(|f| f.path.clone()).collect::<Vec<_>>());
    println!("P09 read C%232.pdf = {:?}", read_file(&bytes, "aasx/files/C%232.pdf").map(|b| b.len()));
}

#[test]
fn p10_signature_detection_only() {
    let env = br#"<environment xmlns="https://admin-shell.io/aas/3/0"><submodels><submodel><id>urn:s</id></submodel></submodels></environment>"#;
    let root = br#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Type="http://schemas.openxmlformats.org/package/2006/relationships/digital-signature/origin" Target="/package/services/digital-signature/origin.psdsor" Id="S"/></Relationships>"#;
    let bytes = zip(&[("_rels/.rels", root), ("aasx/e.aas.xml", env), ("package/services/digital-signature/origin.psdsor", b"")]);
    let pkg = read_aasx(&bytes).unwrap();
    println!("P10 empty origin, no signature parts -> is_signed={} parts={:?}", pkg.security.is_signed, pkg.security.signature_parts);
}

#[test]
fn p11_samm_self_referential_entity() {
    let ttl = format!("{HDR}:A a samm:Aspect ; samm:properties ( :node ) .\n:node a samm:Property ; samm:characteristic :NC .\n:NC a samm-c:SingleEntity ; samm:dataType :Node .\n:Node a samm:Entity ; samm:properties ( :child ) .\n:child a samm:Property ; samm:characteristic :NC .\n");
    let r = samm::generate_aasx_from_samm_ttl(&ttl);
    println!("P11 self-referential entity -> {:?}", r.map(|b| b.len()));
}
