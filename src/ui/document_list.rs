use super::*;
use crate::state::table::Column;
use gpui_kit::component::tooltip::Tooltip;
use std::path::Path;

impl Pad {
    fn list_columns(&self) -> Vec<(Column, f32)> {
        let ext = self.settings.enabled("DOCLIST_EXTENSION");
        let path = self.settings.enabled("DOCLIST_PATH");
        let mut columns = vec![(Column::Name, 1. - if ext { 0.23 } else { 0. } - if path { 0.36 } else { 0. })];
        if ext {
            columns.push((Column::Extension, 0.23));
        }
        if path {
            columns.push((Column::Path, 0.36));
        }
        columns
    }

    fn document_row(&self, row: usize, cx: &mut Context<Self>) -> AnyElement {
        let list = &self.workspace.document_list;
        let Some(&id) = list.table.order.get(row) else { return div().into_any_element() };
        let Some(&(source, _)) = list.rows.get(&id) else { return div().into_any_element() };
        let Some(doc) = self.docs.iter().find(|d| d.id == source) else { return div().into_any_element() };
        let title = doc.title();
        let selected = list.table.selected.contains(&id);
        let divider = list.secondary == Some(id);
        let hover = self.hover();
        let mut line = div()
            .id(("document-list-row", row))
            .flex()
            .items_center()
            .w_full()
            .h(px(23.))
            .when(divider, |d| d.border_t_2().border_color(self.edge()))
            .when(selected, |d| d.bg(self.color(0xcce8ff, 0x264f78)))
            .when(!selected, |d| d.hover(move |s| s.bg(hover)))
            .tooltip(move |w, cx| Tooltip::new(title.clone()).build(w, cx))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                    cx.stop_propagation();
                    pad.choose_document(id, e.modifiers, w, cx);
                }),
            )
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(move |pad, _, w, cx| {
                    cx.stop_propagation();
                    pad.close_list_rows(&[id], w, cx);
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                    cx.stop_propagation();
                    let selected = &pad.workspace.document_list.table.selected;
                    if selected.len() > 1 && selected.contains(&id) {
                        pad.list_menu(e.position, cx);
                    } else {
                        pad.choose_document(id, Modifiers::default(), w, cx);
                        pad.tab_menu(e.position, cx);
                    }
                }),
            );
        for (column, width) in self.list_columns() {
            let mut cell = div().w(relative(width)).flex().items_center().gap(px(3.)).px(px(3.)).overflow_hidden();
            let value = if column == Column::Name {
                cell = cell.child(img(self.tab_icon(doc)).size(px(16.)).flex_shrink_0());
                if self.settings.enabled("DOCLIST_EXTENSION") {
                    Path::new(&doc.name).file_stem().unwrap_or_default().to_string_lossy().into_owned()
                } else {
                    doc.name.clone()
                }
            } else {
                column.value(doc, cx)
            };
            line = line.child(cell.child(div().truncate().child(value)));
        }
        line.into_any_element()
    }

    pub(super) fn document_list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let list = &self.workspace.document_list;
        let mut header = div().flex().w_full().h(px(25.)).border_b_1().border_color(self.edge()).bg(self.bg());
        for (i, (column, width)) in self.list_columns().into_iter().enumerate() {
            let hover = self.hover();
            let label = self.settings.tr(column.label());
            let title = if list.table.sort.is_some_and(|s| s.column == column) {
                list.table.header(column, label)
            } else {
                label.to_owned()
            };
            header = header.child(
                div()
                    .id(("doc-column", i))
                    .w(relative(width))
                    .h_full()
                    .px(px(4.))
                    .border_r_1()
                    .border_color(self.edge())
                    .truncate()
                    .hover(move |s| s.bg(hover))
                    .child(title)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |pad, _, _, cx| {
                            cx.stop_propagation();
                            pad.list_sort(column, cx);
                        }),
                    ),
            );
        }
        let rows = uniform_list(
            "documents",
            list.table.order.len(),
            cx.processor(|pad, range: std::ops::Range<usize>, _, cx| {
                range.map(|row| pad.document_row(row, cx)).collect()
            }),
        )
        .track_scroll(&list.table.scroll)
        .flex_1();
        div()
            .id("document-list")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .track_focus(&self.projects.focus)
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|pad, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    pad.list_options(e.position, cx);
                }),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|pad, e: &MouseDownEvent, w, cx| {
                    if e.click_count == 2 {
                        pad.blank(w, cx);
                    } else {
                        pad.projects.focus.focus(w, cx);
                    }
                }),
            )
            .child(header)
            .child(rows)
    }
}
