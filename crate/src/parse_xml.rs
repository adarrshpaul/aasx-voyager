//! AAS XML environment reader (V2.0 / V2.0.1 `aasenv` and V3.0 `environment`).

use crate::model::*;
use crate::xmldom::{self, Node};
use crate::AasxError;

pub struct XmlEnvironment {
    pub environment: Environment,
    pub aas_version: String,
    pub warnings: Vec<String>,
}

const ELEMENT_TAGS: &[&str] = &[
    "property",
    "multilanguageproperty",
    "range",
    "file",
    "blob",
    "referenceelement",
    "relationshipelement",
    "annotatedrelationshipelement",
    "submodelelementcollection",
    "submodelelementlist",
    "entity",
    "operation",
    "capability",
    "basiceventelement",
    "basicevent",
];

/// V2 wraps each element in `<submodelElement>` / `<dataElement>`.
const ELEMENT_WRAPPERS: &[&str] = &["submodelelement", "dataelement"];

fn is_element(n: &Node) -> bool {
    ELEMENT_TAGS.contains(&n.name.to_ascii_lowercase().as_str())
}

fn is_wrapper(n: &Node) -> bool {
    ELEMENT_WRAPPERS.contains(&n.name.to_ascii_lowercase().as_str())
}

struct Ctx {
    warnings: Vec<String>,
}

pub fn parse_environment(bytes: &[u8]) -> Result<XmlEnvironment, AasxError> {
    let root = xmldom::parse(bytes).map_err(AasxError::Xml)?;
    let root_name = root.name.to_ascii_lowercase();

    let has_collections = ["assetAdministrationShells", "submodels", "conceptDescriptions"]
        .iter()
        .any(|c| root.child(c).is_some());
    if root_name != "environment" && root_name != "aasenv" && !has_collections {
        return Err(AasxError::Xml(format!(
            "root element <{}> is not an AAS environment",
            root.name
        )));
    }

    let ns: Vec<&str> = root.namespaces().collect();
    let extract_ver = |s: &str| -> Option<String> {
        if s.contains("/aas/3/2") || s.contains("/aas/3.2") {
            Some("3.2".to_string())
        } else if s.contains("/aas/3/1") || s.contains("/aas/3.1") {
            Some("3.1".to_string())
        } else if s.contains("/aas/3/0") || s.contains("/aas/3.0") {
            Some("3.0".to_string())
        } else if s.contains("/aas/2/0") || s.contains("/aas/2.0") {
            Some("2.0".to_string())
        } else if s.contains("/aas/3/") {
            Some("3.0".to_string())
        } else if s.contains("/aas/2/") {
            Some("2.0".to_string())
        } else if let Some(pos) = s.find("/aas/") {
            let after = &s[pos + 5..];
            let ver: String = after
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '/')
                .collect();
            let clean = ver.trim_matches('/').replace('/', ".");
            if !clean.is_empty() {
                Some(clean)
            } else {
                None
            }
        } else {
            None
        }
    };

    let aas_version = ns
        .iter()
        .find_map(|n| extract_ver(n))
        .or_else(|| {
            root.attrs
                .iter()
                .find_map(|(_, v)| extract_ver(v))
                .or_else(|| root.children.iter().find_map(|c| c.namespaces().find_map(extract_ver)))
        })
        .or_else(|| if root_name == "aasenv" { Some("2.0".to_string()) } else { None })
        .unwrap_or_default();

    let mut ctx = Ctx { warnings: Vec::new() };
    let mut env = Environment::default();

    // V2: assets are separate identifiables referenced from the shell.
    let mut v2_assets: Vec<(String, String)> = Vec::new();
    if let Some(assets) = root.child("assets") {
        for a in assets.children_named("asset") {
            let id = identifier(a).unwrap_or_default();
            let kind = a.text_of("kind").unwrap_or_else(|| "Instance".into());
            v2_assets.push((id, kind));
        }
    }

    if let Some(shells) = root.child("assetAdministrationShells") {
        for s in shells.children_named("assetAdministrationShell") {
            match parse_shell(s, &v2_assets) {
                Some(shell) => env.asset_administration_shells.push(shell),
                None => ctx.warnings.push("skipped AssetAdministrationShell without id".into()),
            }
        }
    }

    if let Some(sms) = root.child("submodels") {
        for s in sms.children_named("submodel") {
            match parse_submodel(s, &mut ctx) {
                Some(sm) => env.submodels.push(sm),
                None => ctx.warnings.push("skipped Submodel without id".into()),
            }
        }
    }

    if let Some(cds) = root.child("conceptDescriptions") {
        for c in cds.children_named("conceptDescription") {
            match parse_concept_description(c) {
                Some(cd) => env.concept_descriptions.push(cd),
                None => ctx.warnings.push("skipped ConceptDescription without id".into()),
            }
        }
    }

    Ok(XmlEnvironment { environment: env, aas_version, warnings: ctx.warnings })
}

