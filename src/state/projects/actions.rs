use super::*;
use std::sync::Arc;

impl Pad {
    pub fn project_enabled(&self, id: &str) -> bool {
        let Some(i) = self.project_index() else {
            return false;
        };
        let tree = &self.projects.trees[i];
        let file = tree.selected().file.is_some();
        let root = tree.selection.is_empty();
        match id {
            "PROJECT_RELOAD" => tree.path.is_some(),
            "PROJECT_UP" => tree.selection.last().is_some_and(|v| *v > 0),
            "PROJECT_DOWN" => tree
                .selection
                .split_last()
                .is_some_and(|(&last, parent)| tree.root.get(parent).is_some_and(|p| last + 1 < p.children.len())),
            "PROJECT_FOLDER" | "PROJECT_FILES" | "PROJECT_DIRECTORY" => !root && !file,
            "PROJECT_PATH" => file,
            "PROJECT_RENAME" | "PROJECT_REMOVE" => !root,
            _ => true,
        }
    }

    pub fn project_command(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = self.project_index() else {
            return;
        };
        if self.waiting || !self.dialog.is_empty() || !self.project_enabled(id) {
            return;
        }
        self.projects.index = i;
        self.projects.generation[i] += 1;
        let tree = &mut self.projects.trees[i];
        match id {
            "PROJECT_NEW" => return self.project_request(i, After::New, w, cx),
            "PROJECT_OPEN" => return self.project_request(i, After::Open, w, cx),
            "PROJECT_RELOAD" => return self.project_request(i, After::Reload, w, cx),
            "PROJECT_SAVE" | "PROJECT_SAVEAS" | "PROJECT_COPY" => {
                let path = if id == "PROJECT_SAVE" { tree.path.clone() } else { None };
                return self.save_project(i, path, id == "PROJECT_COPY", w, cx);
            }
            "PROJECT_ADD" => return self.prompt("project_add", &[self.settings.tr("Project Name")], w, cx),
            "PROJECT_FOLDER" => return self.prompt("project_folder", &[self.settings.tr("Folder Name")], w, cx),
            "PROJECT_RENAME" => {
                let name = tree.selected().name.clone();
                return self.prompt("project_rename", &[&name], w, cx);
            }
            "PROJECT_PATH" => {
                let name = tree.selected().file.as_deref().map(platform::display).unwrap_or_default();
                return self.prompt("project_path", &[&name], w, cx);
            }
            "PROJECT_FILES" | "PROJECT_DIRECTORY" => {
                return self.add_project_files(i, None, id == "PROJECT_DIRECTORY", w, cx);
            }
            "PROJECT_UP" => tree.move_by(-1),
            "PROJECT_DOWN" => tree.move_by(1),
            "PROJECT_REMOVE" => {
                let node = tree.selected();
                if node.file.is_some() || !node.children.is_empty() {
                    self.dialog = "project_remove".into();
                    self.message =
                        self.settings.tr("Remove \"{}\" from this workspace?").replace("{}", &node.name);
                    self.projects.focus.focus(w, cx);
                    cx.notify();
                    return;
                }
                tree.remove();
            }
            "PROJECT_FIND" => {
                self.projects.search = [false; 3];
                self.projects.search[i] = true;
                self.search("FINDINFILES", w, cx);
                self.projects.searching = true;
                self.projects.available = true;
                return;
            }
            "PROJECT_ACTIVATE" => {
                if let Some(path) = tree.selected().file.clone() {
                    return self.open_paths(vec![path], w, cx);
                }
                tree.toggle();
            }
            _ => return,
        }
        self.project_done(w, cx);
    }

    pub fn project_sources(&self) -> Option<Vec<Arc<crate::foundation::projects::Node>>> {
        self.projects.searching.then(|| {
            self.projects
                .trees
                .iter()
                .zip(self.projects.search)
                .filter(|(_, enabled)| *enabled)
                .map(|(tree, _)| tree.root.clone())
                .collect()
        })
    }
}
