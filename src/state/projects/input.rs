use super::*;
use crate::foundation::catalog::Menu;

const WORKSPACE: &[(&str, &str, &str)] = &[
    ("PROJECT_NEW", "New Workspace", ""),
    ("PROJECT_OPEN", "Open Workspace", ""),
    ("PROJECT_RELOAD", "Reload Workspace", ""),
    ("", "", ""),
    ("PROJECT_SAVE", "Save", ""),
    ("PROJECT_SAVEAS", "Save As...", ""),
    ("PROJECT_COPY", "Save a Copy As...", ""),
    ("", "", ""),
    ("PROJECT_ADD", "Add New Project", ""),
    ("", "", ""),
    ("PROJECT_FIND", "Find in Projects...", ""),
];

const EDIT: &[(&str, &str, &str)] = &[
    ("PROJECT_UP", "Move Up", "Ctrl+Up"),
    ("PROJECT_DOWN", "Move Down", "Ctrl+Down"),
    ("", "", ""),
    ("PROJECT_RENAME", "Rename", "F2"),
    ("PROJECT_FOLDER", "Add Folder", ""),
    ("PROJECT_FILES", "Add Files...", ""),
    ("PROJECT_DIRECTORY", "Add Files from Directory...", ""),
    ("PROJECT_REMOVE", "Remove", "Del"),
    ("PROJECT_PATH", "Modify File Path", ""),
];

impl Pad {
    pub fn project_menu(&mut self, workspace: bool, at: Point<Pixels>, w: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = self.project_index() else {
            return;
        };
        let root = workspace || self.projects.trees[i].selection.is_empty();
        let items = if root { WORKSPACE } else { EDIT };
        let items = items
            .iter()
            .filter(|(id, _, _)| {
                !matches!(*id, "PROJECT_PATH" | "PROJECT_FOLDER" | "PROJECT_FILES" | "PROJECT_DIRECTORY")
                    || self.project_enabled(id)
            })
            .map(|&(id, label, key)| {
                let mut item = Menu::command(self.settings.tr(label), id);
                if !key.is_empty() {
                    item.keys.push(key.into());
                }
                item
            })
            .collect();
        self.projects.focus.focus(w, cx);
        self.menu = Popup::new(None, items, at.x.into(), at.y.into());
        cx.notify();
    }

    pub fn project_select(&mut self, row: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = self.project_index() else {
            return;
        };
        let tree = &mut self.projects.trees[i];
        if self.waiting {
            return;
        }
        if let Some(route) = tree.rows.get(row) {
            tree.selection = route.clone();
            self.projects.focus.focus(w, cx);
            self.projects.scroll[i].scroll_to_item(row, ScrollStrategy::Nearest);
            cx.notify();
        }
    }

    pub fn project_key(&mut self, k: &Keystroke, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(i) = self.project_index() else {
            return false;
        };
        let tree = &self.projects.trees[i];
        let row = tree.row();
        let last = tree.rows.len().saturating_sub(1);
        let ctrl = k.modifiers.control || k.modifiers.platform;
        let action = match k.key.as_str() {
            "up" if ctrl => "PROJECT_UP",
            "down" if ctrl => "PROJECT_DOWN",
            "f2" => "PROJECT_RENAME",
            "delete" => "PROJECT_REMOVE",
            "enter" => "PROJECT_ACTIVATE",
            "left" if tree.selected().expanded && !tree.selected().children.is_empty() => "PROJECT_ACTIVATE",
            "right" if !tree.selected().children.is_empty() && !tree.selected().expanded => "PROJECT_ACTIVATE",
            "f10" if k.modifiers.shift => {
                self.project_menu(false, point(px(35.), px(120.)), w, cx);
                return true;
            }
            "escape" => {
                self.focus(w, cx);
                return true;
            }
            key => {
                let target = match key {
                    "home" => 0,
                    "end" => last,
                    "up" => row.saturating_sub(1),
                    "down" => (row + 1).min(last),
                    "left" if !tree.selection.is_empty() => tree
                        .rows
                        .binary_search_by(|r| r.as_slice().cmp(&tree.selection[..tree.selection.len() - 1]))
                        .unwrap_or_default(),
                    "right" if !tree.selected().children.is_empty() => row + 1,
                    "left" | "right" => row,
                    _ => return false,
                };
                self.project_select(target, w, cx);
                return true;
            }
        };
        self.dispatch(action, w, cx);
        true
    }
}
