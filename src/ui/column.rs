use super::*;
use crate::editor::column::Base;
use gpui_kit::component::input::Input;

fn area(x: f32, y: f32, width: f32, height: f32) -> Div {
    div().absolute().left(px(x)).top(px(y)).w(px(width)).h(px(height))
}

impl Pad {
    fn column_radio(
        &self,
        key: &'static str,
        title: &'static str,
        checked: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .id(key)
            .flex()
            .items_center()
            .gap(px(5.))
            .bg(self.bg())
            .px(px(4.))
            .h(px(22.))
            .child(
                div()
                    .size(px(14.))
                    .rounded_full()
                    .border_color(if checked { rgb(0x0067c0).into() } else { self.edge() })
                    .when(checked, gpui::Styled::border_4)
                    .when(!checked, gpui::Styled::border_1),
            )
            .child(self.settings.tr(title))
            .on_click(cx.listener(move |pad, _, w, cx| pad.column_option(key, w, cx)))
    }

    fn column_dropdown(&self, key: &'static str, label: &'static str, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id(key)
            .flex()
            .items_center()
            .justify_between()
            .size_full()
            .border_1()
            .border_color(self.edge())
            .px(px(6.))
            .bg(self.paper())
            .child(self.settings.tr(label))
            .child("⌄")
            .on_click(cx.listener(move |pad, _, w, cx| pad.column_option(key, w, cx)))
    }

    pub(super) fn column_view(&self, cx: &mut Context<Self>) -> Div {
        let state = &self.workspace.column;
        let numeric = state.numbers;
        let group = |d: Div| d.border_1().border_color(self.edge());
        let field = |i: usize, active: bool, cx: &App| {
            div()
                .size_full()
                .when(active, |d| d.bg(self.paper()).child(Input::new(&self.fields[i]).h(px(24.)).rounded(px(1.))))
                .when(!active, |d| {
                    d.border_1()
                        .border_color(self.edge())
                        .px(px(4.))
                        .truncate()
                        .child(self.fields[i].read(cx).value())
                })
        };
        let mut body = div()
            .relative()
            .h(px(if self.message.is_empty() { 406. } else { 435. }))
            .text_size(px(13.))
            .child(group(area(14., 24., 231., 85.)))
            .child(area(21., 10., 190., 22.).child(self.column_radio("t", "Text to Insert", !numeric, cx)))
            .child(area(33., 55., 190., 26.).when(numeric, |d| d.opacity(0.5)).child(field(0, !numeric, cx)))
            .child(area(264., 32., 133., 26.).child(self.button(("ok", "OK"), cx)))
            .child(area(264., 66., 133., 26.).child(self.button(("cancel", "Cancel"), cx)))
            .child(group(area(14., 145., 388., 245.)))
            .child(area(21., 131., 212., 22.).child(self.column_radio("n", "Number to Insert", numeric, cx)));
        let mut controls = div()
            .absolute()
            .inset_0()
            .child(group(area(30., 172., 354., 76.)))
            .child(area(157., 159., 97., 22.).text_center().bg(self.bg()).child(self.settings.tr("Format")));
        for (key, label, base, x, y) in [
            ("d", "Dec", Base::Decimal, 45., 184.),
            ("h", "Hex", Base::Hex, 201., 184.),
            ("o", "Oct", Base::Octal, 45., 213.),
            ("b", "Bin", Base::Binary, 201., 213.),
        ] {
            controls =
                controls.child(area(x, y, 68., 22.).child(self.column_radio(key, label, state.base == base, cx)));
        }
        controls = controls.child(
            area(282., 182., 76., 25.)
                .child(self.column_dropdown("hex", if state.upper { "A-F" } else { "a-f" }, cx))
                .when(state.base != Base::Hex, |d| d.opacity(0.5).child(div().absolute().inset_0().occlude())),
        );
        for (i, label) in ["Initial number:", "Increase by:", "Repeat:", "Leading:"].into_iter().enumerate() {
            let top = 259. + i as f32 * 32.;
            controls = controls.child(area(18., top + 2., 144., 24.).text_right().child(self.settings.tr(label)));
            controls = if i == 3 {
                controls.child(area(172., top, 183., 25.).child(self.column_dropdown(
                    "l",
                    state.leading.label(),
                    cx,
                )))
            } else {
                controls.child(area(172., top, 93., 25.).child(field(i + 1, numeric, cx)))
            };
        }
        body =
            body.child(controls.when(!numeric, |d| d.opacity(0.5).child(area(16., 154., 382., 234.).occlude())));
        if !state.dropdown.is_empty() {
            let hex = state.dropdown == "hex";
            let hover = self.hover();
            let mut menu = div()
                .absolute()
                .inset_0()
                .occlude()
                .id("close-options")
                .on_click(cx.listener(|pad, _, w, cx| pad.column_option("", w, cx)));
            let mut options = area(
                if hex { 282. } else { 172. },
                if hex { 207. } else { 281. },
                if hex { 76. } else { 183. },
                if hex { 50. } else { 74. },
            )
            .bg(self.paper())
            .shadow_md()
            .border_1()
            .border_color(self.edge())
            .occlude();
            for (index, &option) in state.choices().iter().enumerate() {
                options = options.child(
                    div()
                        .id(option)
                        .h(px(24.))
                        .px(px(5.))
                        .when(state.choice == index, |d| d.bg(hover))
                        .hover(move |s| s.bg(hover))
                        .child(self.settings.tr(option))
                        .on_click(cx.listener(move |pad, _, w, cx| {
                            cx.stop_propagation();
                            pad.column_option(option, w, cx)
                        })),
                );
            }
            menu = menu.child(options);
            body = body.child(menu);
        }
        body.when(!self.message.is_empty(), |d| {
            d.child(
                area(16., 395., 380., 28.).text_color(self.color(0xb00020, 0xff8888)).child(self.message.clone()),
            )
        })
    }
}
