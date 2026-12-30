use super::*;
use crate::{
    editor::changes::{Kind, Mark},
    foundation::appearance::PRESETS,
};
use gpui_kit::component::input::{EditorState, RopeExt};
use std::sync::Arc;

struct Layer {
    marks: Arc<Vec<Mark>>,
    colors: [(Hsla, Hsla); 4],
    margin: bool,
    folds: Pixels,
    indicators: bool,
}

impl Pad {
    pub(super) fn change_layer(
        &self,
        doc: &Document,
        input: Entity<EditorState>,
        folds: Pixels,
    ) -> impl IntoElement {
        let settings = &self.settings;
        let style = |name: &str, default: u32| {
            let pair =
                PRESETS.get(&settings.preset).and_then(|preset| preset.widgets.iter().find(|r| r.0 == name));
            let fg = pair.and_then(|p| settings.color(&p.1)).unwrap_or(default);
            let bg = pair.and_then(|p| settings.color(&p.2)).unwrap_or(fg);
            (rgb(fg).into(), rgb(bg).into())
        };
        let layer = Layer {
            folds,
            marks: doc.changes.marks(),
            colors: [
                style("Change History saved", 0x00a000),
                style("Change History revert origin", 0x008b8b),
                style("Change History revert modified", 0x9acd32),
                style("Change History modified", 0xff8000),
            ],
            margin: settings.enabled("CHECK_CHANGHISTORYMARGIN"),
            indicators: settings.enabled("CHECK_CHANGHISTORYINDICATOR"),
        };
        canvas(|_, _, _| (), move |_, _, w, cx| layer.paint(input.read(cx), w)).absolute().inset_0()
    }
}

impl Layer {
    fn paint(&self, editor: &EditorState, w: &mut Window) {
        if self.marks.is_empty() {
            return;
        }
        let Some(rows) = editor.visible_row_range() else { return };
        let Some(height) = editor.line_height() else { return };
        let area = editor.input_bounds();
        let left = area.left() + editor.text_origin_offset().unwrap_or_default();
        let text = editor.text();
        w.with_content_mask(Some(ContentMask { bounds: area }), |w| {
            for row in rows.take_while(|r| *r < text.lines_len()) {
                if editor.display_map().is_buffer_line_hidden(row) {
                    continue;
                }
                let start = text.line_start_offset(row);
                let end = text.line_end_offset(row);
                let first = self
                    .marks
                    .partition_point(|m| m.range.end < start || (m.range.end == start && !m.range.is_empty()));
                let mut strongest: Option<Kind> = None;
                for mark in self.marks[first..].iter().take_while(|m| m.range.start <= end) {
                    strongest = strongest.max(Some(mark.kind));
                    if self.indicators {
                        let a = mark.range.start.max(start);
                        let b = mark.range.end.min(end);
                        let Some(from) = editor.range_to_bounds(&(a..a)) else { continue };
                        let Some(to) = editor.range_to_bounds(&(b..b)) else { continue };
                        let color = self.colors[mark.kind as usize].0;
                        let mut y = from.top().max(area.top() - height);
                        while y <= to.top() && y < area.bottom() {
                            let x = if y == from.top() { from.left().max(left) } else { left };
                            let right = if y + height > to.top() { to.left() } else { area.right() };
                            if a == b && from.left() >= left {
                                w.paint_quad(fill(
                                    Bounds::new(point(x, y + height - px(4.)), size(px(3.), px(4.))),
                                    color,
                                ));
                            } else if right > x {
                                w.paint_quad(fill(
                                    Bounds::new(point(x, y + height - px(2.)), size(right - x, px(2.))),
                                    color,
                                ));
                            }
                            y += height;
                        }
                    }
                }
                if self.margin
                    && let Some(kind) = strongest
                    && let Some(a) = editor.range_to_bounds(&(start..start))
                {
                    let bottom = editor.range_to_bounds(&(end..end)).map_or(a.bottom(), |b| b.bottom());
                    let bounds =
                        Bounds::new(point(left - self.folds - px(9.), a.top()), size(px(5.), bottom - a.top()));
                    w.paint_quad(fill(bounds, self.colors[kind as usize].1));
                }
            }
        })
    }
}
