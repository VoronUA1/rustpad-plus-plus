use super::table::{Column, Table};
use super::*;

#[derive(Default)]
pub struct Windows {
    pub list: Table,
    pub focus: Option<FocusHandle>,
    pub resume: Option<usize>,
}

impl Pad {
    pub fn open_windows(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let active = self.doc().id;
        self.workspace.windows = Windows::default();
        self.workspace.windows.list.reset(active);
        self.refresh_windows(w, cx);
    }

    fn refresh_windows(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let active = self.doc().id;
        let tabs = self.view_tabs(self.workspace.right_active);
        let windows = &mut self.workspace.windows;
        windows.list.refresh(&self.docs, tabs, cx);
        if windows.list.selected.is_empty() {
            windows.list.reset(active);
        }
        windows.list.reveal();
        self.dialog = "windows".into();
        windows.focus.get_or_insert_with(|| cx.focus_handle()).focus(w, cx);
        cx.notify();
    }

    pub fn resume_windows(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.workspace.windows.resume.take() {
            self.waiting = false;
            if let Some(index) =
                self.docs.iter().position(|doc| doc.id == id && doc.in_view(self.workspace.right_active))
            {
                self.select(index, w, cx);
            }
            self.refresh_windows(w, cx);
        }
    }

    pub fn windows_column(&mut self, column: Column, cx: &mut Context<Self>) {
        let tabs = self.view_tabs(self.workspace.right_active);
        let list = &mut self.workspace.windows.list;
        list.toggle_sort(column, false);
        list.refresh(&self.docs, tabs, cx);
        list.reveal();
        cx.notify();
    }

    pub fn windows_menu(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let items = [("Copy Name(s)", "WINDOW_COPY_NAME"), ("Copy Pathname(s)", "WINDOW_COPY_PATH")]
            .map(|(title, id)| Menu::command(self.settings.tr(title), id));
        self.menu = Popup::new(None, items.into(), position.x.into(), position.y.into());
        cx.notify();
    }

    pub fn windows_action(&mut self, action: &str, w: &mut Window, cx: &mut Context<Self>) {
        if self.dialog != "windows" || self.waiting {
            return;
        }
        let list = &self.workspace.windows.list;
        let ids = list.selection();
        let active = self.doc().id;
        match action {
            "activate" if ids.len() == 1 => {
                if let Some(index) = self.docs.iter().position(|d| d.id == ids[0]) {
                    self.dialog.clear();
                    self.workspace.windows = Windows::default();
                    self.select(index, w, cx);
                }
            }
            "sort" => {
                let sort = list.sort.unwrap_or_default();
                let selected = ids.first().copied().unwrap_or(active);
                self.workspace.windows.list.sort = Some(sort);
                self.sort_documents(sort, selected, w, cx);
                self.refresh_windows(w, cx);
            }
            "WINDOW_COPY_NAME" | "WINDOW_COPY_PATH" if !ids.is_empty() => {
                self.copy_documents(&ids, action == "WINDOW_COPY_PATH", cx);
            }
            "save" | "close" if !ids.is_empty() && !self.docs.iter().any(|d| d.saving) => {
                self.dialog.clear();
                self.workspace.windows.resume = Some(active);
                if action == "close" {
                    self.close_documents(ids, w, cx);
                } else {
                    self.waiting = true;
                    self.save_documents(ids, w, cx);
                }
            }
            _ => (),
        }
        cx.notify();
    }

    pub fn windows_key(&mut self, k: &Keystroke, w: &mut Window, cx: &mut Context<Self>) {
        let key = k.key.as_str();
        let m = k.modifiers;
        let ctrl = m.control || m.platform;
        if !self.menu.levels.is_empty() {
            if key == "escape" {
                self.menu = Popup::default();
            } else {
                self.menu_key(key, w, cx);
            }
            cx.notify();
            return;
        }
        let list = &mut self.workspace.windows.list;
        match key {
            "escape" => self.cancel(w, cx),
            "enter" => self.windows_action("activate", w, cx),
            "a" if ctrl => list.selected.extend(&list.order),
            "c" if ctrl => self.windows_action("WINDOW_COPY_PATH", w, cx),
            "a" if m.alt => self.windows_action("activate", w, cx),
            "t" if m.alt => self.windows_action("sort", w, cx),
            "s" if m.alt || ctrl => self.windows_action("save", w, cx),
            "c" if m.alt => self.windows_action("close", w, cx),
            "o" if m.alt => self.cancel(w, cx),
            "f10" if m.shift => self.windows_menu(point(px(240.), px(190.)), cx),
            _ if list.move_to(key, m.shift) => (),
            _ if !ctrl && !m.alt && key.chars().count() == 1 => {
                let from = list.position(list.cursor).unwrap_or_default() + 1;
                if let Some(&id) =
                    list.order.iter().cycle().skip(from).take(list.order.len()).find(|&&id| {
                        self.docs.iter().any(|d| d.id == id && d.name.to_lowercase().starts_with(key))
                    })
                {
                    list.reset(id);
                }
            }
            _ => (),
        }
        cx.notify();
    }

    pub fn copy_documents(&mut self, ids: &[usize], paths: bool, cx: &mut Context<Self>) {
        let values = ids
            .iter()
            .filter_map(|id| self.docs.iter().find(|d| d.id == *id))
            .map(|d| if paths { d.title() } else { d.name.clone() })
            .collect::<Vec<_>>();
        if !values.is_empty() {
            self.copy(values.join(if cfg!(windows) { "\r\n" } else { "\n" }), cx);
        }
    }

    pub fn close_documents(&mut self, ids: Vec<usize>, w: &mut Window, cx: &mut Context<Self>) {
        let right = self.workspace.right_active;
        self.close_view_rows(ids.into_iter().map(|id| (id, right)).collect(), w, cx);
    }

    pub fn save_documents(&mut self, ids: Vec<usize>, w: &mut Window, cx: &mut Context<Self>) {
        self.save_queue = std::iter::once(0)
            .chain(ids.into_iter().filter(|id| self.docs.iter().any(|d| d.id == *id && d.changed())))
            .collect();
        self.save_next(w, cx);
    }
}
