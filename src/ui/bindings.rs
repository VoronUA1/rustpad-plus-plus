use crate::{
    foundation::catalog::{self, Menu},
    state::Pad,
};
use gpui_kit::Keystroke;
use std::{collections::HashMap, sync::OnceLock};

fn defaults() -> &'static HashMap<String, &'static str> {
    static KEYS: OnceLock<HashMap<String, &'static str>> = OnceLock::new();
    KEYS.get_or_init(|| {
        catalog::menus()
            .iter()
            .flat_map(Menu::all)
            .flat_map(|item| item.keys.iter().map(|key| (key.to_ascii_lowercase(), item.id.as_str())))
            .collect()
    })
}

impl Pad {
    pub fn key_command(&self, k: &Keystroke) -> Option<&'static str> {
        let m = k.modifiers;
        let ctrl = m.control || m.platform;
        let key = k.key.as_str();
        if self.settings.shortcuts.is_empty() && !ctrl && !m.alt && key.len() == 1 {
            return None;
        }
        let label = format!(
            "{}{}{}{}",
            if ctrl { "ctrl+" } else { "" },
            if m.alt { "alt+" } else { "" },
            if m.shift { "shift+" } else { "" },
            key.to_ascii_lowercase()
        );
        if let Some(item) = self.settings.shortcuts.iter().find_map(|(id, binding)| {
            binding.trim().eq_ignore_ascii_case(&label).then(|| catalog::command(id)).flatten()
        }) {
            return Some(&item.id);
        }
        let command = defaults().get(&label).copied().or(match label.as_str() {
            "ctrl+tab" => Some("SWITCH_NEXT"),
            "ctrl+shift+tab" => Some("SWITCH_PREVIOUS"),
            "ctrl+shift+t" => Some("FILE_RESTORELASTCLOSEDFILE"),
            "alt+shift+up" => Some("VIEW_RECT_UP"),
            "alt+shift+down" => Some("VIEW_RECT_DOWN"),
            "alt+shift+left" => Some("VIEW_RECT_LEFT"),
            "alt+shift+right" => Some("VIEW_RECT_RIGHT"),
            "alt+shift+home" => Some("VIEW_RECT_HOME"),
            "alt+shift+end" => Some("VIEW_RECT_END"),
            "alt+shift+pageup" => Some("VIEW_RECT_PAGEUP"),
            "alt+shift+pagedown" => Some("VIEW_RECT_PAGEDOWN"),
            "insert" => Some("EDIT_OVERTYPE"),
            "ctrl+up" => Some("VIEW_SCROLL_UP"),
            "ctrl+down" => Some("VIEW_SCROLL_DOWN"),
            "ctrl+[" => Some("VIEW_PARAGRAPH_UP"),
            "ctrl+]" => Some("VIEW_PARAGRAPH_DOWN"),
            "ctrl+shift+[" | "ctrl+{" => Some("VIEW_PARAGRAPH_SELECT_UP"),
            "ctrl+shift+]" | "ctrl+}" => Some("VIEW_PARAGRAPH_SELECT_DOWN"),
            "ctrl+d" => Some("EDIT_DUP_LINE"),
            "ctrl+l" => Some("EDIT_LINE_CUT"),
            "ctrl+shift+l" => Some("EDIT_LINE_DELETE"),
            "ctrl+shift+x" => Some("EDIT_LINE_COPY"),
            "ctrl+t" => Some("EDIT_LINE_TRANSPOSE"),
            "ctrl+shift+backspace" => Some("EDIT_DELETE_LEFT"),
            "ctrl+shift+delete" => Some("EDIT_DELETE_RIGHT"),
            "alt+backspace" => Some("EDIT_UNDO"),
            "ctrl+shift+z" => Some("EDIT_REDO"),
            "ctrl+=" | "ctrl++" | "ctrl+shift+=" | "ctrl+shift++" | "ctrl+add" | "ctrl+numpadadd" => {
                Some("VIEW_ZOOMIN")
            }
            "ctrl+-" | "ctrl+subtract" | "ctrl+numpadsubtract" => Some("VIEW_ZOOMOUT"),
            "ctrl+/" | "ctrl+divide" | "ctrl+numpaddivide" => Some("VIEW_ZOOMRESTORE"),
            _ => None,
        })?;
        (!self.settings.shortcuts.contains_key(command)).then_some(command)
    }
}
