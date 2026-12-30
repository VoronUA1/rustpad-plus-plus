use super::*;
use crate::foundation::catalog::Menu;
use gpui_kit::component::{input::Input, tooltip::Tooltip};

impl Pad {
    fn outline_row(&self, i: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let row = &self.outline.rows[i];
        let theme = if self.dark { "dark" } else { "light" };
        let kind = if row.branch { "node" } else { "leaf" };
        let image = img(SharedString::from(format!("{theme}/outline_{kind}.ico"))).size(px(16.));
        let arrow = if !row.branch {
            ""
        } else if row.open {
            "▾"
        } else {
            "▸"
        };
        let hover = self.hover();
        let selected = i == self.outline.selected();
        div()
            .id(("outline-item", i))
            .h(px(22.))
            .w_full()
            .flex()
            .items_center()
            .pl(px(row.depth as f32 * 15.))
            .when(selected, |d| d.bg(self.color(0xcce8ff, 0x264f78)))
            .when(!selected, |d| d.hover(move |s| s.bg(hover)))
            .child(div().id(("outline-expand", i)).w(px(16.)).text_center().child(arrow).on_mouse_down(
                MouseButton::Left,
                cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                    cx.stop_propagation();
                    pad.outline.tree.focus(w, cx);
                    pad.outline.select(i);
                    if !arrow.is_empty() && e.click_count == 1 {
                        pad.dispatch("OUTLINE_OPEN", w, cx);
                    }
                    cx.notify();
                }),
            ))
            .child(div().w(px(22.)).child(image))
            .child(div().flex_1().truncate().child(row.name.clone()))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                    pad.outline.tree.focus(w, cx);
                    pad.outline.select(i);
                    if e.click_count == 2 {
                        pad.dispatch("OUTLINE_OPEN", w, cx);
                    }
                    cx.notify();
                }),
            )
    }

    pub(super) fn outline_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut bar = div().flex().items_center().bg(self.bg()).h(px(28.)).px(px(3.)).child(
            div()
                .flex_1()
                .min_w_0()
                .h(px(24.))
                .bg(self.paper())
                .child(Input::new(&self.outline.field).xsmall().rounded(px(1.)).size_full()),
        );
        for (id, label, symbol) in [
            ("OUTLINE_SORT", "Sort", "A↓"),
            ("OUTLINE_RELOAD", "Reload", "↻"),
            ("OUTLINE_SETTINGS", "Preferences", "⚙"),
        ] {
            let hover = self.hover();
            let title = self.settings.tr(label).to_owned();
            bar = bar.child(
                div()
                    .id(id)
                    .w(px(26.))
                    .text_center()
                    .hover(move |s| s.bg(hover))
                    .child(symbol)
                    .when(id == "OUTLINE_SORT" && self.outline.sorted(), |d| d.bg(hover))
                    .tooltip(move |w, cx| Tooltip::new(title.clone()).build(w, cx))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                            if id == "OUTLINE_SETTINGS" {
                                let item = Menu::command(
                                    pad.settings.tr("Sort functions (A to Z) by default"),
                                    "OUTLINE_DEFAULT",
                                );
                                pad.menu = Popup::new(None, vec![item], e.position.x.into(), e.position.y.into());
                                cx.notify();
                            } else {
                                pad.dispatch(id, w, cx);
                            }
                        }),
                    ),
            );
        }
        let list = uniform_list(
            "outline-items",
            self.outline.rows.len(),
            cx.processor(|pad, rows: std::ops::Range<usize>, _, cx| {
                rows.map(|i| pad.outline_row(i, cx).into_any_element()).collect()
            }),
        )
        .track_scroll(&self.outline.scroll)
        .flex_1();
        div().id("outline").flex().flex_col().flex_1().track_focus(&self.outline.tree).child(bar).child(list)
    }
}
