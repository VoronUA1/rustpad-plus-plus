use super::*;
impl Pad {
    pub(super) fn preference_button(
        &self,
        body: Div,
        id: &'static str,
        index: usize,
        label: String,
        cx: &mut Context<Self>,
    ) -> Div {
        let hover = self.hover();
        let active = self.association_active(id, cx)
            || id == "SAVECLOSE_BUTTON" && self.style_changed(cx)
            || matches!(
                id,
                "IDCANCEL"
                    | "BUTTON_ADDVAR"
                    | "BUTTON_RESTORE"
                    | "BUTTON_REMOVE"
                    | "BUTTON_NPC_NOTE"
                    | "BUTTON_NPC_LAUNCHSTYLECONF"
                    | "BUTTON_LAUNCHSTYLECONF_CRLF"
            )
            || id.ends_with("BROWSE_BUTTON") && self.option_active(id);
        body.child(
            div()
                .id(("btn", index))
                .flex()
                .size_full()
                .items_center()
                .justify_center()
                .rounded(px(3.))
                .bg(self.paper())
                .border_1()
                .border_color(self.edge())
                .child(label)
                .when(!active, |d| d.opacity(0.5))
                .when(active, |d| {
                    d.hover(move |s| s.bg(hover)).on_click(cx.listener(move |pad, _, w, cx| match id {
                        "SAVECLOSE_BUTTON" => pad.answer("ok", w, cx),
                        "IDCANCEL" => pad.cancel(w, cx),
                        "BUTTON_NPC_NOTE" => cx.open_url(concat!(
                            env!("CARGO_PKG_REPOSITORY"),
                            "/blob/master/docs/manual.md#show-symbol"
                        )),
                        "ADDFROMLANGEXT_BUTTON" | "REMOVEEXT_BUTTON" => pad.change_association(id, w, cx),
                        "BUTTON_ADDVAR" => pad.add_print_variable(w, cx),
                        "BUTTON_RESTORE" | "BUTTON_REMOVE" => pad.change_language_menu(id == "BUTTON_REMOVE", cx),
                        "BUTTON_NPC_LAUNCHSTYLECONF" | "BUTTON_LAUNCHSTYLECONF_CRLF" => {
                            pad.answer("ok", w, cx);
                            pad.open_symbol_style(id, w, cx)
                        }
                        _ => pad.browse_folder(id, w, cx),
                    }))
                }),
        )
    }
}
