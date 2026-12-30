use super::*;
use crate::{editor::run::VARIABLES, state::run::List};
use gpui_kit::component::input::Input;

impl Pad {
    fn run_row(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let r = &self.workspace.run;
        let hover = self.hover();
        let mut row = div()
            .id(("run-entry", index))
            .flex()
            .h(px(24.))
            .items_center()
            .px(px(7.))
            .w_full()
            .when(r.selected == index, |d| d.bg(self.color(0xcce8ff, 0x264f78)))
            .hover(move |s| s.bg(hover))
            .on_click(cx.listener(move |pad, _, w, cx| pad.run_choose(index, w, cx)));
        if r.list == List::Variables {
            if let Some(&(key, description)) = VARIABLES.get(index) {
                row = row
                    .child(div().w(px(204.)).child(key))
                    .child(div().flex_1().truncate().child(self.settings.tr(description)));
            }
        } else if let Some(value) = r.history.get(index) {
            row = row.truncate().child(value.clone())
        }
        row.into_any_element()
    }
    pub(super) fn run_view(&self, cx: &mut Context<Self>) -> Div {
        let r = &self.workspace.run;
        let hover = self.hover();
        let mut controls =
            div().flex().items_center().h(px(27.)).child(
                div().flex_1().bg(self.paper()).child(Input::new(&self.fields[0]).rounded(px(1.)).h(px(27.))),
            );
        for (id, symbol) in [("history", "▾"), ("browse", "..."), ("variables", "+")] {
            controls = controls.child(
                div()
                    .id(id)
                    .text_center()
                    .border_1()
                    .border_color(self.edge())
                    .w(px(29.))
                    .h(px(27.))
                    .when(id != "history", |d| d.ml(px(4.)))
                    .hover(move |s| s.bg(hover))
                    .child(symbol)
                    .on_click(cx.listener(move |pad, _, w, cx| pad.run_action(id, w, cx))),
            );
        }
        let mut group = div()
            .border_1()
            .border_color(self.edge())
            .px(px(11.))
            .pb(px(14.))
            .child(div().text_center().my(px(7.)).child(self.settings.tr("The Program to Run")))
            .child(controls);
        let count = match r.list {
            List::Variables => VARIABLES.len(),
            List::History => r.history.len(),
            List::Closed => 0,
        };
        if count > 0 {
            group = group.child(
                uniform_list(
                    "run-options",
                    count,
                    cx.processor(|pad, rows: std::ops::Range<usize>, _, cx| {
                        rows.map(|i| pad.run_row(i, cx)).collect()
                    }),
                )
                .track_scroll(&r.scroll)
                .h(px(24. * count.min(11) as f32))
                .w_full()
                .bg(self.paper())
                .border_1()
                .border_color(self.edge()),
            );
        }
        div()
            .flex()
            .flex_col()
            .p(px(12.))
            .gap(px(10.))
            .text_size(px(13.))
            .child(group)
            .when(!self.message.is_empty(), |d| {
                d.child(div().text_color(self.color(0x9f1616, 0xff9a9a)).child(self.message.clone()))
            })
            .child(
                div()
                    .flex()
                    .justify_center()
                    .gap(px(7.))
                    .child(self.button(("ok", "Run"), cx))
                    .child(self.button(("save", "Save..."), cx))
                    .child(self.button(("cancel", "Cancel"), cx)),
            )
    }
}
