use super::*;
use crate::foundation::{catalog::Menu, platform};
use std::collections::HashSet;

impl Pad {
    pub fn hide_results(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.search_generation += 1;
        self.workspace.results_visible = false;
        self.focus(w, cx);
    }

    pub fn toggle_result_focus(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.result_focus.is_focused(w) {
            self.focus(w, cx);
        } else if self.workspace.results_visible || !self.workspace.history.entries.is_empty() {
            self.workspace.results_visible = true;
            self.result_focus.focus(w, cx);
            cx.notify();
        }
    }

    pub fn result_menu(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let secondary = self.workspace.result_tabs.current != 0;
        let items = [
            ("FINDER_REFINE", "Find in these search results..."),
            ("FINDER_CLOSE", "Close these search results"),
            ("", ""),
            ("FINDER_FOLD", "Fold all"),
            ("FINDER_UNFOLD", "Unfold all"),
            ("", ""),
            ("FINDER_COPY", "Copy"),
            ("FINDER_LINES", "Copy Selected Line(s)"),
            ("FINDER_PATHS", "Copy Selected Pathname(s)"),
            ("FINDER_SELECT", "Select All"),
            ("FINDER_CLEAR", "Clear all"),
            ("", ""),
            ("FINDER_OPEN", "Open Selected Pathname(s)"),
            ("", ""),
            ("FINDER_WRAP", "Word wrap long lines"),
            ("FINDER_PURGE", "Purge for every search"),
        ]
        .into_iter()
        .filter(|(id, _)| *id != "FINDER_CLOSE" || secondary)
        .map(|(id, label)| {
            let mut item = Menu::command(self.settings.tr(label), id);
            if id == "FINDER_COPY" {
                item.keys.push("Ctrl+C".into());
            }
            if id == "FINDER_SELECT" {
                item.keys.push("Ctrl+A".into());
            }
            item
        })
        .collect();
        self.menu = Popup::new(None, items, at.x.into(), at.y.into());
        cx.notify();
    }

    pub(super) fn reset_result_scroll(&mut self) {
        let ws = &mut self.workspace;
        ws.result_scroll = UniformListScrollHandle::default();
        ws.wrapped_results = self
            .settings
            .enabled("FINDER_WRAP")
            .then(|| ListState::new(ws.history.len, ListAlignment::Top, px(100.)));
        self.reveal_result();
    }

    pub(super) fn reveal_result(&self) {
        let ws = &self.workspace;
        if ws.history.len == 0 {
            return;
        }
        if let Some(list) = &ws.wrapped_results {
            if list.item_count() != ws.history.len {
                list.reset(ws.history.len);
            }
            list.scroll_to_reveal_item(ws.history.cursor);
        } else {
            ws.result_scroll.scroll_to_item(ws.history.cursor, ScrollStrategy::Nearest);
        }
    }

    pub fn select_result(&mut self, row: usize, extend: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.search_generation += 1;
        let ws = &mut self.workspace;
        ws.history.select(row, extend);
        self.reveal_result();
        self.result_focus.focus(w, cx);
        cx.notify();
    }

    pub fn activate_result(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let log = &mut self.workspace.history;
        let Some(batch) = log.active() else { return };
        if let Some(row) = batch.row(log.cursor)
            && !row.header
        {
            let hit = row.hits.start;
            self.go_hit(hit, w, cx);
        } else {
            log.toggle();
            cx.notify();
        }
    }

