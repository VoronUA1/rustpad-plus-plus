mod input;
mod paint;

use super::*;
use crate::foundation::appearance::PRESETS;
use gpui_kit::component::input::{EditorState, FoldRange, RopeExt};

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Simple,
    Arrow,
    Circle,
    Box,
}

#[derive(Clone, Copy)]
pub(super) struct Widths {
    numbers: Pixels,
    symbols: Pixels,
    changes: Pixels,
    pub(super) folds: Pixels,
    native: Pixels,
}

impl Widths {
    pub(super) fn gap(self) -> Pixels {
        self.numbers + self.symbols + self.changes + self.folds + px(2.) - self.native
    }
}

struct Gutter {
    width: Widths,
    family: String,
    size: Pixels,
    style: Style,
    paper: Hsla,
    ink: Hsla,
    folder: Hsla,
    active: Hsla,
    background: Hsla,
    history: Hsla,
    bookmark: Hsla,
    bookmarks: Vec<usize>,
    hidden: Vec<FoldRange>,
}

#[derive(Clone, Copy)]
struct Row {
    line: usize,
    y: Pixels,
    bottom: Pixels,
}

impl Pad {
    pub(super) fn gutter_widths(&self, doc: &Document, right: bool, cx: &App) -> Widths {
        let s = &self.settings;
        let editor = doc.editor_in(right).read(cx);
        let large = s.large(editor.text().len());
        let folding = !large && !s.enabled("RADIO_FOLDMARGENONE");
        let fold_lane = folding
            && !matches!(
                doc.language.as_str(),
                "ASCII" | "BATCH" | "TEXT" | "MAKEFILE" | "HASKELL" | "SMALLTALK" | "KIX" | "ADA"
            );
        let numbers = if s.numbers {
            let (family, size) = self.document_font(doc, right);
            let (value, min) = if s.enabled("RADIO_CONSTANT") {
                (editor.text().lines_len(), 4)
            } else {
                (editor.visible_row_range().map_or(1, |range| range.end), 3)
            };
            let digits = (value.max(1).ilog10() as usize + 1).max(min);
            let system = cx.text_system();
            let font = system.resolve_font(&font(family.to_owned()));
            system.layout_width(font, px(size), '8') * digits + px(8.)
        } else {
            px(0.)
        };
        Widths {
            numbers,
            symbols: px(if s.enabled("CHECK_BOOKMARKMARGE") { 16. } else { 0. }),
            changes: px(if s.enabled("CHECK_CHANGHISTORYMARGIN") { 9. } else { 0. }),
            folds: px(if fold_lane { 14. } else { 0. }),
            native: px(if folding { 22. } else { 4. }),
        }
    }

    pub(super) fn gutter_layer(
        &self,
        doc: &Document,
        right: bool,
        width: Widths,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let input = doc.editor_in(right).clone();
        let s = &self.settings;
        let color = |key: &str, default: Hsla| s.color(key).map_or(default, |v| rgb(v).into());
        let widget = |name: &str, background: bool, default: Hsla| {
            PRESETS
                .get(&s.preset)
                .and_then(|p| p.widgets.iter().find(|r| r.0 == name))
                .map_or(default, |r| color(if background { &r.2 } else { &r.1 }, default))
        };
        let paper = color("gutter", self.color(0xe4e4e4, 0x252526));
        let (family, size) = self.document_font(doc, right);
        let layer = Gutter {
            width,
            family: family.to_owned(),
            size: px(size),
            style: if s.enabled("RADIO_SIMPLE") {
                Style::Simple
            } else if s.enabled("RADIO_ARROW") {
                Style::Arrow
            } else if s.enabled("RADIO_CIRCLE") {
                Style::Circle
            } else {
                Style::Box
            },
            paper,
            ink: color("numbers", self.color(0x808080, 0x999999)),
            folder: color("fold", self.color(0x808080, 0x999999)),
            active: color("fold_active", self.color(0xcd0000, 0xff7070)),
            background: color("fold_margin", paper),
            history: widget("Change History margin", true, paper),
            bookmark: widget("Bookmark margin", false, rgb(0x426be5).into()),
            bookmarks: doc.bookmarks.get_ranges(cx).iter().map(|r| r.start).collect(),
            hidden: doc.hidden.clone(),
        };
        let weak = cx.weak_entity();
        canvas(
            |_, _, _| (),
            move |_, _, w, cx| {
                let editor = input.read(cx);
                let Some(height) = editor.line_height() else { return };
                let Some(visible) = editor.visible_row_range() else { return };
                let text = editor.text();
                let mut area = editor.input_bounds();
                area.size.width = editor.text_origin_offset().unwrap_or_default().min(area.size.width);
                let rows: Vec<_> = visible
                    .take_while(|r| *r < text.lines_len())
                    .filter_map(|line| {
                        if editor.display_map().is_buffer_line_hidden(line) {
                            return None;
                        }
                        let start = text.line_start_offset(line);
                        let end = text.line_end_offset(line);
                        let y = editor.range_to_bounds(&(start..start))?.top();
                        let bottom = editor.range_to_bounds(&(end..end)).map_or(y + height, |b| b.bottom());
                        Some(Row { line, y, bottom })
                    })
                    .collect();
                w.with_content_mask(Some(ContentMask { bounds: area }), |w| {
                    layer.paint(editor, area, &rows, height, w)
                });
                w.with_content_mask(Some(ContentMask { bounds: area }), |w| {
                    layer.numbers(area, &rows, height, w, cx)
                });
                input::listen(weak, input, right, width, area, rows, w);
            },
        )
        .absolute()
        .inset_0()
    }
}
