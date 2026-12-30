use super::*;
impl Pad {
    pub(in crate::ui) fn mapper_edit(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let m = &self.workspace.mapper;
        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(9.))
            .bg(self.bg())
            .p(px(14.))
            .w(px(465.))
            .max_w_full()
            .border_1()
            .border_color(self.edge())
            .shadow_xl()
            .rounded(px(5.))
            .child(self.settings.tr("Shortcut"));
        if matches!(m.tab, 1 | 2) && m.edit.is_some() {
            body = body.child(div().flex().gap(px(9.)).items_center().child(self.settings.tr("Name")).child(
                div().flex_1().bg(self.paper()).child(Input::new(&self.fields[1]).h(px(26.)).rounded(px(1.))),
            ));
            if !self.message.is_empty() {
                body = body.child(div().text_color(self.color(0x9f1616, 0xff9a9a)).child(self.message.clone()));
            }
        } else {
            body = body.child(
                div().bg(self.paper()).px(px(5.)).child(m.current().map(|r| r.name.clone()).unwrap_or_default()),
            );
        }
        if let Some(edit) = &m.edit {
            let mut keys = div().flex().gap(px(9.)).items_center();
            for (i, label) in ["Ctrl", "Alt", "Shift"].iter().enumerate() {
                keys = keys.child(
                    div()
                        .id(("modifier", i))
                        .child(format!("{} {label}", if edit.modifiers[i] { "☑" } else { "☐" }))
                        .on_click(cx.listener(move |pad, _, _, cx| {
                            if let Some(e) = pad.workspace.mapper.edit.as_mut() {
                                e.modifiers[i] = !e.modifiers[i];
                                cx.notify()
                            }
                        })),
                );
            }
            keys = keys.child(
                div()
                    .id("key-dropdown")
                    .flex()
                    .justify_between()
                    .flex_1()
                    .border_1()
                    .border_color(self.edge())
                    .px(px(6.))
                    .bg(self.paper())
                    .child(edit.key.clone())
                    .child("▾")
                    .on_click(cx.listener(|pad, _, _, cx| {
                        if let Some(e) = pad.workspace.mapper.edit.as_mut() {
                            e.toggle_dropdown();
                            cx.notify()
                        }
                    })),
            );
            body = body.child(keys);
            if m.tab == 4 {
                let mut list = div().id("edit-bindings").overflow_y_scroll().h(px(74.)).bg(self.paper());
                for (i, key) in edit.keys.iter().enumerate() {
                    list = list.child(
                        div()
                            .id(("edit-key", i))
                            .when(i == edit.index, |d| d.bg(self.color(0xcce8ff, 0x264f78)))
                            .child(key.clone())
                            .on_click(cx.listener(move |pad, _, _, cx| {
                                if let Some(e) = pad.workspace.mapper.edit.as_mut()
                                    && let Some(key) = e.keys.get(i).cloned()
                                {
                                    e.set(&key);
                                    e.index = i;
                                    cx.notify()
                                }
                            })),
                    );
                }
                body = body.child(list).child(
                    div()
                        .flex()
                        .gap(px(6.))
                        .child(self.button(("add", "Add"), cx))
                        .child(self.button(("remove", "Remove"), cx))
                        .child(self.button(("apply", "Apply"), cx)),
                );
            }
            let conflicts = m.conflicts(&[edit.label()]);
            body =
                body.child(div().id("key-warning").max_h(px(74.)).overflow_y_scroll().child(if !edit.valid() {
                    format!("{} + {}", "Ctrl / Alt", edit.key)
                } else if edit.key.is_empty() {
                    self.settings.tr("This will disable the accelerator").to_owned()
                } else if conflicts.is_empty() {
                    edit.label()
                } else {
                    format!("{}\n{conflicts}", self.settings.tr("CONFLICT FOUND!"))
                }));
        } else {
            body = body.child(self.settings.tr("Are you sure you want to delete this shortcut?"));
        }
        body = body.child(
            div()
                .flex()
                .justify_end()
                .gap(px(6.))
                .child(self.button(if m.deleting { ("confirm", "Yes") } else { ("ok", "OK") }, cx))
                .child(self.button(("cancel", "Cancel"), cx)),
        );
        if let Some(edit) = m.edit.as_ref().filter(|e| e.dropdown) {
            let mut list = div()
                .id("key-options")
                .track_scroll(&edit.scroll)
                .absolute()
                .top(px(100.))
                .right(px(14.))
                .w(px(220.))
                .max_h(px(190.))
                .overflow_y_scroll()
                .occlude()
                .bg(self.paper())
                .border_1()
                .border_color(self.edge());
            for (i, key) in crate::state::mapper::keys::options().iter().enumerate() {
                let hover = self.hover();
                list = list.child(
                    div()
                        .id(("option", i))
                        .when(edit.option == i, |d| d.bg(self.color(0xcce8ff, 0x264f78)))
                        .h(px(23.))
                        .hover(move |s| s.bg(hover))
                        .child(if key.is_empty() { self.settings.tr("None").to_owned() } else { key.clone() })
                        .on_click(cx.listener(move |pad, _, _, cx| {
                            if let Some(e) = pad.workspace.mapper.edit.as_mut() {
                                e.pick(i);
                                cx.notify()
                            }
                        })),
                );
            }
            body = body.child(list);
        }
        div().absolute().inset_0().occlude().flex().items_center().justify_center().child(body)
    }
}
