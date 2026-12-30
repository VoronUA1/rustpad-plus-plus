use super::{
    Settings, catalog,
    library::{Entry, Library},
    udl,
};
use serde::Deserialize;
use std::{collections::BTreeMap, path::Path, sync::LazyLock};

static LEXERS: LazyLock<Library<Lexer>> = include!(concat!(env!("OUT_DIR"), "/lexers.rs"));

#[derive(Deserialize)]
pub struct Row(pub String, pub String, pub u8);

#[derive(Deserialize)]
pub struct Lexer {
    pub rows: Vec<Row>,
    keywords: BTreeMap<String, String>,
}

pub fn get(name: &str) -> Option<&'static Lexer> {
    LEXERS.get(name)
}

impl Lexer {
    pub fn keywords(&self, class: &str) -> &str {
        self.keywords.get(class).map_or("", String::as_str)
    }
}

impl Row {
    pub fn slot(&self) -> &'static str {
        let name = self.0.as_str();
        if !self.1.is_empty() {
            return if self.1.starts_with("type") { "type" } else { "keyword" };
        }
        if name.contains("COMMENT") {
            return "comment";
        }
        if name.contains("STRING") || name.contains("CHARACTER") {
            return "string";
        }
        if name.contains("NUMBER") {
            return "number";
        }
        if name.contains("OPERATOR") {
            return "operator";
        }
        if name.contains("FUNCTION") {
            return "function";
        }
        if name.contains("VARIABLE") || name.contains("IDENTIFIER") {
            return "variable";
        }
        if name.contains("TYPE") {
            return "type";
        }
        if name.contains("KEYWORD") || name.contains("PREPROCESSOR") {
            return "keyword";
        }
        "foreground"
    }

    pub fn key(&self, lang: &str) -> String {
        if self.1.is_empty() { format!("{lang}.{}", self.slot()) } else { format!("{lang}.words.{}", self.1) }
    }
}

impl Settings {
    pub fn lexer_key(&self, language: &str, field: &str) -> String {
        format!("lexer.{}.{language}.{field}", self.preset)
    }
    pub fn lexer_value(&self, language: &str, field: &str) -> &str {
        self.values.get(&self.lexer_key(language, field)).map_or("", String::as_str)
    }
    pub fn detect_language(&self, languages: &udl::Library, path: &Path, dark: bool) -> String {
        let detected = languages.detect(path, dark);
        if detected.starts_with("UDL:") {
            return detected;
        }
        let ext = path.extension().or_else(|| path.file_name()).unwrap_or_default().to_string_lossy();
        let prefix = format!("lexer.{}.", self.preset);
        self.values
            .range(prefix.clone()..)
            .take_while(|(key, _)| key.starts_with(&prefix))
            .find_map(|(key, value)| {
                let name = key.strip_prefix(&prefix)?.strip_suffix(".extensions")?;
                value
                    .split_whitespace()
                    .any(|s| s.trim_start_matches("*.").trim_start_matches('.').eq_ignore_ascii_case(&ext))
                    .then(|| catalog::language_id(name))
                    .flatten()
            })
            .map_or(detected, str::to_owned)
    }
}
