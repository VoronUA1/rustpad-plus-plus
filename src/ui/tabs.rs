use crate::state::Pad;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{prelude::FluentBuilder, *};
impl Pad {
    pub fn tabs(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let s = &self.settings;
        let size = if s.enabled("CHECK_REDUCE") { 30. } else { 36. };
        let mut row = div()
            .id("tabs")
            .track_scroll(&self.workspace.tab_scroll)
            .flex()
            .flex_shrink_0()
            .items_end()
            .w_full()
            .when(s.enabled("CHECK_TAB_MULTILINE"), Styled::flex_wrap)
            .when(!s.enabled("CHECK_TAB_MULTILINE"), |d| d.h(px(size)).overflow_x_scroll())
            .bg(self.color(0xe4e4e4, 0x282828))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|pad, e: &MouseDownEvent, w, cx| {
                    if e.click_count == 2 {
                        pad.blank(w, cx)
                    }
                }),
            );
        for (idx, d) in self.docs.iter().enumerate() {
            let selected = idx == self.active;
            let hover = self.hover();
            let bg = if d.color != 0 {
                rgb([0, 0xffcccc, 0xd9f3cf, 0xd8e7ff, 0xffe9b9, 0xe7cef7][d.color.min(5)]).into()
            } else if selected || !s.enabled("CHECK_DRAWINACTIVE") {
                self.paper()
            } else {
                self.color(0xc1c1c1, 0x333333)
            };
            let title = d.title();
            let show = selected || s.enabled("CHECK_INACTTABDRAWBUTTON");
            let pin = s.enabled("CHECK_ENABLETABPIN")
                && (d.pinned || (show && !s.enabled("CHECK_SHOWONLYPINNEDBUTTON")));
            let close = show && s.enabled("CHECK_ENABLETABCLOSE");
            let label = if s.enabled("CHECK_USECONTENTASTABNAME") && d.path.is_none() && d.changed() {
                d.input.read(cx).value().lines().next().unwrap_or(&d.name).chars().take(64).collect()
            } else {
                d.name.clone()
            };
            let limit = s.number("EDIT_TABCOMPACTLABELLEN", 0);
            let label = if limit > 0 && label.chars().count() > limit {
                format!("{}…", label.chars().take(limit).collect::<String>())
            } else {
                label
            };

            let icon = if d.monitoring {
                "monitoring.png"
            } else if d.readonly {
                "readonly.png"
            } else if d.changed() {
                "unsaved.png"
            } else {
                "saved.png"
            };
            let disk = img(icon).size(px(19.));
            let tab = div()
                .id(("tab", idx))
                .flex()
                .items_center()
                .min_w(px(113.))
                .gap(px(5.))
                .px(px(3.))
                .h(px(if selected { size } else { size - 2. }))
                .flex_shrink_0()
                .bg(bg)
                .border_r_1()
                .border_color(self.edge())
                .border_t(px(if selected { 4. } else { 1. }))
                .when(selected && s.enabled("CHECK_ORANGE"), |d| {
                    d.border_color(self.settings.color("tab").map_or_else(|| rgb(0x4986f0), rgb))
                })
                .when(!selected, |d| d.text_color(self.color(0x797979, 0xbfbfbf)).hover(move |s| s.bg(hover)))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                        cx.stop_propagation();
                        pad.select(idx, w, cx);
                        if e.click_count == 2 && pad.settings.enabled("CHECK_DBCLICK2CLOSE") {
                            pad.dispatch("FILE_CLOSE", w, cx)
                        }
                    }),
                )
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                        pad.select(idx, w, cx);
                        pad.tab_menu(e.position, cx)
                    }),
                )
                .on_mouse_down(
                    MouseButton::Middle,
                    cx.listener(move |pad, _, w, cx| {
                        pad.select(idx, w, cx);
                        pad.dispatch("FILE_CLOSE", w, cx)
                    }),
                )
                .tooltip(move |w, cx| Tooltip::new(title.clone()).build(w, cx))
                .child(disk)
                .child(div().max_w(px(224.)).truncate().child(label))
                .child(div().flex_1())
                .when(pin, |tab| {
                    tab.child(
                        div()
                            .id(("pin", idx))
                            .size(px(14.))
                            .child(
                                img(if d.pinned { "pinTabButton_pinned.png" } else { "pinTabButton.png" })
                                    .size(px(14.)),
                            )
                            .on_click(cx.listener(move |pad, _, _, cx| {
                                pad.docs[idx].pinned = !pad.docs[idx].pinned;
                                pad.recovery.changed = true;
                                cx.notify()
                            })),
                    )
                })
                .when(close, |tab| {
                    tab.child(
                        div()
                            .id(("close", idx))
                            .text_size(px(15.))
                            .w(px(14.))
                            .text_center()
                            .hover(|s| s.bg(rgb(0xe46a63)).text_color(white()))
                            .on_click(cx.listener(move |pad, _, w, cx| {
                                cx.stop_propagation();
                                pad.select(idx, w, cx);
                                pad.dispatch("FILE_CLOSE", w, cx)
                            }))
                            .child(img("closeTabButton.png").size(px(13.))),
                    )
                });
            row = row.child(tab)
        }
        div().relative().w_full().flex_shrink_0().child(self.wheel_layer(None, false, cx)).child(row)
    }
}
