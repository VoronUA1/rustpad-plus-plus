mod profile;
use super::{catalog, xml::escaped};
use anyhow::{Context, Result, ensure};
use roxmltree::{Document, Node};
use std::{collections::BTreeMap, fmt::Write, path::Path};

type Attributes = BTreeMap<String, String>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Language {
    pub name: String,
    pub ext: String,
    pub dark: bool,
    pub global: Attributes,
    pub prefix: Attributes,
    pub lists: Attributes,
    pub styles: BTreeMap<String, Attributes>,
}

fn attributes(node: Node<'_, '_>) -> Attributes {
    node.attributes().map(|a| (a.name().into(), a.value().into())).collect()
}

fn child<'a>(node: Node<'a, 'a>, name: &str) -> Result<Node<'a, 'a>> {
    node.children().find(|n| n.has_tag_name(name)).with_context(|| format!("Missing {name}"))
}

fn fields(attrs: &Attributes) -> String {
    attrs.iter().map(|(key, value)| format!(" {key}=\"{}\"", escaped(value))).collect()
}

pub fn parse(xml: &str) -> Result<Vec<Language>> {
    let doc = Document::parse(xml.trim_start_matches('\u{feff}'))?;
    let mut languages = Vec::new();
    for node in doc.descendants().filter(|n| n.has_tag_name("UserLang")) {
        let name = node.attribute("name").unwrap_or_default().trim();
        ensure!(!name.is_empty(), "Missing language name");
        let settings = child(node, "Settings")?;
        let mut language = Language {
            name: name.into(),
            ext: node.attribute("ext").unwrap_or_default().into(),
            dark: node.attribute("darkModeTheme") == Some("yes"),
            global: child(settings, "Global").map(attributes).unwrap_or_default(),
            prefix: child(settings, "Prefix").map(attributes).unwrap_or_default(),
            ..Default::default()
        };
        for item in child(node, "KeywordLists")?.children().filter(|n| n.has_tag_name("Keywords")) {
            let key = item.attribute("name").context("Missing keyword list name")?;
            let value = item.children().filter(Node::is_text).filter_map(|n| n.text()).collect();
            language.lists.insert(key.into(), value);
        }
        for item in child(node, "Styles")?.children().filter(|n| n.has_tag_name("WordsStyle")) {
            let mut style = attributes(item);
            let key = style.remove("name").context("Missing style name")?;
            language.styles.insert(key, style);
        }
        languages.push(language);
    }
    ensure!(!languages.is_empty(), "Missing UserLang element");
    Ok(languages)
}

pub fn export(languages: &[Language]) -> String {
    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<RustpadPlus>\n");
    for lang in languages {
        let _ = writeln!(
            xml,
            "  <UserLang name=\"{}\" ext=\"{}\" udlVersion=\"2.1\" darkModeTheme=\"{}\">",
            escaped(&lang.name),
            escaped(&lang.ext),
            if lang.dark { "yes" } else { "no" }
        );
        let _ = writeln!(
            xml,
            "    <Settings>\n      <Global{} />\n      <Prefix{} />\n    </Settings>\n    <KeywordLists>",
            fields(&lang.global),
            fields(&lang.prefix)
        );
        for (key, value) in &lang.lists {
            let _ = writeln!(xml, "      <Keywords name=\"{}\">{}</Keywords>", escaped(key), escaped(value));
        }
        xml.push_str("    </KeywordLists>\n    <Styles>\n");
        for (key, style) in &lang.styles {
            let _ = writeln!(xml, "      <WordsStyle name=\"{}\"{} />", escaped(key), fields(style));
        }
        xml.push_str("    </Styles>\n  </UserLang>\n");
    }
    xml.push_str("</RustpadPlus>\n");
    xml
}

pub fn indexed(text: &str, count: usize) -> Vec<Vec<String>> {
    let mut groups = vec![Vec::new(); count];
    let mut rest = text.trim();
    while !rest.is_empty() {
        let end = if rest.get(2..).is_some_and(|s| s.starts_with("((")) {
            rest.find("))").map(|i| i + 2)
        } else {
            rest.find(char::is_whitespace)
        }
        .unwrap_or(rest.len());
        let (item, next) = rest.split_at(end);
        if let Some((tag, value)) = item.split_at_checked(2)
            && let Ok(index) = tag.parse::<usize>()
            && let Some(group) = groups.get_mut(index)
            && !value.is_empty()
        {
            group.push(value.into());
        }
        rest = next.trim_start();
    }
    groups
}

impl Language {
    pub fn list(&self, key: &str) -> &str {
        self.lists.get(key).map_or("", String::as_str)
    }

    pub fn comments(&self) -> catalog::Language {
        let fields = indexed(self.list("Comments"), 5);
        let first = |i: usize| fields[i].first().cloned().unwrap_or_default();
        catalog::Language {
            name: self.name.clone(),
            ext: self.ext.clone(),
            comment_line: first(0),
            comment_start: first(3),
            comment_end: first(4),
        }
    }
}

#[derive(Default)]
pub struct Library {
    profile: profile::Profile,
    pub languages: Vec<Language>,
    pub scratch: Language,
    pub function_lists: Option<std::path::PathBuf>,
    pub errors: Vec<String>,
}

impl Library {
    pub fn load(dir: &Path) -> Self {
        let mut library = Self { function_lists: Some(dir.join("functionList")), ..Self::default() };
        let mut paths = vec![dir.join("userDefineLang.xml")];
        for folder in ["userDefineLangs", "userDefineLang"] {
            let mut entries = std::fs::read_dir(dir.join(folder))
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("xml")) && p.is_file())
                .collect::<Vec<_>>();
            entries.sort();
            paths.extend(entries);
        }
        for path in paths.into_iter().filter(|p| p.is_file()) {
            match std::fs::read_to_string(&path).map_err(anyhow::Error::from).and_then(|s| parse(&s)) {
                Ok(langs) => {
                    for language in langs {
                        if !library.languages.iter().any(|l| l.name == language.name) {
                            library.languages.push(language);
                        }
                    }
                }
                Err(error) => library.errors.push(format!("{}: {error}", path.display())),
            }
        }
        match parse(include_str!("../../assets/markdown.xml")) {
            Ok(builtins) => {
                for lang in builtins {
                    if !library.languages.iter().any(|l| l.name == lang.name) {
                        library.languages.push(lang);
                    }
                }
            }
            Err(error) => library.errors.push(error.to_string()),
        }
        library.load_profile(dir);
        library
    }

    pub fn get(&self, id: &str) -> Option<&Language> {
        if id == "USER" {
            return Some(&self.scratch);
        }
        let name = id.strip_prefix("UDL:")?;
        self.languages.iter().find(|lang| lang.name == name)
    }

    pub fn detect(&self, path: &Path, dark: bool) -> String {
        let ext = path.extension().or_else(|| path.file_name()).unwrap_or_default().to_string_lossy();
        self.languages
            .iter()
            .filter(|lang| {
                lang.ext
                    .split_whitespace()
                    .any(|s| s.trim_start_matches("*.").trim_start_matches('.').eq_ignore_ascii_case(&ext))
            })
            .min_by_key(|lang| lang.dark != dark)
            .map_or_else(|| catalog::detect(path), |lang| format!("UDL:{}", lang.name))
    }
}