/// V3 `<id>` or V2 `<identification idType="IRI">`.
fn identifier(n: &Node) -> Option<String> {
    n.text_of("id")
        .or_else(|| n.text_of("identification"))
        .filter(|s| !s.is_empty())
}

fn opt_text(n: &Node, name: &str) -> Option<String> {
    non_empty(n.text_of(name))
}

fn lang_strings(n: Option<&Node>) -> Vec<LangString> {
    let Some(n) = n else { return Vec::new() };
    n.children
        .iter()
        .filter_map(|c| {
            if let Some(lang) = c.attr("lang") {
                // V2: <aas:langString lang="EN">text</aas:langString>
                Some(LangString { language: lang.to_string(), text: c.raw_text() })
            } else if c.child("language").is_some() || c.child("text").is_some() {
                // V3: <langStringTextType><language/><text/></…>
                Some(LangString {
                    language: c.text_of("language").unwrap_or_default(),
                    text: c.raw_text_of("text").unwrap_or_default(),
                })
            } else {
                None
            }
        })
        .collect()
}

pub(crate) fn parse_reference(n: &Node) -> Option<Reference> {
    let keys_node = n.child("keys")?;
    let keys: Vec<Key> = keys_node
        .children_named("key")
        .map(|k| match k.attr("type") {
            Some(t) => Key { key_type: t.to_string(), value: k.raw_text() },
            None => Key {
                key_type: k.text_of("type").unwrap_or_else(|| "GlobalReference".into()),
                value: k.raw_text_of("value").unwrap_or_default(),
            },
        })
        .collect();
    let ref_type = opt_text(n, "type").unwrap_or_else(|| infer_reference_type(&keys));
    Some(Reference { ref_type, keys })
}

fn child_reference(n: &Node, name: &str) -> Option<Reference> {
    n.child(name).and_then(parse_reference)
}

fn child_semantic_id(n: &Node, name: &str) -> Option<Reference> {
    let r = child_reference(n, name)?;
    if r.keys.is_empty() {
        None
    } else {
        Some(r)
    }
}

fn child_supplemental_semantic_ids(n: &Node) -> Vec<Reference> {
    let Some(supp_node) = n.child("supplementalSemanticIds") else { return Vec::new() };
    supp_node
        .children_named("reference")
        .filter_map(parse_reference)
        .filter(|r| !r.keys.is_empty())
        .collect()
}

fn parse_value_reference_pairs(ds: &Node) -> Vec<ValueReferencePair> {
    let Some(vrp_node) = ds.child("valueReferencePairs") else { return Vec::new() };
    vrp_node
        .children_named("valueReferencePair")
        .filter_map(|p| {
            let val = p.text_of("value")?;
            let vid = child_reference(p, "valueId")?;
            Some(ValueReferencePair { value: val, value_id: vid })
        })
        .collect()
}

fn parse_administration(n: &Node) -> Option<AdministrativeInformation> {
    let admin = n.child("administration")?;
    let version = opt_text(admin, "version");
    let revision = opt_text(admin, "revision");
    if version.is_none() && revision.is_none() {
        None
    } else {
        Some(AdministrativeInformation { version, revision })
    }
}

