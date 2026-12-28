mod files;
mod panels;
mod recovery;
pub use recovery::Recovery;
mod split;
mod workspace;
use super::*;
use crate::foundation::catalog;
use gpui_kit::component::input::{InputEvent, TabSize};

impl Pad {
    pub fn blank(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.untitled += 1;
        self.add(None, String::new(), self.settings.new_format(), None, w, cx)
    }

    pub fn add(
        &mut self,
        path: Option<PathBuf>,
        text: String,
        format: Format,
        modified: Option<SystemTime>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = path
            .as_ref()
            .and_then(|p| p.file_name())
            .map_or_else(|| format!("new {}", self.untitled), |s| s.to_string_lossy().into_owned());
        let language = path.as_deref().map(catalog::detect).unwrap_or_else(|| self.settings.new_language());
        let saved: SharedString = text.into();
        let s = &self.settings;
        let large = s.large(saved.len());
        let input = cx.new(|cx| {
            EditorState::new(w, cx)
                .language(if large { "plain".into() } else { catalog::syntax(&language) })
                .line_number(s.numbers)
                .show_whitespaces(self.workspace.symbols)
                .folding(!large && !s.enabled("RADIO_FOLDMARGENONE"))
                .indent_guides(s.indent)
                .smart_indent(!s.enabled("RADIO_AUTOINDENT_NONE") && !s.enabled("RADIO_AUTOINDENT_BASIC"))
                .auto_close(false)
                .scroll_beyond_last_line(s.enabled("CHECK_SCROLLBEYONDLASTLINE").then_some(20))
                .soft_wrap(s.wrap && !(large && s.enabled("CHECK_PERFORMANCE_DEACTIVATEWORDWRAP")))
                .gutter_decorations_width(px(14.))
                .tab_size(TabSize { tab_size: s.tabs, hard_tabs: s.hard_tabs })
                .searchable(false)
                .default_value(saved.clone())
        });
        let (bookmarks, marks) = input.update(cx, |input, cx| {
            if !large {
                input.apply_highlighter_fold_candidates(crate::editor::lines::folds(&saved), cx)
            }
            input.set_selected_range(0..0, cx);
            (
                input.create_gutter_decorations_collection(vec![], cx),
                (0..6).map(|_| input.create_decorations_collection(vec![], cx)).collect(),
            )
        });
        self.recovery.changed = true;
        self.serial += 1;
        let id = self.serial;
        cx.subscribe_in(&input, w, move |this, editor, event: &InputEvent, w, cx| {
            if let Some(idx) = this.docs.iter().position(|d| d.id == id) {
                if matches!(event, InputEvent::Change) {
                    this.recovery.changed = true;
                    this.mirror_change(id, editor, w, cx);
                    let doc = &mut this.docs[idx];
                    let state = editor.read(cx);
                    doc.dirty = state.value() != doc.saved;
                    let row = state.cursor_position().line as usize;
                    if doc.changes.last() != Some(&row) {
                        doc.changes.push(row)
                    }
                    if this.active == idx {
                        this.autocomplete(w, cx)
                    }
                }
                if matches!(event, InputEvent::Focus) && this.active != idx {
                    if this.workspace.second == Some(id) {
                        this.workspace.right_active = !this.workspace.right_active;
                        this.workspace.second = Some(this.doc().id)
                    }
                    this.active = idx;
                    this.remember_tab();
                }
                cx.notify();
            }
        })
        .detach();
        cx.observe(&input, move |pad, editor, cx| {
            pad.sync_scroll(&editor, cx);
            cx.notify()
        })
        .detach();
        self.docs.push(Document {
            id,
            input,
            path,
            name,
            saved,
            original: format.clone(),
            format,
            dirty: false,
            readonly: false,
            pinned: false,
            color: 0,
            language,
            modified,
            bookmarks,
            marks,
            anchor: None,
            monitoring: false,
            changes: vec![],
            saving: false,
        });
        self.active = self.docs.len() - 1;
        self.workspace.tab_scroll.scroll_to_item(self.active);
        self.remember_tab();
        self.focus(w, cx);
    }
    pub fn remember_tab(&mut self) {
        let id = self.doc().id;
        self.workspace.recent_tabs.retain(|&tab| tab != id);
        self.workspace.recent_tabs.insert(0, id);
    }
    pub fn select(&mut self, idx: usize, w: &mut Window, cx: &mut Context<Self>) {
        if idx >= self.docs.len() {
            return;
        }
        if self.workspace.second == Some(self.docs[idx].id) {
            self.workspace.right_active = !self.workspace.right_active;
            self.workspace.second = Some(self.doc().id)
        }
        self.recovery.changed = true;
        self.active = idx;
        self.workspace.tab_scroll.scroll_to_item(idx);
        self.remember_tab();
        self.focus(w, cx)
    }

