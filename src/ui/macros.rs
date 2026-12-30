use super::*;
use gpui_kit::component::input::Input;
impl Pad {
    pub(super) fn repeat_view(&self, cx: &mut Context<Self>) -> Div {
        let r = &self.workspace.repeat;
        let current = self.settings.tr("Current recorded macro");
        let mut body = div().flex().flex_col().p(px(12.)).gap(px(7.)).text_size(px(13.)).child(
            div()
                .border_1()
                .border_color(self.edge())
                .p(px(8.))
                .child(div().text_center().child(self.settings.tr("Macro to run")))
                .child(
                    div()
                        .id("macro-choices")
                        .flex()
                        .justify_between()
                        .bg(self.paper())
                        .border_1()
                        .border_color(self.edge())
                        .px(px(6.))
                        .child(r.selected.as_deref().unwrap_or(current).to_owned())
                        .child("▾")
                        .on_click(cx.listener(|pad, _, _, cx| {
                            let r = &mut pad.workspace.repeat;
                            r.dropdown = !r.dropdown;
                            cx.notify()
                        })),
                ),
        );
        if r.dropdown {
            let mut list = div().id("macro-options").max_h(px(120.)).overflow_y_scroll().bg(self.paper());
            for (i, name) in self.macro_choices().into_iter().enumerate() {
                let hover = self.hover();
                list = list.child(
                    div()
                        .id(("macro-option", i))
                        .px(px(6.))
                        .hover(move |s| s.bg(hover))
                        .child(name.as_deref().unwrap_or(current).to_owned())
                        .on_click(cx.listener(move |pad, _, _, cx| {
                            let r = &mut pad.workspace.repeat;
                            r.selected.clone_from(&name);
                            r.dropdown = false;
                            cx.notify();
                        })),
                );
            }
            body = body.child(list);
        }
        for (eof, label) in [(false, "Run"), (true, "Run until the end of file")] {
            let mut row = div().flex().items_center().gap(px(9.)).child(
                div()
                    .id(label)
                    .child(format!("{}  {}", if r.eof == eof { "◉" } else { "○" }, self.settings.tr(label)))
                    .on_click(cx.listener(move |pad, _, w, cx| {
                        pad.workspace.repeat.eof = eof;
                        if !eof {
                            pad.fields[0].update(cx, |input, cx| {
                                input.focus(w, cx);
                                input.select_all(w, cx)
                            })
                        }
                        cx.notify()
                    })),
            );
            if !eof {
                row = row
                    .child(div().w(px(74.)).child(Input::new(&self.fields[0]).h(px(25.)).rounded(px(1.))))
                    .child(self.settings.tr("times"))
            }
            body = body.child(row)
        }
        body.when(!self.message.is_empty(), |d| d.child(self.message.clone())).child(
            div()
                .flex()
                .justify_center()
                .gap(px(8.))
                .child(self.button(("ok", "Run"), cx))
                .child(self.button(("cancel", "Cancel"), cx)),
        )
    }
}