fn parse_specific_asset_ids(n: &Node) -> Vec<SpecificAssetId> {
    let Some(container) = n.child("specificAssetIds") else { return Vec::new() };
    container
        .children_named("specificAssetId")
        .filter_map(|c| {
            let name = opt_text(c, "name")?;
            let value = c.raw_text_of("value").unwrap_or_default();
            let external_subject_id = child_reference(c, "externalSubjectId");
            Some(SpecificAssetId { name, value, external_subject_id })
        })
        .collect()
}

fn parse_qualifiers(n: &Node) -> Vec<Qualifier> {
    let Some(container) = n.child("qualifiers") else { return Vec::new() };
    container
        .children_named("qualifier")
        .filter_map(|c| {
            let q_type = opt_text(c, "type")?;
            let value_type = opt_text(c, "valueType").map(|vt| normalize_value_type(&vt));
            let value = c.raw_text_of("value");
            let value_id = child_reference(c, "valueId");
            Some(Qualifier { qualifier_type: q_type, value_type, value, value_id })
        })
        .collect()
}

fn parse_shell(n: &Node, v2_assets: &[(String, String)]) -> Option<AssetAdministrationShell> {
    let id = identifier(n)?;

    let asset_information = if let Some(ai) = n.child("assetInformation") {
        AssetInformation {
            asset_kind: ai.text_of("assetKind").unwrap_or_else(|| "Instance".into()),
            global_asset_id: opt_text(ai, "globalAssetId")
                // early V3 RC drafts used a reference here
                .or_else(|| child_reference(ai, "globalAssetId").and_then(|r| r.first_value().map(String::from))),
            specific_asset_ids: parse_specific_asset_ids(ai),
            asset_type: opt_text(ai, "assetType"),
            default_thumbnail: ai.child("defaultThumbnail").and_then(|t| {
                let path = t.text_of("path")?;
                Some(Resource { path, content_type: opt_text(t, "contentType") })
            }),
        }
    } else {
        let asset_id = child_reference(n, "assetRef").and_then(|r| r.first_value().map(String::from));
        let kind = asset_id
            .as_ref()
            .and_then(|id| v2_assets.iter().find(|(a, _)| a == id))
            .map(|(_, k)| k.clone())
            .unwrap_or_else(|| "Instance".into());
        AssetInformation { asset_kind: kind, global_asset_id: asset_id, ..Default::default() }
    };

    let mut submodels = Vec::new();
    if let Some(sms) = n.child("submodels") {
        submodels.extend(sms.children_named("reference").filter_map(parse_reference));
    }
    if let Some(sms) = n.child("submodelRefs") {
        submodels.extend(sms.children_named("submodelRef").filter_map(parse_reference));
    }

    Some(AssetAdministrationShell {
        id,
        id_short: opt_text(n, "idShort"),
        administration: parse_administration(n),
        display_name: lang_strings(n.child("displayName")),
        description: lang_strings(n.child("description")),
        derived_from: child_reference(n, "derivedFrom"),
        asset_information,
        submodels,
    })
}

fn parse_submodel(n: &Node, ctx: &mut Ctx) -> Option<Submodel> {
    let id = identifier(n)?;
    Some(Submodel {
        id,
        id_short: opt_text(n, "idShort"),
        administration: parse_administration(n),
        display_name: lang_strings(n.child("displayName")),
        description: lang_strings(n.child("description")),
        kind: opt_text(n, "kind"),
        semantic_id: child_semantic_id(n, "semanticId"),
        supplemental_semantic_ids: child_supplemental_semantic_ids(n),
        qualifiers: parse_qualifiers(n),
        submodel_elements: n
            .child("submodelElements")
            .map(|c| collect_elements(c, ctx))
            .unwrap_or_default(),
    })
}

fn collect_elements(container: &Node, ctx: &mut Ctx) -> Vec<SubmodelElement> {
    let mut out = Vec::new();
    for c in &container.children {
        if is_wrapper(c) {
            for gc in &c.children {
                if is_element(gc) {
                    out.extend(parse_element(gc, ctx));
                } else {
                    ctx.warnings.push(format!("ignored unknown submodel element <{}>", gc.name));
                }
            }
        } else if is_element(c) {
            out.extend(parse_element(c, ctx));
        } else if !c.name.eq_ignore_ascii_case("text") {
            ctx.warnings.push(format!("ignored unknown submodel element <{}>", c.name));
        }
    }
    out
}

