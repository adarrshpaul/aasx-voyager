//! AAS JSON environment reader (V2.0.x and V3.0).

use serde_json::Value;

use crate::model::*;
use crate::xmldom::strip_bom;
use crate::AasxError;

pub struct JsonEnvironment {
    pub environment: Environment,
    pub aas_version: String,
    pub warnings: Vec<String>,
}

struct Ctx {
    warnings: Vec<String>,
}

pub const MAX_JSON_DEPTH: usize = 512;

fn check_json_nesting(bytes: &[u8], max_depth: usize) -> Result<(), AasxError> {
    let mut depth: usize = 0;
    let mut in_string = false;
    let mut escape = false;
    for &b in bytes {
        if in_string {
            if escape {
                escape = false;
            } else if b == b'\\' {
                escape = true;
            } else if b == b'"' {
                in_string = false;
            }
        } else {
            match b {
                b'"' => in_string = true,
                b'{' | b'[' => {
                    depth += 1;
                    if depth > max_depth {
                        return Err(AasxError::Json(format!("NestingLimitExceeded: JSON nesting deeper than {max_depth} levels")));
                    }
                }
                b'}' | b']' => {
                    depth = depth.saturating_sub(1);
                }
                _ => {}
            }
        }
    }
    Ok(())
}

pub fn parse_environment(bytes: &[u8]) -> Result<JsonEnvironment, AasxError> {
    use serde::Deserialize;
    let clean = strip_bom(bytes);
    check_json_nesting(clean, MAX_JSON_DEPTH)?;
    let mut deserializer = serde_json::Deserializer::from_slice(clean);
    deserializer.disable_recursion_limit();
    let root: Value = Value::deserialize(&mut deserializer).map_err(|e| AasxError::Json(e.to_string()))?;
    parse_environment_value(&root)
}

pub fn parse_environment_value(root: &Value) -> Result<JsonEnvironment, AasxError> {
    let obj = root
        .as_object()
        .ok_or_else(|| AasxError::Json("environment root is not a JSON object".into()))?;
    if !["assetAdministrationShells", "submodels", "conceptDescriptions"]
        .iter()
        .any(|k| obj.contains_key(*k))
    {
        return Err(AasxError::Json("JSON document is not an AAS environment".into()));
    }

    let shells = arr(root, "assetAdministrationShells");
    let is_v2 = obj.contains_key("assets") || shells.iter().any(|s| s.get("identification").is_some());
    let schema_str = s(root, "$schema").or_else(|| s(root, "schemaVersion")).unwrap_or_default();
    let aas_version = if is_v2 {
        "2.0".to_string()
    } else if schema_str.contains("/aas/3/2") || schema_str.contains("3.2") || schema_str.contains("3/2") {
        "3.2".to_string()
    } else if schema_str.contains("/aas/3/1") || schema_str.contains("3.1") || schema_str.contains("3/1") {
        "3.1".to_string()
    } else if schema_str.contains("/aas/3/0") || schema_str.contains("3.0") || schema_str.contains("3/0") || schema_str.contains("/aas/3/") {
        "3.0".to_string()
    } else if let Some(pos) = schema_str.find("/aas/") {
        let after = &schema_str[pos + 5..];
        let ver: String = after
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '/')
            .collect();
        let clean = ver.trim_matches('/').replace('/', ".");
        if !clean.is_empty() {
            clean
        } else {
            String::new()
        }
    } else if schema_str.is_empty() {
        if !shells.is_empty() || obj.contains_key("submodels") {
            "3.0".to_string()
        } else {
            String::new()
        }
    } else {
        schema_str
    };

    let mut ctx = Ctx { warnings: Vec::new() };
    let mut env = Environment::default();

    let v2_assets: Vec<(String, String)> = arr(root, "assets")
        .iter()
        .map(|a| (identifier(a).unwrap_or_default(), s(a, "kind").unwrap_or_else(|| "Instance".into())))
        .collect();

    for sh in shells {
        match parse_shell(sh, &v2_assets) {
            Some(x) => env.asset_administration_shells.push(x),
            None => ctx.warnings.push("skipped AssetAdministrationShell without id".into()),
        }
    }
    for sm in arr(root, "submodels") {
        match parse_submodel(sm, &mut ctx) {
            Some(x) => env.submodels.push(x),
            None => ctx.warnings.push("skipped Submodel without id".into()),
        }
    }
    for cd in arr(root, "conceptDescriptions") {
        match parse_concept_description(cd) {
            Some(x) => env.concept_descriptions.push(x),
            None => ctx.warnings.push("skipped ConceptDescription without id".into()),
        }
    }

    Ok(JsonEnvironment { environment: env, aas_version, warnings: ctx.warnings })
}

