use super::*;
use crate::{editor::search::Hit, foundation::platform, state::finder::Batch};

impl Pad {
    pub(crate) fn result_label(&self, batch: &Batch, item: Option<&crate::state::finder::Row>) -> String {
        let finder = &batch.finder;
        if let Some(row) = item {
            let hit = &batch.results[row.hits.start];
            if !row.header {
                return format!("\t{} {}: {}", self.settings.tr("Line"), hit.row + 1, hit.preview);
            }
            let count = if row.hits.len() == 1 {
                self.settings.tr("1 hit").to_owned()
            } else {
                self.settings.tr("{hits} hits").replace("{hits}", &row.hits.len().to_string())
            };
            return format!("  {} ({count})", platform::display(&hit.path));
        }
        let count = batch.results.len();
        let files = finder.file_count();
        let pattern = match (count, files) {
            (1, 1) => "1 hit in 1 file of {total} searched",
            (_, 1) => "{hits} hits in 1 file of {total} searched",
            _ => "{hits} hits in {files} files of {total} searched",
        };
        let counts = self
            .settings
            .tr(pattern)
            .replace("{hits}", &count.to_string())
            .replace("{files}", &files.to_string())
            .replace("{total}", &finder.searched.to_string());
        format!("{} \"{}\" ({counts})", self.settings.tr("Search"), finder.query)
    }

    fn result_text(&self, hits: &[Hit]) -> StyledText {
        let line = &hits[0];
        let style = HighlightStyle {
            background_color: Some(self.color(0xffb6b6, 0x853742)),
            color: Some(self.color(0x640000, 0xffeeee)),
            font_weight: Some(FontWeight::BOLD),
            ..Default::default()
        };
        let marks = hits.iter().filter_map(|hit| {
            let start = hit.range.start - line.preview_start;
            let end = (hit.range.end - line.preview_start).min(line.preview.len());
            (start < end).then_some((start..end, style))
        });
        StyledText::new(line.preview.to_string()).with_highlights(marks)
    }

    fn result_row(&self, row: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let log = &self.workspace.history;
        let batch = &log.entries[log.index(row)];
        let item = batch.row(row);
        let selected = log.selection().contains(&row);
        let header = item.is_none_or(|i| i.header);
        let hover = self.hover();
        let active = self.color(0xcce8ff, 0x294664);
        let base = div()
            .id(("result", row))
            .min_h(px(21.))
            .w_full()
            .flex()
            .items_start()
            .line_height(px(21.))
            .when(self.workspace.wrapped_results.is_none(), |d| d.h(px(21.)).truncate())
            .hover(move |s| s.bg(hover))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                    if !pad.workspace.history.selection().contains(&row) {
                        pad.select_result(row, false, w, cx);
                    } else {
                        pad.result_focus.focus(w, cx);
                    }
                    pad.result_menu(e.position, cx);
                }),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                    pad.select_result(row, e.modifiers.shift, w, cx);
                    if !e.modifiers.shift && ((header && e.click_count == 1) || (!header && e.click_count == 2)) {
                        pad.activate_result(w, cx);
                    }
                }),
            );
        if let Some(line) = item
            && !line.header
        {
            let hits = &batch.results[line.hits.clone()];
            base.pl(px(40.))
                .bg(if selected { active } else { self.paper() })
                .child(
                    div().flex_shrink_0().pr(px(10.)).text_color(self.color(0x005ca8, 0x81bcff)).child(format!(
                        "{} {}:",
                        self.settings.tr("Line"),
                        hits[0].row + 1
                    )),
                )
                .child(div().flex_1().min_w_0().child(self.result_text(hits)))
        } else {
            let (folded, indent, bg, fg) = if let Some(file) = item {
                (
                    batch.finder.folded(file.hits.start),
                    19.,
                    self.color(0xd5f2d5, 0x274331),
                    self.color(0x006400, 0xaff5ba),
                )
            } else {
                (batch.finder.collapsed, 5., self.color(0xd6e7fa, 0x233c57), self.color(0x003d83, 0xaacfff))
            };
            let marker = if folded { "⊞" } else { "⊟" };
            base.pl(px(indent))
                .bg(if selected { active } else { bg })
                .text_color(fg)
                .font_weight(FontWeight::BOLD)
                .child(format!("{marker} {}", self.result_label(batch, item)))
        }
    }

    fn result_tabs(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let tabs = &self.workspace.result_tabs;
        let mut bar = div().id("result-tabs").flex().h(px(23.)).flex_shrink_0().overflow_x_scroll();
        for tab in 0..=tabs.others.len() {
            let name = self.settings.tr("Search results");
            let title = if tab == 0 { name.to_owned() } else { format!("{name} {tab}") };
            bar = bar.child(
                div()
                    .id(("result-tab", tab))
                    .flex_shrink_0()
                    .px(px(9.))
                    .border_1()
                    .border_color(self.edge())
                    .bg(if tab == tabs.current { self.paper() } else { self.bg() })
                    .child(title)
                    .on_click(cx.listener(move |pad, _, w, cx| {
                        pad.switch_results(tab, cx);
                        pad.result_focus.focus(w, cx);
                    })),
            );
        }
        bar
    }

    pub fn results(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let list = if let Some(state) = &self.workspace.wrapped_results {
            if state.item_count() != self.workspace.history.len {
                state.reset(self.workspace.history.len);
            }
            list(state.clone(), cx.processor(|pad, row, _, cx| pad.result_row(row, cx).into_any_element()))
                .flex_1()
                .bg(self.paper())
                .font_family(self.settings.font.clone())
                .into_any_element()
        } else {
            uniform_list(
                "results",
                self.workspace.history.len,
                cx.processor(|pad, rows: std::ops::Range<usize>, _, cx| {
                    rows.map(|row| pad.result_row(row, cx).into_any_element()).collect()
                }),
            )
            .track_scroll(&self.workspace.result_scroll)
            .flex_1()
            .bg(self.paper())
            .font_family(self.settings.font.clone())
            .into_any_element()
        };
        div()
            .id("result-panel")
            .track_focus(&self.result_focus)
            .flex()
            .flex_col()
            .h(px(180.))
            .child(self.panel_header(self.settings.tr("Search results").to_owned(), true, cx))
            .child(list)
            .when(!self.workspace.result_tabs.others.is_empty(), |d| d.child(self.result_tabs(cx)))
    }
}
