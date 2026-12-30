use super::{Language, Library, escaped, export, parse};
use crate::foundation::platform;
use anyhow::{Result, ensure};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub struct Profile {
    path: PathBuf,
    original: Option<String>,
    external: Vec<Language>,
    invalid: bool,
}

pub struct Save {
    path: PathBuf,
    original: Option<String>,
    languages: Vec<Language>,
    hidden: BTreeSet<String>,
}

impl Save {
    pub fn write(self) -> Result<String> {
        let mut data = export(&self.languages);
        let removed = self
            .hidden
            .iter()
            .map(|name| format!("  <Removed name=\"{}\" />\n", escaped(name)))
            .collect::<String>();
        data = data.replace("</RustpadPlus>", &format!("{removed}</RustpadPlus>"));
        roxmltree::Document::parse(&data)?;
        let before = match fs::read_to_string(&self.path) {
            Ok(text) => Some(text),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
            Err(err) => return Err(err.into()),
        };
        ensure!(before == self.original, "Language definitions changed on disk");
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?
        }
        platform::write(&self.path, data.as_bytes())?;
        Ok(data)
    }
}

impl Library {
    pub(super) fn load_profile(&mut self, dir: &Path) {
        let path = dir.join("rustpad-languages.xml");
        self.profile = Profile { path: path.clone(), external: self.languages.clone(), ..Default::default() };
        if !path.exists() {
            return;
        }
        if let Err(error) = self.read_profile(&path) {
            self.errors.push(format!("{}: {error}", path.display()));
            self.profile.invalid = true;
        }
    }

    fn read_profile(&mut self, path: &Path) -> Result<()> {
        let text = fs::read_to_string(path)?;
        let doc = roxmltree::Document::parse(&text)?;
        let root = doc.root_element();
        ensure!(root.has_tag_name("RustpadPlus"), "Unexpected language profile");
        let changes = if root.children().any(|n| n.has_tag_name("UserLang")) { parse(&text)? } else { vec![] };
        for name in root.children().filter(|n| n.has_tag_name("Removed")).filter_map(|n| n.attribute("name")) {
            self.languages.retain(|lang| lang.name != name);
        }
        for lang in changes {
            if let Some(current) = self.languages.iter_mut().find(|l| l.name == lang.name) {
                *current = lang;
            } else {
                self.languages.push(lang);
            }
        }
        self.profile.original = Some(text);
        Ok(())
    }

    pub fn save(&self) -> Result<Save> {
        ensure!(!self.profile.invalid, "Repair the language profile before saving");
        ensure!(!self.profile.path.as_os_str().is_empty(), "No writable language profile");
        let external = &self.profile.external;
        Ok(Save {
            path: self.profile.path.clone(),
            original: self.profile.original.clone(),
            languages: self.languages.iter().filter(|l| !external.contains(l)).cloned().collect(),
            hidden: external
                .iter()
                .filter(|l| !self.languages.iter().any(|item| item.name == l.name))
                .map(|l| l.name.clone())
                .collect(),
        })
    }

    pub fn saved(&mut self, text: String) {
        self.profile.original = Some(text)
    }
}
