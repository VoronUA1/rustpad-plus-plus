use super::*;
use crate::state::table::Column;
use gpui_kit::component::tooltip::Tooltip;

fn part(column: Column) -> f32 {
    match column {
        Column::Name => 0.24,
        Column::Path => 0.28,
        Column::Language => 0.13,
        Column::Size => 0.10,
        Column::Modified => 0.25,
        Column::Extension => 0.,
    }
}

impl Pad {
    fn window_row(&self, i: usize, cx: &mut Context<Self>) -> AnyElement {
        let list = &self.workspace.windows.list;
        let Some(&id) = list.order.get(i) else { return div().into_any_element() };
        let Some(doc) = self.docs.iter().find(|d| d.id == id) else { return div().into_any_element() };
        let selected = list.selected.contains(&id);
        let hover = self.hover();
        let title = doc.title();
        let mut row = div()
            .id(("window", i))
            .h(px(23.))
            .w_full()
            .flex()
            .items_center()
            .when(selected, |d| d.bg(self.color(0xcce8ff, 0x264f78)))
            .when(!selected, |d| d.hover(move |s| s.bg(hover)))
            .tooltip(move |w, cx| Tooltip::new(title.clone()).build(w, cx))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                    let m = e.modifiers;
                    pad.workspace.windows.list.choose(id, m.control || m.platform, m.shift);
                    if e.click_count == 2 {
                        pad.windows_action("activate", w, cx);
                    }
                    cx.notify();
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |pad, e: &MouseDownEvent, _, cx| {
                    if !pad.workspace.windows.list.selected.contains(&id) {
                        pad.workspace.windows.list.reset(id);
                    }
                    pad.windows_menu(e.position, cx);
                }),
            );
        for column in Column::WINDOWS {
            let mut value = column.value(doc, cx);
            if column == Column::Name {
                if doc.changed() {
                    value.push('*');
                } else if doc.readonly || doc.file_readonly {
                    value.push_str(" [");
                    value.push_str(self.settings.tr("Read-only"));
                    value.push(']');
                }
            }
            row = row.child(
                div()
                    .w(relative(part(column)))
                    .px(px(5.))
                    .truncate()
                    .when(!matches!(column, Column::Name | Column::Path), Styled::text_center)
                    .child(value),
            );
        }
        row.into_any_element()
    }

    pub(super) fn windows_view(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let windows = &self.workspace.windows;
        let n = windows.list.selected.len();
        let title = format!(
            "{} - {} {}",
            self.settings.tr("Windows"),
            self.settings.tr("Total documents:"),
            windows.list.order.len()
        );
        let mut header =
            div().flex().w_full().h(px(25.)).flex_shrink_0().bg(self.bg()).border_b_1().border_color(self.edge());
        for (index, column) in Column::WINDOWS.into_iter().enumerate() {
            let hover = self.hover();
            header = header.child(
                div()
                    .id(("windows-column", index))
                    .border_r_1()
                    .border_color(self.edge())
                    .h_full()
                    .w(relative(part(column)))
                    .px(px(4.))
                    .truncate()
                    .hover(move |s| s.bg(hover))
                    .child(windows.list.header(column, self.settings.tr(column.label())))
                    .on_click(cx.listener(move |pad, _, _, cx| pad.windows_column(column, cx))),
            );
        }
        let list = uniform_list(
            "windows-list",
            windows.list.order.len(),
            cx.processor(|pad, rows: std::ops::Range<usize>, _, cx| {
                rows.map(|row| pad.window_row(row, cx)).collect()
            }),
        )
        .track_scroll(&windows.list.scroll)
        .flex_1();
        let mut buttons = div().flex().flex_col().w(px(142.)).gap(px(7.)).flex_shrink_0();
        for (action, label, enabled) in [
            ("activate", "Activate", n == 1),
            ("save", "Save", n > 0),
            ("close", "Close window(s)", n > 0),
            ("sort", "Sort tabs", true),
            ("cancel", "OK", true),
        ] {
            if action == "cancel" {
                buttons = buttons.child(div().flex_1());
            }
            let hover = self.hover();
            buttons = buttons.child(
                div()
                    .id(action)
                    .flex()
                    .items_center()
                    .justify_center()
                    .w_full()
                    .h(px(27.))
                    .border_1()
                    .border_color(self.edge())
                    .rounded(px(2.))
                    .bg(self.bg())
                    .when(action == "activate" && enabled, |d| d.border_color(rgb(0x0078d7)).border_2())
                    .when(!enabled, |d| d.opacity(0.45))
                    .when(enabled, |d| {
                        d.hover(move |s| s.bg(hover)).on_click(cx.listener(move |pad, _, w, cx| {
                            if action == "cancel" {
                                pad.cancel(w, cx);
                            } else {
                                pad.windows_action(action, w, cx);
                            }
                        }))
                    })
                    .child(self.settings.tr(label)),
            );
        }
        div()
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .when_some(windows.focus.as_ref(), InteractiveElement::track_focus)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .w(px(960.))
                    .h(px(530.))
                    .max_w_full()
                    .max_h_full()
                    .bg(self.bg())
                    .border_1()
                    .border_color(self.edge())
                    .shadow_xl()
                    .rounded(px(6.))
                    .overflow_hidden()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .bg(self.paper())
                            .h(px(31.))
                            .pl(px(10.))
                            .child(title)
                            .child(
                                div()
                                    .id("windows-dismiss")
                                    .px(px(12.))
                                    .hover(|s| s.bg(rgb(0xe81123)).text_color(white()))
                                    .child("×")
                                    .on_click(cx.listener(|pad, _, w, cx| pad.cancel(w, cx))),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .p(px(12.))
                            .gap(px(10.))
                            .text_size(px(13.))
                            .min_h_0()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .min_w_0()
                                    .flex_1()
                                    .bg(self.paper())
                                    .border_1()
                                    .border_color(self.edge())
                                    .child(header)
                                    .child(list),
                            )
                            .child(buttons),
                    ),
            )
    }
}
