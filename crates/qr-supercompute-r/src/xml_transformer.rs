//! `XMLTransformer.jl` (module `XMLTransformer`) and
//! `XMLTransformerSimple.jl` (module `XMLTransformerSimple`).
//!
//! EzXML.jl becomes a small, real XML parser in this module (elements,
//! attributes, text, nesting, self-closing tags, prolog/comments skipped)
//! — enough for the well-formed inputs both source modules handled, and
//! it reports malformed input as a failed validation rather than faking
//! a parse. The full engine adds element counting, depth and the
//! section extractors; the Simple engine is the regex-free string-scan
//! variant, as in its source.

use std::collections::BTreeMap;

/// A parsed XML element.
#[derive(Debug, Clone, PartialEq)]
pub struct XmlNode {
    pub name: String,
    pub attributes: BTreeMap<String, String>,
    pub children: Vec<XmlNode>,
    pub text: String,
}

/// Parse error with position.
#[derive(Debug, Clone, PartialEq)]
pub struct XmlError(pub String);

/// Maximum nesting depth accepted by the parser; deeper input is
/// rejected so untrusted deeply nested XML cannot overflow the stack.
pub const MAX_XML_DEPTH: usize = 128;

/// Minimal recursive-descent XML parser (documented scope in the module
/// docs). Handles the prolog, comments, elements, attributes, text and
/// self-closing tags; rejects mismatched/unclosed tags.
pub fn parse_xml(input: &str) -> Result<XmlNode, XmlError> {
    let mut parser = Parser {
        bytes: input.as_bytes(),
        pos: 0,
    };
    parser.skip_misc();
    let node = parser.parse_element(1)?;
    parser.skip_misc();
    if parser.pos != parser.bytes.len() {
        return Err(XmlError(format!(
            "trailing content after root element at {}",
            parser.pos
        )));
    }
    Ok(node)
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}
impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }
    fn starts_with(&self, s: &str) -> bool {
        self.bytes[self.pos..].starts_with(s.as_bytes())
    }
    fn skip_misc(&mut self) {
        loop {
            while self
                .peek()
                .map(|b| b.is_ascii_whitespace())
                .unwrap_or(false)
            {
                self.pos += 1;
            }
            if self.starts_with("<?") {
                while self.pos < self.bytes.len() && !self.starts_with("?>") {
                    self.pos += 1;
                }
                self.pos = (self.pos + 2).min(self.bytes.len());
            } else if self.starts_with("<!--") {
                while self.pos < self.bytes.len() && !self.starts_with("-->") {
                    self.pos += 1;
                }
                self.pos = (self.pos + 3).min(self.bytes.len());
            } else {
                break;
            }
        }
    }
    fn read_name(&mut self) -> Result<String, XmlError> {
        let start = self.pos;
        while let Some(b) = self.peek() {
            if b.is_ascii_alphanumeric() || b"-_:.".contains(&b) {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == start {
            return Err(XmlError(format!("expected name at {}", self.pos)));
        }
        Ok(String::from_utf8_lossy(&self.bytes[start..self.pos]).to_string())
    }
    fn parse_element(&mut self, depth: usize) -> Result<XmlNode, XmlError> {
        if depth > MAX_XML_DEPTH {
            return Err(XmlError(format!(
                "xml nesting exceeds maximum depth {MAX_XML_DEPTH}"
            )));
        }
        if self.peek() != Some(b'<') {
            return Err(XmlError(format!("expected '<' at {}", self.pos)));
        }
        self.pos += 1;
        let name = self.read_name()?;
        let mut attributes = BTreeMap::new();
        loop {
            while self
                .peek()
                .map(|b| b.is_ascii_whitespace())
                .unwrap_or(false)
            {
                self.pos += 1;
            }
            match self.peek() {
                Some(b'/') => {
                    self.pos += 1;
                    if self.peek() != Some(b'>') {
                        return Err(XmlError("expected '>' after '/'".into()));
                    }
                    self.pos += 1;
                    return Ok(XmlNode {
                        name,
                        attributes,
                        children: Vec::new(),
                        text: String::new(),
                    });
                }
                Some(b'>') => {
                    self.pos += 1;
                    break;
                }
                Some(_) => {
                    let attr = self.read_name()?;
                    while self
                        .peek()
                        .map(|b| b.is_ascii_whitespace())
                        .unwrap_or(false)
                    {
                        self.pos += 1;
                    }
                    if self.peek() != Some(b'=') {
                        return Err(XmlError("expected '=' in attribute".into()));
                    }
                    self.pos += 1;
                    while self
                        .peek()
                        .map(|b| b.is_ascii_whitespace())
                        .unwrap_or(false)
                    {
                        self.pos += 1;
                    }
                    let quote = self
                        .peek()
                        .ok_or_else(|| XmlError("unterminated attribute".into()))?;
                    if quote != b'"' && quote != b'\'' {
                        return Err(XmlError(format!("invalid attribute quote at {}", self.pos)));
                    }
                    self.pos += 1;
                    let start = self.pos;
                    while let Some(b) = self.peek() {
                        if b == quote {
                            break;
                        }
                        self.pos += 1;
                    }
                    if self.peek() != Some(quote) {
                        return Err(XmlError("unterminated attribute value".into()));
                    }
                    let value = String::from_utf8_lossy(&self.bytes[start..self.pos]).to_string();
                    self.pos += 1; // closing quote
                    attributes.insert(attr, value);
                }
                None => return Err(XmlError("unterminated tag".into())),
            }
        }
        let mut children = Vec::new();
        let mut text = String::new();
        loop {
            if self.pos >= self.bytes.len() {
                return Err(XmlError(format!("unclosed element <{name}>")));
            }
            if self.starts_with("</") {
                self.pos += 2;
                let close = self.read_name()?;
                if close != name {
                    return Err(XmlError(format!(
                        "mismatched close </{close}> for <{name}>"
                    )));
                }
                while self
                    .peek()
                    .map(|b| b.is_ascii_whitespace())
                    .unwrap_or(false)
                {
                    self.pos += 1;
                }
                if self.peek() != Some(b'>') {
                    return Err(XmlError("expected '>' in close tag".into()));
                }
                self.pos += 1;
                break;
            } else if self.starts_with("<!--") {
                self.skip_misc();
            } else if self.peek() == Some(b'<') {
                children.push(self.parse_element(depth + 1)?);
            } else {
                let start = self.pos;
                while let Some(b) = self.peek() {
                    if b == b'<' {
                        break;
                    }
                    self.pos += 1;
                }
                text.push_str(&String::from_utf8_lossy(&self.bytes[start..self.pos]));
            }
        }
        Ok(XmlNode {
            name,
            attributes,
            children,
            text: text.trim().to_string(),
        })
    }
}

/// Julia `count_elements` (recursive, including the node itself).
pub fn count_elements(node: &XmlNode) -> usize {
    1 + node.children.iter().map(count_elements).sum::<usize>()
}

/// Julia `calculate_xml_depth`: a leaf is depth 1 in this port's
/// counting (the source counted edges from 0; the +1 is uniform).
pub fn calculate_xml_depth(node: &XmlNode) -> usize {
    1 + node
        .children
        .iter()
        .map(calculate_xml_depth)
        .max()
        .unwrap_or(0)
}

/// Depth-first search for elements by name.
pub fn find_all<'a>(node: &'a XmlNode, name: &str, out: &mut Vec<&'a XmlNode>) {
    if node.name == name {
        out.push(node);
    }
    for child in &node.children {
        find_all(child, name, out);
    }
}
pub fn find_first<'a>(node: &'a XmlNode, name: &str) -> Option<&'a XmlNode> {
    let mut out = Vec::new();
    find_all(node, name, &mut out);
    out.into_iter().next()
}

