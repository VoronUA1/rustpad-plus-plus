use super::*;
use gpui_kit::component::input::{Rope, RopeExt};

pub(in crate::state) fn byte_target(text: &Rope, offset: usize, extra: usize) -> usize {
    let mut low = 0;
    let mut high = text.lines_len();
    while low + 1 < high {
        let row = low + (high - low) / 2;
        if text.line_start_offset(row) + row * extra <= offset {
            low = row;
        } else {
            high = row;
        }
    }
    let mut target = (offset - low * extra).min(text.len());
    while target < text.len() && !text.is_char_boundary(target) {
        target += 1;
    }
    target
}

impl Pad {
    pub fn jump_limits(&self, cx: &App) -> (usize, usize) {
        let input = self.input();
        let state = input.read(cx);
        let text = state.text();
        let row = text.offset_to_point(state.cursor()).row;
        if self.workspace.goto_offset {
            let extra = self.doc().format.eol.len().saturating_sub(1);
            let length = text.len() + text.lines_len().saturating_sub(1) * extra;
            (state.cursor() + row * extra, length.saturating_sub(1))
        } else {
            (row + 1, text.lines_len())
        }
    }

    pub fn jump_mode(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) {
        if key != "g" {
            self.workspace.goto_offset = key == "o";
        }
        self.fields[0].update(cx, |i, cx| {
            i.focus(w, cx);
            i.select_all(w, cx);
        });
        cx.notify();
    }

    pub fn jump(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Ok(target) = self.field(0, cx).trim().parse::<usize>() else {
            self.jump_mode("g", w, cx);
            return;
        };
        let input = self.input();
        let text = input.read(cx).text();
        let index = if self.workspace.goto_offset {
            byte_target(text, target, self.doc().format.eol.len().saturating_sub(1))
        } else {
            text.line_start_offset(target.saturating_sub(1).min(text.lines_len().saturating_sub(1)))
        };
        self.dialog.clear();
        self.highlight(index..index, cx);
        self.focus(w, cx);
        cx.notify();
    }
}
