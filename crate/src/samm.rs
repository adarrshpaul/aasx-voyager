//! SAMM (Semantic Aspect Meta Model) to AAS V3 / AASX Generator
//!
//! Complies with the IDTA / Catena-X "AAS SAMM Guideline 1.0"
//! (https://industrialdigitaltwin.io/aas-guides-antora/AAS_SAMM_Guideline/1.0/tool-support-auto-generation.html)
//!
//! Translates SAMM Aspect Models (RDF Turtle .ttl syntax) into AAS V3
//! Submodel Templates and packages them into IDTA-01005 v3.0 AASX archives.

use std::collections::HashMap;

use crate::sample::{xml_escape, write_zip};

pub const SAMPLE_MOVEMENT_TTL: &str = r#"@prefix : <urn:samm:org.eclipse.examples:1.0.0#> .
@prefix samm: <urn:samm:org.eclipse.esmf.samm:meta-model:2.3.0#> .
@prefix samm-c: <urn:samm:org.eclipse.esmf.samm:characteristic:2.3.0#> .
@prefix samm-e: <urn:samm:org.eclipse.esmf.samm:entity:2.3.0#> .
@prefix unit: <urn:samm:org.eclipse.esmf.unit:unit:1.0.0#> .
@prefix xsd: <http://www.w3.org/2001/XMLSchema#> .

# Aspect Definition (Maps to AAS Submodel)
:Movement a samm:Aspect ;
   samm:preferredName "Movement"@en ;
   samm:description "Aspect model for tracking asset kinematics, velocity, and geographical positioning."@en ;
   samm:properties ( :speed :heading :altitude :position ) ;
   samm:operations () ;
   samm:events () .

# Property 1: Speed (Physical Measurement)
:speed a samm:Property ;
   samm:preferredName "Speed"@en ;
   samm:description "Current operational speed over ground"@en ;
   samm:characteristic :SpeedCharacteristic ;
   samm:exampleValue "42.5"^^xsd:float .

:SpeedCharacteristic a samm-c:Measurement ;
   samm:dataType xsd:float ;
   samm-c:unit unit:kilometrePerHour .

# Property 2: Heading (Quantifiable bearing)
:heading a samm:Property ;
   samm:preferredName "Heading"@en ;
   samm:description "Compass bearing relative to true north in degrees"@en ;
   samm:characteristic :HeadingCharacteristic ;
   samm:exampleValue "180.0"^^xsd:float .

:HeadingCharacteristic a samm-c:Quantifiable ;
   samm:dataType xsd:float ;
   samm-c:unit unit:degree .

# Property 3: Altitude (Vertical elevation)
:altitude a samm:Property ;
   samm:preferredName "Altitude"@en ;
   samm:description "Elevation above mean sea level"@en ;
   samm:characteristic :AltitudeCharacteristic ;
   samm:exampleValue "125.0"^^xsd:float .

:AltitudeCharacteristic a samm-c:Measurement ;
   samm:dataType xsd:float ;
   samm-c:unit unit:metre .

# Property 4: Position (Complex Entity Collection)
:position a samm:Property ;
   samm:preferredName "Position"@en ;
   samm:description "2D GPS geographic coordinates"@en ;
   samm:characteristic :PositionCharacteristic .

:PositionCharacteristic a samm-c:SingleEntity ;
   samm:dataType :GeoCoordinates .

# Entity Definition (Maps to AAS SubmodelElementCollection)
:GeoCoordinates a samm:Entity ;
   samm:preferredName "GeoCoordinates"@en ;
   samm:description "Latitude and longitude coordinates in decimal degrees"@en ;
   samm:properties ( :latitude :longitude ) .

:latitude a samm:Property ;
   samm:preferredName "Latitude"@en ;
   samm:description "GPS Latitude"@en ;
   samm:characteristic [ a samm-c:Quantifiable ; samm:dataType xsd:double ; samm-c:unit unit:degree ] ;
   samm:exampleValue "48.7758"^^xsd:double .

:longitude a samm:Property ;
   samm:preferredName "Longitude"@en ;
   samm:description "GPS Longitude"@en ;
   samm:characteristic [ a samm-c:Quantifiable ; samm:dataType xsd:double ; samm-c:unit unit:degree ] ;
   samm:exampleValue "9.1829"^^xsd:double .
"#;

