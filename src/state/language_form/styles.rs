use super::*;

fn flag(key: &str) -> Option<(&str, u32)> {
    let (field, n) = key.split_once(':')?;
    if !matches!(field, "fontStyle" | "colorStyle" | "nesting") {
        return None;
    }
    Some((field, 1u32.checked_shl(n.parse().ok()?)?))
}

impl Form {
    fn bits(&self, field: &str) -> u32 {
        self.attrs.get(field).and_then(|s| s.parse().ok()).unwrap_or(if field == "colorStyle" { 3 } else { 0 })
    }
}

impl Pad {
    pub fn language_checked(&self, key: &str) -> bool {
        let lang = self.selected_language();
        if let Some((name, bit)) = flag(key) {
            return (self.workspace.udl.bits(name) & bit != 0) != (name == "colorStyle");
        }
        if let Some(name) = key.strip_prefix("prefix:") {
            return lang.prefix.get(name).is_some_and(|s| s == "yes");
        }
        if let Some((name, value)) = key.split_once(':') {
            return lang.global.get(name).map_or("0", String::as_str) == value;
        }
        lang.global.get(key).is_some_and(|s| s == "yes")
    }

    pub(super) fn language_option(&mut self, key: &str) {
        if let Some(style) = key.strip_prefix("style:") {
            self.workspace.udl.style = style.into();
            self.workspace.udl.attrs = self.selected_language().styles.get(style).cloned().unwrap_or_default();
        } else if key == "IDOK" {
            let style = std::mem::take(&mut self.workspace.udl.style);
            let attrs = std::mem::take(&mut self.workspace.udl.attrs);
            if !style.is_empty() {
                self.edit_language().styles.insert(style, attrs);
            }
        } else if let Some((field, bit)) = flag(key) {
            let value = self.workspace.udl.bits(field) ^ bit;
            self.workspace.udl.attrs.insert(field.into(), value.to_string());
        } else if let Some((field, value)) = key.split_once('=') {
            self.workspace.udl.attrs.insert(field.into(), value.into());
        } else {
            let value = if self.language_checked(key) { "no" } else { "yes" };
            if let Some(name) = key.strip_prefix("prefix:") {
                self.edit_language().prefix.insert(name.into(), value.into());
            } else if let Some((name, value)) = key.split_once(':') {
                self.edit_language().global.insert(name.into(), value.into());
            } else {
                self.edit_language().global.insert(key.into(), value.into());
            }
        }
    }

    pub fn language_choices(&mut self, key: &str, at: Point<Pixels>, cx: &mut Context<Self>) {
        let mut options = Vec::new();
        if key == "LANGNAME_COMBO" {
            options.push(Menu::command(self.settings.tr("User-Defined"), "udl:select:0"));
            for (i, l) in self.workspace.languages.languages.iter().enumerate() {
                options.push(Menu::command(l.name.clone(), format!("udl:select:{}", i + 1)))
            }
        } else {
            let values=match key{
                "fontName"=>cx.text_system().all_font_names(),
                "fontSize"=>(6..=48).map(|n|n.to_string()).collect(),
                _=>"000000 404040 808080 C0C0C0 FFFFFF 800000 FF0000 FF8000 808000 FFFF00 008000 00FF00 008080 00FFFF 000080 0000FF 800080 FF00FF".split_whitespace().map(String::from).collect()
            };
            options.push(Menu::command(self.settings.tr("Default"), format!("udl:{key}=")));
            for value in values {
                options.push(Menu::command(value.clone(), format!("udl:{key}={value}")))
            }
        }
        self.menu = Popup::new(None, options, at.x.into(), at.y.into());
        cx.notify()
    }
}
