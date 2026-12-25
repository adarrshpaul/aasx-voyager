//! Unified AAS metamodel used for both V2.0.x and V3.0 inputs.
//!
//! Field names follow the IDTA-01001-3-0 JSON serialization (camelCase,
//! `modelType` discriminator) so that the serialized form is close to a
//! V3 environment and can be consumed directly by a JS explorer UI.

use serde::Serialize;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct LangString {
    pub language: String,
    pub text: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Key {
    #[serde(rename = "type")]
    pub key_type: String,
    pub value: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Reference {
    /// `ModelReference` or `ExternalReference` (inferred for V2 inputs).
    #[serde(rename = "type")]
    pub ref_type: String,
    pub keys: Vec<Key>,
}

impl Reference {
    pub fn first_value(&self) -> Option<&str> {
        self.keys.first().map(|k| k.value.as_str())
    }
    pub fn last_value(&self) -> Option<&str> {
        self.keys.last().map(|k| k.value.as_str())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdministrativeInformation {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpecificAssetId {
    pub name: String,
    pub value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_subject_id: Option<Reference>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Qualifier {
    #[serde(rename = "type")]
    pub qualifier_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_id: Option<Reference>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Resource {
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetInformation {
    pub asset_kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_asset_id: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub specific_asset_ids: Vec<SpecificAssetId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_thumbnail: Option<Resource>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetAdministrationShell {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_short: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub administration: Option<AdministrativeInformation>,
    pub display_name: Vec<LangString>,
    pub description: Vec<LangString>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub derived_from: Option<Reference>,
    pub asset_information: AssetInformation,
    pub submodels: Vec<Reference>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Submodel {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_short: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub administration: Option<AdministrativeInformation>,
    pub display_name: Vec<LangString>,
    pub description: Vec<LangString>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub semantic_id: Option<Reference>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub supplemental_semantic_ids: Vec<Reference>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub qualifiers: Vec<Qualifier>,
    pub submodel_elements: Vec<SubmodelElement>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubmodelElement {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_short: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    pub display_name: Vec<LangString>,
    pub description: Vec<LangString>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub semantic_id: Option<Reference>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub supplemental_semantic_ids: Vec<Reference>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub qualifiers: Vec<Qualifier>,
    #[serde(flatten)]
    pub kind: ElementKind,
}

impl SubmodelElement {
    pub fn new(id_short: &str, kind: ElementKind) -> Self {
        SubmodelElement {
            id_short: Some(id_short.to_string()),
            category: None,
            display_name: Vec::new(),
            description: Vec::new(),
            semantic_id: None,
            supplemental_semantic_ids: Vec::new(),
            qualifiers: Vec::new(),
            kind,
        }
    }

    pub fn model_type(&self) -> &'static str {
        self.kind.model_type()
    }

    /// Direct child elements (collection/list values, entity statements, annotations).
    pub fn children(&self) -> &[SubmodelElement] {
        match &self.kind {
            ElementKind::SubmodelElementCollection { value } => value,
            ElementKind::SubmodelElementList { value, .. } => value,
            ElementKind::Entity { statements, .. } => statements,
            ElementKind::AnnotatedRelationshipElement { annotations, .. } => annotations,
            _ => &[],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OperationVariable {
    pub value: Box<SubmodelElement>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "modelType", rename_all_fields = "camelCase")]
pub enum ElementKind {
    Property {
        value_type: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        value: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        value_id: Option<Reference>,
    },
    MultiLanguageProperty {
        value: Vec<LangString>,
    },
    Range {
        value_type: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        min: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        max: Option<String>,
    },
    /// `value` is the package-internal path (e.g. `/aasx/files/motor.svg`) or a URL.
    File {
        content_type: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        value: Option<String>,
    },
    /// `value` is the Base64-encoded blob content.
    Blob {
        content_type: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        value: Option<String>,
    },
    ReferenceElement {
        #[serde(skip_serializing_if = "Option::is_none")]
        value: Option<Reference>,
    },
    RelationshipElement {
        #[serde(skip_serializing_if = "Option::is_none")]
        first: Option<Reference>,
        #[serde(skip_serializing_if = "Option::is_none")]
        second: Option<Reference>,
    },
    AnnotatedRelationshipElement {
        #[serde(skip_serializing_if = "Option::is_none")]
        first: Option<Reference>,
        #[serde(skip_serializing_if = "Option::is_none")]
        second: Option<Reference>,
        annotations: Vec<SubmodelElement>,
    },
    SubmodelElementCollection {
        value: Vec<SubmodelElement>,
    },
    SubmodelElementList {
        #[serde(skip_serializing_if = "Option::is_none")]
        order_relevant: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        semantic_id_list_element: Option<Reference>,
        type_value_list_element: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        value_type_list_element: Option<String>,
        value: Vec<SubmodelElement>,
    },
    Entity {
        entity_type: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        global_asset_id: Option<String>,
        #[serde(skip_serializing_if = "Vec::is_empty", default)]
        specific_asset_ids: Vec<SpecificAssetId>,
        statements: Vec<SubmodelElement>,
    },
    Operation {
        input_variables: Vec<OperationVariable>,
        output_variables: Vec<OperationVariable>,
        inoutput_variables: Vec<OperationVariable>,
    },
    Capability {},
    BasicEventElement {
        #[serde(skip_serializing_if = "Option::is_none")]
        observed: Option<Reference>,
        #[serde(skip_serializing_if = "Option::is_none")]
        direction: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        state: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        message_topic: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        message_broker: Option<Reference>,
        #[serde(skip_serializing_if = "Option::is_none")]
        last_update: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        min_interval: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        max_interval: Option<String>,
    },
}

impl ElementKind {
    pub fn model_type(&self) -> &'static str {
        match self {
            ElementKind::Property { .. } => "Property",
            ElementKind::MultiLanguageProperty { .. } => "MultiLanguageProperty",
            ElementKind::Range { .. } => "Range",
            ElementKind::File { .. } => "File",
            ElementKind::Blob { .. } => "Blob",
            ElementKind::ReferenceElement { .. } => "ReferenceElement",
            ElementKind::RelationshipElement { .. } => "RelationshipElement",
            ElementKind::AnnotatedRelationshipElement { .. } => "AnnotatedRelationshipElement",
            ElementKind::SubmodelElementCollection { .. } => "SubmodelElementCollection",
            ElementKind::SubmodelElementList { .. } => "SubmodelElementList",
            ElementKind::Entity { .. } => "Entity",
            ElementKind::Operation { .. } => "Operation",
            ElementKind::Capability {} => "Capability",
            ElementKind::BasicEventElement { .. } => "BasicEventElement",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValueReferencePair {
    pub value: String,
    pub value_id: Reference,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DataSpecificationIec61360 {
    pub model_type: String,
    pub preferred_name: Vec<LangString>,
    pub short_name: Vec<LangString>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_id: Option<Reference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_of_definition: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_type: Option<String>,
    pub definition: Vec<LangString>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_format: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub value_reference_pairs: Vec<ValueReferencePair>,
}

impl Default for DataSpecificationIec61360 {
    fn default() -> Self {
        DataSpecificationIec61360 {
            model_type: "DataSpecificationIec61360".to_string(),
            preferred_name: Vec::new(),
            short_name: Vec::new(),
            unit: None,
            unit_id: None,
            source_of_definition: None,
            symbol: None,
            data_type: None,
            definition: Vec::new(),
            value_format: None,
            value_reference_pairs: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmbeddedDataSpecification {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_specification: Option<Reference>,
    pub data_specification_content: DataSpecificationIec61360,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConceptDescription {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_short: Option<String>,
    pub display_name: Vec<LangString>,
    pub description: Vec<LangString>,
    pub embedded_data_specifications: Vec<EmbeddedDataSpecification>,
    pub is_case_of: Vec<Reference>,
    /// Non-standard convenience field: eCl@ss IRDIs found in `id` / `isCaseOf`.
    /// Stripped by the V3 JSON export.
    pub eclass_codes: Vec<String>,
}

impl ConceptDescription {
    /// The first IEC 61360 data specification content, if any.
    pub fn iec61360(&self) -> Option<&DataSpecificationIec61360> {
        self.embedded_data_specifications
            .first()
            .map(|e| &e.data_specification_content)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Environment {
    pub asset_administration_shells: Vec<AssetAdministrationShell>,
    pub submodels: Vec<Submodel>,
    pub concept_descriptions: Vec<ConceptDescription>,
}

impl Environment {
    /// Append another environment, skipping identifiables whose `id` already exists.
    pub fn merge(&mut self, other: Environment) {
        for s in other.asset_administration_shells {
            if !self.asset_administration_shells.iter().any(|x| x.id == s.id) {
                self.asset_administration_shells.push(s);
            }
        }
        for s in other.submodels {
            if !self.submodels.iter().any(|x| x.id == s.id) {
                self.submodels.push(s);
            }
        }
        self.concept_descriptions.extend(other.concept_descriptions);
    }

    pub fn submodel(&self, id: &str) -> Option<&Submodel> {
        self.submodels.iter().find(|s| s.id == id)
    }

    pub fn concept_description(&self, id: &str) -> Option<&ConceptDescription> {
        self.concept_descriptions.iter().find(|c| c.id == id)
    }
}

// ---------------------------------------------------------------------------
// Helpers shared by the XML and JSON readers
// ---------------------------------------------------------------------------

/// Infer the V3 reference type for V2 references that carry no explicit type.
pub fn infer_reference_type(keys: &[Key]) -> String {
    match keys.first().map(|k| k.key_type.as_str()) {
        Some("GlobalReference") | Some("FragmentReference") | None => "ExternalReference",
        _ => "ModelReference",
    }
    .to_string()
}

/// V2 uses bare XSD names (`string`), V3 prefixes them (`xs:string`).
pub fn normalize_value_type(v: &str) -> String {
    let v = v.trim();
    if v.is_empty() || v.contains(':') {
        v.to_string()
    } else {
        // V2 sometimes uses capitalised forms such as "String" / "langString".
        let lower = v.to_ascii_lowercase();
        let canonical = match lower.as_str() {
            "datetime" => "dateTime",
            "datetimestamp" => "dateTimeStamp",
            "anyuri" => "anyURI",
            "base64binary" => "base64Binary",
            "hexbinary" => "hexBinary",
            "unsignedint" => "unsignedInt",
            "unsignedlong" => "unsignedLong",
            "unsignedshort" => "unsignedShort",
            "unsignedbyte" => "unsignedByte",
            "positiveinteger" => "positiveInteger",
            "negativeinteger" => "negativeInteger",
            "nonnegativeinteger" => "nonNegativeInteger",
            "nonpositiveinteger" => "nonPositiveInteger",
            "daytimeduration" => "dayTimeDuration",
            "yearmonthduration" => "yearMonthDuration",
            "gyear" => "gYear",
            "gmonth" => "gMonth",
            "gday" => "gDay",
            "gyearmonth" => "gYearMonth",
            "gmonthday" => "gMonthDay",
            "langstring" => "langString",
            _ => lower.as_str(),
        };
        format!("xs:{canonical}")
    }
}

/// Collect eCl@ss IRDIs (`0173-1#…` or URI form `0173/1///…`) from a CD.
pub fn eclass_codes(id: &str, is_case_of: &[Reference]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |v: &str| {
        let v = v.trim();
        if (v.starts_with("0173-1#") || v.starts_with("0173/1///")) && !out.iter().any(|x| x == v) {
            out.push(v.to_string());
        }
    };
    push(id);
    for r in is_case_of {
        for k in &r.keys {
            push(&k.value);
        }
    }
    out
}

pub fn non_empty(s: Option<String>) -> Option<String> {
    s.filter(|v| !v.trim().is_empty())
}
