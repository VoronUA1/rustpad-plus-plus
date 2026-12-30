use super::*;

impl Pad {
    pub fn change_language_menu(&mut self, hidden: bool, cx: &mut Context<Self>) {
        if let Some(m) = catalog::menus()
            .iter()
            .flat_map(catalog::Menu::all)
            .find(|m| m.id.starts_with("LANG_") && m.label == self.workspace.form.selected)
        {
            self.settings.options.insert(m.id.clone(), hidden);
            self.workspace.form.selected.clear();
            cx.notify()
        }
    }
    pub fn control_value(&self, id: &str) -> String {
        let f = &self.workspace.form;
        let s = &self.settings;
        match id {
            _ if id.starts_with("REGEXT_") => f.associations.value(id),
            "SWITCH2THEME_COMBO" => s.preset.clone(),
            "LANGUAGES_COMBO" => f.language.clone(),
            "FONT_COMBO" if f.style == 0 && f.language == GLOBAL && !s.override_font.is_empty() => {
                s.override_font.clone()
            }
            "FONT_COMBO" => s.font.clone(),
            "FONTSIZE_COMBO" if f.style == 0 && f.language == GLOBAL => s.override_size.to_string(),
            "FONTSIZE_COMBO" => ((s.size * 3 + 2) / 4).to_string(),
            "STYLEDESCRIPTION_STATIC" => format!("{}: {}", f.language, self.style_row().0),
            "BACKUPDIR_RESTORESESSION_EDIT" => s.backup_seconds.to_string(),
            "BACKUPDIR_EDIT" => s.backup_directory.clone(),
            "BACKUPDIR_RESTORESESSION_PATH_EDIT" => platform::display(&platform::config().join("backup")),
            "EDIT_TABSIZEVAL" => self.chosen_indent().tabs.tab_size.to_string(),
            "DATETIMEFORMAT_EDIT" => s.date_format.clone(),
            "SEARCHENGINE_EDIT" if s.enabled("SEARCHENGINE_CUSTOM_RADIO") => s.search_url.clone(),
            "COMBO_AUTOUPDATE" => if s.updates { "Enable on Rustpad++ startup" } else { "Disable" }.into(),
            "COMBO_OTHERCP" if s.enabled("RADIO_OTHERCP") || s.values.contains_key(id) => {
                s.new_code_page().1.into()
            }
            "COMBO_LOCALIZATION" => s.locale().name().into(),
            "USER_EXT_EDIT" | "DEF_KEYWORDS_EDIT" | "USER_KEYWORDS_EDIT" => self.lexer_value(id),
            "DEF_EXT_EDIT" => catalog::language(self.style_language()).ext.clone(),
            _ => s.values.get(id).cloned().unwrap_or_else(|| {
                match id {
                    "COMBO_DIALOG_FONT_SIZE" => "8",
                    "COMBO_DIALOG_FONT_NAME" => "MS Shell Dlg",
                    "WIDTH_COMBO" => "1",
                    "COMBO_DEFAULTLANG" => "None (Normal Text)",
                    "EDIT_MAXNBFILEVAL" => "10",
                    "EDIT_CUSTOMIZELENGTHVAL" => "80",
                    "EDIT_TABCOMPACTLABELLEN" | "EDIT_MT" | "EDIT_ML" | "EDIT_MB" | "EDIT_MR" => "0",
                    "EDIT_PERFORMANCE_FILESIZE" => "200",
                    "INSELECTION_THRESHOLD_EDIT" | "FILLFINDWHAT_THRESHOLD_EDIT" => "1024",
                    "COMBO_VARLIST" => "Full file name path",
                    "COMBO_FILEUPDATECHOICE" => "Enable for current file(s)",
                    "COMBO_SYSTRAY_ACTION_CHOICE" => "No action on",
                    "COMBO_SC_TECHNOLOGY_CHOICE" => "DirectWrite (default)",
                    "EDIT_OPENDELIMITER" => "(",
                    "EDIT_CLOSEDELIMITER" => ")",
                    "URISCHEMES_EDIT" => crate::editor::links::SCHEMES,
                    _ => "",
                }
                .into()
            }),
        }
    }
    pub fn choices(&self, id: &str, cx: &App) -> Vec<String> {
        match id {
            "COMBO_OTHERCP" => {
                crate::foundation::appearance::CODE_PAGES.iter().map(|(_, label)| (*label).to_owned()).collect()
            }
            "COMBO_VARLIST" => {
                crate::editor::printing::VARIABLES.iter().map(|(label, _)| (*label).to_owned()).collect()
            }
            "COMBO_HFONTSIZE" | "COMBO_FFONTSIZE" => {
                std::iter::once(String::new()).chain((6..=72).map(|i| i.to_string())).collect()
            }
            "COMBO_LOCALIZATION" => {
                crate::foundation::locale::NAMES.iter().map(|name| (*name).to_owned()).collect()
            }
            "SWITCH2THEME_COMBO" => {
                let mut names: Vec<_> = PRESETS.keys().map(str::to_owned).collect();
                names.sort_by_key(|s| match s.as_str() {
                    crate::foundation::appearance::DEFAULT => 0,
                    "VS2019-Dark" => 1,
                    _ => 2,
                });
                names
            }
            "LANGUAGES_COMBO" => {
                let mut languages = PRESETS
                    .get(&self.settings.preset)
                    .map(|p| p.labels.keys().cloned().collect::<Vec<_>>())
                    .unwrap_or_default();
                languages.insert(0, GLOBAL.into());
                languages
            }
            "FONTSIZE_COMBO" | "COMBO_DIALOG_FONT_SIZE" => (6..=36).map(|i| i.to_string()).collect(),
            "FONT_COMBO" | "COMBO_DIALOG_FONT_NAME" | "COMBO_HFONTNAME" | "COMBO_FFONTNAME" => {
                let mut names = cx.text_system().all_font_names();
                if matches!(id, "COMBO_HFONTNAME" | "COMBO_FFONTNAME") {
                    names.insert(0, String::new())
                }
                if id == "COMBO_DIALOG_FONT_NAME" {
                    names.insert(0, "MS Shell Dlg".into());
                }
                names
            }
            "COMBO_FILEUPDATECHOICE" => {
                vec!["Enable for current file(s)".into(), "Enable for all opened files".into(), "Disable".into()]
            }
            "COMBO_AUTOUPDATE" => vec!["Enable on Rustpad++ startup".into(), "Disable".into()],
            "STYLES_LIST" => self.style_rows().into_iter().map(|item| item.0).collect(),
            _ if id.starts_with("REGEXT_") => self.workspace.form.associations.choices(id),
            "LIST_TABSETTNG" => catalog::indent_languages(),
            "COMBO_DEFAULTLANG" | "LIST_ENABLEDLANG" | "LIST_DISABLEDLANG" => {
                let mut labels: Vec<_> = catalog::menus()
                    .iter()
                    .flat_map(catalog::Menu::all)
                    .filter(|m| m.id.starts_with("LANG_") && m.id != "LANG_TEXT" && !m.label.is_empty())
                    .filter(|m| match id {
                        "LIST_ENABLEDLANG" => !self.settings.enabled(&m.id),
                        "LIST_DISABLEDLANG" => self.settings.enabled(&m.id),
                        _ => true,
                    })
                    .map(|m| m.label.clone())
                    .collect();
                labels.sort_by_cached_key(|label| label.to_ascii_lowercase());
                if id == "COMBO_DEFAULTLANG" {
                    labels.insert(0, "None (Normal Text)".into())
                }
                labels
            }
            _ => vec![],
        }
    }
    pub fn add_print_variable(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(index) = self
            .fields
            .iter()
            .take(crate::editor::printing::PARTS.len())
            .position(|f| f.read(cx).focus_handle(cx).is_focused(w))
            .or(self.workspace.form.print_part)
        else {
            return;
        };
        self.workspace.form.print_part = Some(index);
        let label = self.control_value("COMBO_VARLIST");
        let Some((_, token)) = crate::editor::printing::VARIABLES.iter().find(|(key, _)| *key == label) else {
            return;
        };
        self.fields[index].update(cx, |field, cx| {
            let range = field.selected_range();
            let mut value = field.value().to_string();
            let end = range.start + token.len();
            value.replace_range(range, token);
            field.set_value(value, w, cx);
            field.set_selected_range(end..end, cx);
            field.focus(w, cx);
        });
        cx.notify()
    }
    pub fn open_combo(&mut self, id: &str, cx: &mut Context<Self>) {
        let value = self.control_value(id);
        let index = self.choices(id, cx).iter().position(|v| *v == value);
        let form = &mut self.workspace.form;
        form.dropdown = id.into();
        form.cursor = index;
        form.combo_scroll = ScrollHandle::default();
        form.combo_scroll.scroll_to_item(index.unwrap_or_default());
        cx.notify()
    }
    pub fn combo_key(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) {
        let form = &self.workspace.form;
        let id = form.dropdown.clone();
        if key == "escape" {
            self.workspace.form.dropdown.clear();
            cx.notify();
            return;
        }
        let choices = self.choices(&id, cx);
        let Some(last) = choices.len().checked_sub(1) else { return };
        let cursor = form.cursor.unwrap_or_default().min(last);
        let next = match key {
            "enter" => return self.pick_choice(&id, choices[cursor].clone(), cursor, w, cx),
            "up" => cursor.saturating_sub(1),
            "down" => (cursor + 1).min(last),
            "pageup" => cursor.saturating_sub(10),
            "pagedown" => (cursor + 10).min(last),
            "home" => 0,
            "end" => last,
            _ if key.chars().count() == 1 => {
                let initial = key.to_lowercase();
                (1..=choices.len())
                    .map(|offset| (cursor + offset) % choices.len())
                    .find(|&index| choices[index].to_lowercase().starts_with(&initial))
                    .unwrap_or(cursor)
            }
            _ => return,
        };
        form.combo_scroll.scroll_to_item(next);
        self.workspace.form.cursor = Some(next);
        cx.notify()
    }
    pub fn pick_choice(&mut self, id: &str, value: String, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        if id.starts_with("REGEXT_") {
            return self.select_association(id, index, w, cx);
        }
        let change_style = matches!(id, "LANGUAGES_COMBO" | "SWITCH2THEME_COMBO" | "STYLES_LIST");
        if change_style {
            self.read_style_fields(cx);
        }
        let f = &mut self.workspace.form;
        f.dropdown.clear();
        f.cursor = None;
        if matches!(id, "SWITCH2THEME_COMBO" | "LANGUAGES_COMBO")
            && let Some(scroll) = f.lists.get("STYLES_LIST")
        {
            scroll.scroll_to_top_of_item(0)
        }
        let s = &mut self.settings;
        match id {
            "SWITCH2THEME_COMBO" => {
                s.choose_preset(&value);
                f.language = GLOBAL.into();
                f.style = 0;
            }
            "LANGUAGES_COMBO" => {
                f.language = value;
                f.style = 0;
            }
            "LIST_TABSETTNG" => return self.pick_indent(&value, index, w, cx),
            "STYLES_LIST" => f.style = index,
            "FONT_COMBO" if f.style == 0 && f.language == GLOBAL => s.override_font = value,
            "FONT_COMBO" => s.font = value,
            "FONTSIZE_COMBO" if f.style == 0 && f.language == GLOBAL => {
                s.override_size = value.parse().unwrap_or(10)
            }
            "FONTSIZE_COMBO" => s.size = (value.parse::<u16>().unwrap_or(11) * 4 + 1) / 3,
            "COMBO_OTHERCP" => {
                if let Some(&(key, _)) = crate::foundation::appearance::CODE_PAGES.get(index) {
                    s.values.insert(id.into(), key.into());
                }
            }
            "COMBO_AUTOUPDATE" => s.updates = index == 0,
            "LIST_ENABLEDLANG" | "LIST_DISABLEDLANG" => f.selected = value,
            _ => {
                s.values.insert(id.into(), value);
            }
        }
        if change_style {
            self.load_style_fields(w, cx);
        }
        self.theme(w, cx)
    }
}
