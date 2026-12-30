use super::*;
use crate::foundation::udl::indexed;

pub type Control = (&'static str, &'static str, &'static str, u16, u16, u16, u16);
pub static PAGES: std::sync::LazyLock<Vec<Vec<Control>>> = std::sync::LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../assets/user_language.json")).unwrap_or_default()
});

fn group(key: &str) -> Option<(&str, usize, usize)> {
    let (name, n) = key.split_once(':')?;
    let count = match name {
        "Comments" => 5,
        "Delimiters" => 24,
        _ => return None,
    };
    Some((name, n.parse().ok()?, count))
}

fn value(lang: &Language, key: &str) -> String {
    if key == "EXT" {
        return lang.ext.clone();
    }
    if let Some((name, n, count)) = group(key) {
        return indexed(lang.list(name), count)[n].join(" ");
    }
    lang.list(key).into()
}

fn change(lang: &mut Language, key: &str, text: String) {
    if key == "EXT" {
        lang.ext = text;
        return;
    }
    if let Some((name, n, count)) = group(key) {
        let mut parts = indexed(lang.list(name), count);
        let mut fields = Vec::new();
        let mut rest = text.trim();
        while !rest.is_empty() {
            let end = if rest.starts_with("((") {
                rest.find("))").map(|i| i + 2)
            } else {
                rest.find(char::is_whitespace)
            }
            .unwrap_or(rest.len());
            fields.push(rest[..end].to_owned());
            rest = rest[end..].trim_start();
        }
        parts[n] = fields;
        let mut encoded = Vec::new();
        for (index, items) in parts.iter().enumerate() {
            if items.is_empty() {
                encoded.push(format!("{index:02}"))
            }
            for item in items {
                encoded.push(format!("{index:02}{item}"))
            }
        }
        lang.lists.insert(name.into(), encoded.join(" "));
    } else {
        lang.lists.insert(key.into(), text);
    }
}

impl Pad {
    pub(super) fn language_fields(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let mut inputs = Vec::new();
        let tab = self.workspace.udl.tab;
        for &(kind, key, ..) in PAGES[0].iter().chain(&PAGES[tab + 1]) {
            if kind != "edittext" || key == "EXT" && self.workspace.udl.selected == 0 {
                continue;
            }
            let text = value(self.selected_language(), key);
            let input = cx.new(|cx| TextareaState::new(w, cx).default_value(text));
            cx.subscribe_in(&input, w, move |pad, input, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) && pad.workspace.udl.inputs.iter().any(|(_, e)| e == input)
                {
                    let text = input.read(cx).value().to_string();
                    change(pad.edit_language(), key, text);
                    cx.notify();
                }
            })
            .detach();
            inputs.push((key, input));
        }
        self.workspace.udl.inputs = inputs;
        if let Some((_, field)) = self.workspace.udl.inputs.first() {
            field.update(cx, |f, cx| f.focus(w, cx));
        }
        cx.notify()
    }
}