fn arr<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}

/// String-ish scalar (numbers and bools are stringified).
fn s(v: &Value, key: &str) -> Option<String> {
    match v.get(key)? {
        Value::String(x) => Some(x.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn ne(v: &Value, key: &str) -> Option<String> {
    non_empty(s(v, key))
}

fn identifier(v: &Value) -> Option<String> {
    ne(v, "id").or_else(|| v.get("identification").and_then(|i| ne(i, "id")))
}

/// V3: `"modelType": "Property"`, V2: `"modelType": {"name": "Property"}`.
fn model_type(v: &Value) -> Option<String> {
    match v.get("modelType")? {
        Value::String(x) => Some(x.clone()),
        Value::Object(o) => o.get("name").and_then(Value::as_str).map(String::from),
        _ => None,
    }
}

fn lang_strings(v: Option<&Value>) -> Vec<LangString> {
    match v {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|i| {
                let language = s(i, "language").or_else(|| s(i, "lang"))?;
                Some(LangString { language, text: s(i, "text").unwrap_or_default() })
            })
            .collect(),
        // V2: {"langString": [...]}
        Some(Value::Object(o)) => lang_strings(o.get("langString").or_else(|| o.get("langStrings"))),
        Some(Value::String(t)) => vec![LangString { language: String::new(), text: t.clone() }],
        _ => Vec::new(),
    }
}

fn reference(v: Option<&Value>) -> Option<Reference> {
    let v = v?;
    let keys: Vec<Key> = v
        .get("keys")?
        .as_array()?
        .iter()
        .map(|k| Key { key_type: s(k, "type").unwrap_or_default(), value: s(k, "value").unwrap_or_default() })
        .collect();
    let ref_type = ne(v, "type").unwrap_or_else(|| infer_reference_type(&keys));
    Some(Reference { ref_type, keys })
}

fn semantic_id_reference(v: Option<&Value>) -> Option<Reference> {
    let r = reference(v)?;
    if r.keys.is_empty() {
        None
    } else {
        Some(r)
    }
}

fn supplemental_semantic_ids(v: &Value) -> Vec<Reference> {
    arr(v, "supplementalSemanticIds")
        .iter()
        .filter_map(|r| reference(Some(r)))
        .filter(|r| !r.keys.is_empty())
        .collect()
}

fn parse_value_reference_pairs(v: &Value) -> Vec<ValueReferencePair> {
    arr(v, "valueReferencePairs")
        .iter()
        .filter_map(|p| {
            let val = s(p, "value")?;
            let vid = reference(p.get("valueId"))?;
            Some(ValueReferencePair { value: val, value_id: vid })
        })
        .collect()
}

fn value_type(v: &Value, key: &str) -> String {
    let raw = match v.get(key) {
        Some(Value::String(x)) => x.clone(),
        // V2.0.1: {"dataObjectType": {"name": "string"}}
        Some(Value::Object(o)) => o
            .get("dataObjectType")
            .and_then(|d| d.get("name"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        _ => String::new(),
    };
    normalize_value_type(&raw)
}

fn parse_administration(v: &Value) -> Option<AdministrativeInformation> {
    let admin = v.get("administration")?;
    let version = ne(admin, "version");
    let revision = ne(admin, "revision");
    if version.is_none() && revision.is_none() {
        None
    } else {
        Some(AdministrativeInformation { version, revision })
    }
}

fn parse_specific_asset_ids(v: &Value) -> Vec<SpecificAssetId> {
    arr(v, "specificAssetIds")
        .iter()
        .filter_map(|c| {
            let name = ne(c, "name")?;
            let value = s(c, "value").unwrap_or_default();
            let external_subject_id = reference(c.get("externalSubjectId"));
            Some(SpecificAssetId { name, value, external_subject_id })
        })
        .collect()
}

fn parse_qualifiers(v: &Value) -> Vec<Qualifier> {
    arr(v, "qualifiers")
        .iter()
        .filter_map(|c| {
            let q_type = ne(c, "type")?;
            let value_type = ne(c, "valueType").map(|vt| normalize_value_type(&vt));
            let value = s(c, "value");
            let value_id = reference(c.get("valueId"));
            Some(Qualifier { qualifier_type: q_type, value_type, value, value_id })
        })
        .collect()
}

fn parse_shell(v: &Value, v2_assets: &[(String, String)]) -> Option<AssetAdministrationShell> {
    let id = identifier(v)?;
    let asset_information = if let Some(ai) = v.get("assetInformation") {
        AssetInformation {
            asset_kind: s(ai, "assetKind").unwrap_or_else(|| "Instance".into()),
            global_asset_id: ne(ai, "globalAssetId")
                .or_else(|| reference(ai.get("globalAssetId")).and_then(|r| r.first_value().map(String::from))),
            specific_asset_ids: parse_specific_asset_ids(ai),
            asset_type: ne(ai, "assetType"),
            default_thumbnail: ai.get("defaultThumbnail").and_then(|t| {
                Some(Resource { path: ne(t, "path")?, content_type: ne(t, "contentType") })
            }),
        }
    } else {
        let asset_id = reference(v.get("asset")).and_then(|r| r.first_value().map(String::from));
        let kind = asset_id
            .as_ref()
            .and_then(|id| v2_assets.iter().find(|(a, _)| a == id))
            .map(|(_, k)| k.clone())
            .unwrap_or_else(|| "Instance".into());
        AssetInformation { asset_kind: kind, global_asset_id: asset_id, ..Default::default() }
    };
    Some(AssetAdministrationShell {
        id,
        id_short: ne(v, "idShort"),
        administration: parse_administration(v),
        display_name: lang_strings(v.get("displayName")),
        description: lang_strings(v.get("description")),
        derived_from: reference(v.get("derivedFrom")),
        asset_information,
        submodels: arr(v, "submodels").iter().filter_map(|r| reference(Some(r))).collect(),
    })
}

fn parse_submodel(v: &Value, ctx: &mut Ctx) -> Option<Submodel> {
    Some(Submodel {
        id: identifier(v)?,
        id_short: ne(v, "idShort"),
        administration: parse_administration(v),
        display_name: lang_strings(v.get("displayName")),
        description: lang_strings(v.get("description")),
        kind: ne(v, "kind"),
        semantic_id: semantic_id_reference(v.get("semanticId")),
        supplemental_semantic_ids: supplemental_semantic_ids(v),
        qualifiers: parse_qualifiers(v),
        submodel_elements: elements(arr(v, "submodelElements"), ctx),
    })
}

fn elements(items: &[Value], ctx: &mut Ctx) -> Vec<SubmodelElement> {
    items.iter().filter_map(|i| parse_element(i, ctx)).collect()
}

fn operation_variables(v: &Value, keys: &[&str], ctx: &mut Ctx) -> Vec<OperationVariable> {
    keys.iter()
        .flat_map(|k| arr(v, k).iter())
        .filter_map(|ov| {
            // V3: {"value": <element>}; tolerate a bare element as well
            let el = ov.get("value").filter(|x| x.is_object()).unwrap_or(ov);
            parse_element(el, ctx)
        })
        .map(|e| OperationVariable { value: Box::new(e) })
        .collect()
}

fn content_type(v: &Value) -> String {
    ne(v, "contentType").or_else(|| ne(v, "mimeType")).unwrap_or_default()
}

fn parse_element(v: &Value, ctx: &mut Ctx) -> Option<SubmodelElement> {
    let Some(mt) = model_type(v) else {
        ctx.warnings.push("ignored submodel element without modelType".into());
        return None;
    };
    let kind = match mt.as_str() {
        "Property" => ElementKind::Property {
            value_type: value_type(v, "valueType"),
            value: s(v, "value"),
            value_id: reference(v.get("valueId")),
        },
        "MultiLanguageProperty" => ElementKind::MultiLanguageProperty { value: lang_strings(v.get("value")) },
        "Range" => ElementKind::Range { value_type: value_type(v, "valueType"), min: s(v, "min"), max: s(v, "max") },
        "File" => ElementKind::File { content_type: content_type(v), value: ne(v, "value") },
        "Blob" => ElementKind::Blob { content_type: content_type(v), value: s(v, "value") },
        "ReferenceElement" => ElementKind::ReferenceElement { value: reference(v.get("value")) },
        "RelationshipElement" => ElementKind::RelationshipElement {
            first: reference(v.get("first")),
            second: reference(v.get("second")),
        },
        "AnnotatedRelationshipElement" => {
            let ann = if v.get("annotations").is_some() { "annotations" } else { "annotation" };
            ElementKind::AnnotatedRelationshipElement {
                first: reference(v.get("first")),
                second: reference(v.get("second")),
                annotations: elements(arr(v, ann), ctx),
            }
        }
        "SubmodelElementCollection" => ElementKind::SubmodelElementCollection { value: elements(arr(v, "value"), ctx) },
        "SubmodelElementList" => ElementKind::SubmodelElementList {
            order_relevant: v.get("orderRelevant").and_then(|b| match b {
                Value::Bool(b) => Some(*b),
                Value::String(x) => Some(x.eq_ignore_ascii_case("true")),
                _ => None,
            }),
            semantic_id_list_element: reference(v.get("semanticIdListElement")),
            type_value_list_element: s(v, "typeValueListElement").unwrap_or_default(),
            value_type_list_element: ne(v, "valueTypeListElement").map(|x| normalize_value_type(&x)),
            value: elements(arr(v, "value"), ctx),
        },
        "Entity" => ElementKind::Entity {
            entity_type: s(v, "entityType").unwrap_or_default(),
            global_asset_id: ne(v, "globalAssetId")
                .or_else(|| reference(v.get("asset")).and_then(|r| r.first_value().map(String::from))),
            specific_asset_ids: parse_specific_asset_ids(v),
            statements: elements(arr(v, "statements"), ctx),
        },
        "Operation" => ElementKind::Operation {
            input_variables: operation_variables(v, &["inputVariables", "inputVariable"], ctx),
            output_variables: operation_variables(v, &["outputVariables", "outputVariable"], ctx),
            inoutput_variables: operation_variables(v, &["inoutputVariables", "inoutputVariable"], ctx),
        },
        "Capability" => ElementKind::Capability {},
        "BasicEventElement" | "BasicEvent" => ElementKind::BasicEventElement {
            observed: reference(v.get("observed")),
            direction: ne(v, "direction"),
            state: ne(v, "state"),
            message_topic: ne(v, "messageTopic"),
            message_broker: reference(v.get("messageBroker")),
            last_update: ne(v, "lastUpdate"),
            min_interval: ne(v, "minInterval"),
            max_interval: ne(v, "maxInterval"),
        },
        other => {
            ctx.warnings.push(format!("ignored unknown submodel element type '{other}'"));
            return None;
        }
    };
    Some(SubmodelElement {
        id_short: ne(v, "idShort"),
        category: ne(v, "category"),
        display_name: lang_strings(v.get("displayName")),
        description: lang_strings(v.get("description")),
        semantic_id: semantic_id_reference(v.get("semanticId")),
        supplemental_semantic_ids: supplemental_semantic_ids(v),
        qualifiers: parse_qualifiers(v),
        kind,
    })
}

fn parse_concept_description(v: &Value) -> Option<ConceptDescription> {
    let id = identifier(v)?;
    let is_case_of: Vec<Reference> = arr(v, "isCaseOf").iter().filter_map(|r| reference(Some(r))).collect();
    let embedded_data_specifications = arr(v, "embeddedDataSpecifications")
        .iter()
        .filter_map(|e| {
            let c = e.get("dataSpecificationContent")?;
            Some(EmbeddedDataSpecification {
                data_specification: reference(e.get("dataSpecification")),
                data_specification_content: DataSpecificationIec61360 {
                    preferred_name: lang_strings(c.get("preferredName")),
                    short_name: lang_strings(c.get("shortName")),
                    unit: ne(c, "unit"),
                    unit_id: reference(c.get("unitId")),
                    source_of_definition: ne(c, "sourceOfDefinition"),
                    symbol: ne(c, "symbol"),
                    data_type: ne(c, "dataType"),
                    definition: lang_strings(c.get("definition")),
                    value_format: ne(c, "valueFormat"),
                    value_reference_pairs: parse_value_reference_pairs(c),
                    ..Default::default()
                },
            })
        })
        .collect();
    Some(ConceptDescription {
        eclass_codes: eclass_codes(&id, &is_case_of),
        id,
        id_short: ne(v, "idShort"),
        display_name: lang_strings(v.get("displayName")),
        description: lang_strings(v.get("description")),
        embedded_data_specifications,
        is_case_of,
    })
}
