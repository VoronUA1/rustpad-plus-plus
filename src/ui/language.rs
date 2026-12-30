use super::*;
use crate::state::language_form::PAGES;
use gpui_kit::{base::input::Textarea, component::input::Input};

const X: f32 = 1.55;
const Y: f32 = 1.52;
const TABS: [&str; 4] = ["Folder & Default", "Keywords Lists", "Comment & Number", "Operators & Delimiters"];

impl Pad {
    fn language_page(&self, page: usize, cx: &mut Context<Self>) -> Div {
        let form = &self.workspace.udl;
        let mut body = div().relative().size_full().text_size(px(12.)).line_height(px(14.));
        for (i, &(kind, key, label, x, y, width, height)) in PAGES[page].iter().enumerate() {
            let label = if key == "DOCK_BUTTON" && form.docked { "Undock" } else { label };
            let label = self.settings.tr(label);
            let mut cell = div()
                .absolute()
                .left(px(f32::from(x) * X))
                .top(px(f32::from(y) * Y))
                .w(px(f32::from(width) * X))
                .h(px((f32::from(height) * Y).max(14.)));
            let disabled = form.selected == 0
                && matches!(key, "EXT" | "RENAME_BUTTON" | "REMOVELANG_BUTTON" | "EXPORT_BUTTON")
                || key.starts_with("nesting:")
                    && !form.style.starts_with("DELIMITERS")
                    && !form.style.ends_with("COMMENTS");
            if disabled {
                cell = cell.opacity(0.5)
            }
            let mut click = false;
            match kind {
                "groupbox" => {
                    body = body.child(cell.border_1().border_color(self.edge()));
                    cell = div()
                        .absolute()
                        .left(px(f32::from(x) * X + 7.))
                        .top(px(f32::from(y) * Y - 7.))
                        .px(px(3.))
                        .bg(self.bg())
                        .child(label);
                }
                "edittext" => {
                    cell = cell
                        .bg(self.paper())
                        .border_1()
                        .border_color(self.color(0x808080, 0x606060))
                        .px(px(2.))
                        .overflow_hidden();
                    if let Some((_, input)) = form.inputs.iter().find(|(id, _)| *id == key) {
                        cell = cell.child(div().size_full().child(Textarea::new(input)));
                    }
                }
                "control" | "radio" => {
                    let on = self.language_checked(key);
                    let radio = kind == "radio";
                    cell = cell
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .child(
                            div()
                                .flex_shrink_0()
                                .size(px(13.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .bg(self.paper())
                                .border_1()
                                .border_color(self.color(0x686868, 0x909090))
                                .when(radio, Styled::rounded_full)
                                .child(if !on {
                                    ""
                                } else if radio {
                                    "●"
                                } else {
                                    "✓"
                                }),
                        )
                        .child(label);
                    click = true
                }
                "pushbutton" => {
                    cell = cell
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(self.color(0xe1e1e1, 0x444444))
                        .border_1()
                        .border_color(self.color(0xadadad, 0x777777))
                        .rounded(px(2.))
                        .child(label);
                    click = true
                }
                "combobox" | "color" => {
                    let value = if key == "LANGNAME_COMBO" {
                        if form.selected == 0 {
                            self.settings.tr("User-Defined").to_owned()
                        } else {
                            self.selected_language().name.clone()
                        }
                    } else {
                        form.attrs.get(key).cloned().unwrap_or_default()
                    };
                    cell = cell.border_1().border_color(self.edge()).bg(self.paper());
                    if kind == "color" {
                        cell = cell.bg(rgb(u32::from_str_radix(&value, 16).unwrap_or(if key == "bgColor" {
                            0xffffff
                        } else {
                            0
                        })));
                    } else {
                        cell = cell
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(px(4.))
                            .child(div().truncate().child(value))
                            .child("⌄");
                    }
                    if !disabled {
                        cell = cell.on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |pad, e: &MouseDownEvent, _, cx| {
                                pad.language_choices(key, e.position, cx)
                            }),
                        );
                    }
                }
                "ctext" => {
                    cell = cell.text_center().text_color(rgb(0x0078d7)).underline().child(label);
                    click = true
                }
                _ => cell = cell.when(kind == "rtext", Styled::text_right).child(label),
            }
            let hover = self.hover();
            body = body.child(cell.id(("language-control", page * 100 + i)).when(click && !disabled, |d| {
                d.hover(move |s| s.bg(hover))
                    .on_click(cx.listener(move |pad, _, w, cx| pad.language_action(key, w, cx)))
            }));
        }
        body
    }

