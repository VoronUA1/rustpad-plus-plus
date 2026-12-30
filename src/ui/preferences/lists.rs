use super::*;
use gpui_kit::component::scroll::{Scrollbar, ScrollbarMode};
impl Pad {
    pub(super) fn list(&self, id: &'static str, choices: Vec<String>, cx: &mut Context<Self>) -> impl IntoElement {
        let form = &self.workspace.form;
        let scroll = form.lists.get(id).unwrap_or(&form.combo_scroll);
        let is_combo = form.dropdown == id;
        let mut list = div().id(id).size_full().track_scroll(scroll).overflow_y_scroll();
        let value = self.control_value(id);
        let hover = self.hover();
        for (idx, choice) in choices.into_iter().enumerate() {
            let selected = match id {
                "STYLES_LIST" => idx == self.workspace.form.style,
                "LIST_TABSETTNG" => idx == form.indent_index,
                "LIST_ENABLEDLANG" | "LIST_DISABLEDLANG" => choice == self.workspace.form.selected,
                _ if is_combo && form.cursor.is_some() => form.cursor == Some(idx),
                _ => choice == value,
            };
            list = list.child(
                div()
                    .id((id, idx))
                    .h(px(15.2))
                    .px(px(2.))
                    .truncate()
                    .when(selected, |d| d.bg(rgb(0x0078d7)).text_color(white()))
                    .when(!selected, |d| d.hover(move |s| s.bg(hover)))
                    .child(if id == "COMBO_FILEUPDATECHOICE" {
                        self.settings.tr(&choice).to_owned()
                    } else {
                        choice.clone()
                    })
                    .on_click(cx.listener(move |pad, _, w, cx| pad.pick_choice(id, choice.clone(), idx, w, cx))),
            )
        }
        let bar = Scrollbar::vertical(scroll).mode(ScrollbarMode::Always).styles(|s| {
            s.track(|t| t.width(px(19.)).bg(self.bg()))
                .thumb(|t| t.width(px(4.)).radius(px(2.)).bg(self.color(0x858585, 0xaaaaaa)))
        });
        div()
            .relative()
            .size_full()
            .bg(self.paper())
            .border_1()
            .border_color(if is_combo { rgb(0x0078d7).into() } else { self.color(0x7f8794, 0x666666) })
            .child(list)
            .child(bar)
    }

    pub(super) fn swatches(&self, cx: &mut Context<Self>) -> Div {
        let (_, fg, bg) = self.style_row();
        let mut row = div();
        for (i, key) in [fg, bg].into_iter().enumerate() {
            let color = self.style_color(&key, i == 0);
            row = row.child(place(266., 68. + 27. * i as f32, 17., 16.).child(
                div().id(("color", i)).size_full().bg(rgb(color)).border_1().border_color(self.ink()).when(
                    !key.is_empty(),
                    |d| {
                        d.on_click(cx.listener(move |pad, _, _, cx| {
                            pad.workspace.form.dropdown = key.clone();
                            cx.notify()
                        }))
                    },
                ),
            ))
        }
        row
    }
    pub(super) fn palette(&self, cx: &mut Context<Self>) -> Div {
        let mut row = place(255., 115., 106., 55.)
            .occlude()
            .flex()
            .flex_wrap()
            .p(px(4.))
            .bg(self.bg())
            .border_1()
            .border_color(self.edge())
            .shadow_lg();
        for (i, color) in [
            0x000000, 0x0f0f0f, 0x1e1e1e, 0x323232, 0x444444, 0x686868, 0xaaaaaa, 0xffffff, 0x720000, 0x945500,
            0x566611, 0x007700, 0x0088aa, 0x0055aa, 0x321484, 0x913886, 0xe53336, 0xff8800, 0xffd600, 0x57a64a,
            0x00b3ce, 0x2b91af, 0x264f78, 0xe67ddc, 0xf09b87, 0xf1b790, 0xfff999, 0x32eb87, 0x88dddd, 0x65c9fe,
            0xe0e0ff, 0xf0f0f0,
        ]
        .into_iter()
        .enumerate()
        {
            row = row.child(
                div()
                    .id(("swatch", i))
                    .size(px(22.))
                    .bg(rgb(color))
                    .border_1()
                    .border_color(self.edge())
                    .hover(|s| s.border_color(rgb(0x0078d7)))
                    .on_click(cx.listener(move |pad, _, w, cx| {
                        pad.pick_color(pad.workspace.form.dropdown.clone(), color, w, cx)
                    })),
            )
        }
        row
    }
}

impl Pad {
    pub(super) fn lexer_field(&self, id: &str, body: Div) -> Div {
        match id {
            "USER_EXT_EDIT" => body.child(Input::new(&self.fields[0]).xsmall().size_full().p_0().px(px(4.))),
            "USER_KEYWORDS_EDIT" => body
                .border_1()
                .border_color(self.edge())
                .bg(self.paper())
                .overflow_hidden()
                .when_some(self.workspace.form.keywords.as_ref(), |d, i| {
                    d.child(gpui_kit::base::input::Textarea::new(i))
                }),
            "DEF_KEYWORDS_EDIT" => body.border_1().border_color(self.edge()).bg(self.face()).child(
                div()
                    .id("default-keywords")
                    .size_full()
                    .px(px(3.))
                    .overflow_y_scroll()
                    .whitespace_normal()
                    .child(self.control_value(id)),
            ),
            _ => body,
        }
    }
}
