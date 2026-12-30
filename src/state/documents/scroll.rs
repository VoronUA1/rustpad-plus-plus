use super::*;

#[derive(Default, Clone, Copy)]
struct Position {
    column: f64,
    line: f64,
}

#[derive(Default)]
pub struct ScrollSync {
    gap: Position,
    last: [Option<(EntityId, Point<Pixels>)>; 2],
}

impl Pad {
    fn column_width(&self, right: bool, cx: &App) -> f64 {
        let size = (i32::from(self.settings.font_size()) + self.zoom(right)).clamp(6, 96) as f32;
        let system = cx.text_system();
        let face = system.resolve_font(&font(self.settings.font_family().to_owned()));
        f64::from(f32::from(system.layout_width(face, px(size), 'P')).max(1.))
    }

    fn scroll_position(&self, right: bool, cx: &App) -> Position {
        let Some(doc) = self.visible_doc(right) else { return Position::default() };
        let input = doc.editor_in(right).read(cx);
        Position {
            column: f64::from(f32::from(input.scroll_offset().x)) / self.column_width(right, cx),
            line: input.scroll_y_f64() / line_height(input),
        }
    }

    pub fn toggle_scroll_sync(&mut self, vertical: bool, cx: &App) {
        if self.workspace.second.is_none() {
            return;
        }
        let main = self.scroll_position(false, cx);
        let sub = self.scroll_position(true, cx);
        let last = [false, true].map(|right| {
            let input = self.visible_doc(right)?.editor_in(right);
            Some((input.entity_id(), input.read(cx).scroll_offset()))
        });
        let ws = &mut self.workspace;
        ws.scroll_sync.last = last;
        if vertical {
            ws.sync_v = !ws.sync_v;
            ws.scroll_sync.gap.line = main.line - sub.line;
        } else {
            ws.sync_h = !ws.sync_h;
            ws.scroll_sync.gap.column = main.column - sub.column;
        }
    }

    pub fn sync_visible_scroll(&mut self, cx: &mut Context<Self>) {
        let ws = &self.workspace;
        if !(ws.sync_h || ws.sync_v) || ws.second.is_none() {
            return;
        }
        for side in [ws.right_active, !ws.right_active] {
            if let Some(doc) = self.visible_doc(side) {
                let editor = doc.editor_in(side);
                let current = (editor.entity_id(), editor.read(cx).scroll_offset());
                if ws.scroll_sync.last[usize::from(side)] != Some(current) {
                    self.workspace.scroll_sync.last[usize::from(side)] = Some(current);
                    self.sync_scroll(side, cx);
                    return;
                }
            }
        }
    }

    fn sync_scroll(&mut self, right: bool, cx: &mut Context<Self>) {
        let Some(other) = self.visible_doc(!right).map(|d| d.editor_in(!right).clone()) else { return };
        let state = other.read(cx);
        let mut next = state.scroll_offset();
        let position = self.scroll_position(right, cx);
        let gap = self.workspace.scroll_sync.gap;
        let sign = if right { 1. } else { -1. };
        if self.workspace.sync_h {
            next.x = px(((position.column + sign * gap.column) * self.column_width(!right, cx)).min(0.) as f32);
        }
        let mut y = state.scroll_y_f64();
        if self.workspace.sync_v {
            let max =
                (state.content_height_f64() - f64::from(f32::from(state.input_bounds().size.height))).max(0.);
            y = ((position.line + sign * gap.line) * line_height(state)).clamp(-max, 0.);
            next.y = px(y as f32);
        }
        if next == state.scroll_offset() {
            return;
        }
        self.workspace.scroll_sync.last[usize::from(!right)] = Some((other.entity_id(), next));
        other.update(cx, |editor, cx| {
            if self.workspace.sync_h {
                editor.set_scroll_offset(next, cx);
            }
            if self.workspace.sync_v {
                editor.set_scroll_y_f64(y, cx);
            }
        });
    }
}

fn line_height(editor: &EditorState) -> f64 {
    f64::from(f32::from(editor.line_height().unwrap_or(px(18.))).max(1.))
}
