//! Open Packaging Conventions (ECMA-376 Part 2) layer: ZIP access,
//! relationships, content types and part-name resolution.

use std::collections::BTreeMap;
use std::io::{Cursor, Read};

use serde::Serialize;
use zip::ZipArchive;

use crate::xmldom;
use crate::AasxError;

/// Largest single part we are willing to inflate (guards against zip bombs).
pub const MAX_PART_SIZE: u64 = 256 * 1024 * 1024;

pub const REL_AASX_ORIGIN: &str = "/aasx/relationships/aasx-origin";
pub const REL_AAS_SPEC: &str = "/aasx/relationships/aas-spec";
pub const REL_AAS_SUPPL: &str = "/aasx/relationships/aas-suppl";
pub const REL_THUMBNAIL: &str = "/metadata/thumbnail";
pub const REL_CORE_PROPERTIES: &str = "/metadata/core-properties";
pub const REL_DIGITAL_SIGNATURE_ORIGIN: &str = "/digital-signature/origin";
pub const REL_DIGITAL_SIGNATURE: &str = "/digital-signature/signature";

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoreProperties {
    pub title: Option<String>,
    pub subject: Option<String>,
    pub creator: Option<String>,
    pub keywords: Option<String>,
    pub description: Option<String>,
    pub last_modified_by: Option<String>,
    pub revision: Option<String>,
    pub version: Option<String>,
    pub created: Option<String>,
    pub modified: Option<String>,
    pub category: Option<String>,
    pub content_status: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageSecurity {
    pub is_signed: bool,
    pub signature_origin_path: Option<String>,
    pub signature_parts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Relationship {
    /// Source part ("" for the package root).
    pub source: String,
    pub id: String,
    #[serde(rename = "type")]
    pub rel_type: String,
    /// Normalised part name for internal targets, raw URI for external ones.
    pub target: String,
    pub external: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ContentTypes {
    /// lower-case extension → content type
    pub defaults: BTreeMap<String, String>,
    /// lower-case normalised part name → content type
    pub overrides: BTreeMap<String, String>,
}

impl ContentTypes {
    pub fn lookup(&self, part: &str) -> Option<&str> {
        let norm = normalize_part_name(part).to_ascii_lowercase();
        if let Some(ct) = self.overrides.get(&norm) {
            return Some(ct);
        }
        let ext = norm.rsplit_once('.').map(|(_, e)| e)?;
        self.defaults.get(ext).map(String::as_str)
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageFile {
    pub path: String,
    pub size: u64,
    pub compressed_size: u64,
    pub content_type: String,
}

struct Entry {
    index: usize,
    name: String,
    norm: String,
    is_dir: bool,
}

pub struct OpcPackage<'a> {
    zip: ZipArchive<Cursor<&'a [u8]>>,
    entries: Vec<Entry>,
}

impl<'a> OpcPackage<'a> {
    pub fn open(data: &'a [u8]) -> Result<Self, AasxError> {
        if data.is_empty() {
            return Err(AasxError::InvalidPackage("input is empty".into()));
        }
        if data.len() > 100 * 1024 * 1024 {
            return Err(AasxError::InvalidPackage(format!("PackageSizeLimitExceeded: package size ({} MB) exceeds limit of 100 MB", data.len() / (1024 * 1024))));
        }
        let mut zip = ZipArchive::new(Cursor::new(data))
            .map_err(|e| AasxError::InvalidPackage(format!("not a ZIP/OPC package: {e}")))?;
        if zip.len() > 10_000 {
            return Err(AasxError::InvalidPackage(format!("EntryCountLimitExceeded: package contains {} entries, exceeding limit of 10000", zip.len())));
        }
        let mut total_uncompressed: u64 = 0;
        let mut entries = Vec::with_capacity(zip.len());
        for index in 0..zip.len() {
            let f = zip
                .by_index_raw(index)
                .map_err(|e| AasxError::InvalidPackage(format!("corrupt ZIP entry #{index}: {e}")))?;
            // A name in an unknown encoding must not stop the rest of the package from opening.
            let name = f.name().map(|n| n.into_owned()).unwrap_or_else(|_| String::from_utf8_lossy(f.name_raw()).into_owned());
            total_uncompressed = total_uncompressed.saturating_add(f.size());
            if total_uncompressed > 512 * 1024 * 1024 {
                return Err(AasxError::InvalidPackage("ZipBombDetected: total uncompressed size exceeds limit of 512 MB".into()));
            }
            if f.compressed_size() > 0 && f.size() > 10 * 1024 * 1024 && (f.size() / f.compressed_size()) > 200 {
                return Err(AasxError::InvalidPackage(format!("ZipBombDetected: suspicious compression ratio on '{name}'")));
            }
            entries.push(Entry { index, norm: normalize_part_name(&name), is_dir: f.is_dir(), name });
        }
        Ok(OpcPackage { zip, entries })
    }

    fn find(&self, part: &str) -> Option<&Entry> {
        let norm = normalize_part_name(part);
        if norm.is_empty() {
            return None;
        }
        let files = || self.entries.iter().filter(|e| !e.is_dir);
        files()
            .find(|e| e.norm == norm)
            .or_else(|| files().find(|e| e.norm.eq_ignore_ascii_case(&norm)))
    }

    pub fn contains(&self, part: &str) -> bool {
        self.find(part).is_some()
    }

    /// Canonical (normalised) name of an existing part.
    pub fn canonical_name(&self, part: &str) -> Option<String> {
        self.find(part).map(|e| e.norm.clone())
    }

    pub fn part_names(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().filter(|e| !e.is_dir).map(|e| e.norm.as_str())
    }

    pub fn read_part(&mut self, part: &str) -> Result<Vec<u8>, AasxError> {
        let (index, name) = match self.find(part) {
            Some(e) => (e.index, e.name.clone()),
            None => return Err(AasxError::PartNotFound(part.to_string())),
        };
        let f = self
            .zip
            .by_index(index)
            .map_err(|e| AasxError::InvalidPackage(format!("cannot open '{name}': {e}")))?;
        if f.size() > MAX_PART_SIZE {
            return Err(AasxError::InvalidPackage(format!("DecompressionLimitExceeded: part '{name}' exceeds {MAX_PART_SIZE} bytes (zip bomb guard)")));
        }
        let mut out = Vec::with_capacity(f.size() as usize);
        f.take(MAX_PART_SIZE + 1)
            .read_to_end(&mut out)
            .map_err(|e| AasxError::InvalidPackage(format!("cannot inflate '{name}': {e}")))?;
        if out.len() as u64 > MAX_PART_SIZE {
            return Err(AasxError::InvalidPackage(format!("DecompressionLimitExceeded: part '{name}' exceeds {MAX_PART_SIZE} bytes (zip bomb guard)")));
        }
        Ok(out)
    }

    pub fn read_optional(&mut self, part: &str) -> Result<Option<Vec<u8>>, AasxError> {
        if self.contains(part) {
            self.read_part(part).map(Some)
        } else {
            Ok(None)
        }
    }

    pub fn files(&mut self, ct: &ContentTypes) -> Vec<PackageFile> {
        let mut out = Vec::new();
        for e in self.entries.iter().filter(|e| !e.is_dir) {
            let (size, compressed_size) = match self.zip.by_index_raw(e.index) {
                Ok(f) => (f.size(), f.compressed_size()),
                Err(_) => (0, 0),
            };
            out.push(PackageFile {
                path: e.norm.clone(),
                size,
                compressed_size,
                content_type: content_type_for(ct, &e.norm),
            });
        }
        out
    }
}

/// Resolve a content type: explicit override → known extension → package default → octet-stream.
pub fn content_type_for(ct: &ContentTypes, part: &str) -> String {
    let declared = ct.lookup(part);
    let generic = |c: &str| c == "application/octet-stream" || c.is_empty();
    let norm = normalize_part_name(part).to_ascii_lowercase();
    if let Some(c) = ct.overrides.get(&norm) {
        if !generic(c) {
            return c.clone();
        }
    }
    if let Some(g) = guess_content_type(part) {
        return g.to_string();
    }
    declared
        .filter(|c| !generic(c))
        .unwrap_or("application/octet-stream")
        .to_string()
}

pub fn guess_content_type(path: &str) -> Option<&'static str> {
    let ext = path.rsplit_once('.')?.1.to_ascii_lowercase();
    Some(match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "tif" | "tiff" => "image/tiff",
        "pdf" => "application/pdf",
        "xml" => "application/xml",
        "json" => "application/json",
        "txt" | "aasx-origin" => "text/plain",
        "htm" | "html" => "text/html",
        "csv" => "text/csv",
        "md" => "text/markdown",
        "rels" => "application/vnd.openxmlformats-package.relationships+xml",
        "step" | "stp" => "application/step",
        "iges" | "igs" => "model/iges",
        "stl" => "model/stl",
        "gltf" => "model/gltf+json",
        "glb" => "model/gltf-binary",
        "obj" => "model/obj",
        "zip" => "application/zip",
        "aml" | "amlx" => "application/automationml-aml+xml",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "mp4" => "video/mp4",
        _ => return None,
    })
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let hex = std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok());
            if let Some(v) = hex {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Normalise to a ZIP-style part name: decoded, forward slashes, no leading
/// slash, `.`/`..` resolved, query/fragment removed.
pub fn normalize_part_name(p: &str) -> String {
    let p = p.trim();
    let p = p.split(['#', '?']).next().unwrap_or(p);
    let p = p.strip_prefix("file://").unwrap_or(p);
    let decoded = percent_decode(p).replace('\\', "/");
    let mut segs: Vec<&str> = Vec::new();
    for seg in decoded.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                segs.pop();
            }
            s => segs.push(s),
        }
    }
    segs.join("/")
}

