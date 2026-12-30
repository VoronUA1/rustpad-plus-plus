use super::*;

impl Pad {
    pub fn create_binding(&mut self, tab: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.open_mapper(tab, w, cx);
        self.workspace.mapper.creating = true;
        self.workspace.mapper.edit = Some(Edit::default());
        self.binding_name("", w, cx);
    }

    pub(super) fn binding_name(&self, name: &str, w: &mut Window, cx: &mut Context<Self>) {
        self.fields[1].update(cx, |input, cx| {
            input.set_value(name.to_string(), w, cx);
            input.focus(w, cx);
            input.select_all(w, cx);
        });
    }

    pub(super) fn finish_binding(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let run = self.workspace.mapper.tab == 2;
        self.workspace.mapper = Mapper::default();
        if run {
            self.open_run(w, cx)
        } else {
            self.dialog.clear();
            self.focus(w, cx)
        }
        cx.notify();
    }

    pub(super) fn save_binding(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let name = self.field(1, cx).trim().to_owned();
        let m = &self.workspace.mapper;
        let Some(edit) = &m.edit else { return };
        if name.is_empty() || !edit.valid() {
            return;
        }
        let shortcut = edit.label();
        let existing = m.current().map(|r| r.name.clone());
        let prefix = if m.tab == 1 { "macro" } else { "run" };
        let id = format!("{prefix}:{name}");
        let previous = existing.as_ref().map(|old| format!("{prefix}:{old}"));
        if previous.as_ref() != Some(&id) && m.rows.iter().any(|row| row.id == id) {
            self.message = self.settings.tr("Name already exists").to_owned();
            self.binding_name(&name, w, cx);
            return;
        }
        if m.tab == 1 {
            let commands = if let Some(old) = existing {
                let Some(commands) = self.settings.macros.remove(&old) else { return };
                if self.workspace.repeat.selected.as_ref() == Some(&old) {
                    self.workspace.repeat.selected = Some(name.clone())
                }
                commands
            } else {
                self.recorded.clone()
            };
            self.settings.macros.insert(name, commands);
        } else {
            let command = if let Some(old) = &previous {
                let Some(command) = self.settings.values.remove(old) else { return };
                command
            } else {
                self.workspace.run.last.clone()
            };
            self.settings.values.insert(id.clone(), command);
        }
        if let Some(old) = previous {
            self.settings.shortcuts.remove(&old);
        }
        if !shortcut.is_empty() {
            self.settings.shortcuts.insert(id.clone(), shortcut);
        }
        self.recovery.changed = true;
        self.message.clear();
        if m.creating {
            return self.finish_binding(w, cx);
        }
        self.workspace.mapper.edit = None;
        self.mapper_rows(cx);
        self.mapper_select(&id);
        self.fields[0].update(cx, |input, cx| input.focus(w, cx));
    }
}
