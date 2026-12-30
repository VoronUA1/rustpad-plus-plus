use super::*;
use crate::editor::word;
use gpui_kit::component::input::{BufferPoint, DisplayPoint, RopeExt};

fn offset(editor: &EditorState, row: usize, col: usize) -> usize {
    let map = editor.display_map();
    let pos =
        map.display_pos_to_buffer_pos(DisplayPoint::new(row.min(map.display_row_count().saturating_sub(1)), 0));
    let text = editor.text();
    let line = pos.line.min(text.lines_len().saturating_sub(1));
    let start = text.line_start_offset(line);
    let end = text.line_end_offset(line);
    let mut at = (start + pos.col + col).min(end);
    if row + 1 < map.display_row_count() {
        let next = map.display_pos_to_buffer_pos(DisplayPoint::new(row + 1, 0));
        if next.line == line {
            at = at.min(start + next.col)
        }
    }
    while !text.is_char_boundary(at) {
        at -= 1
    }
    at
}

fn line_edge(editor: &EditorState, action: &str, row: usize) -> usize {
    let text = editor.text();
    let cursor = editor.cursor();
    let line = text.offset_to_point(cursor).row;
    let home = action.contains("HOME");
    let physical = if home { text.line_start_offset(line) } else { text.line_end_offset(line) };
    let mut target = if action.ends_with("DISPLAY") || action.ends_with("WRAP") {
        let edge = if home { offset(editor, row, 0) } else { offset(editor, row, text.len()) };
        if action.ends_with("WRAP") && cursor == edge { physical } else { edge }
    } else {
        physical
    };
    if action.starts_with("VC") {
        target = target.clamp(text.line_start_offset(line), text.line_end_offset(line));
        let indent =
            text.slice(target..text.line_end_offset(line)).chars().take_while(|c| matches!(c, ' ' | '\t')).count();
        if cursor != target + indent {
            target += indent
        }
    }
    target
}

impl Pad {
    pub(super) fn editor_move(&self, action: &str, cx: &mut Context<Self>) {
        let extend = action.ends_with("EXTEND");
        let action = action.strip_suffix("EXTEND").unwrap_or(action);
        let extra = self
            .settings
            .values
            .get("WORDCHAR_CUSTOM_EDIT")
            .filter(|_| self.settings.enabled("RADIO_WORDCHAR_CUSTOM"))
            .map_or("", String::as_str);
        self.input().update(cx, |editor, cx| {
            let text = editor.text();
            let cursor = editor.cursor();
            let selection = editor.selected_range();
            let point = text.offset_to_point(cursor);
            let pos = editor.display_map().buffer_pos_to_display_pos(BufferPoint::new(point.row, point.column));
            let visible = editor.visible_row_range().unwrap_or(0..1);
            let target = match action {
                "DOCUMENTSTART" => 0,
                "DOCUMENTEND" => text.len(),
                "MOVECARETINSIDEVIEW" => offset(
                    editor,
                    pos.row.clamp(visible.start, visible.end.saturating_sub(1).max(visible.start)),
                    pos.col,
                ),
                _ if action.contains("PAGE") => {
                    let down = action.ends_with("DOWN");
                    let page = visible.len().saturating_sub(1).max(1);
                    let edge = if down { visible.end.saturating_sub(1) } else { visible.start };
                    let row = if action.starts_with("STUTTERED") && pos.row != edge {
                        edge
                    } else if down {
                        pos.row + page
                    } else {
                        pos.row.saturating_sub(page)
                    };
                    offset(editor, row, pos.col)
                }
                _ if action.starts_with("WORD") => word::navigate(text, cursor, action, extra),
                _ if action.contains("HOME") || action.starts_with("LINEEND") => {
                    line_edge(editor, action, pos.row)
                }
                _ => return,
            };
            let anchor = if !extend {
                target
            } else if selection.start == cursor {
                selection.end
            } else {
                selection.start
            };
            editor.set_selected_range_with_direction(anchor.min(target)..anchor.max(target), target < anchor, cx);
        });
    }
}
