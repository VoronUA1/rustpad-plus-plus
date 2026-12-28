use super::Settings;
use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};

pub type Colors = BTreeMap<String, u32>;
#[derive(Deserialize)]
pub struct Preset {
    pub colors: Colors,
    pub languages: BTreeMap<String, Colors>,
    pub labels: BTreeMap<String, String>,
    pub widgets: Vec<(String, String, String)>,
    pub points: u16,
    pub font: String,
}
#[derive(Deserialize)]
pub struct Page {
    pub title: String,
    pub items: Vec<Control>,
}
#[derive(Deserialize)]
pub struct Control {
    pub kind: String,
    pub id: String,
    pub label: String,
    pub rect: [f32; 4],
}
pub static FORMS: LazyLock<Vec<Page>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../locales/preferences.json")).unwrap_or_default());
use super::library::{Entry, Library};
pub static PRESETS: LazyLock<Library<Preset>> = include!(concat!(env!("OUT_DIR"), "/themes.rs"));
pub const DEFAULT: &str = "Default (stylers.xml)";
pub const GLOBAL: &str = "Global Styles";
pub const STYLES: [(&str, &str, &str); 16] = [
    ("Global override", "override_fg", "override_bg"),
    ("Default Style", "foreground", "background"),
    ("Indent guideline style", "guide", ""),
    ("Brace highlight style", "brace", "brace_bg"),
    ("Bad brace colour", "bad_brace", "bad_bg"),
    ("Current line background colour", "", "line"),
    ("Mark colour", "", "mark"),
    ("Selected text colour", "", "selection"),
    ("Caret colour", "caret", ""),
    ("Edge colour", "edge", ""),
    ("Line number margin", "numbers", "gutter"),
    ("Fold", "fold", ""),
    ("Fold margin", "", "fold_margin"),
    ("Fold active", "fold_active", ""),
    ("White space symbol", "invisible", ""),
    ("Smart HighLighting", "", "highlight"),
];

impl Settings {
    pub fn number(&self, key: &str, default: usize) -> usize {
        self.values.get(key).and_then(|v| v.parse().ok()).unwrap_or(default)
    }
    pub fn large(&self, bytes: usize) -> bool {
        self.enabled("CHECK_PERFORMANCE_ENABLE")
            && bytes >= self.number("EDIT_PERFORMANCE_FILESIZE", 200).clamp(1, 2046) * 1024 * 1024
    }
    pub fn new_format(&self) -> crate::editor::encoding::Format {
        let encoding = [
            ("RADIO_ANSI", "ANSI"),
            ("RADIO_UTF8", "UTF_8"),
            ("RADIO_UTF16BIG", "UTF_16BE"),
            ("RADIO_UTF16SMALL", "UTF_16LE"),
        ]
        .into_iter()
        .find_map(|(key, value)| self.enabled(key).then_some(value))
        .unwrap_or("AS_UTF_8");
        let eol = if self.enabled("RADIO_F_UNIX") {
            "\n"
        } else if self.enabled("RADIO_F_MAC") {
            "\r"
        } else {
            "\r\n"
        };
        crate::editor::encoding::Format { encoding: encoding.into(), eol }
    }
    pub fn new_language(&self) -> String {
        let Some(label) = self.values.get("COMBO_DEFAULTLANG") else { return "TEXT".into() };
        super::catalog::menus()
            .iter()
            .flat_map(super::catalog::Menu::all)
            .find(|m| m.label == *label && m.id.starts_with("LANG_"))
            .map_or_else(|| "TEXT".into(), |m| m.id[5..].into())
    }
    pub fn dialog_font(&self) -> &str {
        match self.values.get("COMBO_DIALOG_FONT_NAME").map(String::as_str) {
            None | Some("MS Shell Dlg") if cfg!(windows) => "Tahoma",
            None | Some("MS Shell Dlg") => ".SystemUIFont",
            Some(name) => name,
        }
    }
    pub fn start_folder(&self, current: Option<&std::path::Path>) -> Option<std::path::PathBuf> {
        let key = if self.enabled("OPENSAVEDIR_ALWAYSON_RADIO") {
            "OPENSAVEDIR_ALWAYSON_EDIT"
        } else if self.enabled("OPENSAVEDIR_REMEMBERLAST_RADIO") {
            "last_directory"
        } else {
            return current?.parent().map(std::path::Path::to_owned);
        };
        self.values.get(key).filter(|s| !s.is_empty()).map(std::path::PathBuf::from)
    }

    pub fn choose_preset(&mut self, name: &str) {
        if let Some(preset) = PRESETS.get(name) {
            self.preset = name.into();
            self.colors = preset.colors.clone();
            self.size = (preset.points.clamp(6, 54) * 4 + 1) / 3;
            if cfg!(windows) {
                self.font = preset.font.clone()
            }
        }
    }
    pub fn enabled(&self, id: &str) -> bool {
        self.options.get(id).copied().unwrap_or(matches!(
            id,
            "CHECK_PRINTLINENUM"
                | "CHECK_FILL_FIND_FIELD_SELECT_CARET"
                | "CHECK_SHOWONCEPERFOUNDLINE"
                | "CHECK_ENABLEDOCSWITCHER"
                | "CHECK_STYLEMRU"
                | "AUTOC_IGNORENUMBERS"
                | "CHECK_REDUCE"
                | "CHECK_DRAWINACTIVE"
                | "CHECK_ORANGE"
                | "CHECK_ENABLETABCLOSE"
                | "CHECK_ENABLETABPIN"
                | "CHECK_LINECUTCOPYWITHOUTSELECTION"
                | "CHECK_SCROLLBEYONDLASTLINE"
                | "CHECK_BOOKMARKMARGE"
                | "CHECK_FILL_FIND_FIELD_WITH_SELECTED"
                | "CHECK_FILL_DIR_FIELD_FROM_ACTIVE_DOC"
                | "CHECK_LANGMENUCOMPACT"
                | "CHECK_CHANGHISTORYMARGIN"
                | "AUTOC_ENABLECHECK"
                | "AUTOC_USETAB"
                | "AUTOC_USEENTER"
                | "CHECK_PERFORMANCE_ENABLE"
                | "CHECK_PERFORMANCE_DEACTIVATEWORDWRAP"
        ))
    }
    pub fn color(&self, key: &str) -> Option<u32> {
        let key = match key {
            "foreground" if self.enabled("GLOBAL_FG_CHECK") => "override_fg",
            "background" if self.enabled("GLOBAL_BG_CHECK") => "override_bg",
            _ => key,
        };
        self.colors.get(key).copied()
    }
    pub fn font_family(&self) -> &str {
        if self.enabled("GLOBAL_FONT_CHECK") && !self.override_font.is_empty() {
            &self.override_font
        } else {
            &self.font
        }
    }
    pub fn font_size(&self) -> u16 {
        if self.enabled("GLOBAL_FONTSIZE_CHECK") {
            (self.override_size.clamp(6, 54) * 4 + 1) / 3
        } else {
            self.size
        }
    }
    pub fn syntax_color(&self, lang: &str, key: &str) -> Option<u32> {
        if self.enabled("GLOBAL_FG_CHECK") {
            return self.color("foreground");
        }
        self.colors
            .get(&format!("{lang}.{key}"))
            .or_else(|| PRESETS.get(&self.preset)?.languages.get(lang)?.get(key))
            .copied()
            .or_else(|| self.color(key))
            .or_else(|| self.color("foreground"))
    }
}
