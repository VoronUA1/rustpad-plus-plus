use super::*;
use gpui_kit::component::input::Input;

impl Pad {
    pub(super) fn jump_view(&self, cx: &mut Context<Self>) -> Div {
        let (current, limit) = self.jump_limits(cx);
        let offset = self.workspace.goto_offset;
        let row = || div().flex().items_center().gap(px(8.)).h(px(25.));
        let label = |text| div().w(px(164.)).child(self.settings.tr(text));
        let field = || div().w(px(126.)).h(px(24.));
        let mut modes = row();
        for (key, title, selected) in [("l", "Line", !offset), ("o", "Offset", offset)] {
            modes = modes.child(
                div()
                    .id(key)
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .w(px(155.))
                    .child(
                        div()
                            .size(px(14.))
                            .rounded_full()
                            .bg(self.paper())
                            .border_color(if selected { rgb(0x0067c0).into() } else { self.edge() })
                            .when(selected, gpui::Styled::border_4)
                            .when(!selected, gpui::Styled::border_1),
                    )
                    .child(self.settings.tr(title))
                    .on_click(cx.listener(move |pad, _, w, cx| pad.jump_mode(key, w, cx))),
            );
        }
        div()
            .flex()
            .flex_col()
            .text_size(px(13.))
            .px(px(14.))
            .py(px(9.))
            .gap(px(4.))
            .child(modes.mb(px(4.)))
            .child(
                row()
                    .child(label("You are here:"))
                    .child(field().px(px(4.)).border_1().border_color(self.edge()).child(current.to_string())),
            )
            .child(
                row()
                    .child(label("You want to go to:"))
                    .child(field().bg(self.paper()).child(Input::new(&self.fields[0]).h(px(24.)).rounded(px(1.))))
                    .child(div().flex_1().child(self.button(("ok", "Go"), cx))),
            )
            .child(
                row()
                    .child(label("You can't go further than:"))
                    .child(field().px(px(4.)).child(limit.to_string()))
                    .child(div().flex_1().child(self.button(("cancel", "Cancel"), cx))),
            )
    }
}
