mod complete;
pub(super) mod completion;
mod editor_keys;
mod find;
mod folder;
mod hide;
mod indent;
mod jump;
pub(super) use jump::byte_target;
mod line_action;
mod movement;
pub(crate) mod multiple;
mod navigation;
pub(super) mod pairs;
mod search;
pub(super) mod signature;
mod summary;
mod tokens;
mod view;
mod zoom;
use super::*;
use crate::{
    editor::{lines, search::Query, tools},
    foundation::catalog,
};
use gpui_kit::component::input;
use std::ops::Range;

impl Pad {
    pub fn replace(
        &mut self,
        range: Range<usize>,
        text: String,
        select: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.doc().locked() {
            return;
        }
        let new = range.start..range.start + text.len();
        self.input().update(cx, |input, cx| {
            input.set_selected_range(range, cx);
            input.replace(text, w, cx);
            if select {
                input.set_selected_range(new, cx)
            }
        });
        self.smart.revision += 1;
        self.recovery.changed = true;
        self.current().dirty = self.input().read(cx).value() != self.doc().saved;
        self.mirror_change(self.doc().id, &self.input(), w, cx);
        cx.notify()
    }
    pub fn highlight(&self, range: Range<usize>, cx: &mut Context<Self>) {
        self.input().update(cx, |input, cx| input.set_selected_range(range, cx))
    }
    pub fn copy(&mut self, text: String, cx: &mut Context<Self>) {
        self.workspace.clipboard.retain(|s| s != &text);
        self.workspace.clipboard.insert(0, text.clone());
        self.workspace.clipboard.truncate(30);
        cx.write_to_clipboard(ClipboardItem::new_string(text))
    }
    pub fn edit(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        if id == "COLUMNMODE" {
            self.open_column(w, cx);
            return;
        }
        self.focus(w, cx);
        let editor = self.input();
        let input = editor.read(cx);
        let text = input.value();
        let sel = input.selected_range();
        let cursor = input.cursor();
        let chunk = &text[sel.clone()];
        let lines = lines::block(&text, sel.clone());
        let custom =
            self.workspace.languages.get(&self.doc().language).map(crate::foundation::udl::Language::comments);
        let lang = custom.as_ref().unwrap_or_else(|| catalog::language(&self.doc().language));
        let path = self.doc().path.clone().unwrap_or_default();
        let action: Option<Box<dyn Action>> = match id {
            "UNDO" => Some(Box::new(input::Undo)),
            "REDO" => Some(Box::new(input::Redo)),
            "CUT" | "CUT_BINARY" => Some(Box::new(input::Cut)),
            "COPY" | "COPY_BINARY" => Some(Box::new(input::Copy)),
            "PASTE" | "PASTE_BINARY" => Some(Box::new(input::Paste)),
            "DELETE" => Some(Box::new(input::Delete)),
            "SELECTALL" => Some(Box::new(input::SelectAll)),
            "INS_TAB" => Some(Box::new(input::Indent)),
            "RMV_TAB" => Some(Box::new(input::Outdent)),

            _ => None,
        };
        if let Some(action) = action {
            if self.doc().locked() && !matches!(id, "COPY" | "COPY_BINARY" | "SELECTALL") {
                return;
            }
            if matches!(id, "COPY" | "CUT") && !chunk.is_empty() {
                self.copy(chunk.into(), cx)
            }
            w.dispatch_action(action, cx);
            return;
        }
        match id {
            _ if id.starts_with("AUTOCOMPLETE") || id.starts_with("FUNCCALLTIP") => self.complete(id, w, cx),
            "SPLIT_LINES" => {
                if self.doc().selections.len() > 1 && self.doc().selections.first() == Some(&sel) {
                    return;
                }
                let width = self.split_width(w, cx);
                let result = crate::editor::edges::split(&text[lines.clone()], width, self.tab_width());
                if result == text[lines.clone()] {
                    self.highlight(lines, cx)
                } else {
                    self.replace(lines, result, true, w, cx)
                }
            }
            "OVERTYPE" => self.workspace.overtype = !self.workspace.overtype,
            "TOGGLEREADONLY" => self.current().readonly = !self.doc().readonly,
            "SETREADONLYFORALLDOCS" | "CLEARREADONLYFORALLDOCS" => {
                for d in &mut self.docs {
                    d.readonly = id.starts_with("SET")
                }
            }
            "TOGGLESYSTEMREADONLY" => self.system_readonly(path, w, cx),
            "FULLPATHTOCLIP" => self.copy(self.doc().title(), cx),
            "FILENAMETOCLIP" => self.copy(self.doc().name.clone(), cx),
            "CURRENTDIRTOCLIP" => {
                if let Some(dir) = path.parent() {
                    self.copy(dir.display().to_string(), cx)
                }
            }
            "COPY_ALL_NAMES" | "COPY_ALL_PATHS" => self.copy(
                self.docs
                    .iter()
                    .map(|d| if id.ends_with("NAMES") { d.name.clone() } else { d.title() })
                    .collect::<Vec<_>>()
                    .join("\n"),
                cx,
            ),
            "BEGINENDSELECT" | "BEGINENDSELECT_COLUMNMODE" => {
                if let Some(start) = self.current().anchor.take() {
                    let start = text.floor_char_boundary(start.min(text.len()));
                    if id.ends_with("_COLUMNMODE") {
                        self.column_selection(&text, start, cursor, cx)
                    } else {
                        self.highlight(start.min(cursor)..start.max(cursor), cx)
                    }
                } else {
                    self.current().anchor = Some(cursor)
                }
            }
            "OPENSELECTEDFILETOEDIT" | "OPENSELECTEDFILEFOLDERINEXPLORER" => {
                let p = path.parent().unwrap_or(std::path::Path::new(".")).join(chunk.trim());
                if id.ends_with("TOEDIT") {
                    self.open_paths(vec![p], w, cx)
                } else if let Some(parent) = p.parent() {
                    cx.open_with_system(parent)
                }
            }
            "SEARCHONINTERNET" => cx.open_url(&format!(
                "{}{}",
                self.settings.search_url,
                url::form_urlencoded::byte_serialize(chunk.as_bytes()).collect::<String>()
            )),
            "CHANGESEARCHENGINE" => self.prompt("engine", &[&self.settings.search_url.clone()], w, cx),
            "COLUMNMODETIP" => self.alert(
                self.settings.tr(
                    "Hold Alt+Shift and use the arrow keys to select a rectangle. Press Alt+C to edit the column.",
                ),
                cx,
            ),
            "REDACT_SELECTION" => self.replace(
                sel,
                chunk.chars().map(|c| if c.is_whitespace() { c } else { '█' }).collect(),
                true,
                w,
                cx,
            ),
            "LINE_CUT" | "LINE_COPY" | "LINE_DELETE" | "LINE_TRANSPOSE" | "DELETE_LEFT" | "DELETE_RIGHT" => {
                self.line_action(id, &text, cursor, w, cx)
            }
            "DUP_LINE" => {
                if sel.is_empty() {
                    self.replace(lines.end..lines.end, format!("\n{}", &text[lines]), false, w, cx)
                } else {
                    self.replace(sel.end..sel.end, chunk.into(), true, w, cx)
                }
            }
            "LINE_UP" | "LINE_DOWN" => {
                if let Some((range, s, new)) = lines::move_block(&text, lines, id == "LINE_DOWN") {
                    self.replace(range, s, false, w, cx);
                    self.highlight(new, cx)
                }
            }
            "BLANKLINEABOVECURRENT" | "BLANKLINEBELOWCURRENT" => {
                let at = if id.contains("ABOVE") { lines.start } else { lines.end };
                self.replace(at..at, "\n".into(), false, w, cx);
                if id.contains("ABOVE") {
                    self.highlight(at..at, cx)
                }
            }
            "STREAM_COMMENT" | "STREAM_UNCOMMENT" => {
                let (a, b) = if lang.comment_start.is_empty() {
                    ("/*", "*/")
                } else {
                    (lang.comment_start.as_str(), lang.comment_end.as_str())
                };
                let next = if id == "STREAM_COMMENT" {
                    format!("{a}{chunk}{b}")
                } else {
                    chunk.strip_prefix(a).and_then(|s| s.strip_suffix(b)).unwrap_or(chunk).into()
                };
                self.replace(sel, next, true, w, cx)
            }
            _ if id.starts_with("MULTISELECT") => self.multiple(id, &text, sel, cx),
            _ if id.contains("CASE") => self.replace(sel, lines::case(id, chunk), true, w, cx),
            _ if id.starts_with("INSERT_DATETIME") => self.replace(
                sel,
                crate::editor::datetime::insert(
                    id,
                    &self.settings.date_format,
                    self.settings.enabled("DATETIMEFORMAT_REVERSEORDER_CHECK"),
                ),
                false,
                w,
                cx,
            ),
            _ => {
                let range = if sel.is_empty() && !id.contains("COMMENT") { 0..text.len() } else { lines };
                if let Some(s) = lines::transform(id, &text[range.clone()], lang, self.tab_width()) {
                    self.replace(range, s, !sel.is_empty(), w, cx)
                } else {
                    self.unsupported(id, cx)
                }
            }
        }
    }
}