#[derive(Debug, Clone, Default)]
pub struct SammAspect {
    pub urn: String,
    pub id_short: String,
    pub preferred_name: String,
    pub description: String,
    pub properties: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct SammCharacteristic {
    pub urn: String,
    pub kind: String,      // e.g. Measurement, Quantifiable, SingleEntity
    pub data_type: String, // e.g. xsd:float, :GeoCoordinates
    pub unit: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct SammProperty {
    pub urn: String,
    pub id_short: String,
    pub preferred_name: String,
    pub description: String,
    pub characteristic_ref: Option<String>,
    pub inline_char: Option<SammCharacteristic>,
    pub example_value: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct SammEntity {
    pub urn: String,
    pub id_short: String,
    pub preferred_name: String,
    pub description: String,
    pub properties: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct SammModel {
    pub prefixes: HashMap<String, String>,
    pub aspects: Vec<SammAspect>,
    pub properties: HashMap<String, SammProperty>,
    pub characteristics: HashMap<String, SammCharacteristic>,
    pub entities: HashMap<String, SammEntity>,
}

impl SammModel {
    pub fn resolve_iri(&self, token: &str) -> String {
        let token = token.trim();
        if token.starts_with('<') && token.ends_with('>') {
            return token[1..token.len() - 1].to_string();
        }
        if let Some((pfx, local)) = token.split_once(':') {
            if let Some(base) = self.prefixes.get(pfx) {
                return format!("{base}{local}");
            }
        }
        token.to_string()
    }

    pub fn local_name(iri_or_token: &str) -> String {
        let t = iri_or_token.trim_matches(['<', '>']);
        if let Some((_, local)) = t.rsplit_once('#') {
            return local.to_string();
        }
        if let Some((_, local)) = t.rsplit_once('/') {
            return local.to_string();
        }
        if let Some((_, local)) = t.split_once(':') {
            return local.to_string();
        }
        t.to_string()
    }
}

/// Tokenizer for Turtle format
#[derive(Debug, Clone, PartialEq)]
enum Token {
    Ident(String),
    Literal(String),
    Punct(char),
}

fn tokenize_turtle(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(&ch) = chars.peek() {
        if ch.is_whitespace() {
            chars.next();
            continue;
        }

        // Comment
        if ch == '#' {
            while let Some(&c) = chars.peek() {
                chars.next();
                if c == '\n' {
                    break;
                }
            }
            continue;
        }

        // String literal
        if ch == '"' {
            chars.next();
            let mut s = String::new();
            while let Some(&c) = chars.peek() {
                chars.next();
                if c == '\\' {
                    if let Some(escaped) = chars.next() {
                        match escaped {
                            'n' => s.push('\n'),
                            'r' => s.push('\r'),
                            't' => s.push('\t'),
                            '\\' => s.push('\\'),
                            '"' => s.push('"'),
                            'u' => {
                                let mut hex = String::new();
                                for _ in 0..4 {
                                    if let Some(&h) = chars.peek() {
                                        if h.is_ascii_hexdigit() {
                                            chars.next();
                                            hex.push(h);
                                        }
                                    }
                                }
                                if let Ok(cp) = u32::from_str_radix(&hex, 16) {
                                    if let Some(ch_u) = char::from_u32(cp) {
                                        s.push(ch_u);
                                    }
                                }
                            }
                            other => s.push(other),
                        }
                    }
                } else if c == '"' {
                    break;
                } else {
                    s.push(c);
                }
            }
            // Check for lang tag (@en) or datatype (^^xsd:float)
            let mut suffix = String::new();
            if let Some(&'@') = chars.peek() {
                chars.next();
                suffix.push('@');
                while let Some(&c) = chars.peek() {
                    if c.is_alphanumeric() || c == '-' {
                        chars.next();
                        suffix.push(c);
                    } else {
                        break;
                    }
                }
            } else if let Some(&'^') = chars.peek() {
                chars.next();
                if let Some(&'^') = chars.peek() {
                    chars.next();
                    // consume type
                    while let Some(&c) = chars.peek() {
                        if !c.is_whitespace() && c != ';' && c != '.' && c != ')' {
                            chars.next();
                        } else {
                            break;
                        }
                    }
                }
            }
            tokens.push(Token::Literal(s));
            continue;
        }

        // Punctuation
        if ch == '.' || ch == ';' || ch == ',' || ch == '(' || ch == ')' || ch == '[' || ch == ']' {
            chars.next();
            tokens.push(Token::Punct(ch));
            continue;
        }

        // IRI <...>
        if ch == '<' {
            let mut s = String::new();
            while let Some(&c) = chars.peek() {
                chars.next();
                s.push(c);
                if c == '>' {
                    break;
                }
            }
            tokens.push(Token::Ident(s));
            continue;
        }

        // Identifiers / Prefixes
        let mut s = String::new();
        while let Some(&c) = chars.peek() {
            if !c.is_whitespace() && c != '.' && c != ';' && c != ',' && c != '(' && c != ')' && c != '[' && c != ']' && c != '#' {
                chars.next();
                s.push(c);
            } else {
                break;
            }
        }
        if !s.is_empty() {
            tokens.push(Token::Ident(s));
        }
    }
    tokens
}

/// Parse Turtle tokens into a high-level SammModel
pub fn parse_samm_ttl(input: &str) -> Result<SammModel, String> {
    let tokens = tokenize_turtle(input);
    let mut model = SammModel::default();
    let mut idx = 0;

    // First pass: extract prefixes
    while idx < tokens.len() {
        if let Token::Ident(ref id) = tokens[idx] {
            if id.eq_ignore_ascii_case("@prefix") || id.eq_ignore_ascii_case("prefix") {
                idx += 1;
                if idx >= tokens.len() {
                    break;
                }
                let pfx_name = if let Token::Ident(ref p) = tokens[idx] {
                    p.trim_end_matches(':').to_string()
                } else {
                    String::new()
                };
                idx += 1;
                if idx < tokens.len() {
                    if let Token::Ident(ref iri) = tokens[idx] {
                        let clean_iri = iri.trim_matches(['<', '>']).to_string();
                        model.prefixes.insert(pfx_name, clean_iri);
                    }
                }
                while idx < tokens.len() && tokens[idx] != Token::Punct('.') {
                    idx += 1;
                }
                idx += 1; // skip '.'
                continue;
            }
        }
        idx += 1;
    }

    // Second pass: extract subjects & predicate-objects
    idx = 0;
    while idx < tokens.len() {
        // Skip prefix definitions
        if let Token::Ident(ref id) = tokens[idx] {
            if id.eq_ignore_ascii_case("@prefix") || id.eq_ignore_ascii_case("prefix") {
                while idx < tokens.len() && tokens[idx] != Token::Punct('.') {
                    idx += 1;
                }
                idx += 1;
                continue;
            }
        }

        if idx >= tokens.len() {
            break;
        }

        let subject = if let Token::Ident(ref s) = tokens[idx] {
            s.clone()
        } else {
            idx += 1;
            continue;
        };

        idx += 1;
        let resolved_subject = model.resolve_iri(&subject);
        let id_short = SammModel::local_name(&subject);

        // Collect predicate-object pairs until '.'
        let mut pairs: Vec<(String, Vec<Token>)> = Vec::new();
        let mut current_pred = String::new();
        let mut current_objs = Vec::new();

        let mut bracket_depth: usize = 0;
        let mut paren_depth: usize = 0;

        while idx < tokens.len() {
            let tok = &tokens[idx];
            if *tok == Token::Punct('[') {
                bracket_depth += 1;
                current_objs.push(tok.clone());
                idx += 1;
            } else if *tok == Token::Punct(']') {
                bracket_depth = bracket_depth.saturating_sub(1);
                current_objs.push(tok.clone());
                idx += 1;
            } else if *tok == Token::Punct('(') {
                paren_depth += 1;
                current_objs.push(tok.clone());
                idx += 1;
            } else if *tok == Token::Punct(')') {
                paren_depth = paren_depth.saturating_sub(1);
                current_objs.push(tok.clone());
                idx += 1;
            } else if *tok == Token::Punct('.') && bracket_depth == 0 && paren_depth == 0 {
                if !current_pred.is_empty() {
                    pairs.push((current_pred, current_objs));
                }
                idx += 1;
                break;
            } else if *tok == Token::Punct(';') && bracket_depth == 0 && paren_depth == 0 {
                if !current_pred.is_empty() {
                    pairs.push((current_pred, current_objs));
                    current_pred = String::new();
                    current_objs = Vec::new();
                }
                idx += 1;
            } else {
                if current_pred.is_empty() {
                    if let Token::Ident(ref p) = tok {
                        current_pred = p.clone();
                    }
                } else {
                    current_objs.push(tok.clone());
                }
                idx += 1;
            }
        }

        // Determine entity type (a samm:Aspect, a samm:Property, a samm-c:..., a samm:Entity)
        let mut type_val = String::new();
        let mut preferred_name = String::new();
        let mut description = String::new();
        let mut properties_list = Vec::new();
        let mut char_ref = None;
        let mut example_val = None;
        let mut data_type = String::new();
        let mut unit_val = None;
        let mut inline_char = None;

        for (pred, objs) in pairs {
            let p_clean = pred.trim();
            if p_clean == "a" {
                if let Some(Token::Ident(t)) = objs.first() {
                    type_val = t.clone();
                }
            } else if p_clean.ends_with("preferredName") {
                if let Some(Token::Literal(l)) = objs.first() {
                    preferred_name = l.clone();
                }
            } else if p_clean.ends_with("description") {
                if let Some(Token::Literal(l)) = objs.first() {
                    description = l.clone();
                }
            } else if p_clean.ends_with("properties") {
                // Collect property names inside ( ... )
                for o in objs {
                    if let Token::Ident(ref prop_ident) = o {
                        if prop_ident != "(" && prop_ident != ")" {
                            properties_list.push(model.resolve_iri(prop_ident));
                        }
                    }
                }
            } else if p_clean.ends_with("characteristic") {
                // Check if inline blank node [ a samm-c:... ; samm:dataType ... ] or ref
                let mut is_blank = false;
                let mut blank_kind = String::new();
                let mut blank_dt = String::new();
                let mut blank_unit = None;

                let mut b_idx = 0;
                while b_idx < objs.len() {
                    if objs[b_idx] == Token::Punct('[') {
                        is_blank = true;
                    } else if let Token::Ident(ref k) = objs[b_idx] {
                        if k == "a" && b_idx + 1 < objs.len() {
                            if let Token::Ident(ref kt) = objs[b_idx + 1] {
                                blank_kind = SammModel::local_name(kt);
                            }
                        } else if k.ends_with("dataType") && b_idx + 1 < objs.len() {
                            if let Token::Ident(ref dt) = objs[b_idx + 1] {
                                blank_dt = model.resolve_iri(dt);
                            }
                        } else if k.ends_with("unit") && b_idx + 1 < objs.len() {
                            if let Token::Ident(ref u) = objs[b_idx + 1] {
                                blank_unit = Some(SammModel::local_name(u));
                            }
                        }
                    }
                    b_idx += 1;
                }

                if is_blank {
                    inline_char = Some(SammCharacteristic {
                        urn: format!("{resolved_subject}_inlineChar"),
                        kind: blank_kind,
                        data_type: blank_dt,
                        unit: blank_unit,
                    });
                } else if let Some(Token::Ident(ref c)) = objs.first() {
                    char_ref = Some(model.resolve_iri(c));
                }
            } else if p_clean.ends_with("exampleValue") {
                if let Some(Token::Literal(l)) = objs.first() {
                    example_val = Some(l.clone());
                }
            } else if p_clean.ends_with("dataType") {
                if let Some(Token::Ident(dt)) = objs.first() {
                    data_type = model.resolve_iri(dt);
                }
            } else if p_clean.ends_with("unit") {
                if let Some(Token::Ident(u)) = objs.first() {
                    unit_val = Some(SammModel::local_name(u));
                }
            }
        }

        // Categorize into model
        if type_val.ends_with("Aspect") {
            model.aspects.push(SammAspect {
                urn: resolved_subject,
                id_short: id_short.clone(),
                preferred_name: if preferred_name.is_empty() { id_short } else { preferred_name },
                description,
                properties: properties_list,
            });
        } else if type_val.ends_with("Property") {
            model.properties.insert(
                resolved_subject.clone(),
                SammProperty {
                    urn: resolved_subject,
                    id_short: id_short.clone(),
                    preferred_name: if preferred_name.is_empty() { id_short } else { preferred_name },
                    description,
                    characteristic_ref: char_ref,
                    inline_char,
                    example_value: example_val,
                },
            );
        } else if type_val.contains("samm-c:") || type_val.ends_with("Characteristic") || type_val.ends_with("Measurement") || type_val.ends_with("Quantifiable") || type_val.ends_with("SingleEntity") || type_val.ends_with("Trait") {
            let kind = SammModel::local_name(&type_val);
            model.characteristics.insert(
                resolved_subject.clone(),
                SammCharacteristic {
                    urn: resolved_subject,
                    kind,
                    data_type,
                    unit: unit_val,
                },
            );
        } else if type_val.ends_with("Entity") {
            model.entities.insert(
                resolved_subject.clone(),
                SammEntity {
                    urn: resolved_subject,
                    id_short: id_short.clone(),
                    preferred_name: if preferred_name.is_empty() { id_short } else { preferred_name },
                    description,
                    properties: properties_list,
                },
            );
        }
    }

    if model.aspects.is_empty() {
        return Err("No samm:Aspect definition found in Turtle input.".to_string());
    }

    Ok(model)
}

/// Map SAMM / XSD data types to standard AAS XML data types & IEC 61360 types
fn map_data_type(samm_type: &str) -> (&'static str, &'static str) {
    let t = samm_type.trim();
    if t.ends_with("float") {
        ("xs:float", "REAL_MEASURE")
    } else if t.ends_with("double") {
        ("xs:double", "REAL_MEASURE")
    } else if t.ends_with("integer") || t.ends_with("int") {
        ("xs:int", "INTEGER_COUNT")
    } else if t.ends_with("boolean") {
        ("xs:boolean", "BOOLEAN")
    } else if t.ends_with("dateTime") {
        ("xs:dateTime", "DATE")
    } else {
        ("xs:string", "STRING")
    }
}

/// Map unit identifiers to display symbols (e.g. unit:kilometrePerHour -> km/h)
fn map_unit_symbol(u: &str) -> &str {
    let u_clean = SammModel::local_name(u);
    match u_clean.to_lowercase().as_str() {
        "kilometreperhour" => "km/h",
        "metre" | "meter" => "m",
        "millimetre" | "millimeter" => "mm",
        "degree" => "deg",
        "celsius" => "°C",
        "bar" => "bar",
        "pascal" => "Pa",
        "kilogram" => "kg",
        "second" => "s",
        "minute" => "min",
        "hour" => "h",
        "volt" => "V",
        "ampere" => "A",
        "watt" => "W",
        "percent" => "%",
        _ => "unit",
    }
}

/// Generate AAS V3 Environment XML from a parsed SammModel
pub fn samm_to_aas_xml(model: &SammModel) -> String {
    let mut xml = String::from(r#"<?xml version="1.0" encoding="utf-8"?>
<aas:environment xmlns:aas="https://admin-shell.io/aas/3/0"
  xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
  xmlns:xs="http://www.w3.org/2001/XMLSchema">
"#);

    let aspect = &model.aspects[0];
    let aas_id = format!("https://example.com/aas/{}", aspect.id_short.to_lowercase());
    let asset_id = format!("https://example.com/asset/{}", aspect.id_short.to_lowercase());

    // 1. AssetAdministrationShells
    xml.push_str("  <aas:assetAdministrationShells>\n");
    xml.push_str("    <aas:assetAdministrationShell>\n");
    xml.push_str(&format!("      <aas:id>{}</aas:id>\n", xml_escape(&aas_id)));
    xml.push_str(&format!("      <aas:idShort>{}Shell</aas:idShort>\n", xml_escape(&aspect.id_short)));
    xml.push_str("      <aas:assetInformation>\n");
    xml.push_str("        <aas:assetKind>Instance</aas:assetKind>\n");
    xml.push_str(&format!("        <aas:globalAssetId>{}</aas:globalAssetId>\n", xml_escape(&asset_id)));
    xml.push_str("      </aas:assetInformation>\n");
    xml.push_str("      <aas:submodels>\n");
    xml.push_str("        <aas:reference>\n");
    xml.push_str("          <aas:type>ModelReference</aas:type>\n");
    xml.push_str("          <aas:keys>\n");
    xml.push_str("            <aas:key>\n");
    xml.push_str("              <aas:type>Submodel</aas:type>\n");
    xml.push_str(&format!("              <aas:value>{}</aas:value>\n", xml_escape(&aspect.urn)));
    xml.push_str("            </aas:key>\n");
    xml.push_str("          </aas:keys>\n");
    xml.push_str("        </aas:reference>\n");
    xml.push_str("      </aas:submodels>\n");
    xml.push_str("    </aas:assetAdministrationShell>\n");
    xml.push_str("  </aas:assetAdministrationShells>\n");

    // 2. Submodels
    xml.push_str("  <aas:submodels>\n");
    xml.push_str("    <aas:submodel>\n");
    xml.push_str(&format!("      <aas:id>{}</aas:id>\n", xml_escape(&aspect.urn)));
    xml.push_str(&format!("      <aas:idShort>{}</aas:idShort>\n", xml_escape(&aspect.id_short)));
    xml.push_str("      <aas:kind>Instance</aas:kind>\n");
    xml.push_str("      <aas:semanticId>\n");
    xml.push_str("        <aas:type>ExternalReference</aas:type>\n");
    xml.push_str("        <aas:keys>\n");
    xml.push_str("          <aas:key>\n");
    xml.push_str("            <aas:type>GlobalReference</aas:type>\n");
    xml.push_str(&format!("            <aas:value>{}</aas:value>\n", xml_escape(&aspect.urn)));
    xml.push_str("          </aas:key>\n");
    xml.push_str("        </aas:keys>\n");
    xml.push_str("      </aas:semanticId>\n");
    if !aspect.description.is_empty() {
        xml.push_str("      <aas:description>\n");
        xml.push_str("        <aas:langStringTextType>\n");
        xml.push_str("          <aas:language>en</aas:language>\n");
        xml.push_str(&format!("          <aas:text>{}</aas:text>\n", xml_escape(&aspect.description)));
        xml.push_str("        </aas:langStringTextType>\n");
        xml.push_str("      </aas:description>\n");
    }

    xml.push_str("      <aas:submodelElements>\n");

    // Render Submodel Elements from SAMM properties
    let mut concept_queue = Vec::new();
    let mut visited_entities = std::collections::HashSet::new();

    fn render_property(
        prop_urn: &str,
        model: &SammModel,
        xml: &mut String,
        concept_queue: &mut Vec<(String, String, String, String, Option<String>)>,
        visited_entities: &mut std::collections::HashSet<String>,
        depth: usize,
        indent: &str,
    ) {
        if depth > 32 {
            return;
        }
        if let Some(prop) = model.properties.get(prop_urn) {
            // Find characteristic
            let ch = prop.inline_char.as_ref().or_else(|| {
                prop.characteristic_ref.as_ref().and_then(|r| model.characteristics.get(r))
            });

            // Check if characteristic points to an Entity
            let mut is_entity = false;
            let mut entity_urn = String::new();

            if let Some(c) = ch {
                if c.kind == "SingleEntity" || model.entities.contains_key(&c.data_type) {
                    is_entity = true;
                    entity_urn = c.data_type.clone();
                }
            }

            if is_entity {
                if visited_entities.contains(&entity_urn) {
                    return; // Cycle guard prevents infinite recursion
                }
                visited_entities.insert(entity_urn.clone());

                // Render SubmodelElementCollection
                xml.push_str(&format!("{indent}<aas:submodelElementCollection>\n"));
                xml.push_str(&format!("{indent}  <aas:idShort>{}</aas:idShort>\n", xml_escape(&prop.id_short)));
                xml.push_str(&format!("{indent}  <aas:semanticId>\n"));
                xml.push_str(&format!("{indent}    <aas:type>ModelReference</aas:type>\n"));
                xml.push_str(&format!("{indent}    <aas:keys>\n"));
                xml.push_str(&format!("{indent}      <aas:key>\n"));
                xml.push_str(&format!("{indent}        <aas:type>ConceptDescription</aas:type>\n"));
                xml.push_str(&format!("{indent}        <aas:value>{}</aas:value>\n", xml_escape(&prop.urn)));
                xml.push_str(&format!("{indent}      </aas:key>\n"));
                xml.push_str(&format!("{indent}    </aas:keys>\n"));
                xml.push_str(&format!("{indent}  </aas:semanticId>\n"));
                xml.push_str(&format!("{indent}  <aas:value>\n"));

                if let Some(ent) = model.entities.get(&entity_urn) {
                    for child_prop_urn in &ent.properties {
                        render_property(child_prop_urn, model, xml, concept_queue, visited_entities, depth + 1, &format!("{indent}    "));
                    }
                }

                xml.push_str(&format!("{indent}  </aas:value>\n"));
                xml.push_str(&format!("{indent}</aas:submodelElementCollection>\n"));
                visited_entities.remove(&entity_urn);

                concept_queue.push((
                    prop.urn.clone(),
                    prop.id_short.clone(),
                    prop.preferred_name.clone(),
                    prop.description.clone(),
                    None,
                ));
            } else {
                // Scalar Property
                let (dt, _) = ch.map(|c| map_data_type(&c.data_type)).unwrap_or(("xs:string", "STRING"));
                let val = prop.example_value.as_deref().unwrap_or("0");
                let unit = ch.and_then(|c| c.unit.as_ref().map(|u| map_unit_symbol(u).to_string()));

                xml.push_str(&format!("{indent}<aas:property>\n"));
                xml.push_str(&format!("{indent}  <aas:idShort>{}</aas:idShort>\n", xml_escape(&prop.id_short)));
                xml.push_str(&format!("{indent}  <aas:semanticId>\n"));
                xml.push_str(&format!("{indent}    <aas:type>ModelReference</aas:type>\n"));
                xml.push_str(&format!("{indent}    <aas:keys>\n"));
                xml.push_str(&format!("{indent}      <aas:key>\n"));
                xml.push_str(&format!("{indent}        <aas:type>ConceptDescription</aas:type>\n"));
                xml.push_str(&format!("{indent}        <aas:value>{}</aas:value>\n", xml_escape(&prop.urn)));
                xml.push_str(&format!("{indent}      </aas:key>\n"));
                xml.push_str(&format!("{indent}    </aas:keys>\n"));
                xml.push_str(&format!("{indent}  </aas:semanticId>\n"));
                xml.push_str(&format!("{indent}  <aas:valueType>{}</aas:valueType>\n", dt));
                xml.push_str(&format!("{indent}  <aas:value>{}</aas:value>\n", xml_escape(val)));
                xml.push_str(&format!("{indent}</aas:property>\n"));

                concept_queue.push((
                    prop.urn.clone(),
                    prop.id_short.clone(),
                    prop.preferred_name.clone(),
                    prop.description.clone(),
                    unit,
                ));
            }
        }
    }

    for prop_urn in &aspect.properties {
        render_property(prop_urn, model, &mut xml, &mut concept_queue, &mut visited_entities, 0, "        ");
    }

    xml.push_str("      </aas:submodelElements>\n");
    xml.push_str("    </aas:submodel>\n");
    xml.push_str("  </aas:submodels>\n");

    // 3. ConceptDescriptions with IEC 61360 Data Specification (Deduplicated)
    xml.push_str("  <aas:conceptDescriptions>\n");
    let mut seen_concept_ids = std::collections::HashSet::new();
    for (urn, id_short, pref_name, def, unit_opt) in concept_queue {
        if !seen_concept_ids.insert(urn.clone()) {
            continue;
        }
        xml.push_str("    <aas:conceptDescription>\n");
        xml.push_str(&format!("      <aas:id>{}</aas:id>\n", xml_escape(&urn)));
        xml.push_str(&format!("      <aas:idShort>{}</aas:idShort>\n", xml_escape(&id_short)));
        xml.push_str("      <aas:embeddedDataSpecifications>\n");
        xml.push_str("        <aas:embeddedDataSpecification>\n");
        xml.push_str("          <aas:dataSpecification>\n");
        xml.push_str("            <aas:type>ExternalReference</aas:type>\n");
        xml.push_str("            <aas:keys>\n");
        xml.push_str("              <aas:key>\n");
        xml.push_str("                <aas:type>GlobalReference</aas:type>\n");
        xml.push_str("                <aas:value>https://admin-shell.io/DataSpecificationTemplates/DataSpecificationIec61360/3/0</aas:value>\n");
        xml.push_str("              </aas:key>\n");
        xml.push_str("            </aas:keys>\n");
        xml.push_str("          </aas:dataSpecification>\n");
        xml.push_str("          <aas:dataSpecificationContent>\n");
        xml.push_str("            <aas:dataSpecificationIec61360>\n");
        xml.push_str("              <aas:preferredName>\n");
        xml.push_str("                <aas:langStringPreferredNameTypeIec61360>\n");
        xml.push_str("                  <aas:language>en</aas:language>\n");
        xml.push_str(&format!("                  <aas:text>{}</aas:text>\n", xml_escape(&pref_name)));
        xml.push_str("                </aas:langStringPreferredNameTypeIec61360>\n");
        xml.push_str("              </aas:preferredName>\n");
        if !def.is_empty() {
            xml.push_str("              <aas:definition>\n");
            xml.push_str("                <aas:langStringTextType>\n");
            xml.push_str("                  <aas:language>en</aas:language>\n");
            xml.push_str(&format!("                  <aas:text>{}</aas:text>\n", xml_escape(&def)));
            xml.push_str("                </aas:langStringTextType>\n");
            xml.push_str("              </aas:definition>\n");
        }
        if let Some(ref u) = unit_opt {
            xml.push_str(&format!("              <aas:unit>{}</aas:unit>\n", xml_escape(u)));
        }
        xml.push_str("            </aas:dataSpecificationIec61360>\n");
        xml.push_str("          </aas:dataSpecificationContent>\n");
        xml.push_str("        </aas:embeddedDataSpecification>\n");
        xml.push_str("      </aas:embeddedDataSpecifications>\n");
        xml.push_str("    </aas:conceptDescription>\n");
    }
    xml.push_str("  </aas:conceptDescriptions>\n");

    xml.push_str("</aas:environment>\n");
    xml
}

/// Package generated AAS V3 XML into an IDTA-01005 v3.0 AASX binary package
pub fn generate_aasx_from_samm_ttl(ttl_input: &str) -> Result<Vec<u8>, String> {
    let model = parse_samm_ttl(ttl_input)?;
    let aspect = &model.aspects[0];
    let env_xml = samm_to_aas_xml(&model);

    let content_types = r#"<?xml version="1.0" encoding="utf-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml" />
  <Default Extension="xml" ContentType="text/xml" />
  <Override PartName="/aasx/aasx-origin" ContentType="text/plain" />
  <Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml" />
</Types>
"#;

    let root_rels = r#"<?xml version="1.0" encoding="utf-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Type="http://admin-shell.io/aasx/relationships/aasx-origin" Target="/aasx/aasx-origin" Id="Rorigin01" />
  <Relationship Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="/docProps/core.xml" Id="Rcore01" />
</Relationships>
"#;

    let origin_rels = r#"<?xml version="1.0" encoding="utf-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Type="http://admin-shell.io/aasx/relationships/aas-spec" Target="/aasx/aasenv-root.aas.xml" Id="Rspec01" />
</Relationships>
"#;

    let core_props = format!(r#"<?xml version="1.0" encoding="utf-8"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties"
  xmlns:dc="http://purl.org/dc/elements/1.1/"
  xmlns:dcterms="http://purl.org/dc/terms/"
  xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
  <dc:title>{} Aspect Model Digital Twin</dc:title>
  <dc:subject>Generated via IDTA AAS SAMM Guideline 1.0 (Rust WebAssembly)</dc:subject>
  <dc:creator>Foundry SAMM2AASX Web Generator</dc:creator>
  <cp:keywords>AASX, SAMM, ESMF, Catena-X, IDTA, Digital Twin</cp:keywords>
  <dc:description>{}</dc:description>
  <cp:revision>1.0</cp:revision>
  <cp:version>3.0</cp:version>
  <dcterms:created xsi:type="dcterms:W3CDTF">2026-10-18T12:00:00Z</dcterms:created>
  <cp:category>SAMM Aspect Model</cp:category>
  <cp:contentStatus>Draft (IDTA-01005 v3.0 self-tested)</cp:contentStatus>
</cp:coreProperties>
"#, xml_escape(&aspect.preferred_name), xml_escape(&aspect.description));

    let parts: [(&str, &[u8]); 6] = [
        ("[Content_Types].xml", content_types.as_bytes()),
        ("_rels/.rels", root_rels.as_bytes()),
        ("aasx/aasx-origin", b"Intentionally empty."),
        ("aasx/_rels/aasx-origin.rels", origin_rels.as_bytes()),
        ("aasx/aasenv-root.aas.xml", env_xml.as_bytes()),
        ("docProps/core.xml", core_props.as_bytes()),
    ];

    Ok(write_zip(&parts))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_sample_movement_ttl() {
        let model = parse_samm_ttl(SAMPLE_MOVEMENT_TTL).expect("should parse Movement.ttl");
        assert_eq!(model.aspects.len(), 1);
        let aspect = &model.aspects[0];
        assert_eq!(aspect.id_short, "Movement");
        assert_eq!(aspect.properties.len(), 4);

        assert!(model.properties.contains_key("urn:samm:org.eclipse.examples:1.0.0#speed"));
        assert!(model.properties.contains_key("urn:samm:org.eclipse.examples:1.0.0#position"));
        assert!(model.entities.contains_key("urn:samm:org.eclipse.examples:1.0.0#GeoCoordinates"));

        let geo = &model.entities["urn:samm:org.eclipse.examples:1.0.0#GeoCoordinates"];
        assert_eq!(geo.properties.len(), 2);
    }

    #[test]
    fn test_generate_movement_aasx_binary() {
        let aasx_bytes = generate_aasx_from_samm_ttl(SAMPLE_MOVEMENT_TTL).expect("should generate AASX");
        assert!(aasx_bytes.len() > 1000);
        // Verify ZIP PK magic header
        assert_eq!(&aasx_bytes[0..4], b"PK\x03\x04");

        // Verify that our own parser can parse this generated AASX!
        let parsed = crate::read_aasx(&aasx_bytes).expect("generated AASX must be valid");
        assert_eq!(parsed.environment.asset_administration_shells.len(), 1);
        assert_eq!(parsed.environment.submodels.len(), 1);
        let sm = &parsed.environment.submodels[0];
        assert_eq!(sm.id_short.as_deref(), Some("Movement"));
        assert_eq!(sm.submodel_elements.len(), 4); // speed, heading, altitude, position (collection)

        // Check concept descriptions
        for cd in &parsed.environment.concept_descriptions {
            println!("CD: {:?}", cd.id);
        }
        assert_eq!(parsed.environment.concept_descriptions.len(), 6);
    }
}