    fn language_title(&self, title: &'static str, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .bg(self.paper())
            .h(px(28.))
            .pl(px(10.))
            .child(self.settings.tr(title))
            .child(
                div()
                    .id(title)
                    .px(px(12.))
                    .hover(|s| s.bg(rgb(0xe81123)).text_color(white()))
                    .child("×")
                    .on_click(cx.listener(|pad, _, w, cx| pad.language_action("close", w, cx))),
            )
    }

    fn language_prompt(&self, cx: &mut Context<Self>) -> Div {
        let form = &self.workspace.udl;
        let remove = form.prompt == "REMOVELANG_BUTTON";
        let mut row = div().flex().justify_center().gap(px(10.));
        for (key, label) in [("IDOK", "OK"), ("IDCANCEL", "Cancel")] {
            row = row.child(
                div()
                    .id(key)
                    .border_1()
                    .border_color(self.edge())
                    .w(px(78.))
                    .text_center()
                    .child(self.settings.tr(label))
                    .on_click(cx.listener(move |pad, _, w, cx| pad.language_action(key, w, cx))),
            )
        }
        div()
            .w(px(348.))
            .bg(self.bg())
            .border_1()
            .border_color(self.edge())
            .shadow_xl()
            .child(self.language_title("User Defined Language", cx))
            .child(
                div()
                    .p(px(12.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .when(remove, |d| {
                        d.child(format!("{} {}?", self.settings.tr("Remove"), self.selected_language().name))
                    })
                    .when(!remove, |d| d.child(self.settings.tr("Name:")).child(Input::new(&self.fields[0])))
                    .when(!form.error.is_empty(), |d| d.child(form.error.clone()))
                    .child(row),
            )
    }

    pub fn language_view(&self, cx: &mut Context<Self>) -> Div {
        let form = &self.workspace.udl;
        let mut tabs = div().flex().h(px(24.)).items_end();
        for (i, label) in TABS.into_iter().enumerate() {
            tabs = tabs.child(
                div()
                    .id(("language-tab", i))
                    .px(px(8.))
                    .h(px(if i == form.tab { 24. } else { 21. }))
                    .border_1()
                    .border_color(self.edge())
                    .when(i == form.tab, |d| d.bg(self.paper()))
                    .child(self.settings.tr(label))
                    .on_click(cx.listener(move |pad, _, w, cx| pad.language_action(&format!("tab:{i}"), w, cx))),
            )
        }
        let content = div()
            .w(px(490. * X))
            .h(px(470. * Y))
            .pt(px(4.))
            .child(div().h(px(40. * Y)).child(self.language_page(0, cx)))
            .child(
                div().mx(px(10.)).child(tabs).child(
                    div()
                        .h(px(411. * Y))
                        .border_1()
                        .border_color(self.edge())
                        .child(self.language_page(form.tab + 1, cx)),
                ),
            );
        let frame =
            div()
                .relative()
                .flex()
                .flex_col()
                .w(px(490. * X + 20.))
                .h(px(470. * Y + 34.))
                .max_w_full()
                .max_h_full()
                .bg(self.bg())
                .text_size(px(13.))
                .border_1()
                .border_color(self.edge())
                .shadow_xl()
                .child(self.language_title("User Defined Language v2.1", cx))
                .when(!form.error.is_empty() && form.prompt.is_empty(), |d| d.child(form.error.clone()))
                .child(div().id("language-scroll").flex_1().min_h_0().overflow_scroll().child(content))
                .when(!form.style.is_empty() || !form.prompt.is_empty(), |d| {
                    let overlay = div()
                        .absolute()
                        .inset_0()
                        .occlude()
                        .flex()
                        .items_center()
                        .justify_center()
                        .when_some(form.focus.as_ref(), InteractiveElement::track_focus);
                    d.child(if !form.style.is_empty() {
                        overlay.child(
                            div()
                                .w(px(324. * X))
                                .max_w_full()
                                .max_h_full()
                                .bg(self.bg())
                                .border_1()
                                .border_color(self.edge())
                                .shadow_xl()
                                .child(self.language_title("Styler Dialog", cx))
                                .child(div().id("styler-scroll").max_h(px(305. * Y)).overflow_scroll().child(
                                    div().w(px(324. * X)).h(px(305. * Y)).child(self.language_page(5, cx)),
                                )),
                        )
                    } else {
                        overlay.child(self.language_prompt(cx))
                    })
                })
                .when(form.busy, |d| d.child(div().absolute().inset_0().occlude()));
        if form.docked {
            div().flex().h_full().w(px(490. * X + 20.)).max_w(relative(0.65)).flex_shrink_0().child(frame)
        } else {
            div().absolute().inset_0().occlude().flex().items_center().justify_center().child(frame)
        }
    }
}