/// Find element nodes below `n`, descending through non-element wrappers
/// (`operationVariable`, `value`, `submodelElement`, …).
fn find_elements_deep(n: &Node, ctx: &mut Ctx, out: &mut Vec<SubmodelElement>, depth: usize) {
    if depth > 4 {
        return;
    }
    for c in &n.children {
        if is_element(c) {
            out.extend(parse_element(c, ctx));
        } else {
            find_elements_deep(c, ctx, out, depth + 1);
        }
    }
}

fn operation_variables(n: &Node, names: &[&str], ctx: &mut Ctx) -> Vec<OperationVariable> {
    let mut els = Vec::new();
    for c in n.children.iter().filter(|c| names.iter().any(|x| c.name.eq_ignore_ascii_case(x))) {
        find_elements_deep(c, ctx, &mut els, 0);
    }
    els.into_iter().map(|e| OperationVariable { value: Box::new(e) }).collect()
}

fn content_type(n: &Node) -> String {
    opt_text(n, "contentType")
        .or_else(|| opt_text(n, "mimeType"))
        .unwrap_or_default()
}

fn parse_element(n: &Node, ctx: &mut Ctx) -> Option<SubmodelElement> {
    let name = n.name.to_ascii_lowercase();
    let kind = match name.as_str() {
        "property" => ElementKind::Property {
            value_type: normalize_value_type(&n.text_of("valueType").unwrap_or_default()),
            value: n.raw_text_of("value"),
            value_id: child_reference(n, "valueId"),
        },
        "multilanguageproperty" => ElementKind::MultiLanguageProperty {
            value: lang_strings(n.child("value")),
        },
        "range" => ElementKind::Range {
            value_type: normalize_value_type(&n.text_of("valueType").unwrap_or_default()),
            min: n.raw_text_of("min"),
            max: n.raw_text_of("max"),
        },
        "file" => ElementKind::File { content_type: content_type(n), value: n.raw_text_of("value") },
        "blob" => ElementKind::Blob { content_type: content_type(n), value: n.raw_text_of("value") },
        "referenceelement" => ElementKind::ReferenceElement { value: child_reference(n, "value") },
        "relationshipelement" => ElementKind::RelationshipElement {
            first: child_reference(n, "first"),
            second: child_reference(n, "second"),
        },
        "annotatedrelationshipelement" => ElementKind::AnnotatedRelationshipElement {
            first: child_reference(n, "first"),
            second: child_reference(n, "second"),
            annotations: n
                .child("annotations")
                .or_else(|| n.child("annotation"))
                .map(|c| collect_elements(c, ctx))
                .unwrap_or_default(),
        },
        "submodelelementcollection" => ElementKind::SubmodelElementCollection {
            value: n.child("value").map(|c| collect_elements(c, ctx)).unwrap_or_default(),
        },
        "submodelelementlist" => ElementKind::SubmodelElementList {
            order_relevant: n.text_of("orderRelevant").map(|v| v.eq_ignore_ascii_case("true") || v == "1"),
            semantic_id_list_element: child_reference(n, "semanticIdListElement"),
            type_value_list_element: n.text_of("typeValueListElement").unwrap_or_default(),
            value_type_list_element: opt_text(n, "valueTypeListElement").map(|v| normalize_value_type(&v)),
            value: n.child("value").map(|c| collect_elements(c, ctx)).unwrap_or_default(),
        },
        "entity" => ElementKind::Entity {
            entity_type: n.text_of("entityType").unwrap_or_default(),
            global_asset_id: opt_text(n, "globalAssetId")
                .or_else(|| child_reference(n, "assetRef").and_then(|r| r.first_value().map(String::from))),
            specific_asset_ids: parse_specific_asset_ids(n),
            statements: n.child("statements").map(|c| collect_elements(c, ctx)).unwrap_or_default(),
        },
        "operation" => ElementKind::Operation {
            input_variables: operation_variables(n, &["inputVariables", "inputVariable"], ctx),
            output_variables: operation_variables(n, &["outputVariables", "outputVariable"], ctx),
            inoutput_variables: operation_variables(n, &["inoutputVariables", "inoutputVariable"], ctx),
        },
        "capability" => ElementKind::Capability {},
        "basiceventelement" | "basicevent" => ElementKind::BasicEventElement {
            observed: child_reference(n, "observed"),
            direction: opt_text(n, "direction"),
            state: opt_text(n, "state"),
            message_topic: opt_text(n, "messageTopic"),
            message_broker: child_reference(n, "messageBroker"),
            last_update: opt_text(n, "lastUpdate"),
            min_interval: opt_text(n, "minInterval"),
            max_interval: opt_text(n, "maxInterval"),
        },
        _ => return None,
    };
    Some(SubmodelElement {
        id_short: opt_text(n, "idShort"),
        category: opt_text(n, "category"),
        display_name: lang_strings(n.child("displayName")),
        description: lang_strings(n.child("description")),
        semantic_id: child_semantic_id(n, "semanticId"),
        supplemental_semantic_ids: child_supplemental_semantic_ids(n),
        qualifiers: parse_qualifiers(n),
        kind,
    })
}

