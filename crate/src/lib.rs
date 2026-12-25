//! Client-side AASX (Asset Administration Shell package) reader for WebAssembly.
//!
//! * OPC/ZIP package handling (`_rels`, `[Content_Types].xml`, origin → spec → suppl)
//! * AAS V2.0.x and V3.0 environments, XML and JSON
//! * Embedded file extraction (raw bytes or Base64 data URL)
//! * V3 JSON export and a built-in demo package generator

pub mod model;
pub mod opc;
pub mod parse_json;
pub mod parse_xml;
pub mod sample;
pub mod samm;
pub mod xmldom;

#[cfg(test)]
mod tests;

use std::fmt;

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine as _;
use serde::Serialize;
use serde_json::Value;
use wasm_bindgen::prelude::*;

pub use model::*;
pub use opc::{ContentTypes, CoreProperties, PackageFile, PackageSecurity, Relationship};
pub use sample::generate_sample_aasx;

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum AasxError {
    InvalidPackage(String),
    PartNotFound(String),
    NoEnvironment,
    Xml(String),
    Json(String),
}

impl fmt::Display for AasxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AasxError::InvalidPackage(m) => write!(f, "invalid AASX package: {m}"),
            AasxError::PartNotFound(p) => write!(f, "file not found in package: {p}"),
            AasxError::NoEnvironment => write!(f, "no AAS environment (aas-spec part) found in package"),
            AasxError::Xml(m) => write!(f, "invalid AAS XML: {m}"),
            AasxError::Json(m) => write!(f, "invalid AAS JSON: {m}"),
        }
    }
}

impl std::error::Error for AasxError {}

impl From<AasxError> for JsValue {
    fn from(e: AasxError) -> JsValue {
        js_sys_error(&e.to_string())
    }
}

fn js_sys_error(msg: &str) -> JsValue {
    JsError::new(msg).into()
}

// ---------------------------------------------------------------------------
// Package model
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpecPart {
    pub path: String,
    /// `xml` or `json`
    pub format: String,
    /// `3.0` or `2.0`
    pub aas_version: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AasxPackage {
    /// Version of the first spec part (`3.0` / `2.0`).
    pub aas_version: String,
    pub origin_path: Option<String>,
    pub spec_parts: Vec<SpecPart>,
    /// Package thumbnail from the root `metadata/thumbnail` relationship.
    pub thumbnail_path: Option<String>,
    /// Dublin Core package properties from `metadata/core-properties` relationship (IDTA-01005 v3.2).
    pub core_properties: Option<CoreProperties>,
    /// Package digital signatures and security status (IDTA-01005 v3.2).
    pub security: PackageSecurity,
    pub supplementary_files: Vec<String>,
    pub files: Vec<PackageFile>,
    pub relationships: Vec<Relationship>,
    pub content_types: ContentTypes,
    pub environment: Environment,
    pub warnings: Vec<String>,
}

fn load_rels(pkg: &mut opc::OpcPackage, source: &str, warnings: &mut Vec<String>) -> Vec<Relationship> {
    let path = opc::rels_path_for(source);
    match pkg.read_optional(&path) {
        Ok(Some(bytes)) => opc::parse_relationships(source, &bytes).unwrap_or_else(|e| {
            warnings.push(format!("ignored malformed relationships part '{path}': {e}"));
            Vec::new()
        }),
        Ok(None) => Vec::new(),
        Err(e) => {
            warnings.push(format!("cannot read '{path}': {e}"));
            Vec::new()
        }
    }
}

fn detect_format(path: &str, bytes: &[u8]) -> &'static str {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".json") {
        return "json";
    }
    if lower.ends_with(".xml") {
        return "xml";
    }
    match xmldom::strip_bom(bytes).iter().find(|b| !b.is_ascii_whitespace()) {
        Some(b'{') => "json",
        _ => "xml",
    }
}

