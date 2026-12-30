use super::*;
use crate::{editor::symbols::Symbols, foundation::appearance::PRESETS};
use gpui_kit::component::input::{DisplayPoint, EditorState, Rope, RopeExt};
use std::ops::Range;

pub(crate) fn clip_line(
    text: &Rope,
    range: Range<usize>,
    area: Bounds<Pixels>,
    height: Pixels,
    pos: impl Fn(usize) -> Option<Point<Pixels>>,
) -> Range<usize> {
    if range.len() <= 4096 {
        return range;
    }
    let Some(first) = pos(range.start) else { return range.start..range.start };
    let Some(last) = pos(range.end) else { return range.start..range.start };
    let single = first.y == last.y;
    let before = |p: Point<Pixels>, left: bool| {
        if single {
            p.x < if left { area.left() } else { area.right() }
        } else {
            p.y < if left { area.top() - height } else { area.bottom() + height }
        }
    };
    let edge = |left: bool| {
        if !before(first, left) {
            return range.start;
        }
        if before(last, left) {
            return range.end;
        }
        let (mut lo, mut hi) = (range.start, range.end);
        while hi - lo > 4 {
            let mut mid = lo + (hi - lo) / 2;
            while !text.is_char_boundary(mid) {
                mid -= 1
            }
            let Some(point) = pos(mid) else { break };
            if before(point, left) { lo = mid } else { hi = mid }
        }
        if left { lo } else { hi }
    };
    edge(true)..edge(false)
}

struct Layer {
    options: Symbols,
    eol: &'static str,
    ink: Hsla,
    paper: Hsla,
    eol_color: Hsla,
    npc_color: Hsla,
}

impl Pad {
    pub(super) fn symbol_layer(&self, editor: Entity<EditorState>, eol: &'static str) -> impl IntoElement {
        let s = &self.settings;
        let ink = s.color("foreground").map_or(self.ink(), |v| rgb(v).into());
        let paper = s.color("background").map_or(self.paper(), |v| rgb(v).into());
        let color = |name: &str| {
            PRESETS
                .get(&s.preset)
                .and_then(|preset| preset.widgets.iter().find(|r| r.0 == name))
                .and_then(|row| s.color(&row.1))
                .map_or(ink, |v| rgb(v).into())
        };
        let layer = Layer {
            options: Symbols::from(s),
            eol,
            ink,
            paper,
            eol_color: color("EOL custom color"),
            npc_color: color("Non-printing characters custom color"),
        };
        canvas(
            |_, _, _| (),
            move |_, _, w, cx| {
                let input = editor.read(cx);
                let mut area = input.input_bounds();
                let gutter = input.text_origin_offset().unwrap_or_default().min(area.size.width);
                area.origin.x += gutter;
                area.size.width -= gutter;
                w.with_content_mask(Some(ContentMask { bounds: area }), |w| layer.paint(&editor, area, w, cx));
            },
        )
        .absolute()
        .inset_0()
    }
}

struct Symbol {
    at: Point<Pixels>,
    label: SharedString,
    color: Hsla,
    boxed: bool,
}

impl Layer {
    fn draw(&self, mark: Symbol, height: Pixels, w: &mut Window, cx: &mut App) -> Pixels {
        let color = if mark.boxed { self.paper } else { mark.color };
        let run = TextRun {
            len: mark.label.len(),
            font: w.text_style().font(),
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line = w.text_system().shape_line(mark.label, height * 0.63, &[run], None);
        let width = line.width + px(3.);
        if mark.boxed {
            let bounds = Bounds::new(mark.at + point(px(0.), height * 0.08), size(width, height * 0.84));
            w.paint_quad(quad(bounds, px(2.), mark.color, 0., transparent_black(), BorderStyle::Solid));
        }
        let _ = line.paint(mark.at + point(px(1.5), px(0.)), height, TextAlign::Left, None, w, cx);
        width + px(1.)
    }

    fn paint(&self, editor: &Entity<EditorState>, area: Bounds<Pixels>, w: &mut Window, cx: &mut App) {
        let input = editor.read(cx);
        let Some(rows) = input.visible_row_range() else { return };
        let Some(height) = input.line_height() else { return };
        let text = input.text();
        let mut marks = Vec::new();
        let mut ticks = Vec::new();
        for row in rows.take_while(|r| *r < text.lines_len()) {
            let start = text.line_start_offset(row);
            let end = text.line_end_offset(row);
            let pos = |offset| input.range_to_bounds(&(offset..offset)).map(|b| b.origin);
            let visible = clip_line(text, start..end, area, height, pos);
            if self.options.wraps
                && let Some(range) = input.display_map().buffer_line_to_display_row_range(row)
            {
                let lower = input
                    .display_map()
                    .buffer_pos_to_display_pos(gpui_kit::component::input::BufferPoint::new(
                        row,
                        visible.start - start,
                    ))
                    .row;
                let upper = input
                    .display_map()
                    .buffer_pos_to_display_pos(gpui_kit::component::input::BufferPoint::new(
                        row,
                        visible.end - start,
                    ))
                    .row;
                for index in (range.start + 1).max(lower)..range.end.min(upper + 2) {
                    let col = input.display_map().display_pos_to_buffer_pos(DisplayPoint::new(index, 0)).col;
                    if let Some(point) = pos(start + col) {
                        let at = gpui_kit::point(area.right() - height, point.y - height);
                        marks.push(Symbol { at, label: "↵".into(), color: self.ink, boxed: false });
                    }
                }
            }
            let mut tail = None;
            if self.options.eol
                && end < text.len()
                && let Some(origin) = pos(end)
            {
                tail = Some(origin);
                let color = if self.options.custom_eol { self.eol_color } else { self.ink };
                for ch in self.eol.chars() {
                    marks.push(Symbol {
                        at: origin,
                        label: if ch == '\r' { "CR".into() } else { "LF".into() },
                        color,
                        boxed: !self.options.plain,
                    });
                }
            }
            if !self.options.invisible && !self.options.controls {
                continue;
            }
            let base = visible.start;
            let limit = marks.len() + (f32::from(area.size.width) / 3.).ceil() as usize;
            for (index, ch) in text.slice(visible).char_indices() {
                if marks.len() >= limit {
                    break;
                }
                if (' '..='~').contains(&ch) || ch == '\t' {
                    continue;
                }
                let Some((name, custom)) = self.options.label(ch) else { continue };
                let Some(origin) = pos(base + index) else { continue };
                if !area.contains(&origin) {
                    continue;
                }
                let color = if custom { self.npc_color } else { self.ink };
                let at = *tail.get_or_insert_with(|| pos(end).unwrap_or(origin));
                if origin != at {
                    ticks.push((origin, color));
                }
                marks.push(Symbol { at, label: name.into(), color, boxed: true });
            }
        }
        for (origin, color) in ticks {
            w.paint_quad(fill(Bounds::new(origin + point(px(0.), height - px(2.)), size(px(4.), px(2.))), color));
        }
        let mut next = None;
        for mut mark in marks {
            if let Some((y, x)) = next
                && y == mark.at.y
            {
                mark.at.x = mark.at.x.max(x)
            }
            if mark.at.x >= area.right() {
                continue;
            }
            mark.at.x += px(1.);
            let at = mark.at;
            let width = self.draw(mark, height, w, cx);
            next = Some((at.y, at.x + width));
        }
    }
}
