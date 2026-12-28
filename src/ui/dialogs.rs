use crate::{foundation::catalog, state::Pad};
use gpui_kit::{component::input::Input, *};

type Button = (&'static str, &'static str);

impl Pad {
    pub(super) fn button(&self, (id, label): Button, cx: &mut Context<Self>) -> impl IntoElement {
        let hover = self.hover();
        div()
            .id(id)
            .flex()
            .items_center()
            .justify_center()
            .h(px(26.))
            .min_w(px(77.))
            .px(px(9.))
            .rounded(px(2.))
            .bg(self.bg())
            .border_1()
            .border_color(self.color(0xababab, 0x606060))
            .hover(move |s| s.bg(hover).border_color(rgb(0x0078d7)))
            .child(self.settings.tr(label))
            .on_click(cx.listener(move |pad, _, w, cx| pad.answer(id, w, cx)))
    }

    fn field_row(&self, label: &'static str, i: usize) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(px(9.))
            .w_full()
            .child(div().w(px(123.)).text_right().child(self.settings.tr(label)))
            .child(div().flex_1().bg(self.paper()).child(Input::new(&self.fields[i]).h(px(26.)).rounded(px(1.))))
    }

    pub fn dialog_view(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let dialog = self.dialog.as_str();
        let search = matches!(dialog, "FIND" | "REPLACE" | "FINDINFILES" | "MARK" | "FINDINCREMENT");
        let (title, fields): (&str, &[&str]) = match dialog {
            "goto" => ("Go To...", &["Line number :"]),
            "proxy" => ("Set Updater Proxy", &["Proxy URL :"]),
            "engine" => ("Search Engine", &["Search URL :"]),
            "range" => ("Find characters in range", &["From :", "To :"]),
            "column" => ("Column Editor", &["Text to insert :"]),
            "macro" => ("Save Current Recorded Macro", &["Name :"]),
            "repeat" => ("Run a Macro Multiple Times", &["Run times :"]),
            "keys" => ("Shortcut Mapper", &["Command ID :", "Shortcut :"]),
            "run" => ("Run...", &["Command :"]),
            "language" => ("User Defined Language", &["Syntax name :"]),
            "close" => ("Save", &[]),
            "update" => ("Update Rustpad++", &[]),
            "REPLACE" => ("Replace", &[]),
            "MARK" => ("Mark", &[]),
            "FINDINFILES" => ("Find in Files", &[]),
            _ if search => ("Find", &[]),
            _ if dialog.starts_with("TOOL_") => ("Generate digest", &["Text :"]),
            _ => ("Rustpad++", &[]),
        };
        let mut body = div().flex().flex_col().p(px(14.)).gap(px(9.));
        if search {
            body = div().text_size(px(12.5)).child(self.find_view(cx))
        } else {
            let text = match dialog {
                "close" => self.settings.tr("Save file \"{}\"?").replace("{}", &self.doc().name),
                "FILE_RELOAD" => "Reload from disk and discard unsaved changes?".to_string(),
                "FILE_DELETE" => format!("Move {} to the recycle bin and discard changes?", self.doc().name),
                _ => self.message.clone(),
            };
            if !text.is_empty() {
                body = body.child(div().id("dialog-content").max_h(px(250.)).overflow_y_scroll().child(text))
            }
            if dialog == "keys" {
                let mut list = div().id("commands").h(px(190.)).bg(self.paper()).overflow_y_scroll();
                for m in catalog::menus().iter().flat_map(catalog::Menu::all).filter(|m| !m.id.is_empty()) {
                    list = list.child(
                        div()
                            .id(SharedString::from(m.id.clone()))
                            .hover(|s| s.bg(rgb(0xa3c7f4)))
                            .child(format!("{}   {}", m.id, self.caption(m)))
                            .on_click(cx.listener(move |pad, _, w, cx| {
                                let key = pad.shortcut(m).to_string();
                                pad.prompt("keys", &[&m.id, &key], w, cx)
                            })),
                    )
                }
                body = body.child(list)
            }
            for (i, &label) in fields.iter().enumerate() {
                body = body.child(self.field_row(label, i))
            }
            let mut actions = div().flex().justify_end().gap(px(6.)).mt(px(6.));
            let buttons: &[Button] = match dialog {
                "close" => &[("save", "Yes"), ("discard", "No"), ("cancel", "Cancel")],
                "message" => &[("ok", "OK")],
                "update" => &[("ok", "Update"), ("cancel", "Cancel")],
                _ => &[("ok", "OK"), ("cancel", "Cancel")],
            };
            for &button in buttons {
                actions = actions.child(self.button(button, cx))
            }
            body = body.child(actions)
        }
        div().absolute().inset_0().occlude().flex().items_center().justify_center().child(
            div()
                .w(px(if search { 742. } else { 506. }))
                .max_w_full()
                .rounded(px(7.))
                .overflow_hidden()
                .shadow_xl()
                .border_1()
                .border_color(self.edge())
                .bg(self.bg())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .bg(self.paper())
                        .h(px(30.))
                        .pl(px(9.))
                        .child(self.settings.tr(title).to_owned())
                        .child(
                            div()
                                .id("dismiss")
                                .px(px(12.))
                                .text_size(px(16.))
                                .hover(|s| s.bg(rgb(0xe81123)).text_color(white()))
                                .child("×")
                                .on_click(cx.listener(|pad, _, w, cx| pad.cancel(w, cx))),
                        ),
                )
                .child(body),
        )
    }
}
