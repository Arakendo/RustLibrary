//! Deliberately bounded string-only resource adapters; no Fluent conversion.
use crate::localization::CatalogFormat;
use quick_xml::{Reader, events::Event};
use std::collections::BTreeMap;

#[derive(Debug)]
struct Node {
    name: String,
    attributes: BTreeMap<String, String>,
    text: String,
    children: Vec<Node>,
}
fn xml_characters(text: &str) -> Result<(), String> {
    if text.chars().any(|c| {
        !(c == '\t' || c == '\n' || c == '\r' || (c >= ' ' && c != '\u{fffe}' && c != '\u{ffff}'))
    }) {
        return Err("invalid XML character".into());
    }
    Ok(())
}
fn document(source: &str) -> Result<Node, String> {
    if source.len() > 65536 {
        return Err("resource exceeds 64 KiB".into());
    }
    xml_characters(source)?;
    let source = source.replace("\r\n", "\n").replace('\r', "\n");
    let mut reader = Reader::from_str(&source);
    let mut stack: Vec<Node> = Vec::new();
    let mut root = None;
    let mut count = 0;
    let mut declaration_seen = false;
    loop {
        let event = reader
            .read_event()
            .map_err(|e| format!("XML byte {}: {e}", reader.buffer_position()))?;
        match event {
            Event::Start(ref start) | Event::Empty(ref start) => {
                count += 1;
                if count > 2048 || stack.len() >= 16 {
                    return Err("XML exceeds 2048 elements or 16 nesting levels".into());
                }
                let name = std::str::from_utf8(start.name().as_ref())
                    .map_err(|e| e.to_string())?
                    .to_owned();
                let mut attributes = BTreeMap::new();
                for attribute in start.attributes() {
                    let attribute = attribute.map_err(|e| e.to_string())?;
                    let key = std::str::from_utf8(attribute.key.as_ref())
                        .map_err(|e| e.to_string())?
                        .to_owned();
                    let value = attribute
                        .unescape_value()
                        .map_err(|e| e.to_string())?
                        .into_owned();
                    xml_characters(&value)?;
                    if attributes.insert(key, value).is_some() {
                        return Err("duplicate XML attribute".into());
                    }
                }
                let node = Node {
                    name,
                    attributes,
                    text: String::new(),
                    children: Vec::new(),
                };
                if matches!(event, Event::Empty(_)) {
                    attach(node, &mut stack, &mut root)?;
                } else {
                    stack.push(node);
                }
            }
            Event::End(_) => {
                let node = stack.pop().ok_or("unexpected closing element")?;
                attach(node, &mut stack, &mut root)?;
            }
            Event::Text(text) => {
                let text = text.unescape().map_err(|e| e.to_string())?;
                xml_characters(&text)?;
                if let Some(node) = stack.last_mut() {
                    node.text.push_str(&text);
                } else if !text.trim().is_empty() {
                    return Err("text outside XML root".into());
                }
            }
            Event::CData(text) => {
                let text = std::str::from_utf8(&text).map_err(|e| e.to_string())?;
                xml_characters(text)?;
                stack
                    .last_mut()
                    .ok_or("CDATA outside XML root")?
                    .text
                    .push_str(text);
            }
            Event::Decl(declaration) => {
                if declaration_seen || root.is_some() || !stack.is_empty() {
                    return Err("XML declaration must precede root".into());
                }
                declaration_seen = true;
                if declaration.version().map_err(|e| e.to_string())?.as_ref() != b"1.0" {
                    return Err("XML version must be 1.0".into());
                }
                if let Some(encoding) = declaration.encoding() {
                    if !encoding
                        .map_err(|e| e.to_string())?
                        .eq_ignore_ascii_case(b"utf-8")
                    {
                        return Err("only UTF-8 XML resources are supported".into());
                    }
                }
            }
            Event::DocType(_) => return Err("DTD and external entities are not supported".into()),
            Event::PI(_) => return Err("XML processing instructions are not supported".into()),
            Event::Comment(_) => {}
            Event::Eof => break,
        }
    }
    if !stack.is_empty() {
        return Err("unclosed XML element".into());
    }
    root.ok_or_else(|| "missing XML root".into())
}
fn attach(node: Node, stack: &mut [Node], root: &mut Option<Node>) -> Result<(), String> {
    if let Some(parent) = stack.last_mut() {
        parent.children.push(node);
    } else if root.replace(node).is_some() {
        return Err("multiple XML roots".into());
    }
    Ok(())
}
fn attributes(node: &Node, allowed: &[&str]) -> Result<(), String> {
    for key in node.attributes.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(format!("{}: unsupported attribute {key}", node.name));
        }
    }
    Ok(())
}
fn container(node: &Node) -> Result<(), String> {
    if !node.text.trim().is_empty() {
        return Err(format!("{}: unexpected mixed text", node.name));
    }
    Ok(())
}
fn leaf(node: &Node) -> Result<String, String> {
    if !node.children.is_empty() || !node.attributes.is_empty() {
        return Err(format!("{} must contain text only", node.name));
    }
    Ok(node.text.clone())
}
#[derive(Debug, PartialEq)]
enum Part {
    Text(String),
    Count,
}
#[derive(Debug)]
pub struct Entry {
    parts: Vec<Part>,
    pub comment: Option<String>,
}
impl Entry {
    pub fn render(&self, count: Option<u32>) -> String {
        self.parts
            .iter()
            .map(|part| match part {
                Part::Text(text) => text.clone(),
                Part::Count => count.map_or_else(|| "[count]".into(), |n| n.to_string()),
            })
            .collect()
    }
}
pub type StringCatalog = BTreeMap<String, Entry>;
fn template(value: &str, count_allowed: bool, format: CatalogFormat) -> Result<Vec<Part>, String> {
    let mut chars = value.chars().peekable();
    let mut literal = String::new();
    let mut parts = Vec::new();
    while let Some(ch) = chars.next() {
        match ch {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                literal.push('{');
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                literal.push('}');
            }
            '{' => {
                let mut name = String::new();
                let mut closed = false;
                for ch in chars.by_ref() {
                    if ch == '}' {
                        closed = true;
                        break;
                    }
                    name.push(ch);
                }
                let expected = if format == CatalogFormat::Resx {
                    "0"
                } else {
                    "count"
                };
                if !closed || !count_allowed || name != expected {
                    return Err(format!(
                        "unsupported placeholder {{{name}}}; only {{{expected}}} is allowed on count messages (no alignment/format specifiers)"
                    ));
                }
                if !literal.is_empty() {
                    parts.push(Part::Text(std::mem::take(&mut literal)));
                }
                parts.push(Part::Count);
            }
            '}' => return Err("unmatched closing brace; use }} for a literal brace".into()),
            _ => literal.push(ch),
        }
    }
    if !literal.is_empty() {
        parts.push(Part::Text(literal));
    }
    Ok(parts)
}
pub fn parse(source: &str, locale: &str, format: CatalogFormat) -> Result<StringCatalog, String> {
    let root = document(source)?;
    container(&root)?;
    if format == CatalogFormat::Resx {
        if root.name != "root" {
            return Err(".resx requires <root>".into());
        }
        attributes(&root, &["xmlns:xsd", "xmlns:xs"])?;
    } else {
        if root.name != "resources" {
            return Err("XML requires <resources>".into());
        }
        attributes(&root, &["schema_version", "locale"])?;
        if root.attributes.get("schema_version").map(String::as_str) != Some("1") {
            return Err("XML schema_version must be 1".into());
        }
        if root.attributes.get("locale").map(String::as_str) != Some(locale) {
            return Err(format!("XML locale must match {locale}"));
        }
    }
    let mut catalog = BTreeMap::new();
    for node in &root.children {
        if format == CatalogFormat::Resx {
            if node.name == "xsd:schema" || node.name == "xs:schema" {
                // Standard designer schema is inert metadata; never load schemas.
                continue;
            }
            if node.name == "resheader" {
                container(node)?;
                attributes(node, &["name"])?;
                if !matches!(
                    node.attributes.get("name").map(String::as_str),
                    Some("resmimetype" | "version" | "reader" | "writer")
                ) {
                    return Err("unsupported resheader".into());
                }
                if node.children.len() != 1 || node.children[0].name != "value" {
                    return Err("resheader requires one value".into());
                }
                leaf(&node.children[0])?;
                continue;
            }
            if node.name != "data" {
                return Err(format!("unsupported .resx element {}", node.name));
            }
            attributes(node, &["name", "xml:space", "type"])?;
            if let Some(kind) = node.attributes.get("type") {
                if kind.split(',').next().map(str::trim) != Some("System.String") {
                    return Err("only string .resx entries are supported; object/file resources are rejected".into());
                }
            }
            if let Some(space) = node.attributes.get("xml:space") {
                if space != "preserve" && space != "default" {
                    return Err("invalid xml:space".into());
                }
            }
        } else {
            if node.name != "message" {
                return Err(format!("unsupported XML element {}", node.name));
            }
            attributes(node, &["id"])?;
        }
        container(node)?;
        let key = if format == CatalogFormat::Resx {
            "name"
        } else {
            "id"
        };
        let id = node
            .attributes
            .get(key)
            .ok_or_else(|| format!("{} requires {key}", node.name))?;
        let mut value = None;
        let mut comment = None;
        for child in &node.children {
            match child.name.as_str() {
                "value" if value.is_none() => value = Some(leaf(child)?),
                "comment" if comment.is_none() => comment = Some(leaf(child)?),
                _ => {
                    return Err(format!(
                        "{id}: duplicate or unsupported child {}",
                        child.name
                    ));
                }
            }
        }
        let value = value.ok_or_else(|| format!("{id}: missing value"))?;
        if value.trim().is_empty() {
            return Err(format!("{id}: empty value"));
        }
        let parts = template(
            &value,
            matches!(id.as_str(), "saved" | "operation-count"),
            format,
        )
        .map_err(|e| format!("{id}: {e}"))?;
        if catalog
            .insert(id.clone(), Entry { parts, comment })
            .is_some()
        {
            return Err(format!("duplicate message {id}"));
        }
    }
    Ok(catalog)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_xml_rejects_duplicate_and_deep_structures() {
        for source in ["<root><data name='save' name='close'><value>x</value></data></root>".to_owned(), "<root><data name='save'><value>x</value></data><data name='save'><value>y</value></data></root>".to_owned(), format!("<root>{}{}</root>", "<x>".repeat(17), "</x>".repeat(17)), format!("<root>{}</root>", "<x/>".repeat(2049)), "<root><data></root>".to_owned(), "<?xml version='1.0'?><?xml version='1.0'?><root/>".to_owned()] {
            assert!(parse(&source, "en", CatalogFormat::Resx).is_err());
        }
    }
    #[test]
    fn resx_designer_metadata_is_inert_and_string_whitespace_is_preserved() {
        let source = r#"<root xmlns:xsd="http://www.w3.org/2001/XMLSchema"><xsd:schema><xsd:import schemaLocation="file:///never-loaded"/></xsd:schema><resheader name="reader"><value>Never.Instantiate</value></resheader><data name="save" xml:space="preserve" type="System.String, mscorlib"><value>  Save &amp; keep  </value><comment>Translator note</comment></data></root>"#;
        let parsed = parse(source, "en", CatalogFormat::Resx).unwrap();
        assert_eq!(parsed["save"].render(None), "  Save & keep  ");
        assert_eq!(parsed["save"].comment.as_deref(), Some("Translator note"));
    }
}