/// `aasx/aasenv.xml` → `aasx/_rels/aasenv.xml.rels`; package root → `_rels/.rels`.
pub fn rels_path_for(part: &str) -> String {
    let part = normalize_part_name(part);
    match part.rsplit_once('/') {
        Some((dir, file)) => format!("{dir}/_rels/{file}.rels"),
        None => format!("_rels/{part}.rels"),
    }
}

pub fn is_external_uri(target: &str) -> bool {
    let t = target.trim();
    match t.find(':') {
        Some(i) => {
            let scheme = &t[..i];
            i > 1 && scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c)) && !scheme.eq_ignore_ascii_case("file")
        }
        None => false,
    }
}

/// Resolve a relationship target relative to its source part.
pub fn resolve_target(source_part: &str, target: &str) -> String {
    let t = target.trim();
    if t.starts_with('/') {
        return normalize_part_name(t);
    }
    let src = normalize_part_name(source_part);
    let dir = src.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    normalize_part_name(&format!("{dir}/{t}"))
}

pub fn parse_relationships(source: &str, xml: &[u8]) -> Result<Vec<Relationship>, String> {
    let root = xmldom::parse(xml)?;
    if !root.name.eq_ignore_ascii_case("Relationships") {
        return Err(format!("expected <Relationships>, found <{}>", root.name));
    }
    Ok(root
        .children_named("Relationship")
        .filter_map(|r| {
            let rel_type = r.attr("Type")?.trim().to_string();
            let raw_target = r.attr("Target")?.trim().to_string();
            let external = r.attr("TargetMode").is_some_and(|m| m.eq_ignore_ascii_case("External"))
                || is_external_uri(&raw_target);
            let target = if external { raw_target } else { resolve_target(source, &raw_target) };
            Some(Relationship {
                source: source.to_string(),
                id: r.attr("Id").unwrap_or_default().to_string(),
                rel_type,
                target,
                external,
            })
        })
        .collect())
}