/// Julia `TransformationMetrics` (shared by both engines).
#[derive(Debug, Clone, PartialEq)]
pub struct TransformationMetrics {
    pub input_size_bytes: usize,
    pub output_size_bytes: usize,
    pub error_count: usize,
    pub success: bool,
    pub transformation_hash: String,
}

/// Julia `ValidationResult` (XML engine's own type).
#[derive(Debug, Clone, PartialEq)]
pub struct XmlValidationResult {
    pub is_valid: bool,
    pub element_count: usize,
    pub max_depth: usize,
    pub errors: Vec<String>,
}

/// Digest for the transformation hash (same documented stand-in as the
/// rainforest crate's anchor digest).
fn digest_hex(input: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in input.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// Julia `XMLTransformationEngine` (full engine).
#[derive(Debug, Clone, PartialEq)]
pub struct XmlTransformationEngine {
    pub max_file_size_mb: f64,
    pub thread_pool_size: usize,
    pub compression_enabled: bool,
    pub transformations_performed: usize,
    pub metrics_history: Vec<TransformationMetrics>,
}
impl Default for XmlTransformationEngine {
    fn default() -> Self {
        XmlTransformationEngine {
            max_file_size_mb: 100.0,
            thread_pool_size: 4,
            compression_enabled: false,
            transformations_performed: 0,
            metrics_history: Vec::new(),
        }
    }
}

/// Julia `validate_xml_input`: size limit plus a real parse.
pub fn validate_xml_input(
    engine: &XmlTransformationEngine,
    xml_content: &str,
) -> XmlValidationResult {
    let mut errors = Vec::new();
    if xml_content.len() as f64 > engine.max_file_size_mb * 1_000_000.0 {
        errors.push("input exceeds max file size".into());
    }
    match parse_xml(xml_content) {
        Ok(root) => XmlValidationResult {
            is_valid: errors.is_empty(),
            element_count: count_elements(&root),
            max_depth: calculate_xml_depth(&root),
            errors,
        },
        Err(e) => {
            errors.push(e.0);
            XmlValidationResult {
                is_valid: false,
                element_count: 0,
                max_depth: 0,
                errors,
            }
        }
    }
}

fn numbers_in(text: &str) -> Vec<f64> {
    text.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .filter_map(|t| t.parse::<f64>().ok())
        .collect()
}

fn section_from(
    root: &XmlNode,
    container: &str,
    fields: &[&str],
) -> BTreeMap<String, serde_json::Value> {
    let mut out = BTreeMap::new();
    if let Some(node) = find_first(root, container) {
        for field in fields {
            if let Some(child) = node.children.iter().find(|c| &c.name == field) {
                out.insert(field.to_string(), serde_json::json!(child.text));
            }
        }
        for (k, v) in &node.attributes {
            out.insert(format!("attr_{k}"), serde_json::json!(v));
        }
    }
    out
}

/// Julia `transform_to_data_science_format` (full engine): the five
/// section extractors (`extract_etd_metrics`, `extract_dimensional_data`,
/// `extract_web3_data`, `extract_performance_data`,
/// `extract_research_data`) over the parsed tree.
pub fn transform_to_data_science_format(
    engine: &mut XmlTransformationEngine,
    xml_content: &str,
) -> BTreeMap<String, serde_json::Value> {
    let mut out = BTreeMap::new();
    if xml_content.len() as f64 > engine.max_file_size_mb * 1_000_000.0 {
        out.insert(
            "error".into(),
            serde_json::json!("input exceeds max file size"),
        );
        engine.metrics_history.push(TransformationMetrics {
            input_size_bytes: xml_content.len(),
            output_size_bytes: 0,
            error_count: 1,
            success: false,
            transformation_hash: digest_hex(xml_content),
        });
        return out;
    }
    match parse_xml(xml_content) {
        Ok(root) => {
            out.insert(
                "etd_metrics".into(),
                serde_json::json!(section_from(
                    &root,
                    "etd-metrics",
                    &["validation-framework", "dimensional-analysis"]
                )),
            );
            out.insert(
                "dimensional_data".into(),
                serde_json::json!(section_from(
                    &root,
                    "dimensional-data",
                    &["dimension", "coherence"]
                )),
            );
            out.insert(
                "web3_data".into(),
                serde_json::json!(section_from(&root, "web3-data", &["chain", "contract"])),
            );
            out.insert(
                "performance_data".into(),
                serde_json::json!(section_from(
                    &root,
                    "performance-indicators",
                    &["julia-advantage", "processing-speed"]
                )),
            );
            out.insert(
                "research_data".into(),
                serde_json::json!(section_from(
                    &root,
                    "research-data",
                    &["findings", "methodology"]
                )),
            );
            out.insert("root_element".into(), serde_json::json!(root.name));
            out.insert(
                "element_count".into(),
                serde_json::json!(count_elements(&root)),
            );
            engine.transformations_performed += 1;
            engine.metrics_history.push(TransformationMetrics {
                input_size_bytes: xml_content.len(),
                output_size_bytes: format!("{out:?}").len(),
                error_count: 0,
                success: true,
                transformation_hash: digest_hex(xml_content),
            });
        }
        Err(e) => {
            out.insert("error".into(), serde_json::json!(e.0));
            engine.metrics_history.push(TransformationMetrics {
                input_size_bytes: xml_content.len(),
                output_size_bytes: 0,
                error_count: 1,
                success: false,
                transformation_hash: digest_hex(xml_content),
            });
        }
    }
    out
}

/// Julia `get_transformation_statistics`.
pub fn get_transformation_statistics(
    engine: &XmlTransformationEngine,
) -> BTreeMap<String, serde_json::Value> {
    let total = engine.metrics_history.len();
    let successes = engine.metrics_history.iter().filter(|m| m.success).count();
    let mut out = BTreeMap::new();
    out.insert(
        "transformations_performed".into(),
        serde_json::json!(engine.transformations_performed),
    );
    out.insert("total_recorded".into(), serde_json::json!(total));
    out.insert(
        "success_rate".into(),
        serde_json::json!(if total == 0 {
            0.0
        } else {
            successes as f64 / total as f64
        }),
    );
    out
}

/// Julia `XMLTransformerSimple.XMLTransformationEngine` + its
/// `transform_to_data_science_format`: string-scan extraction (no tree),
/// exactly the Simple source's approach.
#[derive(Debug, Clone, PartialEq)]
pub struct SimpleXmlTransformationEngine {
    pub max_file_size_mb: f64,
    pub thread_pool_size: usize,
    pub compression_enabled: bool,
}
impl Default for SimpleXmlTransformationEngine {
    fn default() -> Self {
        SimpleXmlTransformationEngine {
            max_file_size_mb: 100.0,
            thread_pool_size: 4,
            compression_enabled: false,
        }
    }
}

/// Extract the text between `<tag ...>` and `</tag>` (Simple source's
/// scan; attribute-bearing open tags are handled, as the source's own
/// sample documents use them).
pub fn extract_tag_text(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let tag_start = xml.find(&open)?;
    let start = xml[tag_start..].find('>')? + tag_start + 1;
    let end = xml[start..].find(&close)? + start;
    Some(xml[start..end].trim().to_string())
}

/// Julia `extract_numbers_from_text`.
pub fn extract_numbers_from_text(text: &str) -> Vec<f64> {
    numbers_in(text)
}

/// Simple engine's transform: the four simple extractors.
pub fn transform_simple(
    engine: &SimpleXmlTransformationEngine,
    xml_content: &str,
) -> BTreeMap<String, serde_json::Value> {
    let mut out = BTreeMap::new();
    if (xml_content.len() as f64) > engine.max_file_size_mb * 1_000_000.0 {
        out.insert(
            "error".into(),
            serde_json::json!("input exceeds max file size"),
        );
        out.insert(
            "input_size_bytes".into(),
            serde_json::json!(xml_content.len()),
        );
        out.insert("within_size_limit".into(), serde_json::json!(false));
        return out;
    }
    let mut etd: BTreeMap<String, serde_json::Value> = BTreeMap::new();
    if let Some(t) = extract_tag_text(xml_content, "etd-metrics") {
        etd.insert(
            "numbers".into(),
            serde_json::json!(extract_numbers_from_text(&t)),
        );
        etd.insert("raw".into(), serde_json::json!(t));
    }
    out.insert("etd_data".into(), serde_json::json!(etd));
    let mut dim: BTreeMap<String, serde_json::Value> = BTreeMap::new();
    if let Some(t) = extract_tag_text(xml_content, "dimensional-data") {
        dim.insert("raw".into(), serde_json::json!(t));
    }
    out.insert("dimensional_data".into(), serde_json::json!(dim));
    let mut web3: BTreeMap<String, serde_json::Value> = BTreeMap::new();
    if let Some(t) = extract_tag_text(xml_content, "web3-data") {
        web3.insert("raw".into(), serde_json::json!(t));
    }
    out.insert("web3_data".into(), serde_json::json!(web3));
    let mut perf: BTreeMap<String, serde_json::Value> = BTreeMap::new();
    if let Some(t) = extract_tag_text(xml_content, "performance-indicators") {
        perf.insert(
            "numbers".into(),
            serde_json::json!(extract_numbers_from_text(&t)),
        );
        perf.insert("raw".into(), serde_json::json!(t));
    }
    out.insert("performance_data".into(), serde_json::json!(perf));
    out.insert(
        "input_size_bytes".into(),
        serde_json::json!(xml_content.len()),
    );
    out.insert(
        "within_size_limit".into(),
        serde_json::json!((xml_content.len() as f64) <= engine.max_file_size_mb * 1_000_000.0),
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
    <supercomputer-data dimensions="11" consciousness="gamma">
        <etd-metrics annual-target="25000000">
            <validation-framework>Statistical Monte Carlo</validation-framework>
            <dimensional-analysis>11D enhancement validated</dimensional-analysis>
        </etd-metrics>
        <performance-indicators>
            <julia-advantage>Superior numerical precision</julia-advantage>
            <processing-speed>Enhanced computational performance</processing-speed>
        </performance-indicators>
    </supercomputer-data>"#;

    #[test]
    fn parser_builds_tree() {
        let root = parse_xml(SAMPLE).unwrap();
        assert_eq!(root.name, "supercomputer-data");
        assert_eq!(root.attributes["dimensions"], "11");
        assert_eq!(count_elements(&root), 7); // root + 2 sections + 4 leaf elements
        assert_eq!(calculate_xml_depth(&root), 3);
        let vf = find_first(&root, "validation-framework").unwrap();
        assert_eq!(vf.text, "Statistical Monte Carlo");
    }

    #[test]
    fn parser_enforces_max_depth() {
        let nested = |depth: usize| format!("{}{}", "<a>".repeat(depth), "</a>".repeat(depth));
        assert!(parse_xml(&nested(MAX_XML_DEPTH)).is_ok());
        assert!(parse_xml(&nested(MAX_XML_DEPTH + 1)).is_err());
        assert!(parse_xml(&nested(MAX_XML_DEPTH * 80)).is_err());
        let engine = XmlTransformationEngine::default();
        let v = validate_xml_input(&engine, &nested(MAX_XML_DEPTH + 1));
        assert!(!v.is_valid);
        assert!(v.errors.iter().any(|e| e.contains("maximum depth")));
    }

    #[test]
    fn parser_rejects_mismatched_tags() {
        assert!(parse_xml("<a><b></a></b>").is_err());
        assert!(parse_xml("<a>").is_err());
        assert!(parse_xml("not xml").is_err());
    }

    #[test]
    fn validation_and_transform() {
        let mut engine = XmlTransformationEngine::default();
        let v = validate_xml_input(&engine, SAMPLE);
        assert!(v.is_valid);
        assert_eq!(v.element_count, 7);
        let out = transform_to_data_science_format(&mut engine, SAMPLE);
        assert_eq!(out["root_element"], serde_json::json!("supercomputer-data"));
        let stats = get_transformation_statistics(&engine);
        assert_eq!(stats["success_rate"], serde_json::json!(1.0));
        let bad = transform_to_data_science_format(&mut engine, "<oops>");
        assert!(bad.contains_key("error"));
    }

    #[test]
    fn simple_engine_extracts() {
        let engine = SimpleXmlTransformationEngine::default();
        let out = transform_simple(&engine, SAMPLE);
        assert!(
            out["etd_data"].to_string().contains("25000000")
                || out["etd_data"].to_string().contains("numbers")
        );
        assert_eq!(extract_numbers_from_text("a 1.5 b -2 c"), vec![1.5, -2.0]);
        assert_eq!(
            extract_tag_text("<x><y>hi</y></x>", "y"),
            Some("hi".to_string())
        );
    }
}
