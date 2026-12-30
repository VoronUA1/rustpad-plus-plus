use super::*;
use std::sync::OnceLock;

pub fn options() -> &'static [String] {
    static OPTIONS: OnceLock<Vec<String>> = OnceLock::new();
    OPTIONS.get_or_init(||{
 let basic=" ENTER TAB SPACE BACKSPACE DELETE INSERT HOME END PAGEUP PAGEDOWN UP DOWN LEFT RIGHT ESCAPE CAPSLOCK + - = [ ] / . , ; ' \\ \u{60}";
 basic.split(' ').map(str::to_owned)
 .chain(('A'..='Z').chain('0'..='9').map(|c|c.to_string()))
 .chain((1..=24).map(|n|format!("F{n}")))
 .chain(["NUM +","NUM -","NUM /","NUM *","NUM ."].map(str::to_owned))
 .collect()
 })
}

impl Edit {
    pub fn toggle_dropdown(&mut self) {
        self.dropdown = !self.dropdown;
        self.option = options().iter().position(|key| key == &self.key).unwrap_or_default();
        self.scroll.scroll_to_item(self.option);
    }

    pub fn pick(&mut self, i: usize) {
        if let Some(key) = options().get(i) {
            self.key.clone_from(key);
            if key.is_empty() {
                self.modifiers = [false; 3]
            }
        }
        self.dropdown = false;
    }

    pub fn dropdown_key(&mut self, key: &str) {
        let last = options().len() - 1;
        self.option = match key {
            "escape" => {
                self.dropdown = false;
                return;
            }
            "enter" => {
                self.pick(self.option);
                return;
            }
            "home" => 0,
            "end" => last,
            "up" => self.option.saturating_sub(1),
            "down" => (self.option + 1).min(last),
            "pageup" => self.option.saturating_sub(8),
            "pagedown" => (self.option + 8).min(last),
            _ => options().iter().position(|s| s.eq_ignore_ascii_case(key)).unwrap_or(self.option),
        };
        self.scroll.scroll_to_item(self.option);
    }
}