pub fn parse_content_types(xml: &[u8]) -> Result<ContentTypes, String> {
    let root = xmldom::parse(xml)?;
    if !root.name.eq_ignore_ascii_case("Types") {
        return Err(format!("expected <Types>, found <{}>", root.name));
    }
    let mut ct = ContentTypes::default();
    for c in &root.children {
        let Some(content_type) = c.attr("ContentType") else { continue };
        if c.name.eq_ignore_ascii_case("Default") {
            if let Some(ext) = c.attr("Extension") {
                ct.defaults.insert(ext.trim_start_matches('.').to_ascii_lowercase(), content_type.to_string());
            }
        } else if c.name.eq_ignore_ascii_case("Override") {
            if let Some(part) = c.attr("PartName") {
                ct.overrides.insert(normalize_part_name(part).to_ascii_lowercase(), content_type.to_string());
            }
        }
    }
    Ok(ct)
}

pub fn parse_core_properties(xml: &[u8]) -> Result<CoreProperties, String> {
    let root = xmldom::parse(xml)?;
    if !root.name.eq_ignore_ascii_case("coreProperties") {
        return Err(format!("expected <coreProperties>, found <{}>", root.name));
    }
    let non_empty = |s: Option<String>| s.filter(|v| !v.trim().is_empty());
    Ok(CoreProperties {
        title: non_empty(root.text_of("title")),
        subject: non_empty(root.text_of("subject")),
        creator: non_empty(root.text_of("creator")),
        keywords: non_empty(root.text_of("keywords")),
        description: non_empty(root.text_of("description")),
        last_modified_by: non_empty(root.text_of("lastModifiedBy")),
        revision: non_empty(root.text_of("revision")),
        version: non_empty(root.text_of("version")),
        created: non_empty(root.text_of("created")),
        modified: non_empty(root.text_of("modified")),
        category: non_empty(root.text_of("category")),
        content_status: non_empty(root.text_of("contentStatus")),
    })
}
