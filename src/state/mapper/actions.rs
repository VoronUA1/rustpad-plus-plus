use super::*;
impl Pad {
    pub fn mapper_menu(&mut self, index: usize, position: Point<Pixels>, cx: &mut Context<Self>) {
        let m = &mut self.workspace.mapper;
        m.select(index);
        let mut items = vec![Menu::command(self.settings.tr("Modify"), "mapper:modify")];
        if m.tab != 4 {
            items.push(Menu::command(self.settings.tr("Clear"), "mapper:clear"))
        }
        if matches!(m.tab, 1 | 2) {
            items.push(Menu::command(self.settings.tr("Delete"), "mapper:delete"))
        }
        self.menu = Popup::new(None, items, position.x.into(), position.y.into());
        cx.notify();
    }
    pub fn mapper_action(&mut self, action: &str, w: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        if action == "ok" && matches!(self.workspace.mapper.tab, 1 | 2) {
            return self.save_binding(w, cx);
        }
        let m = &mut self.workspace.mapper;
        if action == "cancel" {
            self.message.clear();
            if m.creating {
                return self.finish_binding(w, cx);
            }
            if m.edit.take().is_some() || m.deleting {
                m.deleting = false;
                self.fields[0].update(cx, |i, cx| i.focus(w, cx));
            } else {
                self.workspace.mapper = Mapper::default();
                self.cancel(w, cx);
            }
            return;
        }
        if action == "reset-filter" {
            self.fields[0].update(cx, |i, cx| {
                i.set_value("", w, cx);
                i.focus(w, cx)
            });
            return;
        }
        let Some(row) = m.current() else { return };
        let id = row.id.clone();
        let index = m.selected;
        match action {
            "modify" => {
                let mut edit = Edit { keys: row.keys.clone(), ..Default::default() };
                edit.set(row.keys.first().map_or("", String::as_str));
                let name = row.name.clone();
                m.edit = Some(edit);
                if matches!(m.tab, 1 | 2) {
                    self.binding_name(&name, w, cx)
                }
                return;
            }
            "delete" if matches!(m.tab, 1 | 2) => {
                m.deleting = true;
                return;
            }
            "confirm" if m.deleting => {
                if let Some(name) = id.strip_prefix("macro:") {
                    self.settings.macros.remove(name);
                } else if id.starts_with("run:") {
                    self.settings.values.remove(&id);
                }
                self.settings.shortcuts.remove(&id);
                m.deleting = false;
            }
            "clear" if m.tab != 4 => {
                self.settings.shortcuts.insert(id.clone(), String::new());
            }
            "ok" | "add" | "remove" | "apply" => {
                let Some(edit) = m.edit.as_mut() else { return };
                if action != "remove" && !edit.valid() {
                    return;
                }
                let key = edit.label();
                if m.tab != 4 {
                    edit.keys = vec![key];
                } else {
                    match action {
                        "apply" | "ok" if key.is_empty() && edit.keys.len() == 1 => edit.keys.clear(),
                        "remove" if edit.keys.len() > 1 && edit.index < edit.keys.len() => {
                            edit.keys.remove(edit.index);
                            edit.index = edit.index.saturating_sub(1);
                            let selected = edit.keys.get(edit.index).cloned().unwrap_or_default();
                            edit.set(&selected);
                        }
                        "add" if !key.is_empty() && !edit.keys.iter().any(|s| s.eq_ignore_ascii_case(&key)) => {
                            edit.index = edit.keys.len();
                            edit.keys.push(key);
                        }
                        "apply" | "ok"
                            if !key.is_empty()
                                && !edit
                                    .keys
                                    .iter()
                                    .enumerate()
                                    .any(|(i, s)| i != edit.index && s.eq_ignore_ascii_case(&key)) =>
                        {
                            if let Some(old) = edit.keys.get_mut(edit.index) {
                                *old = key
                            } else {
                                edit.keys.push(key)
                            }
                        }
                        _ => {}
                    }
                    if action != "ok" {
                        return;
                    }
                }
                self.settings.shortcuts.insert(id.clone(), edit.keys.join("\t"));
                m.edit = None;
            }
            _ => return,
        }
        self.recovery.changed = true;
        self.mapper_rows(cx);
        self.workspace.mapper.select(index);
        self.mapper_select(&id);
        self.fields[0].update(cx, |i, cx| i.focus(w, cx));
    }

    pub fn mapper_key(&mut self, k: &Keystroke, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let m = &mut self.workspace.mapper;
        let key = k.key.as_str();
        if !self.menu.levels.is_empty() {
            if key == "escape" {
                self.menu = Popup::default()
            } else {
                self.menu_key(key, w, cx)
            }
            cx.notify();
            return true;
        }
        if let Some(edit) = m.edit.as_mut() {
            if edit.dropdown {
                edit.dropdown_key(key);
                cx.notify();
                return true;
            }
            if key == "f4" || (k.modifiers.alt && key == "down") {
                edit.toggle_dropdown();
                cx.notify();
                return true;
            }
            if matches!(m.tab, 1 | 2)
                && !matches!(key, "enter" | "escape")
                && !k.modifiers.alt
                && (!k.modifiers.control
                    || matches!(
                        key,
                        "a" | "c" | "v" | "x" | "z" | "y" | "left" | "right" | "backspace" | "delete"
                    ))
                && self.fields[1].read(cx).focus_handle(cx).is_focused(w)
            {
                self.message.clear();
                cx.notify();
                return false;
            }
            match key {
                "escape" => self.mapper_action("cancel", w, cx),
                "enter" if !k.modifiers.modified() => self.mapper_action("ok", w, cx),
                "control" | "alt" | "shift" | "platform" => {}
                _ => edit.set(&key_label(k)),
            }
        } else if m.deleting {
            match key {
                "escape" | "n" => self.mapper_action("cancel", w, cx),
                "enter" | "y" => self.mapper_action("confirm", w, cx),
                _ => {}
            }
        } else {
            match key {
                "escape" => self.mapper_action("cancel", w, cx),
                "enter" => self.mapper_action("modify", w, cx),
                "up" => m.select(m.selected.saturating_sub(1)),
                "down" => m.select(m.selected + 1),
                "pageup" => m.select(m.selected.saturating_sub(12)),
                "pagedown" => m.select(m.selected + 12),
                "tab" => {
                    m.tab = (m.tab + if k.modifiers.shift { 4 } else { 1 }) % 5;
                    self.mapper_filter(cx)
                }
                _ => return false,
            }
        }
        cx.notify();
        true
    }
}
