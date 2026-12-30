mod edit;

use super::*;
use crate::state::mapper::TABS;
use gpui_kit::component::input::Input;

impl Pad {
    pub(super) fn saved_menu(&self, items: &mut Vec<crate::foundation::catalog::Menu>, macros: bool) {
        use crate::foundation::catalog::Menu;
        let before = items.len();
        let (title, id) = if macros {
            items.extend(self.settings.macros.keys().map(|k| Menu::command(k, format!("macro:{k}"))));
            ("Modify Shortcut/Delete Macro...", "SETTING_SHORTCUT_MAPPER_MACRO")
        } else {
            items.extend(
                self.settings
                    .values
                    .keys()
                    .filter_map(|id| id.strip_prefix("run:").map(|name| Menu::command(name, id))),
            );
            ("Modify Shortcut/Delete Command...", "SETTING_SHORTCUT_MAPPER_RUN")
        };
        if items.len() > before {
            items.insert(before, Menu::default());
            items.push(Menu::default());
            items.push(Menu::command(self.settings.tr(title), id));
        }
    }
    fn mapper_row(&self, i: usize, cx: &mut Context<Self>) -> AnyElement {
        let m = &self.workspace.mapper;
        let Some(&index) = m.visible.get(i) else { return div().into_any_element() };
        let item = &m.rows[index];
        let hover = self.hover();
        let mut row = div()
            .id(("mapper-row", i))
            .w_full()
            .flex()
            .h(px(23.))
            .border_b_1()
            .border_color(self.edge())
            .when(item.conflict, |d| d.text_color(self.color(0xb30000, 0xff8080)))
            .when(i == m.selected, |d| d.bg(self.color(0xcce8ff, 0x264f78)))
            .when(i != m.selected, |d| d.hover(move |s| s.bg(hover)))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |pad, e: &MouseDownEvent, _, cx| pad.mapper_menu(i, e.position, cx)),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                    pad.workspace.mapper.select(i);
                    if e.click_count == 2 {
                        pad.mapper_action("modify", w, cx)
                    }
                    cx.notify();
                }),
            );
        for (text, width) in [
            ((i + 1).to_string(), 0.07),
            (item.name.clone(), 0.43),
            (item.keys.join(", "), if matches!(m.tab, 0 | 3) { 0.28 } else { 0.5 }),
            (item.category.clone(), 0.22),
        ] {
            if width == 0.22 && !matches!(m.tab, 0 | 3) {
                continue;
            }
            row = row.child(
                div().w(relative(width)).px(px(5.)).truncate().border_r_1().border_color(self.edge()).child(text),
            );
        }
        row.into_any_element()
    }
    pub(super) fn mapper_view(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let m = &self.workspace.mapper;
        let mut tabs = div().flex().items_end().h(px(29.));
        for (i, label) in TABS.iter().enumerate() {
            let hover = self.hover();
            tabs = tabs.child(
                div()
                    .id(("mapper-tab", i))
                    .px(px(8.))
                    .truncate()
                    .border_1()
                    .border_color(self.edge())
                    .when(i == m.tab, |d| d.bg(self.paper()).h(px(29.)))
                    .hover(move |s| s.bg(hover))
                    .child(self.settings.tr(label).to_owned())
                    .on_click(cx.listener(move |pad, _, w, cx| {
                        pad.workspace.mapper.tab = i;
                        pad.mapper_filter(cx);
                        pad.fields[0].update(cx, |input, cx| input.focus(w, cx));
                    })),
            );
        }
        let mut header = div().flex().h(px(24.)).border_b_1().border_color(self.edge());
        for (label, width) in [
            ("", 0.07),
            ("Name", 0.43),
            ("Shortcut", if matches!(m.tab, 0 | 3) { 0.28 } else { 0.5 }),
            (if m.tab == 3 { "Plugin" } else { "Category" }, 0.22),
        ] {
            if width == 0.22 && !matches!(m.tab, 0 | 3) {
                continue;
            }
            header = header.child(
                div()
                    .w(relative(width))
                    .px(px(5.))
                    .border_r_1()
                    .border_color(self.edge())
                    .child(self.settings.tr(label)),
            );
        }
        let list = uniform_list(
            "mapper-list",
            m.visible.len(),
            cx.processor(|pad, rows: std::ops::Range<usize>, _, cx| rows.map(|i| pad.mapper_row(i, cx)).collect()),
        )
        .track_scroll(&m.scroll)
        .flex_1();
        let conflicts = m.current().map_or_else(String::new, |r| m.conflicts(&r.keys));
        let mut actions = div()
            .flex()
            .gap(px(5.))
            .items_center()
            .child(self.settings.tr("Filter"))
            .child(div().flex_1().bg(self.paper()).child(Input::new(&self.fields[0]).h(px(26.)).rounded(px(1.))))
            .child(
                div()
                    .id("reset-filter")
                    .px(px(6.))
                    .child("×")
                    .on_click(cx.listener(|pad, _, w, cx| pad.mapper_action("reset-filter", w, cx))),
            );
        for (id, label, active) in [
            ("modify", "Modify", true),
            ("clear", "Clear", m.tab != 4),
            ("delete", "Delete", matches!(m.tab, 1 | 2)),
            ("cancel", "Close", true),
        ] {
            let enabled = id == "cancel" || active && m.current().is_some();
            actions = actions.child(
                div()
                    .when(!enabled, |d| d.opacity(0.4))
                    .child(self.button((id, label), cx))
                    .when(!enabled, |d| d.child(div().absolute().inset_0().occlude())),
            );
        }
        div()
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(13.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .w(px(795.))
                    .h(px(585.))
                    .max_w_full()
                    .max_h_full()
                    .border_1()
                    .border_color(self.edge())
                    .bg(self.bg())
                    .shadow_xl()
                    .rounded(px(6.))
                    .overflow_hidden()
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .bg(self.paper())
                            .px(px(10.))
                            .h(px(31.))
                            .items_center()
                            .child(self.settings.tr("Shortcut Mapper"))
                            .child(
                                div()
                                    .id("mapper-dismiss")
                                    .child("×")
                                    .on_click(cx.listener(|pad, _, w, cx| pad.mapper_action("cancel", w, cx))),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_h_0()
                            .p(px(10.))
                            .child(tabs)
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .min_h_0()
                                    .flex_1()
                                    .border_1()
                                    .border_color(self.edge())
                                    .child(header)
                                    .child(
                                        div().flex().flex_col().flex_1().min_h_0().bg(self.paper()).child(list),
                                    ),
                            )
                            .child(
                                div()
                                    .id("conflicts")
                                    .h(px(62.))
                                    .my(px(8.))
                                    .overflow_y_scroll()
                                    .p(px(4.))
                                    .border_1()
                                    .border_color(self.edge())
                                    .child(if conflicts.is_empty() && m.current().is_some() {
                                        self.settings.tr("No shortcut conflicts for this item.").to_owned()
                                    } else {
                                        conflicts
                                    }),
                            )
                            .child(actions),
                    ),
            )
            .when(m.edit.is_some() || m.deleting, |d| d.child(self.mapper_edit(cx)))
    }
}
