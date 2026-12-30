use super::*;

impl Gutter {
    pub(super) fn numbers(
        &self,
        area: Bounds<Pixels>,
        rows: &[Row],
        height: Pixels,
        w: &mut Window,
        cx: &mut App,
    ) {
        let symbol = area.left() + self.width.numbers;
        for &row in rows {
            let line = row.line;
            if self.width.numbers > px(0.) {
                let label: SharedString = (line + 1).to_string().into();
                let run = TextRun {
                    len: label.len(),
                    font: font(self.family.clone()),
                    color: self.ink,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let number = w.text_system().shape_line(label, self.size, &[run], None);
                let _ = number.paint(
                    point(symbol - px(4.) - number.width, row.y),
                    height,
                    TextAlign::Left,
                    None,
                    w,
                    cx,
                );
            }
        }
    }

    pub(super) fn paint(
        &self,
        editor: &EditorState,
        area: Bounds<Pixels>,
        rows: &[Row],
        height: Pixels,
        w: &mut Window,
    ) {
        let x = area.left();
        let symbol = x + self.width.numbers;
        let history = symbol + self.width.symbols;
        let folder = history + self.width.changes;
        w.paint_quad(fill(area, self.paper));
        for (x, width, color) in
            [(history, self.width.changes, self.history), (folder, self.width.folds, self.background)]
        {
            if width > px(0.) {
                w.paint_quad(fill(Bounds::new(point(x, area.top()), size(width, area.size.height)), color))
            }
        }
        let cursor = editor.cursor_position().line as usize;
        let folds = editor.fold_candidates();
        let mut next = 0;
        let mut end = 0;
        let mut active = 0;
        for &row in rows {
            let line = row.line;
            let middle = row.y + height / 2.;
            if self.width.symbols > px(0.) {
                let center = point(symbol + px(8.), middle);
                let start = editor.text().line_start_offset(line);
                let last = editor.text().line_end_offset(line);
                let index = self.bookmarks.partition_point(|p| *p < start);
                if self.bookmarks.get(index).is_some_and(|p| *p <= last) {
                    let radius = (height * 0.34).min(px(6.));
                    let bounds = Bounds::new(center - point(radius, radius), size(radius * 2., radius * 2.));
                    w.paint_quad(quad(bounds, radius, self.bookmark, px(1.), self.ink, BorderStyle::Solid));
                }
                for section in &self.hidden {
                    if (section.start_line == line || section.end_line == line)
                        && editor.display_map().is_folded_at(section.start_line)
                    {
                        arrow(w, center, self.active, if section.start_line == line { 1 } else { -1 });
                    }
                }
            }
            if self.width.folds == px(0.) {
                continue;
            }
            let mut header = false;
            let mut parent = end > line;
            while let Some(fold) = folds.get(next).filter(|r| r.start_line <= line) {
                next += 1;
                if self.hidden.contains(fold) {
                    continue;
                }
                if fold.start_line == line {
                    header = true;
                    parent = end > line;
                }
                if !editor.display_map().is_folded_at(fold.start_line) {
                    end = end.max(fold.end_line);
                    if fold.start_line <= cursor && cursor <= fold.end_line {
                        active = fold.end_line;
                    }
                }
            }
            let center = point(folder + px(7.), middle);
            let color =
                if cursor == line && header || active > 0 && active >= line { self.active } else { self.folder };
            let closed = editor.display_map().is_folded_at(line);
            let tree = matches!(self.style, Style::Box | Style::Circle);
            if tree && (parent || header && !closed || line == end && end > 0) {
                let top = if header && !parent { middle } else { row.y };
                let bottom = if line == end { middle } else { row.bottom };
                w.paint_quad(fill(Bounds::new(point(center.x, top), size(px(1.), bottom - top)), color));
                if line == end {
                    w.paint_quad(fill(Bounds::new(center, size(px(6.), px(1.))), color));
                }
            }
            if header {
                self.icon(w, center, closed, color);
            }
        }
    }

    fn icon(&self, w: &mut Window, center: Point<Pixels>, closed: bool, color: Hsla) {
        if matches!(self.style, Style::Arrow) {
            arrow(w, center, color, if closed { 0 } else { 1 });
            return;
        }
        if !matches!(self.style, Style::Simple) {
            let radius = if matches!(self.style, Style::Circle) { px(6.) } else { px(0.) };
            let bounds = Bounds::new(center - point(px(5.5), px(5.5)), size(px(11.), px(11.)));
            w.paint_quad(quad(bounds, radius, self.background, px(1.), color, BorderStyle::Solid));
        }
        w.paint_quad(fill(Bounds::new(center - point(px(3.5), px(0.5)), size(px(7.), px(1.))), color));
        if closed {
            w.paint_quad(fill(Bounds::new(center - point(px(0.5), px(3.5)), size(px(1.), px(7.))), color));
        }
    }
}

fn arrow(w: &mut Window, center: Point<Pixels>, color: Hsla, direction: i32) {
    let mut triangle = PathBuilder::fill();
    let vertex =
        |x, y| center + if direction == 0 { point(px(y), px(x)) } else { point(px(x), px(y) * direction as f32) };
    triangle.move_to(vertex(-5., -3.));
    triangle.line_to(vertex(5., -3.));
    triangle.line_to(vertex(0., 4.));
    triangle.close();
    if let Ok(path) = triangle.build() {
        w.paint_path(path, color)
    }
}