    pub fn close(&mut self, cmd: &str, w: &mut Window, cx: &mut Context<Self>) {
        if self.waiting || self.docs.iter().any(|d| d.saving) {
            return;
        }
        if !self.closing.is_empty() {
            return;
        }
        self.exiting = cmd == "FILE_EXIT";
        if self.exiting && self.snapshots_enabled() {
            self.finish_exit(w, cx);
            return;
        }
        self.pending_close.clear();
        self.closing = self
            .docs
            .iter()
            .enumerate()
            .filter(|(idx, d)| match cmd {
                "FILE_CLOSE" => *idx == self.active,
                "FILE_CLOSEALL_BUT_CURRENT" => *idx != self.active,
                "FILE_CLOSEALL_BUT_PINNED" => !d.pinned,
                "FILE_CLOSEALL_TOLEFT" => *idx < self.active,
                "FILE_CLOSEALL_TORIGHT" => *idx > self.active,
                "FILE_CLOSEALL_UNCHANGED" => !d.changed(),
                _ => true,
            })
            .map(|(_, d)| d.id)
            .collect();
        self.advance(false, w, cx)
    }

    pub fn advance(&mut self, mut discard: bool, w: &mut Window, cx: &mut Context<Self>) {
        while let Some(id) = self.closing.front().copied() {
            if let Some(idx) = self.docs.iter().position(|d| d.id == id) {
                if !discard && self.docs[idx].changed() {
                    self.active = idx;
                    self.dialog = "close".into();
                    cx.notify();
                    return;
                }
                self.pending_close.push(id)
            }
            discard = false;
            self.closing.pop_front();
        }
        if self.exiting {
            self.finish_exit(w, cx)
        } else {
            self.recovery.changed = true;
            let active = self.doc().id;
            for id in std::mem::take(&mut self.pending_close) {
                if let Some(idx) = self.docs.iter().position(|d| d.id == id) {
                    let d = self.docs.remove(idx);
                    self.workspace.recent_tabs.retain(|&id| id != d.id);
                    if let Some(path) = d.path {
                        self.closed.push(path)
                    }
                    if self.workspace.second == Some(id) {
                        self.workspace.second = None;
                    }
                    if self.workspace.mirror.as_ref().is_some_and(|(source, _)| *source == id) {
                        self.workspace.mirror = None
                    }
                }
            }
            if self.docs.is_empty() {
                self.blank(w, cx);
                if self.settings.enabled("CHECK_TAB_LAST_EXIT") {
                    self.finish_exit(w, cx);
                    return;
                }
            }
            self.active =
                self.docs.iter().position(|d| d.id == active).unwrap_or(self.active.min(self.docs.len() - 1));
            if self.workspace.second == Some(self.doc().id) {
                self.workspace.second = None
            }
            self.focus(w, cx);
            self.checkpoint(w, cx)
        }
    }
    pub fn cancel(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.dialog.as_str(), "settings" | "style")
            && let Some(previous) = self.workspace.before_settings.take()
        {
            self.settings = previous;
            self.theme(w, cx);
            self.apply_editor(w, cx)
        }
        self.dialog.clear();
        self.pending_close.clear();
        self.message.clear();
        self.save_queue.clear();
        self.closing.clear();
        self.exiting = false;
        self.menu = Popup::default();
        self.focus(w, cx)
    }
}
