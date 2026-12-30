use super::*;
use crate::state::character_range::Mode;
use gpui_kit::component::input::Input;

impl Pad {
    fn range_control(
        &self,
        key: &'static str,
        title: &'static str,
        checked: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let radio = key != "p";
        div()
            .id(key)
            .flex()
            .items_center()
            .gap(px(5.))
            .h(px(24.))
            .child(
                div()
                    .size(px(14.))
                    .rounded(px(if radio { 7. } else { 2. }))
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_1()
                    .border_color(self.edge())
                    .bg(self.paper())
                    .when(checked, |d| {
                        d.bg(rgb(0x0067c0))
                            .text_color(white())
                            .when(radio, |d| d.child(div().size(px(7.)).rounded_full().bg(white())))
                            .when(!radio, |d| d.child("✓"))
                    }),
            )
            .child(self.settings.tr(title))
            .on_click(cx.listener(move |pad, _, w, cx| pad.range_option(key, w, cx)))
    }

    pub(super) fn range_view(&self, cx: &mut Context<Self>) -> Div {
        let state = &self.character_range;
        let custom = state.mode == Mode::Custom;
        let field = |i: usize| {
            let input = &state.fields[i];
            div()
                .w(px(45.))
                .h(px(24.))
                .when(custom, |d| d.bg(self.paper()).child(Input::new(input).h(px(24.)).rounded(px(1.))))
                .when(!custom, |d| {
                    d.border_1()
                        .border_color(self.edge())
                        .opacity(0.55)
                        .text_center()
                        .child(input.read(cx).value())
                })
        };
        let [start, end] = [0, 1].map(field);
        let options = div()
            .flex()
            .flex_col()
            .flex_1()
            .gap(px(5.))
            .child(self.range_control("n", "Non-ASCII characters (128–255)", state.mode == Mode::NonAscii, cx))
            .child(self.range_control("a", "ASCII characters (0–127)", state.mode == Mode::Ascii, cx))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .child(self.range_control("r", "Custom range (0–255)", custom, cx))
                    .child(start)
                    .child("–")
                    .child(end),
            );
        let buttons = div()
            .flex()
            .flex_col()
            .w(px(120.))
            .gap(px(7.))
            .child(self.button(("ok", "Find"), cx))
            .child(self.button(("cancel", "Close"), cx));
        let direction = div()
            .flex()
            .flex_col()
            .border_1()
            .border_color(self.edge())
            .w(px(136.))
            .px(px(10.))
            .pb(px(4.))
            .child(div().mt(px(1.)).bg(self.bg()).child(self.settings.tr("Direction")))
            .child(self.range_control("u", "Up", state.up, cx))
            .child(self.range_control("d", "Down", !state.up, cx));
        div()
            .track_focus(&state.focus)
            .flex()
            .flex_col()
            .p(px(14.))
            .gap(px(19.))
            .text_size(px(13.))
            .child(div().flex().child(options).child(buttons))
            .child(div().flex().items_end().gap(px(12.)).child(direction).child(self.range_control(
                "p",
                "Wrap around",
                state.wrap,
                cx,
            )))
            .when(!self.message.is_empty(), |d| {
                d.child(div().text_color(self.color(0xb00020, 0xff8888)).child(self.message.clone()))
            })
    }
}
