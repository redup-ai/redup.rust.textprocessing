//! Parsers for turglem dictionary XML files (`paradigms.xml` and `lemmas.xml`).

use roxmltree::Node;

use crate::error::CompileError;

/// One `<f>` form element of a paradigm.
#[derive(Debug, Clone)]
pub(crate) struct RawForm {
    pub(crate) prefix: String,
    pub(crate) suffix: String,
    pub(crate) pos: u8,
    pub(crate) grammem: u64,
}

/// One `<l>` lemma element.
#[derive(Debug, Clone)]
pub(crate) struct RawLemma {
    pub(crate) word: String,
    pub(crate) paradigm: u32,
}

/// Parses a `paradigms.xml` document.
///
/// Paradigms and forms keep their document order: their positions are the
/// paradigm and form indices used by the dictionary format.
pub(crate) fn parse_paradigms(xml: &str) -> Result<Vec<Vec<RawForm>>, CompileError> {
    let doc = roxmltree::Document::parse(xml)?;
    let root = doc.root_element();
    if !root.has_tag_name("paradigms") {
        return Err(CompileError::XmlStructure {
            message: format!(
                "expected <paradigms> root element, found <{}>",
                root.tag_name().name()
            ),
        });
    }
    let mut paradigms = Vec::new();
    for paradigm in root
        .children()
        .filter(|node| node.is_element() && node.has_tag_name("paradigm"))
    {
        let mut forms = Vec::new();
        for form in paradigm
            .children()
            .filter(|node| node.is_element() && node.has_tag_name("f"))
        {
            let suffix = required_attr(form, "f", "s")?;
            let prefix = form.attribute("p").unwrap_or("").to_owned();
            let pos = parse_attr::<u8>(form, "f", "ps")?;
            let grammem = parse_attr::<u64>(form, "f", "g")?;
            forms.push(RawForm {
                prefix,
                suffix,
                pos,
                grammem,
            });
        }
        paradigms.push(forms);
    }
    Ok(paradigms)
}

/// Parses a `lemmas.xml` document, preserving lemma order.
pub(crate) fn parse_lemmas(xml: &str) -> Result<Vec<RawLemma>, CompileError> {
    let doc = roxmltree::Document::parse(xml)?;
    let root = doc.root_element();
    if !root.has_tag_name("lemmas") {
        return Err(CompileError::XmlStructure {
            message: format!(
                "expected <lemmas> root element, found <{}>",
                root.tag_name().name()
            ),
        });
    }
    let mut lemmas = Vec::new();
    for lemma in root
        .children()
        .filter(|node| node.is_element() && node.has_tag_name("l"))
    {
        let word = required_attr(lemma, "l", "id")?;
        let paradigm = parse_attr::<u32>(lemma, "l", "p")?;
        lemmas.push(RawLemma { word, paradigm });
    }
    Ok(lemmas)
}

fn required_attr(
    node: Node<'_, '_>,
    element: &'static str,
    attribute: &'static str,
) -> Result<String, CompileError> {
    node.attribute(attribute)
        .map(str::to_owned)
        .ok_or(CompileError::MissingAttribute { element, attribute })
}

fn parse_attr<T: std::str::FromStr>(
    node: Node<'_, '_>,
    element: &'static str,
    attribute: &'static str,
) -> Result<T, CompileError> {
    let raw = required_attr(node, element, attribute)?;
    raw.parse::<T>().map_err(|_| CompileError::InvalidNumber {
        element,
        attribute,
        value: raw,
    })
}
