use super::table::{Column, Table};
use super::*;
use std::collections::{HashMap, HashSet};

pub const OPTIONS: [(&str, &str); 3] =
    [("DOCLIST_EXTENSION", "Ext."), ("DOCLIST_PATH", "Path"), ("DOCLIST_GROUP", "Group by View")];

#[derive(Default)]
pub struct DocumentList {
    pub table: Table,
    active: usize,
    previous: Vec<(usize, String, bool, Option<usize>)>,
    right_order: Vec<usize>,
    pub secondary: Option<usize>,
    pub rows: HashMap<usize, (usize, bool)>,
}

impl Pad {
    pub fn update_document_list(&mut self, cx: &App) {
        if self.workspace.panel != "VIEW_DOCLIST" {
            return;
        }
        let active = self.doc().row_key(self.workspace.right_active);
        let group = self.settings.enabled("DOCLIST_GROUP");
        let list = &mut self.workspace.document_list;
        let changed = list.right_order != self.workspace.right_tabs
            || list.previous.len() != self.docs.len()
            || self.docs.iter().zip(&list.previous).any(|(doc, (id, name, right, mirror))| {
                doc.id != *id
                    || doc.name != *name
                    || doc.right != *right
                    || doc.mirror.as_ref().map(|m| m.id) != *mirror
            });
        if changed {
            list.right_order.clone_from(&self.workspace.right_tabs);
            list.previous = self
                .docs
                .iter()
                .map(|d| (d.id, d.name.clone(), d.right, d.mirror.as_ref().map(|m| m.id)))
                .collect();
            let index: HashMap<_, _> = self.docs.iter().map(|d| (d.id, d)).collect();
            list.rows.clear();
            let mut order = Vec::new();
            for (right, doc) in self
                .docs
                .iter()
                .filter(|d| d.in_view(false))
                .map(|d| (false, d))
                .chain(list.right_order.iter().filter_map(|id| index.get(id).map(|d| (true, *d))))
            {
                let key = doc.row_key(right);
                list.rows.insert(key, (doc.id, right));
                order.push(key);
            }
            if let Some(sort) = list.table.sort {
                let rank: HashMap<_, _> =
                    sort.order(&self.docs, cx).into_iter().enumerate().map(|(i, id)| (id, i)).collect();
                order.sort_by_key(|key| {
                    let (id, right) = list.rows[key];
                    (group && right, rank[&id])
                });
            }
            list.secondary = order.iter().copied().find(|key| group && list.rows[key].1);
            list.table.order = order;
            list.table.selected.retain(|id| list.rows.contains_key(id));
            if !list.rows.contains_key(&list.table.cursor) {
                list.table.cursor = active
            }
        }
        if active != list.active || list.table.selected.is_empty() && changed {
            list.table.reset(active);
            list.active = active;
        }
    }

    pub fn close_list_rows(&mut self, keys: &[usize], w: &mut Window, cx: &mut Context<Self>) {
        let selected = keys.iter().filter_map(|key| self.workspace.document_list.rows.get(key).copied()).collect();
        self.close_view_rows(selected, w, cx);
    }

    pub(super) fn close_view_rows(
        &mut self,
        selected: HashSet<(usize, bool)>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.waiting || !self.closing.is_empty() || self.docs.iter().any(|d| d.saving) {
            return;
        }
        self.pending_close.clear();
        self.workspace.closing_copies.clear();
        for d in &self.docs {
            let left = selected.contains(&(d.id, false));
            let right = selected.contains(&(d.id, true));
            if d.mirror.is_some() && left != right {
                self.workspace.closing_copies.push((d.id, left))
            } else if left || right {
                self.closing.push_back(d.id)
            }
        }
        self.advance(false, w, cx)
    }

    pub fn list_sort(&mut self, column: Column, cx: &mut Context<Self>) {
        let list = &mut self.workspace.document_list;
        list.table.toggle_sort(column, true);
        list.previous.clear();
        self.update_document_list(cx);
        self.workspace.document_list.table.reveal();
        cx.notify();
    }

    pub fn list_options(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let mut items = OPTIONS.map(|(id, label)| Menu::command(self.settings.tr(label), id)).to_vec();
        items.insert(2, Menu::default());
        self.menu = Popup::new(None, items, at.x.into(), at.y.into());
        cx.notify();
    }

    pub fn list_menu(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let items = [
            ("Close", "DOCLIST_CLOSE"),
            ("Save", "DOCLIST_SAVE"),
            ("", ""),
            ("Copy Name(s)", "DOCLIST_NAMES"),
            ("Copy Pathname(s)", "DOCLIST_PATHS"),
        ]
        .map(|(title, id)| Menu::command(self.settings.tr(title), id));
        self.menu = Popup::new(None, items.into(), at.x.into(), at.y.into());
        cx.notify();
    }

    pub fn list_command(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        let list = &mut self.workspace.document_list;
        if OPTIONS.iter().any(|(option, _)| *option == id) {
            self.settings.options.insert(id.into(), !self.settings.enabled(id));
            if list.table.sort.is_some_and(|s| {
                matches!((id, s.column), ("DOCLIST_EXTENSION", Column::Extension) | ("DOCLIST_PATH", Column::Path))
            }) {
                list.table.sort = None;
            }
            list.previous.clear();
            cx.notify();
            return;
        }
        let keys = list.table.selection();
        if id == "DOCLIST_CLOSE" {
            return self.close_list_rows(&keys, w, cx);
        }
        let mut seen = HashSet::new();
        let ids: Vec<_> = keys
            .iter()
            .filter_map(|key| list.rows.get(key).map(|row| row.0))
            .filter(|id| seen.insert(*id))
            .collect();
        if ids.is_empty() {
            return;
        }
        match id {
            "DOCLIST_SAVE" if !self.docs.iter().any(|d| d.saving) => self.save_documents(ids, w, cx),
            "DOCLIST_NAMES" | "DOCLIST_PATHS" => self.copy_documents(&ids, id == "DOCLIST_PATHS", cx),
            _ => (),
        }
    }

    pub fn choose_document(&mut self, id: usize, mods: Modifiers, w: &mut Window, cx: &mut Context<Self>) {
        let Some(&(source, right)) = self.workspace.document_list.rows.get(&id) else { return };
        let Some(index) = self.docs.iter().position(|doc| doc.id == source) else { return };
        let ctrl = mods.control || mods.platform;
        self.workspace.document_list.table.choose(id, ctrl, mods.shift);
        if ctrl || mods.shift {
            self.projects.focus.focus(w, cx);
        } else {
            self.select_view(index, right, w, cx);
        }
        cx.notify();
    }

    pub fn list_key(&mut self, k: &Keystroke, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.workspace.panel != "VIEW_DOCLIST" {
            return false;
        }
        let table = &mut self.workspace.document_list.table;
        let cursor = table.cursor;
        let ctrl = k.modifiers.control || k.modifiers.platform;
        match k.key.as_str() {
            "enter" => self.choose_document(cursor, Modifiers::default(), w, cx),
            "escape" => self.focus(w, cx),
            "a" if ctrl => table.selected.extend(&table.order),
            "c" if ctrl => self.dispatch("DOCLIST_PATHS", w, cx),
            "f10" if k.modifiers.shift => self.list_menu(point(px(45.), px(130.)), cx),
            key => {
                if !table.move_to(key, k.modifiers.shift) {
                    return false;
                }
            }
        }
        cx.notify();
        true
    }
}
