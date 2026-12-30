use crate::state::Popup;
use crate::{foundation::catalog, state::Pad};
use gpui_kit::{Context, ScrollHandle, Window};

impl Popup {
    pub fn new(root: Option<usize>, entries: Vec<catalog::Menu>, x: f32, y: f32) -> Self {
        Self { root, levels: vec![(entries, x, y)], selected: vec![], scroll: vec![ScrollHandle::default()] }
    }

    fn select_entry(&mut self, depth: usize, index: usize) {
        self.selected.truncate(depth);
        self.selected.push(index);
        if let Some(scroll) = self.scroll.get(depth) {
            if index == 0 {
                scroll.set_offset(Default::default());
            } else if self.levels[depth].0.len() == index + 1 {
                scroll.scroll_to_bottom();
            } else {
                scroll.scroll_to_item(index);
            }
        }
    }

    pub(super) fn expand(&mut self, depth: usize, children: Vec<catalog::Menu>, x: f32, y: f32) {
        self.levels.truncate(depth + 1);
        self.scroll.truncate(depth + 1);
        if !children.is_empty() {
            self.levels.push((children, x, y));
            self.scroll.push(ScrollHandle::default());
        }
    }
}
impl Pad {
    pub(super) fn escape_menu(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.menu.levels.len() > 1 {
            self.menu_key("left", w, cx);
        } else {
            self.menu = Default::default();
            cx.notify();
        }
    }

    pub(super) fn menu_character(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(depth) = self.menu.levels.len().checked_sub(1) else { return false };
        let mut chars = key.chars();
        let Some(letter) = chars.next() else { return false };
        if chars.next().is_some() {
            return false;
        }
        let list = &self.menu.levels[depth].0;
        let mut choices = Vec::new();
        let mut prefixes = Vec::new();
        for (i, item) in list.iter().enumerate() {
            if item.label.is_empty() || !self.enabled(&item.id, cx) {
                continue;
            }
            if item.mnemonic.is_some_and(|c| c.eq_ignore_ascii_case(&letter)) {
                choices.push(i);
            } else if item.mnemonic.is_none() && item.label.to_lowercase().starts_with(&key.to_lowercase()) {
                prefixes.push(i);
            }
        }
        if choices.is_empty() {
            choices = prefixes;
        }
        if choices.is_empty() {
            return true;
        }
        let current = self.menu.selected.get(depth);
        let at = current
            .and_then(|i| choices.iter().position(|j| j == i))
            .map_or(0, |index| (index + 1) % choices.len());
        self.menu.select_entry(depth, choices[at]);
        if choices.len() == 1 {
            self.menu_key("enter", w, cx);
        } else {
            cx.notify();
        }
        true
    }

    pub(crate) fn menu_key(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) {
        let depth = self.menu.levels.len() - 1;
        let list = &self.menu.levels[depth].0;
        let idx = self.menu.selected.get(depth).copied();
        let n = list.len();
        if n == 0 {
            return;
        }
        if matches!(key, "home" | "end") {
            let mut choices = list.iter().enumerate().filter(|(_, item)| !item.label.is_empty());
            let target = if key == "home" { choices.next() } else { choices.next_back() };
            if let Some((i, _)) = target {
                self.menu.select_entry(depth, i);
                cx.notify();
            }
        } else if key == "left" && depth > 0 {
            self.menu.levels.pop();
            self.menu.scroll.pop();
            self.menu.selected.truncate(depth);
            cx.notify()
        } else if matches!(key, "enter" | "right")
            && let Some(index) = idx
            && !list[index].items.is_empty()
        {
            self.choose(depth, index, w, cx);
            self.menu.selected.truncate(depth + 1);
            if let Some(sub) = self.menu.levels.last() {
                self.menu.selected.push(sub.0.iter().position(|item| !item.label.is_empty()).unwrap_or_default())
            }
        } else if matches!(key, "left" | "right")
            && let Some(i) = self.menu.root
        {
            let len = catalog::menus().len();
            self.open_menu((i + if key == "right" { 1 } else { len - 1 }) % len, cx)
        } else if key == "enter"
            && let Some(item) = idx.and_then(|i| list.get(i))
        {
            let id = item.id.clone();
            if !id.is_empty() && self.enabled(&id, cx) {
                self.dispatch(&id, w, cx)
            }
        } else {
            let up = matches!(key, "up" | "pageup");
            let mut at = idx.unwrap_or(if up { 0 } else { n - 1 });
            if matches!(key, "pageup" | "pagedown") {
                let page = ((f32::from(w.viewport_size().height) - 30.) / 22.).max(1.) as usize;
                at =
                    if up { at.saturating_sub(page - 1).max(1) } else { (at + page - 1).min(n.saturating_sub(2)) };
            }
            for _ in 0..n {
                at = (at + if up { n - 1 } else { 1 }) % n;
                if !list[at].label.is_empty() {
                    break;
                }
            }
            self.menu.select_entry(depth, at);
            cx.notify()
        }
    }
}