/// Fallback when no `aas-spec` relationship exists: look for environment files.
fn discover_spec_parts(pkg: &opc::OpcPackage) -> Vec<String> {
    let candidates: Vec<String> = pkg
        .part_names()
        .filter(|n| {
            let l = n.to_ascii_lowercase();
            (l.ends_with(".xml") || l.ends_with(".json"))
                && !l.contains("_rels/")
                && l != "[content_types].xml"
        })
        .map(String::from)
        .collect();
    let in_aasx = |n: &String| n.to_ascii_lowercase().starts_with("aasx/");
    let marked = |n: &String| n.to_ascii_lowercase().contains(".aas.");

    let preferred: Vec<String> = candidates.iter().filter(|n| in_aasx(n) && marked(n)).cloned().collect();
    if !preferred.is_empty() {
        return preferred;
    }
    let any_marked: Vec<String> = candidates.iter().filter(|n| marked(n)).cloned().collect();
    if !any_marked.is_empty() {
        return any_marked;
    }
    // Last resort: any XML/JSON directly under aasx/ (but not under aasx/files etc.)
    candidates
        .into_iter()
        .filter(|n| in_aasx(n) && n.matches('/').count() <= 2)
        .collect()
}

/// Parse a complete AASX package from memory.
pub fn read_aasx(data: &[u8]) -> Result<AasxPackage, AasxError> {
    let mut pkg = opc::OpcPackage::open(data)?;
    let mut warnings = Vec::new();

    let content_types = match pkg.read_optional("[Content_Types].xml")? {
        Some(b) => opc::parse_content_types(&b).unwrap_or_else(|e| {
            warnings.push(format!("ignored malformed [Content_Types].xml: {e}"));
            ContentTypes::default()
        }),
        None => {
            warnings.push("package has no [Content_Types].xml".into());
            ContentTypes::default()
        }
    };

    let mut relationships = load_rels(&mut pkg, "", &mut warnings);

    let origin_path = relationships
        .iter()
        .find(|r| r.rel_type.ends_with(opc::REL_AASX_ORIGIN) && !r.external)
        .map(|r| r.target.clone());
    let thumbnail_path = relationships
        .iter()
        .find(|r| r.rel_type.ends_with(opc::REL_THUMBNAIL) && !r.external)
        .and_then(|r| pkg.canonical_name(&r.target));
    let core_properties_path = relationships
        .iter()
        .find(|r| r.rel_type.ends_with(opc::REL_CORE_PROPERTIES) && !r.external)
        .and_then(|r| pkg.canonical_name(&r.target));
    let core_properties = if let Some(ref path) = core_properties_path {
        match pkg.read_part(path) {
            Ok(bytes) => match opc::parse_core_properties(&bytes) {
                Ok(cp) => Some(cp),
                Err(e) => {
                    warnings.push(format!("failed to parse core properties at '{path}': {e}"));
                    None
                }
            },
            Err(e) => {
                warnings.push(format!("cannot read core properties part '{path}': {e}"));
                None
            }
        }
    } else {
        None
    };

    let signature_origin_path = relationships
        .iter()
        .find(|r| r.rel_type.ends_with(opc::REL_DIGITAL_SIGNATURE_ORIGIN) && !r.external)
        .and_then(|r| pkg.canonical_name(&r.target));
    let mut signature_parts = Vec::new();
    if let Some(ref orig) = signature_origin_path {
        let sig_rels = load_rels(&mut pkg, orig, &mut warnings);
        for r in sig_rels.iter().filter(|r| r.rel_type.ends_with(opc::REL_DIGITAL_SIGNATURE) && !r.external) {
            if let Some(p) = pkg.canonical_name(&r.target) {
                if !signature_parts.contains(&p) {
                    signature_parts.push(p);
                }
            }
        }
        relationships.extend(sig_rels);
    }
    let security = PackageSecurity {
        is_signed: signature_origin_path.is_some() || !signature_parts.is_empty(),
        signature_origin_path,
        signature_parts,
    };

    let mut spec_paths: Vec<String> = Vec::new();
    if let Some(origin) = &origin_path {
        let origin_rels = load_rels(&mut pkg, origin, &mut warnings);
        for r in origin_rels.iter().filter(|r| r.rel_type.ends_with(opc::REL_AAS_SPEC) && !r.external) {
            match pkg.canonical_name(&r.target) {
                Some(n) if !spec_paths.contains(&n) => spec_paths.push(n),
                Some(_) => {}
                None => warnings.push(format!("aas-spec target '{}' is missing from the package", r.target)),
            }
        }
        relationships.extend(origin_rels);
    } else {
        warnings.push("no aasx-origin relationship in _rels/.rels".into());
    }

    if spec_paths.is_empty() {
        spec_paths = discover_spec_parts(&pkg);
        if !spec_paths.is_empty() {
            warnings.push(format!("environment located by file search: {}", spec_paths.join(", ")));
        }
    }
    if spec_paths.is_empty() {
        return Err(AasxError::NoEnvironment);
    }

    let mut environment = Environment::default();
    let mut spec_parts = Vec::new();
    let mut supplementary_files: Vec<String> = Vec::new();
    let mut first_error = None;

    for path in &spec_paths {
        let spec_rels = load_rels(&mut pkg, path, &mut warnings);
        for r in spec_rels.iter().filter(|r| r.rel_type.ends_with(opc::REL_AAS_SUPPL) && !r.external) {
            let name = pkg.canonical_name(&r.target).unwrap_or_else(|| {
                warnings.push(format!("supplementary file '{}' is missing from the package", r.target));
                r.target.clone()
            });
            if !supplementary_files.contains(&name) {
                supplementary_files.push(name);
            }
        }
        relationships.extend(spec_rels);

        let bytes = pkg.read_part(path)?;
        let format = detect_format(path, &bytes);
        let parsed = if format == "json" {
            parse_json::parse_environment(&bytes).map(|j| (j.environment, j.aas_version, j.warnings))
        } else {
            parse_xml::parse_environment(&bytes).map(|x| (x.environment, x.aas_version, x.warnings))
        };
        match parsed {
            Ok((env, aas_version, w)) => {
                warnings.extend(w.into_iter().map(|m| format!("{path}: {m}")));
                environment.merge(env);
                spec_parts.push(SpecPart { path: path.clone(), format: format.into(), aas_version });
            }
            Err(e) => {
                warnings.push(format!("{path}: {e}"));
                first_error.get_or_insert(e);
            }
        }
    }

    if spec_parts.is_empty() {
        return Err(first_error.unwrap_or(AasxError::NoEnvironment));
    }

    let files = pkg.files(&content_types);
    Ok(AasxPackage {
        aas_version: spec_parts[0].aas_version.clone(),
        origin_path,
        spec_parts,
        thumbnail_path,
        core_properties,
        security,
        supplementary_files,
        files,
        relationships,
        content_types,
        environment,
        warnings,
    })
}

