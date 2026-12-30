use super::*;

pub struct SaveAll {
    active: usize,
    right: bool,
    selected: [Option<usize>; 2],
}

impl Pad {
    pub fn save_all(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.workspace.launch.forbid_save || self.docs.iter().any(|doc| doc.saving) {
            return;
        }
        let mut count = 0;
        for doc in &self.docs {
            if doc.changed() {
                count += 1 + usize::from(doc.mirror.is_some());
            }
        }
        if count == 0 {
            return;
        }
        if count == 1 && self.doc().changed() {
            return self.save("FILE_SAVE", w, cx);
        }
        if self.settings.enabled("CHECK_SAVEALLCONFIRM") {
            self.workspace.save_choice = 0;
            self.dialog = "save_all".into();
            self.message=self.settings.tr("Are you sure you want to save all modified documents?\n\nChoose “Always yes” to skip this dialog next time.\nYou can turn it back on in Preferences.").into();
            cx.notify();
        } else {
            self.confirm_save_all("yes", w, cx);
        }
    }

    pub fn confirm_save_all(&mut self, choice: &str, w: &mut Window, cx: &mut Context<Self>) {
        self.dialog.clear();
        self.message.clear();
        if !matches!(choice, "yes" | "always") || self.workspace.launch.forbid_save {
            return self.focus(w, cx);
        }
        if choice == "always" {
            self.settings.options.insert("CHECK_SAVEALLCONFIRM".into(), false);
            self.recovery.changed = true;
        }
        let mut queued = std::collections::HashSet::new();
        let ids = [false, true]
            .into_iter()
            .flat_map(|right| self.view_tabs(right))
            .filter_map(|i| {
                let doc = &self.docs[i];
                (doc.changed() && queued.insert(doc.id)).then_some(doc.id)
            })
            .collect();
        self.workspace.save_all = Some(SaveAll {
            active: self.doc().id,
            right: self.workspace.right_active,
            selected: [false, true].map(|right| self.visible_doc(right).map(|d| d.id)),
        });
        self.waiting = true;
        self.save_documents(ids, w, cx);
    }

    pub(super) fn finish_save_all(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(batch) = self.workspace.save_all.take() {
            self.waiting = false;
            self.restore_views(batch.active, batch.right, batch.selected, w, cx);
        }
    }
}
