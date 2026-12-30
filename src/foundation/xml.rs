use super::platform;
use anyhow::{Context, Result, ensure};
use roxmltree::Document;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

pub(crate) fn escaped(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn session(paths: &[PathBuf], active: usize) -> String {
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<RustpadPlus>\n<Session activeView=\"0\">\n<mainView activeIndex=\"{active}\">\n"
    );
    for path in paths {
        let name = escaped(&platform::display(path));
        xml.push_str(&format!("<File filename=\"{name}\" />\n"))
    }
    xml.push_str("</mainView>\n<subView activeIndex=\"0\" />\n</Session>\n</RustpadPlus>\n");
    xml
}

pub fn paths(text: &str, base: &Path) -> Result<Vec<PathBuf>> {
    let text = text.trim_start_matches('\u{feff}').trim_start();
    if text.starts_with('[') {
        return Ok(serde_json::from_str(text)?);
    }
    let doc = Document::parse(text)?;
    let session =
        doc.descendants().find(|node| node.has_tag_name("Session")).context("Missing Session element")?;
    let mut files = Vec::new();
    for node in session.descendants().filter(|node| node.has_tag_name("File")) {
        let name = node.attribute("filename").context("Missing file name")?;
        if !name.is_empty() {
            files.push(base.join(name))
        }
    }
    Ok(files)
}
pub fn shortcuts(text: &str) -> Result<usize> {
    let doc = Document::parse(text)?;
    let root = doc.root_element();
    ensure!(
        root.has_tag_name("RustpadPlus")
            || root.children().any(|node| matches!(
                node.tag_name().name(),
                "InternalCommands" | "UserDefinedCommands" | "ScintillaKeys" | "PluginCommands" | "Macros"
            )),
        "Unexpected shortcuts document"
    );
    let mut count = 0;
    for node in root.descendants().filter(|node| node.attribute("Key").is_some()) {
        node.attribute("Key").context("Missing key")?.parse::<u16>()?;
        for attr in ["Ctrl", "Alt", "Shift"] {
            ensure!(matches!(node.attribute(attr), Some("yes" | "no")), "Expected yes or no for {attr}");
        }
        count += 1;
    }
    Ok(count)
}
pub fn theme(text: &str) -> Result<BTreeMap<String, u32>> {
    let doc = Document::parse(text)?;
    let mut colors = BTreeMap::new();
    for node in doc.descendants().filter(|node| node.has_tag_name("WidgetStyle")) {
        let Some(name) = node.attribute("name") else { continue };
        let mut read = |key: &str, attribute: &str| {
            if let Some(value) = node.attribute(attribute)
                && value.len() == 6
                && let Ok(rgb) = u32::from_str_radix(value, 16)
            {
                colors.insert(key.to_owned(), rgb);
            }
        };
        match name {
            "Default Style" => {
                read("foreground", "fgColor");
                read("background", "bgColor")
            }
            "Current line background colour" => read("line", "bgColor"),
            "Line number margin" => {
                read("gutter", "bgColor");
                read("numbers", "fgColor")
            }
            "Selected text colour" => read("selection", "bgColor"),
            _ => {}
        }
    }
    ensure!(colors.contains_key("background"), "Theme has no default background");
    Ok(colors)
}