/// Raw bytes of any part, addressed by package path (`/aasx/files/x.pdf`,
/// `aasx/files/x.pdf`, percent-encoded or not; case-insensitive fallback).
pub fn read_file(data: &[u8], path: &str) -> Result<Vec<u8>, AasxError> {
    if opc::is_external_uri(path) {
        return Err(AasxError::PartNotFound(format!("{path} (external URI, not part of the package)")));
    }
    opc::OpcPackage::open(data)?.read_part(path)
}

/// Content type used for an embedded file.
pub fn file_content_type(data: &[u8], path: &str) -> Result<String, AasxError> {
    let mut pkg = opc::OpcPackage::open(data)?;
    let ct = match pkg.read_optional("[Content_Types].xml")? {
        Some(b) => opc::parse_content_types(&b).unwrap_or_default(),
        None => ContentTypes::default(),
    };
    Ok(opc::content_type_for(&ct, path))
}

/// `data:<mime>;base64,<payload>` for an embedded file.
pub fn read_file_data_url(data: &[u8], path: &str) -> Result<String, AasxError> {
    let bytes = read_file(data, path)?;
    let mime = file_content_type(data, path)?;
    Ok(format!("data:{mime};base64,{}", BASE64.encode(bytes)))
}

// ---------------------------------------------------------------------------
// V3 JSON export
// ---------------------------------------------------------------------------

