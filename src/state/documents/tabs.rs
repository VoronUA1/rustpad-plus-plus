use super::*;

impl Pad {
    fn pin_boundary(&self) -> usize {
        self.docs.partition_point(|doc| doc.pinned)
    }

    fn transfer_tab(&mut self, from: usize, to: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self.workspace.right_active && from != to {
            let order = &mut self.workspace.right_tabs;
            if let Some(a) = order.iter().position(|id| *id == self.docs[from].id)
                && let Some(b) = order.iter().position(|id| *id == self.docs[to].id)
            {
                let id = order.remove(a);
                order.insert(b, id);
                self.select(from, w, cx);
            }
            return;
        }
        if from != to {
            let tab = self.docs.remove(from);
            self.docs.insert(to, tab);
        }
        self.select(to, w, cx);
    }

    pub fn pin_tab(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        if index >= self.docs.len() || !self.settings.enabled("CHECK_ENABLETABPIN") {
            return;
        }
        let pinned = self.docs[index].pinned;
        let target = self.pin_boundary().saturating_sub(usize::from(pinned));
        self.docs[index].pinned = !pinned;
        let doc = self.docs.remove(index);
        let id = doc.id;
        self.docs.insert(target, doc);
        if let Some(pos) = self.workspace.right_tabs.iter().position(|i| *i == id) {
            self.workspace.right_tabs.remove(pos);
            let boundary = self
                .workspace
                .right_tabs
                .iter()
                .take_while(|i| self.docs.iter().any(|d| d.id == **i && d.pinned))
                .count();
            self.workspace.right_tabs.insert(boundary, id);
        }
        self.select(target, w, cx);
    }

    pub fn side_of_tab(&self, index: usize) -> Option<std::cmp::Ordering> {
        if !self.workspace.right_active {
            return self.docs[index].in_view(false).then(|| index.cmp(&self.active));
        }
        let pos = |id| self.workspace.right_tabs.iter().position(|i| *i == id);
        Some(pos(self.docs[index].id)?.cmp(&pos(self.doc().id)?))
    }

    pub fn tab_target(&self, id: &str) -> Option<usize> {
        let group: Vec<_> = self
            .view_tabs(self.workspace.right_active)
            .into_iter()
            .filter(|&i| self.docs[i].pinned == self.doc().pinned)
            .collect();
        let index = group.iter().position(|i| *i == self.active)?;
        let target = match id {
            "VIEW_GOTO_START" => *group.first()?,
            "VIEW_GOTO_END" => *group.last()?,
            "VIEW_TAB_MOVEFORWARD" => *group.get(index + 1)?,
            "VIEW_TAB_MOVEBACKWARD" => *group.get(index.checked_sub(1)?)?,
            _ => return None,
        };
        (target != self.active).then_some(target)
    }

    pub fn move_tab(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(target) = self.tab_target(id) {
            self.transfer_tab(self.active, target, w, cx)
        }
    }

    pub fn drop_tab(&mut self, from: usize, to: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self.waiting || self.settings.enabled("CHECK_LOCK") || !self.dialog.is_empty() {
            return;
        }
        let Some(source) = self.docs.iter().position(|doc| doc.id == from) else { return };
        let Some(target) = self.docs.iter().position(|doc| doc.id == to) else { return };
        if self.docs[source].in_view(self.workspace.right_active)
            && self.docs[target].in_view(self.workspace.right_active)
            && self.docs[source].pinned == self.docs[target].pinned
        {
            self.transfer_tab(source, target, w, cx)
        }
    }
}

fn invalid(c: char) -> bool {
    c.is_control() || "\\/:*?\"<>|".contains(c)
}

impl Pad {
    pub fn blank(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        loop {
            self.untitled += 1;
            let candidate = format!("new {}", self.untitled);
            if !self.docs.iter().any(|doc| doc.name.eq_ignore_ascii_case(&candidate)) {
                break;
            }
        }
        self.add(None, String::new(), self.settings.new_format(), None, w, cx)
    }

    fn name_taken(&self, index: usize, value: &str) -> bool {
        let name = value.to_lowercase();
        self.docs.iter().enumerate().any(|(i, d)| i != index && d.name.to_lowercase() == name)
    }

    pub fn rename_draft(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let name = self.field(0, cx).trim().to_owned();
        let Some(index) =
            self.docs.iter().position(|doc| doc.id == self.workspace.rename_tab && doc.path.is_none())
        else {
            return self.cancel(w, cx);
        };
        if name.is_empty()
            || name.chars().any(invalid)
            || name.encode_utf16().count() > 63
            || self.name_taken(index, &name)
        {
            let message = if self.name_taken(index, &name) {
                "Name already exists"
            } else {
                "Enter a valid tab name (1–63 characters)."
            };
            self.message = self.settings.tr(message).to_owned();
            self.fields[0].update(cx, |i, cx| {
                i.focus(w, cx);
                i.select_all(w, cx)
            });
            cx.notify();
            return;
        }
        if self.docs[index].name != name {
            self.docs[index].name = name;
            self.docs[index].renamed = true;
            self.recovery.changed = true;
        }
        self.dialog.clear();
        self.message.clear();
        self.focus(w, cx);
        cx.notify();
    }

    pub(super) fn update_draft_name(&mut self, index: usize, cx: &App) {
        let doc = &self.docs[index];
        if !self.settings.enabled("CHECK_USECONTENTASTABNAME") || doc.renamed || doc.path.is_some() {
            return;
        }
        let mut length = 0;
        let name: String = doc
            .input
            .read(cx)
            .text()
            .chars()
            .take_while(|&c| c != '\n')
            .skip_while(|c| c.is_whitespace())
            .filter(|&c| !invalid(c))
            .take_while(|c| {
                length += c.len_utf16();
                length <= 63
            })
            .collect();
        let name = name.trim();
        if !name.is_empty() && name != doc.name && !self.name_taken(index, name) {
            self.docs[index].name = name.into()
        }
    }
}
