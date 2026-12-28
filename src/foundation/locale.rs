use super::Settings;
use std::{collections::HashMap, sync::OnceLock};

pub const NAMES: [&str; 7] = ["English", "Deutsch", "Español", "Français", "日本語", "Türkçe", "简体中文"];
const SOURCES: [&str; 6] = [
    include_str!("../../locales/de.json"),
    include_str!("../../locales/es.json"),
    include_str!("../../locales/fr.json"),
    include_str!("../../locales/ja.json"),
    include_str!("../../locales/tr.json"),
    include_str!("../../locales/zh-CN.json"),
];

type Dictionary = HashMap<String, String>;
static TRANSLATIONS: [OnceLock<Dictionary>; 6] = [const { OnceLock::new() }; 6];

#[derive(Clone, Copy)]
pub struct Locale(Option<usize>);

impl Locale {
    pub fn translate(self, key: &str) -> &str {
        let Some(index) = self.0 else {
            return key;
        };
        TRANSLATIONS[index]
            .get_or_init(|| serde_json::from_str(SOURCES[index]).unwrap_or_default())
            .get(key)
            .map_or(key, String::as_str)
    }
}

impl Settings {
    pub fn locale(&self) -> Locale {
        let index = self
            .values
            .get("COMBO_LOCALIZATION")
            .and_then(|name| NAMES[1..].iter().position(|item| *item == name));
        Locale(index)
    }
    pub fn tr<'a>(&self, key: &'a str) -> &'a str {
        self.locale().translate(key)
    }
}