    pub fn result_key(&mut self, k: &Keystroke, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let ctrl = k.modifiers.control || k.modifiers.platform;
        let log = &self.workspace.history;
        let row = log.cursor;
        let last = log.len.saturating_sub(1);
        let cmd = match k.key.as_str() {
            "f" if ctrl && !k.modifiers.shift => "FINDER_REFINE",
            "a" if ctrl => "FINDER_SELECT",
            "c" if ctrl => "FINDER_COPY",
            "delete" => "FINDER_DELETE",
            "escape" => "FINDER_HIDE",
            "enter" => "FINDER_ACTIVATE",
            "left" | "right" => {
                let Some(batch) = log.active() else { return true };
                let right = k.key == "right";
                if let Some(item) = batch.row(row) {
                    if item.header && batch.finder.folded(item.hits.start) == right {
                        self.activate_result(w, cx);
                    } else if !right {
                        let target = if item.header {
                            batch.start
                        } else {
                            batch.start
                                + 1
                                + batch.finder.rows[..row - batch.start - 1]
                                    .iter()
                                    .rposition(|r| r.header)
                                    .unwrap_or(0)
                        };
                        self.select_result(target, false, w, cx);
                    }
                } else if batch.finder.collapsed == right {
                    self.activate_result(w, cx);
                }
                return true;
            }
            "up" | "down" | "home" | "end" | "pageup" | "pagedown" => {
                let target = match k.key.as_str() {
                    "up" => row.saturating_sub(1),
                    "down" => row + 1,
                    "home" => 0,
                    "pageup" => row.saturating_sub(6),
                    "pagedown" => row + 6,
                    _ => last,
                };
                self.select_result(target, k.modifiers.shift, w, cx);
                return true;
            }
            _ => return !ctrl && !k.modifiers.alt && k.key.len() == 1,
        };
        self.dispatch(cmd, w, cx);
        true
    }

    fn copy_results(&mut self, id: &str, cx: &mut Context<Self>) {
        let log = &self.workspace.history;
        let mut lines = Vec::new();
        match id {
            "FINDER_COPY" if log.all_selected() => {
                for batch in &log.entries {
                    lines.push(self.result_label(batch, None));
                    for item in batch.all_rows() {
                        lines.push(self.result_label(batch, Some(&item)));
                    }
                }
            }
            "FINDER_COPY" => {
                for row in log.selection() {
                    if let Some(batch) = log.entries.get(log.index(row)) {
                        lines.push(self.result_label(batch, batch.row(row)));
                    }
                }
            }
            "FINDER_PATHS" => {
                let mut seen = HashSet::new();
                for hit in log.selected_hits() {
                    if seen.insert(&hit.path) {
                        lines.push(platform::display(&hit.path));
                    }
                }
            }
            _ => {
                for hit in log.selected_hits() {
                    if lines.last().is_none_or(|text: &String| text.as_str() != hit.preview.as_ref()) {
                        lines.push(hit.preview.to_string());
                    }
                }
            }
        }
        if !lines.is_empty() {
            let newline = if cfg!(windows) { "\r\n" } else { "\n" };
            self.copy(lines.join(newline), cx);
        }
    }

    pub fn finder_command(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        self.search_generation += 1;
        let log = &mut self.workspace.history;
        match id {
            "FINDER_REFINE" => self.refine_dialog(w, cx),
            "FINDER_CLOSE" => self.close_results_tab(cx),
            "FINDER_ACTIVATE" => self.activate_result(w, cx),
            "FINDER_HIDE" => self.hide_results(w, cx),
            "FINDER_SELECT" => log.select_all(),
            "FINDER_WRAP" => {
                self.settings.options.insert(id.into(), !self.settings.enabled(id));
                self.reset_result_scroll();
            }
            "FINDER_PURGE" if self.workspace.result_tabs.current == 0 => {
                let purge = !self.settings.enabled(id);
                self.settings.options.insert(id.into(), purge);
            }
            "FINDER_FOLD" | "FINDER_UNFOLD" => log.fold(id == "FINDER_FOLD"),
            "FINDER_CLEAR" => *log = Default::default(),
            "FINDER_DELETE" => {
                log.remove();
                self.reveal_result();
            }
            "FINDER_LINES" | "FINDER_COPY" | "FINDER_PATHS" => self.copy_results(id, cx),
            "FINDER_OPEN" => {
                let mut seen = HashSet::new();
                let paths: Vec<_> = log
                    .selected_hits()
                    .filter(|hit| hit.path.is_absolute() && seen.insert(&hit.path))
                    .map(|hit| hit.path.to_path_buf())
                    .collect();
                if !paths.is_empty() {
                    self.open_paths(paths, w, cx);
                }
            }
            _ => {}
        }
        cx.notify();
    }
}
