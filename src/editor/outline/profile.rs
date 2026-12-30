use super::definition::{Definition, Pattern};
use anyhow::{Context, Result, ensure};
use roxmltree::{Document, Node};
use std::{
    fs,
    path::{Component, Path},
};

fn child<'a>(node: Node<'a, 'a>, tag: &str) -> Option<Node<'a, 'a>> {
    node.children().find(|n| n.has_tag_name(tag))
}

fn expressions(node: Node<'_, '_>, tag: &str) -> Vec<String> {
    child(node, tag)
        .into_iter()
        .flat_map(|n| n.children())
        .filter_map(|n| n.attribute("expr").map(str::to_owned))
        .collect()
}

fn pattern(node: Node<'_, '_>) -> Pattern {
    Pattern {
        pattern: node.attribute("mainExpr").unwrap_or_default().into(),
        names: expressions(node, "functionName"),
        groups: expressions(node, "className"),
    }
}

fn definition(text: &str) -> Result<Definition> {
    let mut xml = String::with_capacity(text.len());
    let mut quote = None;
    for c in text.chars() {
        if quote == Some(c) {
            quote = None
        } else if quote.is_none() && matches!(c, '\'' | '"') {
            quote = Some(c)
        }
        if quote.is_some() && c == '\n' { xml.push_str("&#10;") } else { xml.push(c) }
    }
    let doc = Document::parse(&xml)?;
    let node = doc.descendants().find(|n| n.has_tag_name("parser")).context("Missing function list parser")?;
    let group = child(node, "classRange");
    let symbol = |key: &str| group.and_then(|n| n.attribute(key)).unwrap_or_default().into();
    Ok(Definition {
        comment: node.attribute("commentExpr").unwrap_or_default().into(),
        function: child(node, "function").map(pattern),
        group: group.map(pattern),
        method: group.and_then(|g| child(g, "function")).map(pattern),
        open: symbol("openSymbole"),
        close: symbol("closeSymbole"),
    })
}

fn file_name(folder: &Path, lang: &str) -> Result<Option<String>> {
    if let Some(name) = lang.strip_prefix("UDL:") {
        let path = folder.join("overrideMap.xml");
        if !path.is_file() {
            return Ok(None);
        }
        let xml = fs::read_to_string(path)?;
        let doc = Document::parse(&xml)?;
        return Ok(doc
            .descendants()
            .find(|n| n.has_tag_name("association") && n.attribute("userDefinedLangName") == Some(name))
            .and_then(|n| n.attribute("id"))
            .map(str::to_owned));
    }
    let name = match lang {
        "JS" | "JAVASCRIPT" => "javascript.js",
        "FORTRAN_77" => "fortran77",
        "AU3" => "autoit",
        other => other,
    };
    Ok(Some(format!("{}.xml", name.to_ascii_lowercase())))
}

pub(super) fn load(folder: &Path, lang: &str) -> Result<Option<Definition>> {
    if !folder.is_dir() {
        return Ok(None);
    }
    let Some(name) = file_name(folder, lang)? else { return Ok(None) };
    let file = Path::new(&name);
    ensure!(
        matches!(file.components().next(), Some(Component::Normal(_)))
            && file.components().count() == 1
            && file.extension().is_some_and(|e| e.eq_ignore_ascii_case("xml")),
        "Invalid function list file"
    );
    let path = folder.join(file);
    if !path.is_file() {
        return Ok(None);
    }
    ensure!(path.canonicalize()?.starts_with(folder.canonicalize()?), "Function list outside profile");
    Ok(Some(definition(&fs::read_to_string(path)?)?))
}
