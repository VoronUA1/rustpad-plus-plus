use super::*;
use gpui_kit::component::input::Input;

impl Pad {
    fn inc_button(&self, id: &'static str, label: &'static str, cx: &mut Context<Self>) -> impl IntoElement {
        let hover = self.hover();
        div()
            .id(id)
            .flex()
            .items_center()
            .justify_center()
            .h(px(25.))
            .w(px(27.))
            .rounded(px(2.))
            .border_1()
            .border_color(self.edge())
            .bg(self.paper())
            .hover(move |d| d.bg(hover))
            .child(label)
            .on_click(cx.listener(move |pad, _, w, cx| pad.incremental_action(id, w, cx)))
    }

    pub(super) fn incremental_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let bar = &self.incremental;
        let mut row = div()
            .id("incremental-bar")
            .flex()
            .flex_shrink_0()
            .items_center()
            .w_full()
            .h(px(36.))
            .overflow_x_scroll()
            .gap(px(5.))
            .px(px(5.))
            .text_size(px(13.))
            .bg(self.bg())
            .child(self.inc_button("INC_CLOSE", "×", cx))
            .child(self.inc_button("INC_TOP", if self.settings.enabled("INC_TOP") { "˅" } else { "˄" }, cx))
            .child(div().ml(px(15.)).child(self.settings.tr("Find:")))
            .child(
                div()
                    .w(px(285.))
                    .min_w(px(125.))
                    .h(px(25.))
                    .bg(self.paper())
                    .when(bar.missing, |d| d.border_1().border_color(rgb(0xe44646)))
                    .child(Input::new(&bar.field).xsmall().rounded(px(1.)).size_full()),
            )
            .child(self.inc_button("INC_PREV", "<", cx))
            .child(self.inc_button("INC_NEXT", ">", cx));
        for (id, label) in
            [("INC_MATCH_CASE", "Match case"), ("INC_HIGHLIGHT", "Highlight all"), ("INC_COUNT", "Count")]
        {
            let checked = self.settings.enabled(id);
            row = row.child(
                div()
                    .id(id)
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .ml(px(13.))
                    .gap(px(5.))
                    .child(
                        div()
                            .size(px(15.))
                            .rounded(px(3.))
                            .border_1()
                            .border_color(self.edge())
                            .bg(self.paper())
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(checked, |d| d.bg(rgb(0x0067c0)).text_color(white()).child("✓")),
                    )
                    .child(self.settings.tr(label))
                    .on_click(cx.listener(move |pad, _, w, cx| pad.incremental_action(id, w, cx))),
            );
        }
        row.child(
            div()
                .ml(px(8.))
                .flex_shrink_0()
                .when(bar.missing, |d| d.text_color(rgb(0xdb3131)))
                .child(bar.status.clone()),
        )
    }
}
