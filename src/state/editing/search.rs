use super::*;
use crate::editor::{lines, search};
use gpui_kit::component::input::{GutterDecoration, TextDecoration};
use std::{collections::BTreeSet, ops::Range};

impl Pad {
    pub fn search(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        let input = self.input();
        let text = input.read(cx).value();
        let sel = input.read(cx).selected_range();
        let cursor = input.read(cx).cursor();
        let chunk = &text[sel.clone()];
        let row = lines::number(&text, cursor);
        match id {
            "FIND" | "FINDINFILES" | "REPLACE" | "FINDINCREMENT" | "MARK" => {
                let s = &self.settings;
                if s.enabled("CHECK_FILL_FIND_FIELD_WITH_SELECTED")
                    && !chunk.is_empty()
                    && chunk.chars().count() <= s.number("FILLFINDWHAT_THRESHOLD_EDIT", 1024)
                {
                    self.query.find = chunk.into()
                } else if chunk.is_empty() && s.enabled("CHECK_FILL_FIND_FIELD_SELECT_CARET") {
                    let word = |c: char| {
                        c.is_alphanumeric()
                            || c == '_'
                            || (s.enabled("RADIO_WORDCHAR_CUSTOM")
                                && s.values.get("WORDCHAR_CUSTOM_EDIT").is_some_and(|extra| extra.contains(c)))
                    };
                    let start = text[..cursor]
                        .char_indices()
                        .rev()
                        .take_while(|(_, ch)| word(*ch))
                        .last()
                        .map_or(cursor, |(i, _)| i);
                    let end = text[cursor..]
                        .char_indices()
                        .take_while(|(_, ch)| word(*ch))
                        .last()
                        .map_or(cursor, |(i, ch)| cursor + i + ch.len_utf8());
                    if start < end {
                        self.query.find = text[start..end].into()
                    }
                }
                if (self.query.directory.is_empty()
                    || self.settings.enabled("CHECK_FILL_DIR_FIELD_FROM_ACTIVE_DOC"))
                    && let Some(dir) = self.doc().path.as_ref().and_then(|p| p.parent())
                {
                    self.query.directory = dir.display().to_string()
                }
                self.query.scope = sel.clone();
                self.query.in_selection =
                    !sel.is_empty() && sel.len() >= self.settings.number("INSELECTION_THRESHOLD_EDIT", 1024);
                let q = self.query.clone();
                self.prompt(id, &[&q.find, &q.replace, &q.directory, &q.filter], w, cx)
            }
            "FINDCHARINRANGE" => self.prompt("range", &["128", "255"], w, cx),
            "GOTOLINE" => self.prompt("goto", &[&(row + 1).to_string()], w, cx),
            "GOTOMATCHINGBRACE" | "SELECTMATCHINGBRACES" => {
                if let Some(range) = search::matching(&text, cursor) {
                    let to = if cursor.abs_diff(range.start) <= 1 { range.end - 1 } else { range.start };
                    self.highlight(if id.starts_with("GO") { to..to } else { range }, cx)
                }
            }
            "GOTONEXTFOUND" | "GOTOPREVFOUND" => {
                let n = self.workspace.results.len();
                if n > 0 {
                    self.go_hit((self.workspace.hit + if id == "GOTOPREVFOUND" { n - 1 } else { 1 }) % n, w, cx)
                }
            }
            "CLEAR_CHANGE_HISTORY" => self.current().changes.clear(),
            "CHANGED_NEXT" | "CHANGED_PREV" => {
                let rows = self.doc().changes.iter().copied().collect();
                if let Some(r) = adjacent(&rows, row, id.ends_with("PREV")) {
                    self.goto(r, cx)
                }
            }
            _ if id.contains("BOOKMARK") || id.ends_with("MARKEDLINES") || id == "INVERSEMARKS" => {
                self.bookmark(id, &text, row, w, cx)
            }
            _ if id.contains("MARKER")
                || id.contains("STYLE")
                || id.contains("MARKALL")
                || id.contains("MARKONE")
                || id.ends_with("MARKS")
                || id == "MARKEDTOCLIP" =>
            {
                self.styles(id, &text, sel, cx)
            }
            _ if id.ends_with("NEXT") || id.ends_with("PREV") => {
                if id.contains("SETAND") || id.contains("VOLATILE") {
                    self.query.find = chunk.into()
                }
                if self.query.find.is_empty() {
                    self.search("FIND", w, cx);
                    return;
                }
                match self.query.next(&text, sel, id.ends_with("PREV")) {
                    Ok(Some(range)) => {
                        self.highlight(range, cx);
                        self.message.clear()
                    }
                    Ok(None) => self.feedback("No matches found", cx),
                    Err(err) => self.feedback(err, cx),
                }
            }
            _ => self.unsupported(id, cx),
        }
    }

    pub fn feedback(&mut self, value: impl ToString, cx: &mut Context<Self>) {
        if self.dialog.is_empty() {
            self.alert(value, cx)
        } else {
            self.message = value.to_string();
            cx.notify()
        }
    }