fn ensure_element_conformance(elem: &mut SubmodelElement) {
    match &mut elem.kind {
        ElementKind::RelationshipElement { first, second } => {
            if first.is_none() {
                *first = Some(Reference {
                    ref_type: "ModelReference".into(),
                    keys: vec![],
                });
            }
            if second.is_none() {
                *second = Some(Reference {
                    ref_type: "ModelReference".into(),
                    keys: vec![],
                });
            }
        }
        ElementKind::AnnotatedRelationshipElement { first, second, annotations } => {
            if first.is_none() {
                *first = Some(Reference {
                    ref_type: "ModelReference".into(),
                    keys: vec![],
                });
            }
            if second.is_none() {
                *second = Some(Reference {
                    ref_type: "ModelReference".into(),
                    keys: vec![],
                });
            }
            for a in annotations {
                ensure_element_conformance(a);
            }
        }
        ElementKind::SubmodelElementCollection { value } => {
            for child in value {
                ensure_element_conformance(child);
            }
        }
        ElementKind::SubmodelElementList { value, .. } => {
            for child in value {
                ensure_element_conformance(child);
            }
        }
        ElementKind::Entity { statements, .. } => {
            for child in statements {
                ensure_element_conformance(child);
            }
        }
        _ => {}
    }
}

fn ensure_conformance(env: &mut Environment) {
    for sm in &mut env.submodels {
        for elem in &mut sm.submodel_elements {
            ensure_element_conformance(elem);
        }
    }
    for cd in &mut env.concept_descriptions {
        let fallback_text = cd.id_short.clone().unwrap_or_else(|| {
            cd.id
                .rsplit(['/', '#', ':'])
                .next()
                .unwrap_or("Concept")
                .to_string()
        });
        for eds in &mut cd.embedded_data_specifications {
            if eds.data_specification.is_none() {
                eds.data_specification = Some(Reference {
                    ref_type: "ExternalReference".to_string(),
                    keys: vec![Key {
                        key_type: "GlobalReference".to_string(),
                        value: "https://admin-shell.io/DataSpecificationTemplates/DataSpecificationIec61360/3/0".to_string(),
                    }],
                });
            }
            if eds.data_specification_content.preferred_name.is_empty() {
                if !eds.data_specification_content.short_name.is_empty() {
                    eds.data_specification_content.preferred_name =
                        eds.data_specification_content.short_name.clone();
                } else {
                    eds.data_specification_content.preferred_name.push(LangString {
                        language: "en".to_string(),
                        text: fallback_text.clone(),
                    });
                }
            }
        }
    }
}

fn strip_empty(v: &mut Value) {
    match v {
        Value::Object(map) => {
            map.remove("eclassCodes");
            for child in map.values_mut() {
                strip_empty(child);
            }
            map.retain(|k, c| {
                if k == "preferredName" || k == "first" || k == "second" || k == "keys" {
                    return true;
                }
                !matches!(c, Value::Null) && !matches!(c, Value::Array(a) if a.is_empty())
            });
        }
        Value::Array(items) => items.iter_mut().for_each(strip_empty),
        _ => {}
    }
}

fn tag_model_type(v: &mut Value, collection: &str, model_type: &str) {
    if let Some(items) = v.get_mut(collection).and_then(Value::as_array_mut) {
        for item in items {
            if let Some(o) = item.as_object_mut() {
                o.insert("modelType".into(), Value::String(model_type.into()));
            }
        }
    }
}

/// Serialize an environment as IDTA-01001-3-0 style JSON.
pub fn environment_to_v3_json(env: &Environment) -> Value {
    let mut env_copy = env.clone();
    ensure_conformance(&mut env_copy);
    let mut v = serde_json::to_value(&env_copy).expect("environment is always serializable");
    tag_model_type(&mut v, "assetAdministrationShells", "AssetAdministrationShell");
    tag_model_type(&mut v, "submodels", "Submodel");
    tag_model_type(&mut v, "conceptDescriptions", "ConceptDescription");
    strip_empty(&mut v);
    // An environment keeps its top-level arrays even if empty, but conceptDescriptions must be omitted if empty per AAS V3 schema.
    if let Some(o) = v.as_object_mut() {
        for k in ["assetAdministrationShells", "submodels"] {
            o.entry(k).or_insert_with(|| Value::Array(Vec::new()));
        }
        if let Some(cds) = o.get("conceptDescriptions").and_then(Value::as_array) {
            if cds.is_empty() {
                o.remove("conceptDescriptions");
            }
        }
    }
    v
}

pub fn export_environment_json(data: &[u8]) -> Result<String, AasxError> {
    let pkg = read_aasx(data)?;
    Ok(serde_json::to_string_pretty(&environment_to_v3_json(&pkg.environment)).expect("valid JSON value"))
}

