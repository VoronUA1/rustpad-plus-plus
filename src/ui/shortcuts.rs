use crate::{
    foundation::catalog::{self, Menu},
    state::{Pad, Popup},
};
use gpui_kit::*;

impl Pad {
    pub fn shortcut<'a>(&'a self, m: &'a Menu) -> &'a str {
        self.settings.shortcuts.get(&m.id).or_else(|| m.keys.last()).map_or("", String::as_str)
    }
    pub fn key(&mut self, e: &KeystrokeEvent, w: &mut Window, cx: &mut Context<Self>) {
        let k = &e.keystroke;
        let key = k.key.as_str();
        let m = k.modifiers;
        let ctrl = m.control || m.platform;
        let stop = |w: &mut Window, cx: &mut Context<Self>| {
            cx.stop_propagation();
            w.prevent_default()
        };
        if self.waiting {
            stop(w, cx);
            return;
        }
        if !self.dialog.is_empty() {
            if !self.workspace.form.dropdown.is_empty() && matches!(self.dialog.as_str(), "settings" | "style") {
                self.combo_key(key, w, cx);
                stop(w, cx)
            } else if self.dialog == "settings"
                && matches!(key, "up" | "down" | "home" | "end")
                && !self.fields.iter().any(|f| f.read(cx).focus_handle(cx).is_focused(w))
            {
                let page = self.workspace.form.page;
                let next = match key {
                    "home" => 0,
                    "end" => 23,
                    "up" => page.saturating_sub(1),
                    _ => (page + 1).min(23),
                };
                self.read_page(cx);
                self.show_page(next, w, cx);
                stop(w, cx)
            } else if key == "escape" {
                self.cancel(w, cx);
                stop(w, cx)
            } else if key == "enter" {
                let choice = match self.dialog.as_str() {
                    "close" => "save",
                    "FIND" | "REPLACE" | "FINDINCREMENT" => {
                        if m.shift {
                            "prev"
                        } else {
                            "next"
                        }
                    }
                    "MARK" => "mark",
                    "FINDINFILES" => "files",
                    _ => "ok",
                };
                self.answer(choice, w, cx);
                stop(w, cx)
            } else if matches!(
                self.dialog.as_str(),
                "close" | "message" | "update" | "FILE_RELOAD" | "FILE_DELETE" | "style"
            ) || self.dialog == "settings"
                && !self.fields.iter().any(|f| f.read(cx).focus_handle(cx).is_focused(w))
            {
                stop(w, cx)
            }
            return;
        }
        if !self.workspace.switching.is_empty() {
            match key {
                "tab" => self.cycle_tabs(!m.shift, w, cx),
                "up" | "left" => self.cycle_tabs(false, w, cx),
                "down" | "right" => self.cycle_tabs(true, w, cx),
                _ => self.finish_switch(key == "enter", w, cx),
            }
            stop(w, cx);
            return;
        }
        if key == "f10" && !ctrl && !m.shift {
            if self.menu.root.is_none() {
                self.open_menu(0, cx)
            } else {
                self.menu = Popup::default();
                cx.notify()
            }
            stop(w, cx);
            return;
        }
        if key == "escape" {
            if !self.menu.levels.is_empty() {
                self.menu = Popup::default();
                cx.notify();
                stop(w, cx);
                return;
            }
            self.menu = Popup::default();
            self.workspace.distraction = false;
            self.workspace.compact = false;
            if w.is_fullscreen() {
                w.toggle_fullscreen()
            }
            cx.notify();
            stop(w, cx);
            return;
        }
        let completing = self
            .menu
            .levels
            .first()
            .is_some_and(|(items, _, _)| items.first().is_some_and(|i| i.id.starts_with("complete:")));
        if completing {
            if key == "tab" && self.settings.enabled("AUTOC_USETAB")
                || key == "enter" && self.settings.enabled("AUTOC_USEENTER")
            {
                self.menu_key("enter", w, cx);
                stop(w, cx);
                return;
            }
            if ctrl || m.alt || !matches!(key, "up" | "down") {
                self.menu = Popup::default();
                cx.notify()
            }
        }
        if !self.menu.levels.is_empty() && matches!(key, "up" | "down" | "left" | "right" | "enter") {
            self.menu_key(key, w, cx);
            stop(w, cx);
            return;
        }
        let command = self.key_command(k).or_else(|| {
            if !ctrl && !m.alt || key.len() != 1 || key.chars().all(char::is_alphanumeric) {
                return None;
            }
            let mapped = cx.keyboard_mapper().map_key_equivalent(k.clone(), false);
            self.key_command(&Keystroke {
                key: mapped.key().into(),
                modifiers: *mapped.modifiers(),
                key_char: None,
            })
        });
        if !command.is_some_and(|id| id.starts_with("VIEW_RECT_")) {
            self.workspace.rectangle = None;
        }
        if let Some(cmd) = command {
            if matches!(cmd, "SWITCH_NEXT" | "SWITCH_PREVIOUS") {
                self.cycle_tabs(cmd == "SWITCH_NEXT", w, cx);
                stop(w, cx);
                return;
            }
            let native = matches!(key, "c" | "v" | "x" | "z" | "y" | "a") && ctrl && !m.alt && !m.shift
                || key == "delete" && !ctrl && !m.alt && !m.shift;
            if matches!(cmd, "EDIT_COPY" | "EDIT_CUT")
                && self.input().read(cx).selected_range().is_empty()
                && !self.settings.enabled("CHECK_LINECUTCOPYWITHOUTSELECTION")
            {
                stop(w, cx);
                return;
            }
            if native
                && !self.recording
                && !self.settings.shortcuts.contains_key(cmd)
                && matches!(
                    cmd,
                    "EDIT_UNDO"
                        | "EDIT_REDO"
                        | "EDIT_DELETE"
                        | "EDIT_SELECTALL"
                        | "EDIT_COPY"
                        | "EDIT_CUT"
                        | "EDIT_PASTE"
                )
            {
                return;
            }
            self.dispatch(cmd, w, cx);
            stop(w, cx);
            return;
        }
        if m.alt
            && !ctrl
            && !m.shift
            && let Some(i) =
                ["f", "e", "s", "v", "n", "l", "t", "o", "m", "r", "p", "w", "?"].iter().position(|&s| s == key)
        {
            self.open_menu(i, cx);
            stop(w, cx);
            return;
        }
        if !ctrl && !m.alt {
            if let Some(ch) = k.key_char.as_deref()
                && (self.insert_pair(ch, w, cx) || self.overtype(ch, w, cx))
            {
                stop(w, cx);
            } else if self.recording
                && let Some(c) = match key {
                    "enter" => Some("\n"),
                    "tab" => Some("\t"),
                    "space" => Some(" "),
                    _ => k.key_char.as_deref(),
                }
            {
                self.recorded.push(format!("insert:{c}"))
            }
        }
    }

    fn menu_key(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) {
        let depth = self.menu.levels.len() - 1;
        let list = &self.menu.levels[depth].0;
        let idx = self.menu.selected.get(depth).copied();
        let n = list.len();
        if n == 0 {
            return;
        }
        if key == "left" && depth > 0 {
            self.menu.levels.pop();
            self.menu.selected.truncate(depth);
            cx.notify()
        } else if matches!(key, "enter" | "right")
            && let Some(index) = idx
            && !list[index].items.is_empty()
        {
            self.choose(depth, index, w, cx);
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
            let mut at = idx.unwrap_or(if key == "up" { 0 } else { n - 1 });
            for _ in 0..n {
                at = (at + if key == "up" { n - 1 } else { 1 }) % n;
                if !list[at].label.is_empty() {
                    break;
                }
            }
            self.menu.selected.truncate(depth);
            self.menu.selected.push(at);
            cx.notify()
        }
    }
}
