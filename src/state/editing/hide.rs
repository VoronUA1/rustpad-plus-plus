use super::*;
use gpui_kit::component::input::{FoldRange, RopeExt};

fn selected_lines(editor: &EditorState) -> Option<FoldRange> {
    let text = editor.text();
    let last = text.lines_len().checked_sub(2)?;
    let selection = editor.selected_range();
    let start = text.offset_to_point(selection.start).row.max(1);
    let end = text.offset_to_point(selection.end).row.min(last);
    (start <= end).then(|| FoldRange::new(start - 1, end + 1))
}

fn merge(sections: &mut Vec<FoldRange>, mut next: FoldRange) -> FoldRange {
    sections.retain(|range| {
        if range.end_line <= next.start_line || range.start_line >= next.end_line {
            return true;
        }
        next.start_line = next.start_line.min(range.start_line);
        next.end_line = next.end_line.max(range.end_line);
        false
    });
    sections.push(next);
    sections.sort_unstable_by_key(|r| r.start_line);
    next
}

pub(super) fn combine(candidates: &mut Vec<FoldRange>, sections: &[FoldRange]) {
    candidates.retain(|r| sections.binary_search_by_key(&r.start_line, |s| s.start_line).is_err());
    candidates.extend_from_slice(sections);
    candidates.sort_by_key(|r| r.start_line);
}

impl Pad {
    pub(super) fn hide_lines(&mut self, cx: &mut Context<Self>) {
        let input = self.input();
        let state = input.read(cx);
        let Some(selected) = selected_lines(state) else { return };
        let previous = self.doc().hidden.clone();
        let mut sections = previous.clone();
        sections.retain(|r| state.display_map().folded_ranges().contains(r));
        let merged = merge(&mut sections, selected);
        for editor in self.doc().editors() {
            editor.update(cx, |state, cx| {
                if state.display_map().is_folded_at(merged.start_line) {
                    state.set_folded(merged.start_line, false, cx);
                }
                let mut candidates = state.fold_candidates().to_vec();
                candidates.retain(|r| !previous.contains(r));
                combine(&mut candidates, &sections);
                state.apply_highlighter_fold_candidates(candidates, cx);
                state.set_folded(merged.start_line, true, cx);
                if state.display_map().is_buffer_line_hidden(state.cursor_position().line as usize) {
                    let offset = state.text().line_end_offset(merged.start_line);
                    state.set_selected_range(offset..offset, cx);
                }
            })
        }
        sections.retain(|r| input.read(cx).display_map().folded_ranges().contains(r));
        self.current().hidden = sections;
    }
}
