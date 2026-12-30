mod fields;
mod files;
mod styles;
use super::*;
use crate::foundation::udl::Language;
pub use fields::PAGES;
use gpui_kit::component::input::{InputEvent, TextareaState};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Form {
    pub selected: usize,
    pub tab: usize,
    pub inputs: Vec<(&'static str, Entity<TextareaState>)>,
    pub focus: Option<FocusHandle>,
    pub prompt: String,
    pub style: String,
    pub attrs: BTreeMap<String, String>,
    pub error: String,
    pub docked: bool,
    pub dirty: bool,
    pub busy: bool,
}

impl Pad {
    pub fn selected_language(&self) -> &Language {
        let library = &self.workspace.languages;
        self.workspace
            .udl
            .selected
            .checked_sub(1)
            .and_then(|i| library.languages.get(i))
            .unwrap_or(&library.scratch)
    }

    fn edit_language(&mut self) -> &mut Language {
        let form = &mut self.workspace.udl;
        let library = &mut self.workspace.languages;
        if let Some(i) = form.selected.checked_sub(1)
            && let Some(lang) = library.languages.get_mut(i)
        {
            form.dirty = true;
            return lang;
        }
        &mut library.scratch
    }

    pub fn open_language(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.dialog = "language".into();
        self.workspace.udl.docked = false;
        self.workspace.udl.error = self.workspace.languages.errors.join("\n");
        if let Some(name) = self.doc().language.strip_prefix("UDL:")
            && let Some(idx) = self.workspace.languages.languages.iter().position(|lang| lang.name == name)
        {
            self.workspace.udl.selected = idx + 1;
        } else if self.doc().language == "USER" {
            self.workspace.udl.selected = 0
        }
        self.language_fields(w, cx);
    }

    fn rename_language(&mut self, target: &str, cx: &mut Context<Self>) {
        let old = format!("UDL:{}", self.selected_language().name);
        for doc in self.docs.iter_mut().filter(|doc| doc.language == old) {
            doc.language = target.into();
            for input in doc.editors() {
                input.update(cx, |i, cx| i.set_highlighter("plain", cx))
            }
        }
        self.recovery.changed = true;
    }

    fn confirm_language(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let action = self.workspace.udl.prompt.clone();
        let name = self.field(0, cx).trim().to_string();
        if action == "REMOVELANG_BUTTON" {
            if let Some(i) = self.workspace.udl.selected.checked_sub(1) {
                self.rename_language("TEXT", cx);
                self.workspace.languages.languages.remove(i);
                self.workspace.udl.selected = 0;
            }
        } else {
            if name.is_empty()
                || self.workspace.languages.languages.iter().any(|l| l.name.eq_ignore_ascii_case(&name))
            {
                self.workspace.udl.error = self.settings.tr("Choose a unique language name.").into();
                return;
            }
            if action == "RENAME_BUTTON" {
                self.rename_language(&format!("UDL:{name}"), cx);
                self.edit_language().name = name;
            } else {
                let mut lang =
                    if action == "SAVEAS_BUTTON" { self.selected_language().clone() } else { Language::default() };
                lang.name = name;
                self.workspace.languages.languages.push(lang);
                self.workspace.udl.selected = self.workspace.languages.languages.len();
            }
        }
        self.workspace.udl.dirty = true;
        self.workspace.udl.prompt.clear();
        self.language_fields(w, cx)
    }

    pub fn language_action(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) {
        if self.workspace.udl.busy {
            return;
        }
        self.workspace.udl.error.clear();
        cx.notify();
        if let Some(n) = key.strip_prefix("tab:").and_then(|s| s.parse::<usize>().ok()).filter(|&n| n < 4) {
            self.workspace.udl.tab = n;
            return self.language_fields(w, cx);
        }
        if let Some(n) = key
            .strip_prefix("select:")
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|&n| n <= self.workspace.languages.languages.len())
        {
            self.workspace.udl.selected = n;
            return self.language_fields(w, cx);
        }
        match key {
            "close" | "IDCANCEL"
                if !self.workspace.udl.prompt.is_empty() || !self.workspace.udl.style.is_empty() =>
            {
                self.workspace.udl.prompt.clear();
                self.workspace.udl.style.clear();
                self.language_fields(w, cx)
            }
            "close" => self.close_language(false, w, cx),
            "DOCK_BUTTON" => {
                self.workspace.udl.docked = !self.workspace.udl.docked;
                self.dialog = if self.workspace.udl.docked { String::new() } else { "language".into() };
            }
            "ADDNEW_BUTTON" | "SAVEAS_BUTTON" | "RENAME_BUTTON" | "REMOVELANG_BUTTON" => {
                self.workspace.udl.prompt = key.into();
                let name =
                    if key == "RENAME_BUTTON" { self.selected_language().name.clone() } else { String::new() };
                self.fields[0].update(cx, |f, cx| {
                    f.set_value(name, w, cx);
                    f.select_all(w, cx);
                    f.focus(w, cx)
                });
            }
            "IDOK" if !self.workspace.udl.prompt.is_empty() => self.confirm_language(w, cx),
            "IMPORT_BUTTON" | "EXPORT_BUTTON" => self.transfer_language(key == "IMPORT_BUTTON", w, cx),
            "WEB_HELP_LINK" => {
                cx.open_url(concat!(env!("CARGO_PKG_REPOSITORY"), "/blob/master/docs/languages.md"))
            }
            "IDOK" => {
                self.language_option(key);
                self.language_fields(w, cx);
            }
            _ if key.starts_with("style:") => {
                self.workspace.udl.focus.get_or_insert_with(|| cx.focus_handle()).focus(w, cx);
                self.language_option(key);
            }
            _ => self.language_option(key),
        }
    }

    pub fn language_key(&mut self, k: &Keystroke, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.workspace.udl.busy {
            return true;
        }
        let key = k.key.as_str();
        if !self.menu.levels.is_empty() {
            if key == "escape" {
                self.menu = Popup::default();
                cx.notify()
            } else {
                self.menu_key(key, w, cx)
            }
            return true;
        }
        let form = &self.workspace.udl;
        let popup = !form.prompt.is_empty() || !form.style.is_empty();
        if key == "escape" {
            self.language_action("close", w, cx)
        } else if key == "enter" && popup {
            self.language_action("IDOK", w, cx)
        } else if !form.style.is_empty() {
            return true;
        } else if key == "tab" && !popup {
            if k.modifiers.control {
                let n = (form.tab + if k.modifiers.shift { 3 } else { 1 }) % 4;
                self.language_action(&format!("tab:{n}"), w, cx)
            } else if !form.inputs.is_empty() {
                let i =
                    form.inputs.iter().position(|(_, f)| f.read(cx).focus_handle(cx).is_focused(w)).unwrap_or(0);
                let n = form.inputs.len();
                form.inputs[(i + if k.modifiers.shift { n - 1 } else { 1 }) % n]
                    .1
                    .update(cx, |f, cx| f.focus(w, cx));
            }
        } else {
            return false;
        }
        true
    }
}