fn parse_iec61360(content: &Node) -> Option<DataSpecificationIec61360> {
    let ds = content
        .children
        .iter()
        .find(|c| c.name.eq_ignore_ascii_case("dataSpecificationIec61360"))?;
    Some(DataSpecificationIec61360 {
        preferred_name: lang_strings(ds.child("preferredName")),
        short_name: lang_strings(ds.child("shortName")),
        unit: opt_text(ds, "unit"),
        unit_id: child_reference(ds, "unitId"),
        source_of_definition: opt_text(ds, "sourceOfDefinition"),
        symbol: opt_text(ds, "symbol"),
        data_type: opt_text(ds, "dataType"),
        definition: lang_strings(ds.child("definition")),
        value_format: opt_text(ds, "valueFormat"),
        value_reference_pairs: parse_value_reference_pairs(ds),
        ..Default::default()
    })
}

fn parse_concept_description(n: &Node) -> Option<ConceptDescription> {
    let id = identifier(n)?;

    let mut is_case_of = Vec::new();
    for c in n.children_named("isCaseOf") {
        if c.child("keys").is_some() {
            is_case_of.extend(parse_reference(c)); // V2: one reference per element
        } else {
            is_case_of.extend(c.children_named("reference").filter_map(parse_reference));
        }
    }

    let mut eds_nodes: Vec<&Node> = Vec::new();
    for c in &n.children {
        if c.name.eq_ignore_ascii_case("embeddedDataSpecifications") {
            eds_nodes.extend(c.children_named("embeddedDataSpecification"));
        } else if c.name.eq_ignore_ascii_case("embeddedDataSpecification") {
            eds_nodes.push(c);
        }
    }
    let embedded_data_specifications = eds_nodes
        .into_iter()
        .filter_map(|e| {
            let content = parse_iec61360(e.child("dataSpecificationContent")?)?;
            let data_spec = child_reference(e, "dataSpecification").or_else(|| {
                Some(Reference {
                    ref_type: "ExternalReference".to_string(),
                    keys: vec![Key {
                        key_type: "GlobalReference".to_string(),
                        value: "https://admin-shell.io/DataSpecificationTemplates/DataSpecificationIec61360/3/0".to_string(),
                    }],
                })
            });
            Some(EmbeddedDataSpecification {
                data_specification: data_spec,
                data_specification_content: content,
            })
        })
        .collect();

    Some(ConceptDescription {
        eclass_codes: eclass_codes(&id, &is_case_of),
        id,
        id_short: opt_text(n, "idShort"),
        display_name: lang_strings(n.child("displayName")),
        description: lang_strings(n.child("description")),
        embedded_data_specifications,
        is_case_of,
    })
}
