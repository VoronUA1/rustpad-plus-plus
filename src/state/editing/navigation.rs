use super::*;

fn paragraph_start(text: &str, cursor: usize, down: bool) -> usize {
    let line = lines::block(text, cursor..cursor);
    if down {
        let mut blank = false;
        let mut start = line.start;
        for row in text[start..].split_inclusive('\n') {
            if row.trim().is_empty() {
                blank = true;
            } else if blank {
                return start;
            }
            start += row.len();
        }
        return text.len();
    }
    let mut end = if cursor == line.start { cursor.saturating_sub(1) } else { line.end };
    let mut content = false;
    for row in text[..end].rsplit('\n') {
        if row.trim().is_empty() {
            if content {
                return (end + 1).min(text.len());
            }
        } else {
            content = true;
        }
        end = end.saturating_sub(row.len() + 1);
    }
    0
}

impl Pad {
    pub(super) fn column_select(&mut self, direction: &str, cx: &mut Context<Self>) {
        use crate::editor::rectangle::Rectangle;
        let id = self.doc().id;
        let editor = self.input();
        let input = editor.read(cx);
        let text = input.value();
        let page = input.visible_row_range().map_or(1, |range| range.len().saturating_sub(1).max(1));
        let cursor = input.cursor();
        let tabs = self.settings.tabs.max(1);
        let rect = self.workspace.rectangle.get_or_insert_with(|| Rectangle::new(id, &text, cursor, tabs));
        if rect.document != id {
            *rect = Rectangle::new(id, &text, cursor, tabs);
        }
        let ranges = rect.extend(&text, direction, page, tabs);
        editor.update(cx, |editor, cx| {
            let mut selections = ranges.into_iter();
            if let Some(first) = selections.next() {
                editor.set_selected_range(first, cx);
                for range in selections {
                    editor.add_selection(range, cx)
                }
            }
        });
    }

    pub(super) fn paragraph(&self, down: bool, extend: bool, cx: &mut Context<Self>) {
        self.input().update(cx, |editor, cx| {
            let cursor = editor.cursor();
            let target = paragraph_start(&editor.value(), cursor, down);
            let range = editor.selected_range();
            let anchor = if !extend {
                target
            } else if cursor == range.start {
                range.end
            } else {
                range.start
            };
            editor.set_selected_range_with_direction(anchor.min(target)..anchor.max(target), target < anchor, cx)
        })
    }

    pub(super) fn scroll_line(&self, down: bool, cx: &mut Context<Self>) {
        let right = self.workspace.second.is_some() && self.workspace.right_active;
        let height = ((f64::from(self.settings.font_size()) + f64::from(self.zoom(right))) * 1.15).round();
        self.input().update(cx, |editor, cx| editor.scroll_by_y_f64(if down { -height } else { height }, cx))
    }

    pub fn overtype(&mut self, ch: &str, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.workspace.overtype
            || self.doc().readonly
            || self.doc().monitoring
            || ch.is_empty()
            || ch.chars().any(char::is_control)
        {
            return false;
        }
        let editor = self.input();
        let input = editor.read(cx);
        let mut range = input.selected_range();
        if !range.is_empty() || !input.focus_handle(cx).is_focused(w) {
            return false;
        }
        let value = input.value();
        range.end += value[range.start..]
            .chars()
            .take_while(|&c| c != '\n')
            .take(ch.chars().count())
            .map(char::len_utf8)
            .sum::<usize>();
        if self.recording {
            self.recorded.push(format!("insert:{ch}"));
        }
        self.replace(range, ch.into(), false, w, cx);
        true
    }
}
