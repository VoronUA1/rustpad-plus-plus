mod actions;
mod files;
mod input;
use super::*;
use crate::foundation::{
    platform,
    projects::{Node, Tree},
};

pub const PANELS: [&str; 3] = ["VIEW_PROJECT_PANEL_1", "VIEW_PROJECT_PANEL_2", "VIEW_PROJECT_PANEL_3"];

enum After {
    None,
    New,
    Open,
    File(PathBuf),
    Reload,
    Exit,
}

pub struct Projects {
    pub trees: [Tree; 3],
    pub focus: FocusHandle,
    pub scroll: [UniformListScrollHandle; 3],
    pub search: [bool; 3],
    pub searching: bool,
    pub available: bool,
    index: usize,
    after: After,
    generation: [usize; 3],
}

impl Projects {
    pub fn new(cx: &mut Context<Pad>) -> Self {
        Self {
            trees: Default::default(),
            focus: cx.focus_handle(),
            scroll: Default::default(),
            search: [false; 3],
            searching: false,
            available: false,
            index: 0,
            after: After::None,
            generation: [0; 3],
        }
    }
}

impl Pad {
    pub fn project_index(&self) -> Option<usize> {
        PANELS.iter().position(|id| *id == self.workspace.panel)
    }

    fn project_done(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.dialog.clear();
        self.message.clear();
        self.recovery.changed = true;
        if let Some(i) = self.project_index() {
            self.projects.focus.focus(w, cx);
            self.projects.scroll[i].scroll_to_item(self.projects.trees[i].row(), ScrollStrategy::Nearest);
        } else {
            self.focus(w, cx);
        }
        cx.notify()
    }

    fn install_tree(&mut self, i: usize, tree: Tree) {
        let key = format!("workspace_{}", i + 1);
        if let Some(path) = &tree.path {
            self.settings.values.insert(key, platform::display(path));
        } else {
            self.settings.values.remove(&key);
        }
        self.projects.generation[i] += 1;
        self.projects.trees[i] = tree;
        self.projects.scroll[i] = Default::default();
        self.recovery.changed = true;
    }

    pub fn restore_projects(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        for i in 0..3 {
            let Some(path) = self.settings.values.get(&format!("workspace_{}", i + 1)).cloned() else {
                continue;
            };
            let generation = self.projects.generation[i];
            self.work(
                w,
                cx,
                move || Ok(Tree::load(path.into())),
                move |pad, result, _, _| {
                    if pad.projects.generation[i] == generation
                        && !pad.projects.trees[i].dirty
                        && let Ok(tree) = result
                    {
                        pad.install_tree(i, tree);
                    }
                },
            )
        }
    }

    pub fn open_workspace_file(&mut self, path: PathBuf, w: &mut Window, cx: &mut Context<Self>) {
        if self.waiting || !self.dialog.is_empty() {
            return;
        }
        if self.project_index() != Some(0) {
            self.panel(PANELS[0], w, cx);
        }
        self.projects.generation[0] += 1;
        if self.projects.trees[0].path.as_ref() != Some(&path) {
            self.project_request(0, After::File(path), w, cx);
        }
    }

    pub fn check_project_exit(&mut self, start: usize, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(i) = (start..3).find(|i| self.projects.trees[*i].dirty) {
            self.project_request(i, After::Exit, w, cx);
        } else {
            self.write_exit(w, cx);
        }
    }

    fn project_request(&mut self, i: usize, after: After, w: &mut Window, cx: &mut Context<Self>) {
        self.projects.index = i;
        self.projects.after = after;
        if !self.projects.trees[i].dirty {
            self.project_continue(w, cx);
            return;
        }
        self.dialog = "project_save".into();
        let name = self.projects.trees[i]
            .path
            .as_deref()
            .map(platform::display)
            .unwrap_or_else(|| self.settings.tr(&format!("Project Panel {}", i + 1)).to_owned());
        self.message = self.settings.tr("Save changes to workspace \"{}\"?").replace("{}", &name);
        self.projects.focus.focus(w, cx);
        cx.notify()
    }

    fn project_continue(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let i = self.projects.index;
        let after = std::mem::replace(&mut self.projects.after, After::None);
        self.dialog.clear();
        self.message.clear();
        match after {
            After::New => {
                self.install_tree(i, Tree::default());
                self.project_done(w, cx)
            }
            After::File(path) => self.load_project(i, Some(path), w, cx),
            After::Open => self.load_project(i, None, w, cx),
            After::Reload => self.load_project(i, self.projects.trees[i].path.clone(), w, cx),
            After::Exit => self.check_project_exit(i + 1, w, cx),
            After::None => self.project_done(w, cx),
        }
    }

    pub fn project_cancel(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.waiting {
            return;
        }
        self.projects.after = After::None;
        self.pending_close.clear();
        self.exiting = false;
        self.project_done(w, cx)
    }

    pub fn project_answer(&mut self, choice: &str, w: &mut Window, cx: &mut Context<Self>) {
        let i = self.projects.index;
        let value = self.field(0, cx);
        let path = self.projects.trees[i].path.clone();
        let tree = &mut self.projects.trees[i];
        match self.dialog.as_str() {
            "project_save" if choice == "save" => return self.save_project(i, path, false, w, cx),
            "project_save" if choice == "discard" => return self.project_continue(w, cx),
            "project_save" => return self.project_cancel(w, cx),
            "project_remove" if choice == "remove" => tree.remove(),
            "project_remove" => return self.project_cancel(w, cx),
            _ if value.trim().is_empty() => return,
            "project_add" => {
                tree.selection.clear();
                tree.add(vec![Node::folder(value)]);
            }
            "project_folder" => tree.add(vec![Node::folder(value)]),
            "project_rename" => {
                if let Some(file) = &tree.selected().file {
                    if value.contains(['/', '\\']) || matches!(value.as_str(), "." | "..") {
                        return;
                    }
                    let target = file.with_file_name(value);
                    return self.relink_project(i, target, w, cx);
                } else {
                    tree.rename(value)
                }
            }
            "project_path" => {
                let Some(path) = tree.file_path(&value) else {
                    return;
                };
                return self.relink_project(i, path, w, cx);
            }
            _ => return,
        }
        self.project_done(w, cx)
    }
}