// ---------------------------------------------------------------------------
// wasm-bindgen exports
// ---------------------------------------------------------------------------

fn to_js<T: Serialize>(value: &T) -> Result<JsValue, JsValue> {
    let ser = serde_wasm_bindgen::Serializer::json_compatible();
    value.serialize(&ser).map_err(|e| js_sys_error(&e.to_string()))
}

/// Parse an `.aasx` file into a plain JS object (package metadata + environment).
#[wasm_bindgen]
pub fn parse_aasx(data: &[u8]) -> Result<JsValue, JsValue> {
    to_js(&read_aasx(data)?)
}

/// Same as `parse_aasx`, but returns a JSON string.
#[wasm_bindgen]
pub fn parse_aasx_json(data: &[u8]) -> Result<String, JsValue> {
    let pkg = read_aasx(data)?;
    serde_json::to_string(&pkg).map_err(|e| js_sys_error(&e.to_string()))
}

/// Raw bytes of an embedded file (thumbnail, PDF, CAD, …) → `Uint8Array`.
#[wasm_bindgen]
pub fn extract_file(data: &[u8], path: &str) -> Result<Vec<u8>, JsValue> {
    Ok(read_file(data, path)?)
}

/// Base64 data URL (`data:<mime>;base64,…`) of an embedded file.
#[wasm_bindgen]
pub fn extract_file_base64(data: &[u8], path: &str) -> Result<String, JsValue> {
    Ok(read_file_data_url(data, path)?)
}

/// Bytes of the built-in "Smart Linear Actuator" demo package.
#[wasm_bindgen]
pub fn get_sample_aasx() -> Vec<u8> {
    generate_sample_aasx()
}

/// The package environment as pretty-printed AAS V3.0 JSON.
#[wasm_bindgen]
pub fn export_aas_json(data: &[u8]) -> Result<String, JsValue> {
    Ok(export_environment_json(data)?)
}

/// Generate an IDTA-01005 v3.0 AASX binary package from a SAMM Aspect Model (Turtle .ttl).
/// Implements IDTA AAS SAMM Guideline 1.0 (SAMM2SMT).
#[wasm_bindgen]
pub fn generate_aasx_from_samm(ttl_string: &str) -> Result<Vec<u8>, JsValue> {
    samm::generate_aasx_from_samm_ttl(ttl_string).map_err(|e| js_sys_error(&e))
}

/// Returns the canonical SAMM Movement.ttl Aspect Model benchmark.
#[wasm_bindgen]
pub fn get_sample_samm_ttl() -> String {
    samm::SAMPLE_MOVEMENT_TTL.to_string()
}

/// Stateful handle that keeps the package bytes inside WASM memory, so repeated
/// file extractions don't copy the whole archive across the JS boundary.
#[wasm_bindgen]
pub struct AasxDocument {
    data: Vec<u8>,
    package: AasxPackage,
}

#[wasm_bindgen]
impl AasxDocument {
    #[wasm_bindgen(constructor)]
    pub fn new(data: Vec<u8>) -> Result<AasxDocument, JsValue> {
        let package = read_aasx(&data)?;
        Ok(AasxDocument { data, package })
    }

    pub fn package(&self) -> Result<JsValue, JsValue> {
        to_js(&self.package)
    }

    #[wasm_bindgen(js_name = extractFile)]
    pub fn extract_file(&self, path: &str) -> Result<Vec<u8>, JsValue> {
        Ok(read_file(&self.data, path)?)
    }

    #[wasm_bindgen(js_name = extractFileDataUrl)]
    pub fn extract_file_data_url(&self, path: &str) -> Result<String, JsValue> {
        let bytes = read_file(&self.data, path)?;
        let mime = opc::content_type_for(&self.package.content_types, path);
        Ok(format!("data:{mime};base64,{}", BASE64.encode(bytes)))
    }

    #[wasm_bindgen(js_name = contentType)]
    pub fn content_type(&self, path: &str) -> String {
        opc::content_type_for(&self.package.content_types, path)
    }

    #[wasm_bindgen(js_name = exportJson)]
    pub fn export_json(&self) -> String {
        serde_json::to_string_pretty(&environment_to_v3_json(&self.package.environment)).expect("valid JSON value")
    }
}
