use super::*;
use crate::foundation::lexer::{self, Row};
use gpui_kit::component::input::TextareaState;

impl Pad {
    pub fn lexer_row(&self) -> Option<&'static Row> {
        lexer::get(self.style_language())?.rows.get(self.workspace.form.style)
    }

    pub fn keyword_class(&self) -> Option<&'static str> {
        self.lexer_row().map(|row| row.1.as_str()).filter(|name| !name.is_empty())
    }

    pub fn form_input_key(&self, key: &str, w: &Window, cx: &App) -> bool {
        if self.dialog == "settings" {
            if self.workspace.form.page == 10
                && self.workspace.form.associations.custom()
                && self.fields[0].read(cx).focus_handle(cx).is_focused(w)
            {
                return true;
            }
            return self
                .workspace
                .form
                .schemes
                .as_ref()
                .is_some_and(|field| field.read(cx).focus_handle(cx).is_focused(w));
        }
        let form = &self.workspace.form;
        self.dialog == "style"
            && form.dropdown.is_empty()
            && form.language != GLOBAL
            && (key != "enter" && self.fields[0].read(cx).focus_handle(cx).is_focused(w)
                || form.keywords.as_ref().is_some_and(|i| i.read(cx).focus_handle(cx).is_focused(w)))
    }

    pub(super) fn word_font(&self, id: &str) -> Option<(String, u8, u8)> {
        let bit = match id {
            "BOLD_CHECK" => 1,
            "ITALIC_CHECK" => 2,
            "UNDERLINE_CHECK" => 4,
            _ => return None,
        };
        let class = self.keyword_class()?;
        let key = self.settings.lexer_key(self.style_language(), &format!("font.{class}"));
        let font =
            self.settings.values.get(&key).and_then(|v| v.parse::<u8>().ok()).unwrap_or(self.lexer_row()?.2);
        Some((key, font, bit))
    }

    pub fn style_changed(&self, cx: &App) -> bool {
        if self.workspace.before_settings.as_ref() != Some(&self.settings) {
            return true;
        }
        if self.workspace.form.language == GLOBAL {
            return false;
        }
        let lang = self.style_language();
        self.settings.lexer_value(lang, "extensions") != self.field(0, cx)
            || self
                .workspace
                .form
                .keywords
                .as_ref()
                .is_some_and(|i| i.read(cx).value().as_str() != self.control_value("USER_KEYWORDS_EDIT"))
    }

    pub(super) fn load_style_fields(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.workspace.form.keywords = None;
        if self.workspace.form.language == GLOBAL {
            return;
        }
        let ext = self.control_value("USER_EXT_EDIT");
        self.fields[0].update(cx, |i, cx| i.set_value(ext, w, cx));
        if self.keyword_class().is_some() {
            let value = self.control_value("USER_KEYWORDS_EDIT");
            let input = cx.new(|cx| TextareaState::new(w, cx).default_value(value));
            cx.observe(&input, |_, _, cx| cx.notify()).detach();
            self.workspace.form.keywords = Some(input);
        }
    }

    pub(super) fn read_style_fields(&mut self, cx: &App) {
        if self.workspace.form.language == GLOBAL {
            return;
        }
        let language = self.style_language().to_owned();
        let mut save = |key: &str, value: &str| {
            let name = self.settings.lexer_key(&language, key);
            let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
            if value.is_empty() {
                self.settings.values.remove(&name);
            } else {
                self.settings.values.insert(name, value);
            }
        };
        save("extensions", self.fields[0].read(cx).value().as_str());
        if let Some(input) = &self.workspace.form.keywords
            && let Some(row) = lexer::get(&language).and_then(|lexer| lexer.rows.get(self.workspace.form.style))
        {
            save(&row.1, input.read(cx).value().as_str());
        }
    }

    pub(super) fn lexer_value(&self, id: &str) -> String {
        let name = self.style_language();
        match id {
            "USER_EXT_EDIT" => self.settings.lexer_value(name, "extensions").into(),
            "DEF_KEYWORDS_EDIT" => lexer::get(name)
                .and_then(|lex| self.keyword_class().map(|class| lex.keywords(class)))
                .unwrap_or_default()
                .into(),
            _ => {
                self.keyword_class().map(|class| self.settings.lexer_value(name, class)).unwrap_or_default().into()
            }
        }
    }

    pub fn style_color(&self, key: &str, foreground: bool) -> u32 {
        let s = &self.settings;
        if let Some(value) = s.colors.get(key) {
            return *value;
        }
        if foreground && let Some(row) = self.lexer_row() {
            return s.syntax_color(self.style_language(), row.slot()).unwrap_or_default();
        }
        s.color(if foreground { "foreground" } else { "background" }).unwrap_or_default()
    }
}

impl Pad {
    pub fn open_symbol_style(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        self.open_form(true, w, cx);
        let label = if id == "BUTTON_NPC_LAUNCHSTYLECONF" {
            "Non-printing characters custom color"
        } else {
            "EOL custom color"
        };
        if let Some(index) = self.style_rows().iter().position(|row| row.0 == label) {
            self.pick_choice("STYLES_LIST", label.into(), index, w, cx);
            if let Some(scroll) = self.workspace.form.lists.get("STYLES_LIST") {
                scroll.scroll_to_top_of_item(index)
            }
        }
    }
}
