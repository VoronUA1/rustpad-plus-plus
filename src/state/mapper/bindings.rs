use crate::{
    foundation::catalog::{self, Menu},
    state::Pad,
};
use gpui_kit::Keystroke;
use std::{collections::HashMap, sync::OnceLock};

const EXTRA: &[(&str, &str)] = &[
    ("Ctrl+Tab", "SWITCH_NEXT"),
    ("Ctrl+Shift+Tab", "SWITCH_PREVIOUS"),
    ("Ctrl+Shift+T", "FILE_RESTORELASTCLOSEDFILE"),
    ("Ctrl++", "VIEW_ZOOMIN"),
    ("Ctrl+-", "VIEW_ZOOMOUT"),
    ("Ctrl+/", "VIEW_ZOOMRESTORE"),
];
pub(super) fn initial_keys(id: &str, menu: &[String]) -> Vec<String> {
    let mut keys = menu.to_vec();
    for &(name, linked, labels) in super::editor::COMMANDS {
        if id == name || id == linked {
            for key in labels.split('\t').filter(|key| !key.is_empty()) {
                if !keys.iter().any(|k| k.eq_ignore_ascii_case(key)) {
                    keys.push(key.to_owned())
                }
            }
        }
    }
    for &(key, command) in EXTRA {
        if command == id && !keys.iter().any(|s| s.eq_ignore_ascii_case(key)) {
            keys.push(key.into())
        }
    }
    keys
}
fn defaults() -> &'static HashMap<String, &'static str> {
    static KEYS: OnceLock<HashMap<String, &'static str>> = OnceLock::new();
    KEYS.get_or_init(|| {
        super::editor::COMMANDS
            .iter()
            .flat_map(|&(name, linked, labels)| {
                let id = if linked.is_empty() { name } else { linked };
                labels.split('\t').filter(|key| !key.is_empty()).map(move |key| (key.to_ascii_lowercase(), id))
            })
            .chain(EXTRA.iter().map(|&(key, id)| (key.to_ascii_lowercase(), id)))
            .chain(
                catalog::menus()
                    .iter()
                    .flat_map(Menu::all)
                    .flat_map(|item| item.keys.iter().map(|key| (key.to_ascii_lowercase(), item.id.as_str()))),
            )
            .collect()
    })
}

pub(crate) fn key_label(k: &Keystroke) -> String {
    let m = k.modifiers;
    let key = match k.key.to_ascii_lowercase().as_str() {
        "add" | "numpadadd" => "Num +",
        "subtract" | "numpadsubtract" => "Num -",
        "divide" | "numpaddivide" => "Num /",
        "multiply" | "numpadmultiply" => "Num *",
        "decimal" | "numpaddecimal" => "Num .",
        "=" | "+" if (m.control || m.platform) && !m.alt => return "Ctrl++".into(),
        "{" if (m.control || m.platform) && !m.alt => return "Ctrl+Shift+[".into(),
        "}" if (m.control || m.platform) && !m.alt => return "Ctrl+Shift+]".into(),
        _ => &k.key.to_ascii_uppercase(),
    };
    format!(
        "{}{}{}{}",
        if m.control || m.platform { "Ctrl+" } else { "" },
        if m.alt { "Alt+" } else { "" },
        if m.shift { "Shift+" } else { "" },
        key
    )
}
impl Pad {
    pub fn shortcut<'a>(&'a self, m: &'a Menu) -> &'a str {
        self.settings
            .shortcuts
            .get(&m.id)
            .or_else(|| m.keys.last())
            .and_then(|s| s.split('\t').next())
            .unwrap_or_default()
    }
    pub fn key_command(&self, k: &Keystroke) -> Option<&str> {
        let m = k.modifiers;
        if !m.control
            && !m.platform
            && !m.alt
            && k.key.len() == 1
            && (self.settings.shortcuts.is_empty() || k.key.as_bytes()[0].is_ascii_alphanumeric())
        {
            return None;
        }
        let label = key_label(k).to_ascii_lowercase();
        if let Some((id, _)) = self.settings.shortcuts.iter().find(|(id, keys)| {
            keys.split('\t').any(|key| key.trim().eq_ignore_ascii_case(&label)) && self.known_binding(id)
        }) {
            return Some(id);
        }
        let command = defaults().get(&label).copied()?;
        (!self.settings.shortcuts.contains_key(command)).then_some(command)
    }

    fn known_binding(&self, id: &str) -> bool {
        match id.split_once(':') {
            Some(("macro", name)) => self.settings.macros.contains_key(name),
            Some(("plugin", name)) => {
                !self.workspace.launch.no_plugins && self.settings.plugins.contains_key(name)
            }
            Some(("run", _)) => self.settings.values.contains_key(id),
            _ => {
                catalog::command(id).is_some()
                    || crate::foundation::history::COMMANDS.iter().any(|(cmd, _)| *cmd == id)
                    || EXTRA.iter().any(|&(_, cmd)| cmd == id)
                    || super::editor::COMMANDS.iter().any(|&(name, linked, _)| name == id || linked == id)
            }
        }
    }

    pub(crate) fn disabled_key(&self, k: &Keystroke) -> bool {
        !self.settings.shortcuts.is_empty()
            && defaults()
                .get(&key_label(k).to_ascii_lowercase())
                .is_some_and(|&cmd| self.settings.shortcuts.contains_key(cmd))
    }
}