    pub fn goto(&self, row: usize, cx: &mut Context<Self>) {
        let text = self.input().read(cx).value();
        let offset = lines::offset(&text, row);
        self.highlight(offset..offset, cx)
    }
    pub fn mark(&self, idx: usize, ranges: Vec<Range<usize>>, cx: &mut Context<Self>) {
        let color =
            [self.settings.color("mark").unwrap_or(0xff9292), 0x8ffc9c, 0x7ddaff, 0xffcb80, 0xe09df4, 0xffef59]
                [idx];
        let style = HighlightStyle {
            background_color: Some(rgb(color).into()),
            color: Some(
                rgb(if (color >> 16) + ((color >> 8) & 255) + (color & 255) < 380 { 0xffffff } else { 0x111111 })
                    .into(),
            ),
            ..Default::default()
        };
        self.doc().marks[idx].set(ranges.into_iter().map(|range| TextDecoration::new(range, style)).collect(), cx)
    }
    fn styles(&mut self, id: &str, text: &str, sel: Range<usize>, cx: &mut Context<Self>) {
        let idx = id.chars().find_map(|c| c.to_digit(10)).unwrap_or_default() as usize;
        let ranges = self.doc().marks[idx].get_ranges(cx);
        if id == "CLEARALLMARKS" {
            for i in 0..6 {
                self.mark(i, vec![], cx)
            }
        } else if id.starts_with("UNMARK") {
            self.mark(idx, vec![], cx)
        } else if id.contains("TOCLIP") {
            let mut all = if id.starts_with("ALL") {
                self.doc().marks.iter().flat_map(|m| m.get_ranges(cx)).collect()
            } else {
                ranges
            };
            all.sort_by_key(|r| r.start);
            self.copy(all.iter().filter_map(|r| text.get(r.clone())).collect::<Vec<_>>().join("\n"), cx)
        } else if id.starts_with("GO") {
            let positions = ranges.iter().map(|r| r.start).collect();
            if let Some(at) = adjacent(&positions, sel.start, id.contains("PREV"))
                && let Some(r) = ranges.into_iter().find(|r| r.start == at)
            {
                self.highlight(r, cx)
            }
        } else if !sel.is_empty() {
            let marks = if id.starts_with("MARKONE") {
                vec![sel]
            } else {
                text.match_indices(&text[sel]).map(|(i, s)| i..i + s.len()).collect()
            };
            self.mark(idx, marks, cx)
        }
    }
    fn bookmark(&mut self, id: &str, text: &str, row: usize, w: &mut Window, cx: &mut Context<Self>) {
        let mut rows: BTreeSet<_> =
            self.doc().bookmarks.get_ranges(cx).into_iter().map(|r| lines::number(text, r.start)).collect();
        let mut list: Vec<_> = text.split('\n').map(String::from).collect();
        match id {
            "TOGGLE_BOOKMARK" => {
                if !rows.insert(row) {
                    rows.remove(&row);
                }
            }
            "NEXT_BOOKMARK" | "PREV_BOOKMARK" => {
                if let Some(r) = adjacent(&rows, row, id.starts_with("PREV")) {
                    self.goto(r, cx)
                }
            }
            "CLEAR_BOOKMARKS" => rows.clear(),
            "INVERSEMARKS" => rows = (0..list.len()).filter(|i| !rows.contains(i)).collect(),
            _ => {
                if matches!(id, "COPYMARKEDLINES" | "CUTMARKEDLINES") {
                    self.copy(
                        rows.iter().filter_map(|&i| list.get(i).cloned()).collect::<Vec<_>>().join("\n"),
                        cx,
                    );
                    if id == "COPYMARKEDLINES" {
                        return;
                    }
                }
                if id == "PASTEMARKEDLINES" {
                    if let Some(value) = cx.read_from_clipboard().and_then(|v| v.text()) {
                        for &r in &rows {
                            if let Some(line) = list.get_mut(r) {
                                line.clone_from(&value)
                            }
                        }
                    }
                } else {
                    list = list
                        .into_iter()
                        .enumerate()
                        .filter(|(i, _)| rows.contains(i) == (id == "DELETEUNMARKEDLINES"))
                        .map(|(_, s)| s)
                        .collect()
                }
                self.replace(0..text.len(), list.join("\n"), false, w, cx);
                rows.clear()
            }
        }
        self.set_bookmarks(rows, text, cx)
    }
    pub fn set_bookmarks(&self, rows: BTreeSet<usize>, text: &str, cx: &mut Context<Self>) {
        self.doc().bookmarks.set(
            rows.into_iter()
                .map(|r| {
                    let i = lines::offset(text, r);
                    GutterDecoration::new(lines::block(text, i..i)).with_color(rgb(0x426be5).into())
                })
                .collect(),
            cx,
        );
    }
}

fn adjacent(rows: &BTreeSet<usize>, row: usize, back: bool) -> Option<usize> {
    if back {
        rows.range(..row).next_back().or_else(|| rows.last())
    } else {
        rows.range(row + 1..).next().or_else(|| rows.first())
    }
    .copied()
}
