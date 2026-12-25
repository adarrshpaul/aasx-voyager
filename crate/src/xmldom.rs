//! Minimal namespace-agnostic XML DOM built on quick-xml.
//!
//! AAS XML comes with several namespace prefixes (`aas:`, `IEC61360:`, none)
//! across V2/V3, so element and attribute lookups use local names only.
//! DTDs and entity declarations are never expanded.

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

/// Hard cap on element nesting to keep hostile input from exhausting memory/stack.
pub const MAX_XML_DEPTH: usize = 256;
pub const MAX_XML_ATTRIBUTES: usize = 256;

#[derive(Debug, Clone, Default)]
pub struct Node {
    pub name: String,
    /// (qualified key, value)
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
    pub text: String,
}

impl Node {
    pub fn child(&self, name: &str) -> Option<&Node> {
        self.children.iter().find(|c| c.name.eq_ignore_ascii_case(name))
    }

    pub fn children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Node> + 'a {
        self.children
            .iter()
            .filter(move |c| c.name.eq_ignore_ascii_case(name))
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| {
                let local = k.rsplit(':').next().unwrap_or(k);
                !k.starts_with("xmlns") && local.eq_ignore_ascii_case(name)
            })
            .map(|(_, v)| v.as_str())
    }

    pub fn raw_text(&self) -> String {
        self.text.clone()
    }

    pub fn trimmed_text(&self) -> String {
        self.text.trim().to_string()
    }

    pub fn raw_text_of(&self, name: &str) -> Option<String> {
        self.child(name).map(|c| c.raw_text())
    }

    /// Text of a direct child; `None` if the child is absent.
    pub fn text_of(&self, name: &str) -> Option<String> {
        self.child(name).map(|c| c.trimmed_text())
    }

    pub fn namespaces(&self) -> impl Iterator<Item = &str> {
        self.attrs
            .iter()
            .filter(|(k, _)| k == "xmlns" || k.starts_with("xmlns:"))
            .map(|(_, v)| v.as_str())
    }
}

pub fn strip_bom(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes)
}

fn start_node(e: &BytesStart) -> Result<Node, String> {
    let name = String::from_utf8_lossy(e.local_name().as_ref()).into_owned();
    let mut attrs = Vec::new();
    for a in e.attributes() {
        // quick-xml compares each name with all earlier ones (RUSTSEC-2026-0194), so many attributes take quadratic time.
        if attrs.len() >= MAX_XML_ATTRIBUTES {
            return Err(format!("AttributeLimitExceeded: more than {MAX_XML_ATTRIBUTES} attributes on <{name}>"));
        }
        let a = a.map_err(|err| format!("invalid attribute on <{name}>: {err}"))?;
        let key = String::from_utf8_lossy(a.key.as_ref()).into_owned();
        let value = a
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(|err| format!("invalid attribute value on <{name}>: {err}"))?
            .into_owned();
        attrs.push((key, value));
    }
    Ok(Node { name, attrs, children: Vec::new(), text: String::new() })
}

fn attach(stack: &mut [Node], root: &mut Option<Node>, node: Node) -> Result<(), String> {
    if let Some(parent) = stack.last_mut() {
        parent.children.push(node);
        Ok(())
    } else if root.is_none() {
        *root = Some(node);
        Ok(())
    } else {
        Err("multiple root elements".to_string())
    }
}

pub fn parse(xml: &[u8]) -> Result<Node, String> {
    let mut reader = Reader::from_reader(strip_bom(xml));
    // Do not call reader.trim_text(true) so raw whitespace in data values is preserved
    let mut buf = Vec::new();
    let mut stack: Vec<Node> = Vec::new();
    let mut root: Option<Node> = None;

    loop {
        let event = reader
            .read_event_into(&mut buf)
            .map_err(|e| format!("XML error at byte {}: {e}", reader.buffer_position()))?;
        match event {
            Event::Start(e) => {
                if stack.len() >= MAX_XML_DEPTH {
                    return Err(format!("NestingLimitExceeded: XML nesting deeper than {MAX_XML_DEPTH} levels"));
                }
                stack.push(start_node(&e)?);
            }
            Event::Empty(e) => {
                let node = start_node(&e)?;
                attach(&mut stack, &mut root, node)?;
            }
            Event::End(_) => {
                let node = stack.pop().ok_or("unbalanced end tag")?;
                attach(&mut stack, &mut root, node)?;
            }
            Event::Text(t) => {
                if let Some(top) = stack.last_mut() {
                    let s = t.decode().map_err(|e| format!("invalid text content: {e}"))?;
                    top.text.push_str(&s);
                }
            }
            // quick-xml reports each entity, such as &amp; or &#228;, as its own event.
            Event::GeneralRef(r) => {
                if let Some(top) = stack.last_mut() {
                    if let Some(c) = r.resolve_char_ref().map_err(|e| format!("invalid text content: {e}"))? {
                        top.text.push(c);
                    } else {
                        let name = r.decode().map_err(|e| format!("invalid text content: {e}"))?;
                        let s = quick_xml::escape::resolve_predefined_entity(&name)
                            .ok_or_else(|| format!("invalid text content: unknown entity '{name}'"))?;
                        top.text.push_str(s);
                    }
                }
            }
            Event::CData(c) => {
                if let Some(top) = stack.last_mut() {
                    top.text.push_str(&String::from_utf8_lossy(&c.into_inner()));
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }

    if !stack.is_empty() {
        return Err(format!("unexpected end of document: <{}> not closed", stack[stack.len() - 1].name));
    }
    root.ok_or_else(|| "document has no root element".to_string())
}

#[cfg(test)]
mod entity_tests {
    use super::parse;

    #[test]
    fn keeps_entities_and_spaces_in_text() {
        let node = parse("<a b=\"x &amp; y\"> R&amp;D &lt;5&#176;C &#xE4; </a>".as_bytes()).unwrap();
        assert_eq!(node.text, " R&D <5\u{b0}C \u{e4} ");
        assert_eq!(node.attrs[0].1, "x & y");
    }

    #[test]
    fn refuses_unknown_entities() {
        assert!(parse(b"<a>&boom;</a>").is_err());
    }
}
